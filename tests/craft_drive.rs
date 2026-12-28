//! How the large sub moves, and what stops her.

use abyss::craft::deck::Frame;
use abyss::craft::drive::{self, Bump, DriveTuning, Motion, STOP, Wheel, touching};
use abyss::craft::fit::Stats;
use abyss::craft::grampus::BALLS;
use engine::prelude::*;

const STATS: Stats = Stats {
    speed: 62.0,
    lift: 26.0,
    hull: 600,
    rated: 380.0,
    power: 400.0,
    makes: 1.0,
    uses: 4.0,
    noise: 2.0,
    lamp: 200.0,
    sonar: 0.0,
    hold: 40,
    torpedoes: 0,
    tubes: 0,
};

const TUNING: DriveTuning = DriveTuning {
    response: 0.012,
    lift_response: 0.02,
    turn_response: 0.03,
    turn_still: 0.06,
    turn_speed: 0.22,
    bump_free: 8.0,
    bump_hurt: 1.2,
    draught: 20.0,
    sinks: 40.0,
};

/// Open water over the trench, clear of the floor and the walls.
const OPEN: Frame = Frame::new(vec3(3300.0, 2060.0, -120.0), 0.0);

fn sail(frame: &mut Frame, motion: &mut Motion, wheel: Wheel, water: f32, steps: u32) -> Vec<Bump> {
    (0..steps)
        .filter_map(|_| {
            let bump = drive::step(frame, motion, wheel, (1.0, water, 0.45), &STATS, (&BALLS, &TUNING));
            assert_eq!(touching(frame, &BALLS, &TUNING), None, "in the ground at {:?}", frame.pos);
            bump
        })
        .collect()
}

#[test]
fn she_keeps_to_an_order_and_is_slow_to_speed_and_to_stop() {
    let (mut frame, mut motion) = (OPEN, Motion::STILL);
    motion.ring(3);
    sail(&mut frame, &mut motion, Wheel::default(), 0.0, 60);
    let early = motion.vel.x;
    sail(&mut frame, &mut motion, Wheel::default(), 0.0, 200);
    assert!(early > 5.0 && early < 40.0 && motion.vel.x > early, "{early} then {}", motion.vel.x);
    motion.order = STOP;
    let from = frame.pos.x;
    sail(&mut frame, &mut motion, Wheel::default(), 0.0, 300);
    assert!(frame.pos.x - from > 20.0, "she ran on {}", frame.pos.x - from);
    assert!(motion.vel.x < 3.0);
}

#[test]
fn the_rudder_turns_her_more_with_way_on() {
    let turned = |order: i32| {
        let (mut frame, mut motion) = (OPEN, Motion::STILL);
        motion.ring(order);
        sail(&mut frame, &mut motion, Wheel::default(), 0.0, 120);
        sail(&mut frame, &mut motion, Wheel { rudder: 1.0, rise: 0.0 }, 0.0, 120);
        frame.heading
    };
    assert!(turned(0) > 0.03 && turned(2) > turned(0) * 1.5, "{} {}", turned(0), turned(2));
}

#[test]
fn she_floats_at_her_draught_and_sinks_when_swamped() {
    let (mut frame, mut motion) = (OPEN, Motion::STILL);
    let up = Wheel { rudder: 0.0, rise: 1.0 };
    sail(&mut frame, &mut motion, up, 0.0, 900);
    assert!(frame.pos.z <= -20.0 && frame.pos.z > -21.0, "at {}", frame.pos.z);
    sail(&mut frame, &mut motion, up, 0.8, 240);
    assert!(frame.pos.z < -23.0, "swamped at {}", frame.pos.z);
}

#[test]
fn a_wall_at_speed_hurts_her_and_a_nudge_does_not() {
    // South, from the water off the reef into its north edge.
    let start = Frame::new(vec3(2700.0, 3250.0, -80.0), std::f32::consts::FRAC_PI_2);
    let (mut frame, mut motion) = (start, Motion::STILL);
    motion.ring(3);
    let bumps = sail(&mut frame, &mut motion, Wheel::default(), 0.0, 1200);
    assert!(bumps.iter().any(|bump| bump.damage > 10), "{bumps:?}");
    // Still against it, she takes no more.
    let more = sail(&mut frame, &mut motion, Wheel::default(), 0.0, 300);
    assert!(more.is_empty(), "{more:?}");
}
