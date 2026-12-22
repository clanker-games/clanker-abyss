//! How the large sub moves: slowly to speed, slowly to a stop, and by an
//! order that stands.
//!
//! The helm gives an order, from astern to full ahead, and she keeps to it
//! with no one at the wheel: a crew of one can set her going and walk aft to
//! weld. The rudder and the ballast are held. She is a row of balls to the
//! floor and the rocks, and what stops her at speed hurts her.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::deck::Frame;
use super::fit::Stats;
use crate::seabed;
use crate::sub::wrapped;

/// The large sub's handling.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DriveTuning {
    /// The share of the speed asked for that she gains a step, ahead, up and
    /// down, and turning.
    pub response: f32,
    pub lift_response: f32,
    pub turn_response: f32,
    /// Radians a second she turns with the rudder over, at a stand and at
    /// speed.
    pub turn_still: f32,
    pub turn_speed: f32,
    /// Units a second she may touch at unhurt, and the hull each unit past it
    /// takes.
    pub bump_free: f32,
    pub bump_hurt: f32,
    /// How high she floats: her middle is never nearer the surface.
    pub draught: f32,
    /// Units a second she sinks with every room full.
    pub sinks: f32,
}

/// The orders of the helm, astern to full ahead, and the share of her speed
/// each is.
pub const ORDERS: [(&str, f32); 5] = [
    ("ASTERN", -0.35),
    ("STOP", 0.0),
    ("SLOW", 0.35),
    ("HALF", 0.65),
    ("FULL", 1.0),
];
pub const STOP: u8 = 1;

/// How a craft is moving.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Motion {
    /// Units a second, in the sea's own axes.
    pub vel: Vec3,
    /// Radians a second.
    pub turn: f32,
    /// The order that stands, by its place in [`ORDERS`].
    pub order: u8,
    /// How far the screws have turned, in 256ths of a turn.
    pub prop: u32,
}

impl Motion {
    pub const STILL: Motion = Motion {
        vel: vec3(0.0, 0.0, 0.0),
        turn: 0.0,
        order: STOP,
        prop: 0,
    };

    /// Ring for more speed, or for less.
    pub fn ring(&mut self, by: i32) {
        self.order = (i32::from(self.order) + by).clamp(0, ORDERS.len() as i32 - 1) as u8;
    }

    pub fn share(&self) -> f32 {
        ORDERS[(self.order as usize).min(ORDERS.len() - 1)].1
    }
}

/// What the wheel is held to: the rudder, right over 0, and the ballast, up
/// over 0, each from -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wheel {
    pub rudder: f32,
    pub rise: f32,
}

/// A touch hard enough to hurt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bump {
    pub damage: i32,
    /// Where on her, in her own frame.
    pub at: Vec3,
}

/// The first of her balls that is where nothing can be, by its place in the
/// row.
pub fn touching(frame: &Frame, balls: &[(f32, f32)], tuning: &DriveTuning) -> Option<usize> {
    if frame.pos.z > -tuning.draught {
        return Some(balls.len() / 2);
    }
    (balls.iter()).position(|(along, radius)| {
        seabed::blocked(frame.to_world(vec3(*along, 0.0, 0.0)), *radius)
    })
}

/// One step of her. `power` is the share of her drive there is power for,
/// `water` the share of her inside that is water, and `swamped` the share she
/// cannot carry.
pub fn step(
    frame: &mut Frame,
    motion: &mut Motion,
    wheel: Wheel,
    (power, water, swamped): (f32, f32, f32),
    stats: &Stats,
    (balls, tuning): (&[(f32, f32)], &DriveTuning),
) -> Option<Bump> {
    let ahead = frame.way_out(vec3(1.0, 0.0, 0.0));
    let going = motion.vel.dot(ahead) / stats.speed.max(1.0);
    // Heavy with water she is slower.
    let heavy = 1.0 - (water * 0.6).min(0.6);
    let wanted = motion.share() * stats.speed * power * heavy;

    // The rudder bites by her way through the water, and backs when she does.
    let bite = tuning.turn_still * power + tuning.turn_speed * going.clamp(-0.5, 1.0);
    motion.turn += (wheel.rudder * bite - motion.turn) * tuning.turn_response;

    let sinking = if water >= swamped {
        water * tuning.sinks
    } else {
        0.0
    };
    let rise = wheel.rise * stats.lift * power * heavy - sinking;
    let level = ahead * wanted;
    motion.vel.x += (level.x - motion.vel.x) * tuning.response;
    motion.vel.y += (level.y - motion.vel.y) * tuning.response;
    motion.vel.z += (rise - motion.vel.z) * tuning.lift_response;
    let turned = (motion.share() * power * 14.0) as i32;
    motion.prop = (motion.prop as i32 + turned).rem_euclid(256) as u32;

    let mut bump: Option<Bump> = None;
    let mut struck = |ball: usize, speed: f32| {
        let past = speed.abs() - tuning.bump_free;
        if past > 0.0 {
            let damage = (past * tuning.bump_hurt).ceil() as i32;
            let at = vec3(balls[ball].0, if ball.is_multiple_of(2) { -30.0 } else { 30.0 }, -10.0);
            if bump.is_none_or(|before| damage > before.damage) {
                bump = Some(Bump { damage, at });
            }
        }
    };

    // Turned first, then moved along x, y and z, each only where she fits.
    if motion.turn != 0.0 {
        let next = Frame::new(frame.pos, wrapped(frame.heading + motion.turn * DT));
        match touching(&next, balls, tuning) {
            None => *frame = next,
            Some(ball) => {
                struck(ball, motion.turn * balls[ball].0);
                motion.turn = 0.0;
            }
        }
    }
    let step = motion.vel * DT;
    for (axis, part) in [
        vec3(step.x, 0.0, 0.0),
        vec3(0.0, step.y, 0.0),
        vec3(0.0, 0.0, step.z),
    ]
    .into_iter()
    .enumerate()
    {
        if part.length() == 0.0 {
            continue;
        }
        let next = Frame::new(frame.pos + part, frame.heading);
        let Some(ball) = touching(&next, balls, tuning) else {
            *frame = next;
            continue;
        };
        // Along the ground she rides up a slope that is not a wall.
        if axis < 2 {
            let over = Frame::new(next.pos + vec3(0.0, 0.0, part.length() + 0.1), next.heading);
            if touching(&over, balls, tuning).is_none() {
                *frame = over;
                continue;
            }
        }
        let along = [&mut motion.vel.x, &mut motion.vel.y, &mut motion.vel.z];
        let speed = along.into_iter().nth(axis).expect("one of three");
        struck(ball, *speed);
        *speed = 0.0;
    }
    bump
}
