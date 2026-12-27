//! The rules of play in a sub: how it is steered and stopped, mining and its
//! noise, the creatures' hunt and bite, torpedoes, and the boat's service.
//! `tests/crew.rs` has the divers and the boat.

use std::f32::consts::PI;

use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::craft::Craft;
use abyss::life::{Kind, Mood, Quarry};
use abyss::seabed::{CEILING, LAND, Ore, Stands, blocked, floor_height};
use abyss::ways::facing;
use abyss::{Event, FIRE, Tuning, World, sub};
use engine::prelude::*;

fn tuned(start: &str) -> Tuning {
    Tuning {
        start: start.into(),
        ..Tuning::default()
    }
}

/// The sub member 1 pilots.
fn my_sub(world: &World) -> &Craft {
    let id = world.crew.get(1).helm().expect("member 1 is at a helm");
    world.crafts.get(id).expect("the sub")
}

fn my_sub_mut(world: &mut World) -> &mut Craft {
    let id = world.crew.get(1).helm().expect("member 1 is at a helm");
    world.crafts.get_mut(id).expect("the sub")
}

/// A run of `script` from `world`, to its end: the world then, and the
/// events with their frames.
fn played(world: World, script: &str) -> (World, Vec<(u64, Event)>) {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = (runner.events().iter())
        .map(|e| (e.frame, e.event.clone()))
        .collect();
    (runner.into_state(), events)
}

/// A world at a scenario with no creature in it.
fn empty_sea(start: &str) -> World {
    let mut world = World::new(1, tuned(start));
    world.life.creatures.clear();
    world
}

// The sub.

#[test]
fn up_drives_the_sub_the_way_it_faces_and_the_mouse_turns_it() {
    let mut world = empty_sea("ore");
    let start = vec3(LAND / 2.0, LAND / 2.0 + 200.0, -60.0);
    let craft = my_sub_mut(&mut world);
    (craft.pos, craft.heading, craft.tilt) = (start, -PI / 2.0, 0.0);
    let (north, _) = played(world.clone(), "up:90");
    let at = my_sub(&north).pos;
    assert!(at.y < start.y - 60.0, "north to {}", at.y);
    assert!((at.x - start.x).abs() < 1.0);
    // A quarter turn to the right, then ahead: east.
    let counts = (PI / 2.0 / world.tuning.sub.sensitivity) as i32;
    let (east, _) = played(world, &format!("~{counts},0 up:90"));
    let craft = my_sub(&east);
    assert!(craft.pos.x > start.x + 60.0, "east to {}", craft.pos.x);
    assert!(craft.heading.abs() < 0.01);
}

#[test]
fn a_look_down_is_a_dive_and_the_floor_stops_it() {
    let world = empty_sea("slope");
    let radius = world.tuning.sub.radius;
    let from = my_sub(&world).pos;
    let (dived, _) = played(world, "a:200 ~0,900 up:900");
    let craft = my_sub(&dived);
    let floor = floor_height(craft.pos.x, craft.pos.y);
    assert!(craft.pos.z >= floor + radius - 0.01, "the sub at {} over a floor at {floor}", craft.pos.z);
    assert!(craft.pos.z < floor + radius + 14.0, "from {} it dived only to {}", from.z, craft.pos.z);
    // The tilt is held to its most, however far the mouse goes.
    assert_eq!(craft.tilt, dived.tuning.sub.tilt_most);
}

#[test]
fn the_sub_rises_till_it_floats_and_no_further_and_sinks_with_b() {
    let (risen, _) = played(empty_sea("ore"), "a:400");
    assert_eq!(my_sub(&risen).pos.z, sub::AFLOAT);
    let (sunk, _) = played(risen, "b:60");
    assert!(my_sub(&sunk).pos.z < CEILING - 20.0);
}

// Mining.

#[test]
fn the_laser_cuts_a_shard_in_its_time_and_the_noise_rises_and_falls() {
    let mut world = empty_sea("ore");
    world.tuning.laser.shard_steps = 40;
    let (cut, events) = played(world, "mine:45");
    let mined: Vec<_> = (events.iter())
        .filter(|(_, event)| matches!(event, Event::Mined { .. }))
        .collect();
    assert_eq!(mined.len(), 1, "{events:?}");
    assert!(matches!(mined[0], (40, Event::Mined { ore: Ore::Copper, left: 3, .. })));
    assert_eq!((&my_sub(&cut).hold, cut.mined), (&Stock::of(&[(Good::Copper, 1)]), 1));
    assert!(cut.mining.noise > 0.25, "noise {}", cut.mining.noise);
    let (quiet, _) = played(cut, "wait:200");
    assert_eq!(quiet.mining.noise, 0.0);
    assert!(quiet.mining.beams.is_empty());
}

