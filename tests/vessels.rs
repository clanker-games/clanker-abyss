//! The large sub, docks and bases as players have them: boarding, walking,
//! the helm, the guns, breaches, wrecks, the bay, fittings, building, and all
//! of it saved, with one to four players.

use abyss::base::parts::Part;
use abyss::craft::fit::Fitting;
use abyss::craft::{Craft, CraftKind, grampus};
use abyss::crew::{At, Prompt};
use abyss::life::{Kind, Quarry};
use abyss::supply::goods::Good;
use abyss::vessels::VesselEvent;
use abyss::{Event, Tuning, World};
use engine::prelude::*;

fn started(start: &str) -> World {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    let mut world = World::new(1, tuning);
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

/// `world` after `script`, every step checked, a save of it among them, and
/// the events.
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

fn large(world: &World) -> &Craft {
    (world.crafts.list.iter()).find(|c| c.kind == CraftKind::Grampus).expect("a large sub")
}

fn large_mut(world: &mut World) -> &mut Craft {
    (world.crafts.list.iter_mut()).find(|c| c.kind == CraftKind::Grampus).expect("a large sub")
}

fn small(world: &World) -> &Craft {
    (world.crafts.list.iter()).find(|c| c.kind == CraftKind::Pike).expect("a small sub")
}

/// Stand a diver somewhere in the large sub, or in the base.
fn stand(world: &mut World, member: u8, id: u32, feet: Vec3, heading: f32) {
    let diver = world.crew.get_mut(member);
    diver.at = At::Deck { craft: id };
    diver.pos = feet;
    diver.vel = Vec3::ZERO;
    diver.heading = heading;
}

fn told(events: &[Event], is: impl Fn(&VesselEvent) -> bool) -> bool {
    events.iter().any(|event| matches!(event, Event::Vessel(event) if is(event)))
}

/// The world as a save of it makes it again.
fn saved(world: &World) -> World {
    let save = world.save().expect("it saves");
    World::load(1, world.tuning.clone(), &save).expect("the save loads")
}

#[test]
fn an_order_stands_with_no_one_at_the_helm() {
    let world = started("grampus");
    let from = large(&world).pos;
    // Two rings ahead, then off the helm and aft.
    let (gone, events) = played(world, "up:1 wait:5 up:1 wait:5 use:1 down:200");
    assert!(told(&events, |event| matches!(event, VesselEvent::Rang { order: 3, .. })));
    let diver = gone.crew.get(1);
    assert!(matches!(diver.at, At::Deck { .. }));
    assert!(diver.pos.x < 120.0, "still at x {}", diver.pos.x);
    let went = (large(&gone).pos - from).length();
    assert!(went > 25.0, "she went {went}");
    // And the diver went with her.
    assert!((gone.body(1) - large(&gone).pos).length() < 160.0);
}

#[test]
fn a_crewmate_walks_her_rooms_while_another_drives() {
    let mut world = started("grampus");
    let id = large(&world).id;
    // The second comes in, and stands aft in the workshop.
    (world, _) = played(world, "wait:1 | a:1");
    stand(&mut world, 2, id, vec3(30.0, 0.0, grampus::UPPER), 0.0);
    let (after, _) = played(world, "up:1 wait:2 up:1 wait:2 right:240 | up:120 wait:120");
    let walker = after.crew.get(2);
    assert_eq!(walker.at, At::Deck { craft: id });
    assert_eq!(walker.pos.z, grampus::UPPER);
    assert!(walker.pos.x > 55.0, "walked to x {}", walker.pos.x);
    assert!(large(&after).heading > 0.05, "she turned to {}", large(&after).heading);
}

#[test]
fn a_diver_leaves_by_the_pool_and_comes_back_by_it() {
    let mut world = started("grampus");
    let id = large(&world).id;
    let hatch = vec3(84.0, 1.0, grampus::LOWER);
    stand(&mut world, 1, id, hatch, std::f32::consts::FRAC_PI_2);
    assert_eq!(world.prompt(1), Some(Prompt::Out { hull: id }));
    let (out, events) = played(world, "use:1 wait:20");
    assert_eq!(out.crew.get(1).at, At::Water);
    assert!(events.iter().any(|event| matches!(event, Event::Dived { member: 1, .. })));
    assert_eq!(out.prompt(1), Some(Prompt::Climb { craft: id }));
    let (back, _) = played(out, "use:1 wait:2");
    assert_eq!(back.crew.get(1).at, At::Deck { craft: id });
    assert_eq!(back.crew.get(1).pos.z, grampus::LOWER);
}

#[test]
fn ladders_lead_between_her_decks() {
    let mut world = started("grampus");
    let id = large(&world).id;
    let ladder = grampus::LADDERS[0].at;
    stand(&mut world, 1, id, ladder.at_height(grampus::LOWER), 0.0);
    let (up, _) = played(world, "a:90");
    assert_eq!(up.crew.get(1).pos.z, grampus::UPPER);
    let (down, _) = played(up, "b:90");
    assert_eq!(down.crew.get(1).pos.z, grampus::LOWER);
}

#[test]
fn a_bite_breaches_the_room_it_is_at_and_a_diver_welds_it() {
    let mut world = started("grampus");
    let craft = large_mut(&mut world);
    let (deck, id) = (craft.deck().expect("rooms"), craft.id);
    let mut ids = Ids::new();
    let tuning = Tuning::default();
    let stats = craft.stats(&tuning);
    let of = abyss::craft::hull::Of { deck: &deck, stats: &stats, tuning: &tuning.vessels.hull };
    craft.hull.hit(tuning.vessels.hull.breach_every, vec3(-120.0, 30.0, 5.0), of, &mut ids, &mut Vec::new());
    // Her pumps keep up with one breach so near the surface.
    craft.hull.pumps = false;
    let breach = craft.hull.breaches[0].clone();
    assert_eq!(usize::from(breach.room), grampus::ENGINE);

    // It floods, and is dry again a while after it is welded.
    let (wet, _) = played(world, "wait:240");
    assert!(large(&wet).hull.water[grampus::ENGINE] > 0.01);
    let mut wet = wet;
    let x = breach.at.x.clamp(-138.0, -90.0);
    // From between the engines, which stand along the walls.
    stand(&mut wet, 1, id, vec3(x, 6.0, grampus::UPPER), 0.0);
    assert!(matches!(wet.prompt(1), Some(Prompt::Weld { .. })), "{:?}", wet.prompt(1));
    let (dry, events) = played(wet, "use:120 wait:200");
    assert!(told(&events, |event| matches!(event, VesselEvent::Welded { member: 1, .. })));
    assert!(large(&dry).hull.breaches.is_empty());
}

#[test]
fn what_hunts_her_bites_her_hull() {
    let mut world = started("grampus");
    // Away from the boat, where nothing hunts.
    let at = large(&world).pos;
    world.tuning.boat.safe = 10.0;
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Lancer, at + vec3(-150.0, 90.0, 0.0));
    let whole = large(&world).hull.points;
    let (bitten, events) = played(world, "wait:500");
    assert!(events.iter().any(|event| {
        matches!(event, Event::Bitten { who: Quarry::Craft(_), .. })
    }));
    assert!(large(&bitten).hull.points < whole);
}

