//! The rules of play: how the sub is steered and stopped, mining and its
//! noise, the creatures' hunt and bite, torpedoes, and the dock.

use std::f32::consts::PI;

use abyss::life::{Kind, Mood};
use abyss::seabed::{CEILING, DOCK, DOCK_HALF, LAND, Ore, Zone, floor_height, in_dock};
use abyss::sub::{START, START_HEADING};
use abyss::{Event, FIRE, MINE, Tuning, World};
use engine::prelude::*;

fn tuned(start: &str) -> Tuning {
    Tuning {
        start: start.into(),
        ..Tuning::default()
    }
}

/// A hold with so many pieces of copper, cobalt and lumen.
fn hold(copper: u32, cobalt: u32, lumen: u32) -> [u32; Ore::COUNT] {
    let mut hold = [0; Ore::COUNT];
    hold[Ore::Copper.index()] = copper;
    hold[Ore::Cobalt.index()] = cobalt;
    hold[Ore::Lumen.index()] = lumen;
    hold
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
    let world = World::new(1, tuned("dock"));
    assert_eq!((world.sub.pos, world.sub.heading), (START, START_HEADING));
    let (north, _) = played(world.clone(), "up:90");
    assert!(north.sub.pos.y < START.y - 60.0, "north to {}", north.sub.pos.y);
    assert!((north.sub.pos.x - START.x).abs() < 1.0);
    // A quarter turn to the right, then ahead: east.
    let counts = (PI / 2.0 / world.tuning.sub.sensitivity) as i32;
    let (east, _) = played(world, &format!("~{counts},0 up:90"));
    assert!(east.sub.pos.x > START.x + 60.0, "east to {}", east.sub.pos.x);
    assert!((east.sub.heading - 0.0).abs() < 0.01);
}

#[test]
fn a_look_down_is_a_dive_and_the_floor_stops_it() {
    let world = World::new(1, tuned("dock"));
    let radius = world.tuning.sub.radius;
    let (dived, _) = played(world, "~0,600 up:150");
    let pos = dived.sub.pos;
    assert!(pos.z < START.z - 30.0, "dived to {}", pos.z);
    let floor = floor_height(pos.x, pos.y);
    assert!(pos.z >= floor + radius - 0.01, "the sub at {} over a floor at {floor}", pos.z);
    // The tilt is held to its most, however far the mouse goes.
    assert_eq!(dived.sub.tilt, dived.tuning.sub.tilt_most);
}

#[test]
fn the_sub_rises_to_the_ceiling_and_no_further_and_sinks_with_b() {
    let (risen, _) = played(World::new(1, tuned("dock")), "a:300");
    assert!(risen.sub.pos.z > CEILING - 1.5 && risen.sub.pos.z <= CEILING);
    let (sunk, _) = played(risen, "b:60");
    assert!(sunk.sub.pos.z < CEILING - 20.0);
}

#[test]
fn the_dock_stops_the_sub() {
    // Sunk to the floor at the launch, turned round and driven south, at
    // the dock's legs.
    let world = World::new(1, tuned("dock"));
    let counts = (PI / world.tuning.sub.sensitivity) as i32;
    let (south, _) = played(world, &format!("b:90 ~{counts},0 up:300"));
    let pos = south.sub.pos;
    assert!(!in_dock(pos, south.tuning.sub.radius));
    assert!(pos.y < DOCK.y - DOCK_HALF, "the sub passed into the dock, to {}", pos.y);
    assert!(pos.y > DOCK.y - DOCK_HALF - 12.0, "the sub stopped short, at {}", pos.y);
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
    assert_eq!((cut.hold, cut.mined), (hold(1, 0, 0), 1));
    assert!(cut.mining.noise > 0.25, "noise {}", cut.mining.noise);
    let (quiet, _) = played(cut, "wait:200");
    assert_eq!(quiet.mining.noise, 0.0);
    assert_eq!(quiet.mining.cutting, None);
}

#[test]
fn the_laser_cuts_nothing_it_does_not_face() {
    let world = empty_sea("ore");
    // Turned half round first.
    let counts = (PI / world.tuning.sub.sensitivity) as i32;
    let (turned, events) = played(world, &format!("~{counts},0 mine:120"));
    assert!(events.is_empty(), "{events:?}");
    assert_eq!((turned.mined, turned.mining.noise), (0, 0.0));
}