#[test]
fn the_laser_cuts_nothing_it_does_not_face() {
    let world = empty_sea("ore");
    // Turned half round first.
    let counts = (PI / world.tuning.sub.sensitivity) as i32;
    let (turned, _) = played(world, &format!("~{counts},0 mine:120"));
    assert_eq!((turned.mined, turned.mining.noise), (0, 0.0));
}

#[test]
fn a_full_hold_cuts_no_more_and_says_so_once() {
    let mut world = empty_sea("ore");
    world.tuning.laser.shard_steps = 20;
    world.tuning.vessels.pike.hold = 2;
    let (full, events) = played(world, "mine:120");
    assert_eq!(my_sub(&full).held(), 2);
    let said = (events.iter())
        .filter(|(_, event)| *event == Event::HoldFull { member: 1 })
        .count();
    assert_eq!(said, 1, "{events:?}");
    assert!(full.crew.get(1).full);
}

/// A sub at a torn hull of the deep, looking at it.
fn at_hulk() -> World {
    let mut world = empty_sea("trench");
    let spots = abyss::seabed::all_spots().iter().filter(|spot| spot.stands == Stands::Hulk);
    let (at, heading) = (spots.flat_map(|spot| (0..8).map(move |way| (spot, way as f32 * PI / 4.0))))
        .map(|(spot, heading)| (spot.pos() - facing(heading, 0.0) * 48.0 + vec3(0.0, 0.0, 9.0), heading))
        .find(|&(at, heading)| (0..5).all(|n| !blocked(at + facing(heading, 0.0) * (n as f32 * 9.0), 10.0)))
        .expect("a hull with room before it");
    let craft = my_sub_mut(&mut world);
    (craft.pos, craft.heading, craft.tilt) = (at, heading, 0.0);
    world
}

#[test]
fn a_plate_cut_from_a_torn_hull_is_three_pieces_of_scrap() {
    let mut world = at_hulk();
    world.tuning.laser.shard_steps = 20;
    let (cut, events) = played(world, "mine:25");
    let mined = events.iter().filter(|(_, event)| matches!(event, Event::Mined { ore: Ore::Scrap, .. })).count();
    assert_eq!(mined, 1, "{events:?}");
    assert_eq!(my_sub(&cut).hold, Stock::of(&[(Good::Scrap, 3)]));
}

#[test]
fn a_hold_takes_no_more_of_a_plate_than_it_has_room_for() {
    let mut world = at_hulk();
    world.tuning.laser.shard_steps = 20;
    world.tuning.vessels.pike.hold = 4;
    let (full, _) = played(world, "mine:100");
    assert_eq!(my_sub(&full).hold, Stock::of(&[(Good::Scrap, 4)]));
}

#[test]
fn cutting_is_heard_further_the_longer_it_lasts() {
    let mut world = empty_sea("ore");
    // A snapper roams well past what it sees and past where cutting is heard
    // as it starts, but within what a long cut is heard.
    let middle = vec2(LAND / 2.0, LAND / 2.0);
    let from = my_sub(&world).pos;
    let far = from + (middle - from.ground()).normalized().at_height(0.0) * 280.0;
    let id = world.life.loose(&mut world.ids, &world.tuning.life.clone(), Kind::Snapper, far);
    world.life.creatures[0].mood = Mood::Roam;
    let at = world.life.creatures[0].pos;
    let apart = (at - from).length();
    assert!(apart > world.tuning.laser.hear_near + 110.0, "{apart} apart");
    assert!(apart < world.tuning.laser.hear_far - 110.0, "{apart} apart");

    let (quiet, events) = played(world.clone(), "wait:200");
    let alerts = |events: &[(u64, Event)]| events.iter().any(|(_, e)| matches!(e, Event::Alerted { .. }));
    assert!(!alerts(&events), "with no cutting: {events:?}");
    assert_eq!(quiet.life.hunters(), 0);

    let (loud, events) = played(world, "mine:200");
    let heard = (events.iter())
        .find(|(_, event)| matches!(event, Event::Alerted { .. }))
        .unwrap_or_else(|| panic!("nothing heard the cutting: {events:?}"));
    assert!(heard.0 > 15, "heard at once, at frame {}", heard.0);
    assert!(matches!(heard.1, Event::Alerted { count: 1, .. }));
    let snapper = (loud.life.creatures.iter()).find(|c| c.id == id).expect("the snapper");
    assert!(snapper.hunting());
}