#[test]
fn the_guns_the_shock_and_the_ping_work_from_their_posts() {
    let mut world = started("grampus");
    let at = large(&world).pos;
    let racks = large(&world).torpedoes;
    assert!(racks > 0);
    let World { life, ids, tuning, .. } = &mut world;
    let near = at + vec3(0.0, 60.0, 0.0);
    life.loose(ids, &tuning.life, Kind::Snapper, near);
    let (after, events) = played(world, "ping:1 wait:2 mine:1 wait:2 fire:1 wait:10");
    assert!(told(&events, |event| matches!(event, VesselEvent::Pinged { .. })));
    assert!(told(&events, |event| matches!(event, VesselEvent::Shocked { .. })));
    assert_eq!(large(&after).torpedoes, racks - 1);
    // With a gunner at the guns the helm no longer fires.
    let mut two = after;
    (two, _) = played(two, "wait:1 | a:1");
    let id = large(&two).id;
    two.crew.get_mut(1).at = At::Helm { craft: id };
    stand(&mut two, 2, id, vec3(66.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    assert_eq!(two.prompt(2), Some(Prompt::Guns { craft: id }));
    let before = large(&two).torpedoes;
    let (fired, _) = played(two, "wait:60 fire:4 | use:1 wait:59 wait:4");
    assert_eq!(large(&fired).torpedoes, before);
    let (fired, _) = played(fired, "wait:9 | fire:1 wait:8");
    assert_eq!(large(&fired).torpedoes, before - 1);
}

#[test]
fn a_small_sub_leaves_the_bay_and_docks_in_it_again() {
    let mut world = started("grampus");
    let (id, sub) = (large(&world).id, small(&world).id);
    stand(&mut world, 1, id, vec3(14.0, -20.0, grampus::LOWER), std::f32::consts::FRAC_PI_2);
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: sub }));
    let (out, events) = played(world, "use:1 wait:5");
    assert!(told(&events, |event| matches!(event, VesselEvent::Undocked { .. })));
    assert_eq!(out.crew.get(1).at, At::Helm { craft: sub });
    assert!(small(&out).docked.is_none());
    assert_eq!(out.prompt(1), Some(Prompt::Dock { craft: sub }));
    let (back, events) = played(out, "use:1 wait:5");
    assert!(told(&events, |event| matches!(event, VesselEvent::Docked { .. })));
    assert!(small(&back).docked.is_some());
    assert_eq!(back.crew.get(1).at, At::Deck { craft: id });
    // It goes where she goes.
    let mut back = back;
    back.crew.get_mut(1).at = At::Helm { craft: id };
    let (gone, _) = played(back, "up:1 wait:2 up:1 wait:200");
    let hung = small(&gone).pos - large(&gone).pos;
    assert!(hung.length() < 40.0, "it hangs at {hung:?} from her");
}