#[test]
fn a_full_hold_cuts_no_more_and_says_so_once() {
    let mut world = empty_sea("ore");
    world.tuning.laser.shard_steps = 20;
    world.tuning.sub.hold = 2;
    let (full, events) = played(world, "mine:120");
    assert_eq!(full.held(), 2);
    let said = (events.iter())
        .filter(|(_, event)| *event == Event::HoldFull)
        .count();
    assert_eq!(said, 1, "{events:?}");
    assert!(full.hold_full);
}

#[test]
fn cutting_is_heard_further_the_longer_it_lasts() {
    let mut world = empty_sea("ore");
    // A snapper roams well past what it sees and past where cutting is heard
    // as it starts, but within what a long cut is heard.
    let middle = vec2(LAND / 2.0, LAND / 2.0);
    let far = world.sub.pos + (middle - world.sub.pos.ground()).normalized().at_height(0.0) * 280.0;
    let id = world.life.loose(&mut world.ids, &world.tuning.life.clone(), Kind::Snapper, far);
    world.life.creatures[0].mood = Mood::Roam;
    let at = world.life.creatures[0].pos;
    let apart = (at - world.sub.pos).length();
    assert!(apart > world.tuning.laser.hear_near + 110.0, "{apart} apart");
    assert!(apart < world.tuning.laser.hear_far - 110.0, "{apart} apart");

    let (quiet, events) = played(world.clone(), "wait:200");
    assert!(events.is_empty(), "with no cutting: {events:?}");
    assert_eq!(quiet.life.hunters(), 0);

    let (loud, events) = played(world, "mine:200");
    let heard = (events.iter())
        .find(|(_, event)| matches!(event, Event::Alerted { .. }))
        .unwrap_or_else(|| panic!("nothing heard the cutting: {events:?}"));
    assert!(heard.0 > 15, "heard at once, at frame {}", heard.0);
    assert_eq!(heard.1, Event::Alerted { count: 1 });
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
fn the_dock_banks_the_hold_mends_the_hull_and_loads_the_tubes() {
    let mut world = World::new(1, tuned("dock"));
    world.hold = hold(2, 1, 1);
    world.sub.hull = 40;
    world.sub.torpedoes = 3;
    let (docked, events) = played(world, "wait:400");
    let banked = Event::Banked {
        copper: 2,
        cobalt: 1,
        lumen: 1,
        credits: 4 + 4 + 10,
    };
    assert_eq!(events, [(1, banked)]);
    assert_eq!((docked.credits, docked.banked, docked.hold), (18, hold(2, 1, 1), hold(0, 0, 0)));
    assert_eq!(docked.sub.hull, docked.tuning.sub.hull);
    assert_eq!(docked.sub.torpedoes, docked.tuning.sub.torpedoes);
    assert!(docked.docked);
}

// The creatures.

#[test]
fn the_sea_is_stocked_with_each_kind_in_its_zone_and_each_harder_than_the_last() {
    let world = World::new(3, tuned("dock"));
    let life = &world.tuning.life;
    for kind in Kind::ALL {
        let of_kind: Vec<_> = (world.life.creatures.iter())
            .filter(|c| c.kind == kind)
            .collect();
        assert_eq!(of_kind.len(), life.breed(kind).count as usize, "{kind:?}");
        for creature in of_kind {
            assert_eq!(Kind::of(Zone::at(creature.home.ground())), kind, "{kind:?} {} at home", creature.id);
        }
    }
    assert!(life.snapper.hp < life.lancer.hp && life.lancer.hp < life.maw.hp);
    assert!(life.snapper.damage < life.lancer.damage && life.lancer.damage < life.maw.damage);
    // A lancer outruns the sub; the sub outruns a maw.
    assert!(life.lancer.speed > world.tuning.sub.speed);
    assert!(life.maw.speed < world.tuning.sub.speed);
}

#[test]
fn a_hunter_swims_at_the_sub_bites_it_and_falls_back() {
    let world = World::new(1, tuned("hunt"));
    assert_eq!(world.life.hunters(), 1);
    let hull = world.sub.hull;
    let (after, events) = played(world, "wait:240");
    let bites: Vec<_> = (events.iter())
        .filter_map(|(frame, event)| match event {
            Event::Bitten { kind: Kind::Snapper, damage, .. } => Some((*frame, *damage)),
            _ => None,
        })
        .collect();
    assert!(!bites.is_empty(), "no bite in 240 steps: {events:?}");
    let taken: i32 = bites.iter().map(|(_, damage)| damage).sum();
    assert_eq!(after.sub.hull, hull - taken);
    // Bites of one creature are apart by its wait at least.
    for pair in bites.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= u64::from(after.tuning.life.bite_wait));
    }
}

