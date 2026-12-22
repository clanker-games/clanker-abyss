//! The sub: how it is steered, what stops it, and the camera behind it.
//!
//! The mouse turns the view and the sub with it, with no end to a turn. Up
//! and down drive it the way the view faces, so a dive is a look down; left
//! and right slide it sideways, `a` rises and `b` sinks. It is a ball of
//! [`SubTuning::radius`] to the floor and the rocks.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::seabed::{self, CEILING, DOCK, floor_height};

/// Where the sub is launched, beside the dock, and the way it faces: north,
/// toward the deep.
pub const START: Vec3 = vec3(DOCK.x, DOCK.y - 64.0, DOCK.z + 44.0);
pub const START_HEADING: f32 = -PI / 2.0;

/// How far ahead of the sub the camera looks, where the cross in the middle
/// of the picture and the sub's own line meet.
pub const AIM_AHEAD: f32 = 130.0;

/// The sub's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubTuning {
    /// Units per second ahead at full thrust, and up or down.
    pub speed: f32,
    pub lift: f32,
    /// The share of the speed asked for that it gains a step.
    pub response: f32,
    /// Radians the view turns for one count of the mouse.
    pub sensitivity: f32,
    /// Radians the view tilts up or down from level, at most.
    pub tilt_most: f32,
    /// The ball it is to the floor and the rocks.
    pub radius: f32,
    /// Its hull whole, and the torpedoes it holds.
    pub hull: i32,
    pub torpedoes: u32,
    /// The pieces of ore its hold takes.
    pub hold: u32,
    /// The steps from the hull's loss to a new launch.
    pub relaunch: u32,
}

/// The camera's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraTuning {
    /// Units the camera stands behind the sub along the view, and above it.
    pub back: f32,
    pub up: f32,
    /// Radians from the top of the canvas to the bottom.
    pub view_angle: f32,
}

/// The sub's part of the state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sub {
    pub pos: Vec3,
    pub vel: Vec3,
    /// The way it faces on the ground, in radians clockwise seen from above
    /// from +x, kept from -pi to pi.
    pub heading: f32,
    /// How far its nose is down from level, in radians; negative is up.
    pub tilt: f32,
    pub hull: i32,
    pub torpedoes: u32,
    /// Steps until it may fire again.
    pub fire_wait: u32,
    /// Steps until it is launched again after its hull was lost; 0 while it
    /// swims.
    pub lost_wait: u32,
    /// How far its propeller has turned, in 256ths of a turn.
    pub prop: u32,
    /// How hard it is being turned, right and down, smoothed: the hull is
    /// drawn leaning into a turn. It changes nothing but the picture.
    pub lean: Vec2,
}

/// `angle` brought into -pi to pi, from however many turns away: one step's
/// look can be several.
pub fn wrapped(angle: f32) -> f32 {
    let turned = (angle + PI).rem_euclid(TAU) - PI;
    turned.clamp(-PI, PI)
}

/// The way a heading and a tilt face, of length 1.
pub fn facing(heading: f32, tilt: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(heading);
    let (down, level) = trig::sin_cos(tilt);
    vec3(cos * level, sin * level, -down)
}

/// `v` at a length of 1, or nothing for a `v` of no length.
pub fn unit(v: Vec3) -> Vec3 {
    let length = v.length();
    if length > 1e-5 {
        v * (1.0 / length)
    } else {
        vec3(0.0, 0.0, 0.0)
    }
}

/// The heading and the tilt of a way: [`facing`] the other way round.
pub fn heading_tilt(way: Vec3) -> (f32, f32) {
    let level = way.ground().length();
    (trig::atan2(way.y, way.x), trig::atan2(-way.z, level))
}

/// The turn that has a solid's +x along a heading and a tilt, never rolled.
pub fn pointing(heading: f32, tilt: f32) -> Turn3 {
    Turn3::about_z(heading) * Turn3::about(vec3(0.0, 1.0, 0.0), tilt)
}

impl Sub {
    /// A sub whole and armed, at the dock.
    pub fn launched(tuning: &SubTuning) -> Sub {
        Sub {
            pos: START,
            vel: vec3(0.0, 0.0, 0.0),
            heading: START_HEADING,
            tilt: 0.0,
            hull: tuning.hull,
            torpedoes: tuning.torpedoes,
            fire_wait: 0,
            lost_wait: 0,
            prop: 0,
            lean: Vec2::ZERO,
        }
    }

    /// Whether it swims: its hull is not lost.
    pub fn alive(&self) -> bool {
        self.lost_wait == 0
    }

    /// The way it faces, of length 1.
    pub fn facing(&self) -> Vec3 {
        facing(self.heading, self.tilt)
    }

    /// How far it is under the surface.
    pub fn depth(&self) -> f32 {
        -self.pos.z
    }

    /// Its nose, where a torpedo leaves and the laser starts.
    pub fn nose(&self) -> Vec3 {
        self.pos + pointing(self.heading, self.tilt).apply(vec3(15.0, 0.0, -3.0))
    }