#[test]
fn a_shard_cut_in_the_trench_can_call_a_maw_and_one_on_the_shelf_calls_nothing() {
    for (start, kind) in [("trench", Some(Kind::Maw)), ("ore", None)] {
        let mut world = empty_sea(start);
        world.tuning.laser.shard_steps = 20;
        // Certain at the trench's floor, and less by the depth above it.
        world.tuning.laser.calls = if kind.is_some() { 4.0 } else { 0.0 };
        let (after, events) = played(world, "mine:25");
        let called: Vec<_> = (events.iter())
            .filter_map(|(_, event)| match event {
                Event::Called { kind, .. } => Some(*kind),
                _ => None,
            })
            .collect();
        assert_eq!(called, kind.into_iter().collect::<Vec<_>>(), "start = {start}");
        assert_eq!(after.life.hunters(), called.len());
    }
}

#[test]
fn the_boat_banks_a_sub_s_hold_mends_its_hull_and_loads_its_tubes() {
    let mut world = empty_sea("ore");
    let boat = world.crafts.home().pos;
    let craft = my_sub_mut(&mut world);
    craft.pos = boat + vec3(0.0, 90.0, -30.0);
    let hold = Stock::of(&[(Good::Copper, 2), (Good::Cobalt, 1), (Good::Lumen, 1)]);
    (craft.hold, craft.hull.points, craft.torpedoes) = (hold.clone(), 40, 3);
    world.supply.stores.add(Good::Torpedo, 5);
    let (served, events) = played(world, "wait:400");
    let banked: Vec<_> = (events.iter())
        .filter_map(|(frame, event)| match event {
            Event::Banked { pieces, .. } => Some((*frame, *pieces)),
            _ => None,
        })
        .collect();
    assert_eq!(banked, [(1, 4)]);
    assert_eq!(served.supply.stores, hold);
    let craft = my_sub(&served);
    assert_eq!(craft.held(), 0);
    assert_eq!(craft.hull.points, served.tuning.vessels.pike.hull);
    // Torpedoes are made or bought: it takes what the stores have.
    assert_eq!(craft.torpedoes, 3 + 5);
}

// The creatures.

#[test]
fn a_hunter_swims_at_the_sub_bites_it_and_falls_back() {
    let world = World::new(1, tuned("hunt"));
    assert_eq!(world.life.hunters(), 1);
    let hull = my_sub(&world).hull.points;
    let (after, events) = played(world, "wait:240");
    let bites: Vec<_> = (events.iter())
        .filter_map(|(frame, event)| match event {
            Event::Bitten { kind: Kind::Snapper, damage, who: Quarry::Craft(_), .. } => Some((*frame, *damage)),
            _ => None,
        })
        .collect();
    assert!(!bites.is_empty(), "no bite in 240 steps: {events:?}");
    let taken: i32 = bites.iter().map(|(_, damage)| damage).sum();
    assert_eq!(my_sub(&after).hull.points, hull - taken);
    // Bites of one creature are apart by its wait at least.
    for pair in bites.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= u64::from(after.tuning.life.bite_wait));
    }
}

#[test]
fn nothing_hunts_by_the_boat() {
    let mut world = empty_sea("hunt");
    let boat = world.crafts.home().pos;
    my_sub_mut(&mut world).pos = boat + vec3(0.0, 90.0, -30.0);
    let near = boat + vec3(0.0, 150.0, -30.0);
    world.life.loose(&mut world.ids, &world.tuning.life.clone(), Kind::Snapper, near);
    let (after, events) = played(world, "wait:300");
    assert!(!events.iter().any(|(_, e)| matches!(e, Event::Bitten { .. } | Event::Spotted { .. })), "{events:?}");
    assert_eq!(after.life.hunters(), 0);
}