#[test]
fn nothing_hunts_by_the_dock() {
    let mut world = World::new(1, tuned("dock"));
    let near = world.sub.pos + vec3(60.0, 0.0, 10.0);
    world.life.loose(&mut world.ids, &world.tuning.life.clone(), Kind::Snapper, near);
    let (after, events) = played(world, "wait:300");
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(after.life.hunters(), 0);
    assert_eq!(after.sub.hull, after.tuning.sub.hull);
}

#[test]
fn a_lost_hull_loses_the_hold_and_a_new_sub_is_launched_at_the_dock() {
    let mut world = World::new(1, tuned("hunt"));
    world.sub.hull = 4;
    world.hold = hold(3, 0, 0);
    world.tuning.sub.relaunch = 60;
    let (after, events) = played(world, "wait:400");
    let lost = (events.iter())
        .find(|(_, event)| matches!(event, Event::SubLost { .. }))
        .unwrap_or_else(|| panic!("the hull was not lost: {events:?}"));
    assert_eq!(lost.1, Event::SubLost { ore: 3 });
    assert!(events.contains(&(lost.0 + 60, Event::Launched)), "{events:?}");
    assert_eq!((after.losses, after.hold), (1, hold(0, 0, 0)));
    assert!(after.sub.alive() && after.sub.hull == after.tuning.sub.hull);
    assert!((after.sub.pos - START).length() < 30.0);
    assert_eq!(after.life.hunters(), 0);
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
            world.sub.face(at, &tuning);
        }
        world.step(&Input::NONE.holding(FIRE), &mut events);
        steps += 1;
    }
    assert_eq!(world.kills, 1, "no kill in {steps} steps: {events:?}");
    assert!(events.iter().any(|e| matches!(e, Event::Killed { kind: Kind::Snapper, .. })));
    assert_eq!(world.life.hunters(), 0);
    assert_eq!(world.sub.hull, world.tuning.sub.hull, "it was struck before it bit");
}

#[test]
fn torpedoes_leave_one_a_wait_run_out_and_burst_on_the_floor() {
    let mut world = empty_sea("ore");
    world.tuning.sub.torpedoes = 2;
    world.sub.torpedoes = 2;
    let wait = world.tuning.torpedo.wait;
    let (after, events) = played(world, &format!("~0,200 fire:{}", wait * 3));
    let fired: Vec<u64> = (events.iter())
        .filter(|(_, event)| matches!(event, Event::Fired { .. }))
        .map(|(frame, _)| *frame)
        .collect();
    // The first step is the look down.
    assert_eq!(fired, [2, 2 + u64::from(wait)]);
    assert!(events.contains(&(2 + 2 * u64::from(wait), Event::Dry)));
    assert_eq!(after.sub.torpedoes, 0);
    // Fired down at the floor, each bursts on it.
    let bursts: Vec<_> = (events.iter())
        .filter_map(|(_, event)| match event {
            Event::Exploded { x, y, z } => Some(vec3(*x, *y, *z)),
            _ => None,
        })
        .collect();
    assert_eq!(bursts.len(), 2, "{events:?}");
    for at in bursts {
        assert!((at.z - floor_height(at.x, at.y)).abs() < 12.0, "a burst at {} over the floor", at.z);
    }
    let _ = MINE;
}

#[test]
fn a_blast_hurts_what_it_strikes_more_than_what_is_near_and_is_heard() {
    let mut world = empty_sea("ore");
    let ahead = world.sub.nose() + world.sub.facing() * 40.0;
    let tuning = world.tuning.life.clone();
    let struck = world.life.loose(&mut world.ids, &tuning, Kind::Maw, ahead);
    let near = world.life.loose(&mut world.ids, &tuning, Kind::Maw, ahead + vec3(0.0, 0.0, 30.0));
    for creature in &mut world.life.creatures {
        creature.mood = Mood::Roam;
    }
    let mut events = Vec::new();
    world.step(&Input::NONE.holding(FIRE), &mut events);
    for _ in 0..30 {
        world.step(&Input::NONE, &mut events);
    }
    let hp = |id: u32| world.life.creatures.iter().find(|c| c.id == id).map(|c| c.hp);
    let whole = world.tuning.life.maw.hp;
    assert_eq!(hp(struck), Some(whole - world.tuning.torpedo.damage), "{events:?}");
    assert_eq!(hp(near), Some(whole - world.tuning.torpedo.splash_damage), "{events:?}");
    assert_eq!(world.life.hunters(), 2);
}
