//! The boxes of the earlier crew: where they lie, and what opening one does.

use abyss::crew::{At, Prompt};
use abyss::finds::{FINDS, places};
use abyss::heights::START_BOAT;
use abyss::seabed::{Zone, floor_height, solid};
use abyss::supply::goods::Good;
use abyss::{Event, Tuning, World};
use engine::prelude::*;

/// `world` after `script`, and the events.
fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

/// A game whose first member swims beside a box and looks at it, after a
/// script that says who is there.
fn beside(find: usize, script: &str) -> World {
    let (mut world, _) = played(World::new(5, Tuning { start: "boat".into(), ..Tuning::default() }), script);
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    let at = places()[find];
    let open = (0..8)
        .map(|n| Vec2::from_angle(n as f32 * 0.78) * 9.0)
        .find(|off| !solid(at + off.at_height(9.0), 3.0))
        .expect("room beside the box");
    let diver = world.crew.get_mut(1);
    diver.at = At::Water;
    diver.pos = at + open.at_height(9.0);
    (diver.heading, diver.tilt, diver.vel) = (trig::atan2(-open.y, -open.x), 0.0, Vec3::ZERO);
    world
}

#[test]
fn each_zone_has_two_boxes_or_more_on_open_ground() {
    for zone in Zone::ALL {
        assert!(FINDS.iter().filter(|find| find.zone == zone).count() >= 2, "{}", zone.title());
    }
    // A save keeps which are open as a bit each.
    assert!(FINDS.len() <= 32);
    // What the east has, one in each of its parts and two on its reef.
    assert_eq!(FINDS[18..].iter().filter(|find| find.at.0 > 6144.0).count(), 7);
    for (find, at) in FINDS.iter().zip(places()) {
        // The throat runs under the reef.
        let here = Zone::at(at.ground());
        assert!(here == find.zone || find.title == "The throat", "{} is in {}", find.title, here.title());
        let steep = (0..8)
            .map(|n| at.ground() + Vec2::from_angle(n as f32 * 0.78) * 10.0)
            .map(|by| (floor_height(by.x, by.y) - at.z).abs())
            .fold(0.0, f32::max);
        assert!(steep < 6.0, "{} lies on a slope of {steep} in 10", find.title);
        let ways = (0..8)
            .map(|n| *at + (Vec2::from_angle(n as f32 * 0.78) * 12.0).at_height(9.0))
            .filter(|by| !solid(*by, 3.0))
            .count();
        assert!(ways >= 6, "{} is open from {ways} of 8 sides", find.title);
        for line in find.lines {
            assert!(line.len() <= 40, "{line} is too long for the feed");
        }
    }
    let near = |at: &Vec3| (at.ground() - START_BOAT.ground()).length();
    assert!(near(&places()[0]) < 160.0, "the first is not in sight of the boat");
}

#[test]
fn every_box_opens_once_and_gives_what_is_in_it() {
    for (index, find) in FINDS.iter().enumerate() {
        let world = beside(index, "wait:2");
        assert_eq!(world.prompt(1), Some(Prompt::Find { find: index }), "{}", find.title);
        let held = |world: &World| -> u32 {
            let floats = world.supply.hands.loot.iter().map(|loot| &loot.goods);
            floats.chain([&world.crew.get(1).kit.pack])
                .map(|stock| find.goods.iter().map(|&(good, _)| stock.count(good)).sum::<u32>())
                .sum()
        };
        let before = held(&world);
        let (world, events) = played(world, "use:1 wait:1");
        assert!(events.iter().any(|e| matches!(e, Event::Found { member: 1, .. })), "{}", find.title);
        let given: u32 = find.goods.iter().map(|&(_, count)| count).sum();
        assert_eq!(held(&world) - before, given, "{}", find.title);
        assert_ne!(world.prompt(1), Some(Prompt::Find { find: index }), "{} opens twice", find.title);
        assert!(world.crew.get(1).kit.notes.iter().any(|note| note.text == find.lines[1]));
    }
}

#[test]
fn the_whole_crew_reads_it_and_a_save_keeps_it() {
    let world = beside(3, "wait:2 | up:2 | up:2");
    let (world, _) = played(world, "use:1 wait:1");
    assert_eq!(world.crew.here().len(), 3);
    for member in world.crew.here() {
        let notes = &world.crew.get(member).kit.notes;
        assert!(notes.iter().any(|note| note.text == FINDS[3].lines[0]), "member {member} was not told");
    }
    let again = World::from_kept(5, Tuning::default(), world.kept()).expect("a world");
    assert!(again.opened(3) && !again.opened(2));
}

#[test]
fn a_full_pack_leaves_the_rest_by_the_box() {
    let mut world = beside(6, "wait:2");
    let tuning = world.tuning.supply.clone();
    world.crew.get_mut(1).kit.gather(Good::Scrap, 99, &tuning);
    let (world, _) = played(world, "use:1 wait:1");
    let floats: u32 = world.supply.hands.loot.iter().map(|loot| loot.goods.count(Good::Cell)).sum();
    assert_eq!(floats, 2);
}