#[test]
fn a_wreck_lies_where_it_sank_till_it_is_patched() {
    let mut world = started("grampus");
    large_mut(&mut world).hull.points = 1;
    world.tuning.vessels.grampus.rated = -1.0e6;
    let id = large(&world).id;
    let (sunk, events) = played(world, "wait:100");
    assert!(events.iter().any(|event| matches!(event, Event::CraftLost { .. })));
    assert!(large(&sunk).dead);
    let mut sunk = saved(&sunk);
    sunk.tuning.vessels.grampus.rated = 380.0;
    assert!(large(&sunk).dead, "a save forgot that she is a wreck");
    let _ = id;
    // A diver beside her patches her.
    let beside = large(&sunk).frame().to_world(vec3(0.0, 52.0, 0.0));
    (sunk, _) = played(sunk, "wait:1");
    let diver = sunk.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, beside);
    sunk.tuning.supply.gear.air[0] = 1666.0;
    sunk.crew.get_mut(1).air = 99_000;
    assert!(matches!(sunk.prompt(1), Some(Prompt::Patch { .. })), "{:?}", sunk.prompt(1));
    sunk.tuning.vessels.drive.sinks = 0.0;
    let (raised, events) = played(sunk, "use:380");
    assert!(told(&events, |event| matches!(event, VesselEvent::Raised { .. })));
    assert!(!large(&raised).dead && large(&raised).hull.points >= 50);
}

#[test]
fn a_small_sub_under_its_rating_is_crushed_and_plates_take_it_deeper() {
    let mut world = started("ore");
    world.tuning.vessels.pike.rated = 0.0;
    let (crushed, events) = played(world, "wait:200");
    assert!(told(&events, |event| matches!(event, VesselEvent::Crushed { .. })));
    assert!(small(&crushed).hull.points < crushed.tuning.vessels.pike.hull);
    let world = started("trench");
    assert!(small(&world).stats(&world.tuning).rated > world.tuning.vessels.pike.rated);
    let (_, events) = played(world, "wait:200");
    assert!(!told(&events, |event| matches!(event, VesselEvent::Crushed { .. })));
}