    /// Turn it so that it faces `at`.
    pub fn face(&mut self, at: Vec3, tuning: &SubTuning) {
        let (heading, tilt) = heading_tilt(at - self.pos);
        self.heading = wrapped(heading);
        self.tilt = tilt.clamp(-tuning.tilt_most, tuning.tilt_most);
    }

    /// One step of the sub under the player's hand.
    pub fn steer(&mut self, input: &Input, tuning: &SubTuning) {
        let (right, down) = input.look;
        self.heading = wrapped(self.heading + f32::from(right) * tuning.sensitivity);
        self.tilt = (self.tilt + f32::from(down) * tuning.sensitivity)
            .clamp(-tuning.tilt_most, tuning.tilt_most);

        let turned = vec2(f32::from(right), f32::from(down)) * (tuning.sensitivity * 9.0);
        let turned = vec2(turned.x.clamp(-0.5, 0.5), turned.y.clamp(-0.3, 0.3));
        self.lean += (turned - self.lean) * 0.12;

        let ahead = self.facing();
        let (sin, cos) = trig::sin_cos(self.heading);
        let aside = vec3(-sin, cos, 0.0);
        let (drive, slide) = (-input.axis_y(), input.axis_x());
        let rise = f32::from(u8::from(input.a)) - f32::from(u8::from(input.b));
        let wanted = ahead * (drive * tuning.speed)
            + aside * (slide * tuning.speed * 0.7)
            + vec3(0.0, 0.0, rise * tuning.lift);
        self.vel = self.vel + (wanted - self.vel) * tuning.response;
        self.swim(tuning.radius);
        let turned = (self.vel.length() * 0.35) as u32 + 1;
        self.prop = (self.prop + turned) % 256;
    }

    /// One step of a sub with no hull: it sinks, slowly, to the floor.
    pub fn sink(&mut self, tuning: &SubTuning) {
        self.vel = self.vel + (vec3(0.0, 0.0, -14.0) - self.vel) * 0.05;
        self.lean *= 0.9;
        self.swim(tuning.radius);
    }

    /// Move by its speed, along x, then y, then z, each stopped by what is in
    /// the way. A move along the ground that the floor stops is tried again a
    /// little higher, so the sub rides up a slope it meets.
    fn swim(&mut self, radius: f32) {
        let step = self.vel * DT;
        for (axis, part) in [
            vec3(step.x, 0.0, 0.0),
            vec3(0.0, step.y, 0.0),
            vec3(0.0, 0.0, step.z),
        ]
        .into_iter()
        .enumerate()
        {
            let next = self.pos + part;
            if !seabed::blocked(next, radius) {
                self.pos = next;
                continue;
            }
            if axis < 2 {
                let floor = floor_height(next.x, next.y) + radius;
                let climb = floor - next.z;
                let over = vec3(next.x, next.y, floor);
                let most = part.length() * 1.5 + 0.25;
                if climb > 0.0 && climb <= most && !seabed::blocked(over, radius) {
                    self.pos = over;
                    continue;
                }
            }
            match axis {
                0 => self.vel.x = 0.0,
                1 => self.vel.y = 0.0,
                _ => self.vel.z = 0.0,
            }
        }
    }

    /// Where the camera stands: behind the sub along the view and above it,
    /// lifted over the floor and nearer where the floor would stand between
    /// them, and never above the surface.
    pub fn eye(&self, camera: &CameraTuning) -> Vec3 {
        let wanted = self.pos - self.facing() * camera.back + vec3(0.0, 0.0, camera.up);
        // Nearer along the same line, and lifted over the floor under it,
        // until the floor is not between the camera and the sub.
        let mut eye = wanted;
        for share in [1.0, 0.85, 0.7, 0.55] {
            eye = self.pos + (wanted - self.pos) * share;
            eye.z = eye.z.max(floor_height(eye.x, eye.y) + 8.0).min(CEILING + 6.0);
            if !seabed::floor_between(self.pos, eye) {
                break;
            }
        }
        eye
    }

    /// The camera: at [`Sub::eye`], looking past the sub along its line.
    pub fn camera(&self, camera: &CameraTuning) -> Camera3 {
        let at = self.pos + self.facing() * AIM_AHEAD;
        Camera3::look(self.eye(camera), at).angle(camera.view_angle)
    }

    /// The sub's part of the scene: its hull, leaning into its turn, and its
    /// propeller turning.
    pub fn draw(&self, d: &mut DrawList) {
        let turn = pointing(self.heading + self.lean.x, self.tilt + self.lean.y)
            * Turn3::about(vec3(1.0, 0.0, 0.0), self.lean.x * 0.9);
        for part in ["sub", "sub_paint_0", "sub_pods"] {
            d.solid(part, self.pos).orient(turn).tag("sub", 0);
        }
        let spin = Turn3::about(vec3(1.0, 0.0, 0.0), self.prop as f32 / 256.0 * TAU);
        d.solid("sub_prop", self.pos + turn.apply(vec3(-17.2, 0.0, 0.4)))
            .orient(turn * spin)
            .no_shadow()
            .tag("sub", 0);
    }
}
