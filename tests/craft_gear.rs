//! The sonar, the arc ring and the decoys.

use abyss::craft::deck::Frame;
use abyss::craft::gear::{Gear, GearTuning, NoShock, drop_decoy, from_hull, step_decoys};
use abyss::craft::grampus::BALLS;
use abyss::life::{Kind, Life, Mood};
use abyss::{Tuning, World};
use engine::prelude::*;

fn sea() -> (Life, Ids, GearTuning, Tuning) {
    let tuning = Tuning::default();
    let mut world = World::new(1, tuning.clone());
    world.life.creatures.clear();
    (world.life, world.ids, tuning.vessels.gear.clone(), tuning)
}

const FRAME: Frame = Frame::new(vec3(3300.0, 2060.0, -300.0), 0.0);

#[test]
fn a_ping_runs_out_and_marks_what_it_has_passed_for_a_while() {
    let (mut life, _, tuning, _) = sea();
    let (mut gear, mut power) = (Gear::default(), 50.0);
    assert!(gear.send_ping((FRAME.pos, 0.0), &mut power, &mut life, 0, &tuning).is_none(), "no sonar");
    assert!(gear.send_ping((FRAME.pos, 900.0), &mut power, &mut life, 0, &tuning).is_some());
    assert_eq!(power, 45.0);
    assert!(gear.send_ping((FRAME.pos, 900.0), &mut power, &mut life, 0, &tuning).is_none(), "too soon");
    let ping = gear.ping.unwrap();
    let thing = FRAME.pos + vec3(420.0, 0.0, 0.0);
    assert_eq!(ping.shows(thing, 50, &tuning), 0.0, "not there yet");
    assert!(ping.shows(thing, 62, &tuning) > 0.9);
    assert!(ping.shows(thing, 300, &tuning) < 0.6);
    for tick in 0..2000 {
        gear.step(tick, &tuning);
    }
    assert_eq!(gear.ping, None);
}

#[test]
fn a_shock_hurts_and_throws_off_what_is_close_along_the_whole_hull_and_nothing_far() {
    let (mut life, mut ids, tuning, all) = sea();
    // By the stern, by the bow, and well off the side.
    let near = life.loose(&mut ids, &all.life, Kind::Maw, FRAME.pos + vec3(-150.0, 50.0, 0.0));
    let bow = life.loose(&mut ids, &all.life, Kind::Snapper, FRAME.pos + vec3(150.0, -50.0, 0.0));
    let far = life.loose(&mut ids, &all.life, Kind::Lancer, FRAME.pos + vec3(0.0, 150.0, 0.0));
    let (mut gear, mut power) = (Gear::default(), 100.0);
    let shocked = gear.shock((&FRAME, &BALLS), &mut power, &mut life, 5, &tuning).unwrap();
    assert_eq!((shocked.struck, shocked.killed), (2, vec![bow]));
    assert_eq!(gear.arcs.len(), 2, "a bolt to each");
    let of = |id: u32| life.creatures.iter().find(|c| c.id == id).unwrap();
    assert!(matches!(of(near).mood, Mood::Recoil { .. }) && of(near).vel.y > 50.0);
    assert_eq!(of(near).hp, all.life.maw.hp - tuning.arc_damage);
    assert_eq!(of(far).hp, all.life.lancer.hp);
    assert_eq!(gear.shock((&FRAME, &BALLS), &mut power, &mut life, 6, &tuning), Err(NoShock::Charging(tuning.arc_wait)));
    // With nothing within its reach it takes no power, and may soon be tried again.
    let (mut empty, _, _, _) = sea();
    empty.creatures.clear();
    let (mut gear, before) = (Gear::default(), power);
    assert_eq!(gear.shock((&FRAME, &BALLS), &mut power, &mut empty, 7, &tuning), Err(NoShock::NothingNear));
    assert!(power == before && gear.arc_wait < 60 && gear.arc.is_some());
    let mut none = 1.0;
    assert_eq!(Gear::default().shock((&FRAME, &BALLS), &mut none, &mut life, 8, &tuning), Err(NoShock::NoPower));
}

#[test]
fn the_hull_s_nearest_side_is_how_far_off_a_place_is() {
    assert!(from_hull(&FRAME, &BALLS, FRAME.pos) < -30.0);
    let off = from_hull(&FRAME, &BALLS, FRAME.pos + vec3(0.0, 80.0, 0.0));
    assert!((off - 44.0).abs() < 0.1, "{off}");
}

#[test]
fn a_decoy_calls_for_its_time_and_no_more_than_the_most_are_out() {
    let (_, mut ids, tuning, _) = sea();
    let (mut decoys, mut gear) = (Vec::new(), Gear::default());
    for _ in 0..5 {
        gear.decoy_wait = 0;
        drop_decoy(&mut decoys, &mut gear, FRAME.pos, &mut ids, &tuning);
    }
    assert_eq!(decoys.len(), tuning.decoy_most);
    for _ in 0..tuning.decoy_life {
        step_decoys(&mut decoys);
    }
    assert!(decoys.is_empty());
}