#[test]
fn the_refit_console_fits_from_the_stores_and_paints() {
    let mut world = started("sub");
    let home = world.crafts.home().id;
    let sub = small(&world).id;
    world.supply.stores.add(Good::of_fitting(Fitting::PikePlating).expect("a good"), 1);
    let table = abyss::boat::STATIONS.iter().find(|s| s.does == abyss::craft::Does::Refit);
    world.crew.get_mut(1).pos = table.expect("a refit station").to;
    assert_eq!(world.prompt(1), Some(Prompt::Refit { hull: home }));
    assert_eq!(world.yard(home), [home, sub]);
    let paint = small(&world).look.paint;
    // On to the sub, plating in its first slot, and down to its paint.
    let script = "use:1 wait:1 build:1 wait:1 right:1 wait:1 a:1 wait:1 \
                  down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 \
                  right:1 wait:1 b:1 wait:1";
    let whole = small(&world).hull.points;
    let (after, events) = played(world, script);
    assert!(told(&events, |event| matches!(event, VesselEvent::Fitted { craft, .. } if *craft == sub)));
    assert!(small(&after).fits.has(Fitting::PikePlating));
    assert!(small(&after).hull.points > whole);
    assert_ne!(small(&after).look.paint, paint);
    assert_eq!(after.spare(Fitting::PikePlating), 0);
    assert!(after.crew.get(1).panel.is_none());
    assert_eq!(small(&saved(&after)).fits, small(&after).fits);
}