#[test]
fn a_lost_hull_puts_the_pilot_in_the_water_and_the_sub_sinks_and_is_gone() {
    let mut world = World::new(1, tuned("hunt"));
    my_sub_mut(&mut world).hull.points = 4;
    world.tuning.sub.sinks = 60;
    let id = my_sub(&world).id;
    let (after, events) = played(world, "wait:300");
    let lost = (events.iter())
        .find(|(_, event)| matches!(event, Event::CraftLost { .. }))
        .unwrap_or_else(|| panic!("the hull was not lost: {events:?}"));
    assert!(lost.0 + 60 < 300);
    assert!(after.crafts.get(id).is_none(), "the wreck is still there");
    assert_eq!(after.crew.get(1).aboard(), None);
    assert!(after.losses >= 1);
}

// Torpedoes.

#[test]
fn a_torpedo_kills_the_snapper_it_strikes() {
    let mut world = World::new(1, tuned("hunt"));
    world.life.creatures.retain(|creature| creature.hunting());
    let mut events = Vec::new();
    let mut steps = 0;
    while world.kills == 0 && steps < 200 {
        // The sub is turned to face the snapper before each step.
        let at = world.life.creatures.iter().find(|c| c.hunting()).map(|c| c.pos);
        if let Some(at) = at {
            let tuning = world.tuning.sub.clone();
            sub::face(my_sub_mut(&mut world), at, &tuning);
        }
        world.step(&Input::NONE.holding(FIRE), &mut events);
        steps += 1;
    }
    assert_eq!(world.kills, 1, "no kill in {steps} steps: {events:?}");
    assert!(events.iter().any(|e| matches!(e, Event::Killed { kind: Kind::Snapper, .. })));
    assert_eq!(world.life.hunters(), 0);
    assert_eq!(my_sub(&world).hull.points, world.tuning.vessels.pike.hull, "it was struck before it bit");
}

#[test]
fn torpedoes_leave_one_a_wait_run_out_and_burst_on_the_floor() {
    let mut world = empty_sea("ore");
    world.tuning.vessels.pike.torpedoes = 2;
    my_sub_mut(&mut world).torpedoes = 2;
    let wait = world.tuning.torpedo.wait;
    let (after, events) = played(world, &format!("~0,200 fire:{}", wait * 3));
    let fired: Vec<u64> = (events.iter())
        .filter(|(_, event)| matches!(event, Event::Fired { .. }))
        .map(|(frame, _)| *frame)
        .collect();
    // The first step is the look down.
    assert_eq!(fired, [2, 2 + u64::from(wait)]);
    let dry = 2 + 2 * u64::from(wait);
    assert!(events.iter().any(|(frame, e)| *frame == dry && matches!(e, Event::Dry { .. })), "{events:?}");
    assert_eq!(my_sub(&after).torpedoes, 0);
    // Fired down at the floor, each bursts on it.
    let bursts: Vec<_> = (events.iter())
        .filter_map(|(_, event)| match event {
            Event::Exploded { at: [x, y, z], .. } => Some(vec3(*x, *y, *z)),
            _ => None,
        })
        .collect();
    assert_eq!(bursts.len(), 2, "{events:?}");
    for at in bursts {
        assert!((at.z - floor_height(at.x, at.y)).abs() < 12.0, "a burst at {} over the floor", at.z);
    }
}

#[test]
fn a_blast_hurts_what_it_strikes_most_and_what_is_off_it_less_and_is_heard() {
    let mut world = empty_sea("ore");
    let craft = my_sub(&world);
    let ahead = sub::nose(craft, world.tick) + sub::facing(craft.heading, craft.tilt) * 40.0;
    let tuning = world.tuning.life.clone();
    let aside = abyss::ways::aside(craft.heading) * 72.0;
    let struck = world.life.loose(&mut world.ids, &tuning, Kind::Maw, ahead);
    let near = world.life.loose(&mut world.ids, &tuning, Kind::Maw, ahead + aside);
    for creature in &mut world.life.creatures {
        creature.mood = Mood::Roam;
        creature.goal = creature.pos;
    }
    let mut events = Vec::new();
    world.step(&Input::NONE.holding(FIRE), &mut events);
    for _ in 0..30 {
        world.step(&Input::NONE, &mut events);
    }
    let hp = |id: u32| world.life.creatures.iter().find(|c| c.id == id).map(|c| c.hp);
    let whole = world.tuning.life.maw.hp;
    assert_eq!(hp(struck), Some(whole - world.tuning.torpedo.damage), "{events:?}");
    let (torpedo, left) = (&world.tuning.torpedo, hp(near).expect("it lives"));
    let took = whole - left;
    assert!((torpedo.splash_damage..torpedo.damage).contains(&took), "it took {took}: {events:?}");
    assert_eq!(world.life.hunters(), 2);
}