#[test]
fn the_damage_console_shuts_doors_and_stops_the_pumps() {
    let mut world = started("grampus");
    let id = large(&world).id;
    stand(&mut world, 1, id, vec3(-29.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    assert_eq!(world.prompt(1), Some(Prompt::Damage { hull: id }));
    let (after, _) = played(world, "use:1 wait:1 a:1 wait:1 down:1 wait:1 a:1 wait:1 b:1 wait:2");
    let hull = &large(&after).hull;
    assert!(!hull.pumps);
    assert_eq!(hull.shut.count_ones() as usize, grampus::DOORS.len());
    assert!(after.crew.get(1).panel.is_none());
}

#[test]
fn a_base_is_built_and_taken_down_by_hand() {
    let mut world = started("base");
    let id = world.crafts.bases[0].id;
    let pieces = world.crafts.bases[0].pieces.len();
    // From the first room, looking at a corner that is free.
    let part = Part::Locker;
    let good = Good::of_part(part).expect("a kit");
    let had = world.stored(good);
    world.crew.get_mut(1).build = Some(part);
    let diver = world.crew.get_mut(1);
    (diver.heading, diver.tilt) = (2.4, 0.4);
    assert!(world.ghost(1).is_some_and(|ghost| ghost.ok.is_ok()), "{:?}", world.ghost(1));
    let (built, events) = played(world, "fire:1 wait:2");
    assert!(told(&events, |event| matches!(event, VesselEvent::Built { part: Part::Locker, .. })));
    assert_eq!(built.crafts.bases[0].pieces.len(), pieces + 1);
    assert_eq!(built.stored(good), had - 1);
    let (taken, events) = played(built, "mine:1 wait:2");
    assert!(told(&events, |event| matches!(event, VesselEvent::Taken { .. })));
    assert_eq!(taken.crafts.bases[0].pieces.len(), pieces);
    assert_eq!(taken.stored(good), had);
    assert_eq!(taken.crafts.bases[0].id, id);
}

#[test]
fn a_diver_goes_out_by_the_hatch_and_in_again() {
    let mut world = started("base");
    let id = world.crafts.bases[0].id;
    let floor = world.crew.get(1).pos.z;
    let (heading, x) = (std::f32::consts::PI, -15.0);
    stand(&mut world, 1, id, vec3(x, 0.0, floor), heading);
    assert_eq!(world.prompt(1), Some(Prompt::Out { hull: id }));
    let (out, _) = played(world, "use:1 wait:10");
    assert_eq!(out.crew.get(1).at, At::Water);
    assert!(out.crafts.within(out.body(1)).is_none());
    assert_eq!(out.prompt(1), Some(Prompt::Climb { craft: id }));
    let (back, _) = played(out, "use:1 wait:3");
    assert_eq!(back.crew.get(1).at, At::Deck { craft: id });
    // And walks through the passage to the far room.
    let (far, _) = played(back, "up:200");
    assert!(far.crew.get(1).pos.x > 80.0, "walked to x {}", far.crew.get(1).pos.x);
}

#[test]
fn who_sleeps_in_a_bunk_wakes_there_and_a_save_keeps_it() {
    let mut world = started("base");
    let base = &world.crafts.bases[0];
    let (id, bunk) = (base.id, *base.pieces.iter().find(|p| p.part == Part::Bunk).expect("a bunk"));
    let station = abyss::base::plan::inside(base).stations.into_iter()
        .find(|s| s.post == abyss::craft::station::Post::Bunk)
        .expect("a place by the bunk");
    stand(&mut world, 1, id, station.feet, station.facing);
    assert_eq!(world.prompt(1), Some(Prompt::Bunk { piece: bunk.id }));
    let (slept, _) = played(world, "use:1 wait:2");
    assert_eq!(slept.crew.get(1).bunk, Some(bunk.id));
    // Out cold in the sea, they wake in the base.
    let mut cold = slept.clone();
    let beside = cold.crafts.bases[0].frame.to_world(vec3(-60.0, 0.0, 40.0));
    let diver = cold.crew.get_mut(1);
    (diver.at, diver.pos, diver.health) = (At::Water, beside, 0);
    cold.tuning.diver.out = 20;
    let (awake, _) = played(cold, "wait:40");
    assert_eq!(awake.crew.get(1).at, At::Deck { craft: id });
    // And from a save they come in there.
    let (again, _) = played(saved(&slept), "wait:3");
    let home = again.crafts.bases[0].id;
    assert_eq!(again.crew.get(1).at, At::Deck { craft: home });
}

#[test]
fn a_save_keeps_the_large_sub_what_she_carries_and_the_base() {
    let mut world = started("grampus");
    let mut other = started("base");
    world.crafts.bases = std::mem::take(&mut other.crafts.bases);
    (world, _) = played(world, "wait:30");
    let again = saved(&world);
    let (a, b) = (large(&world), large(&again));
    assert_eq!((&a.fits, a.look, &a.hull.water, a.torpedoes), (&b.fits, b.look, &b.hull.water, b.torpedoes));
    assert!(small(&again).docked.is_some());
    assert_eq!(again.crafts.docked_in(b.id).map(|craft| craft.kind), Some(CraftKind::Pike));
    let (one, two) = (&world.crafts.bases[0], &again.crafts.bases[0]);
    let shape = |base: &abyss::base::Base| -> Vec<_> {
        base.pieces.iter().map(|p| (p.part, p.cell, p.side)).collect()
    };
    assert_eq!(shape(one), shape(two));
    assert_eq!((one.hull.power, one.air), (two.hull.power, two.air));
}

/// Four players at once: one drives, one mans the guns, one works a console,
/// one is out in the water. It runs the same twice and from any frame.
#[test]
fn four_play_her_at_once_and_it_comes_out_the_same_from_any_frame() {
    let mut world = started("grampus");
    let id = large(&world).id;
    (world, _) = played(world, "wait:2 | a:1 | a:1 | a:1");
    stand(&mut world, 2, id, vec3(66.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    stand(&mut world, 3, id, vec3(-29.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    stand(&mut world, 4, id, vec3(84.0, 1.0, grampus::LOWER), std::f32::consts::FRAC_PI_2);
    let at = large(&world).pos;
    world.tuning.boat.safe = 10.0;
    for (kind, off) in [(Kind::Snapper, vec3(90.0, 120.0, 0.0)), (Kind::Lancer, vec3(-100.0, 130.0, 10.0))] {
        let World { life, ids, tuning, .. } = &mut world;
        life.loose(ids, &tuning.life, kind, at + off);
    }
    let script = "up:1 wait:3 up:1 wait:30 right:120 mine:1 wait:30 ping:1 wait:200 \
                  | wait:2 use:1 wait:4 ~200,20:10 fire:120 ~-100,0:10 fire:100 \
                  | wait:5 use:1 wait:4 a:1 wait:20 down:1 wait:4 a:1 wait:40 a:1 wait:20 b:1 up:60 \
                  | wait:8 use:1 wait:8 up:60 fire:60 down:80 use:1 wait:30 a:60";
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure}");
    }
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
}
