//! The PIKE, the small sub: how it is steered, what stops it, and its camera.
//!
//! The mouse turns the view and the sub with it, with no end to a turn. Up
//! and down drive it the way the view faces, so a dive is a look down; left
//! and right slide it sideways, `a` rises and `b` sinks. It is a ball of
//! [`SubTuning::radius`] to the floor and the rocks.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::fit::Stats;
use crate::craft::{Block, Craft, block, outside};
use crate::seabed::{self, CEILING, floor_height};
pub use crate::ways::{aside, facing, heading_tilt, pointing, unit, wrapped};

/// The box a swimmer is stopped by.
pub const BLOCKS: &[Block] = &[block((-15.0, 14.0), (-7.0, 7.0), (-6.0, 6.0))];

/// Its bottom, to what grows under it: its skids, as wide as its pods.
pub const BOTTOMS: &[(Vec3, Vec3, f32)] = &[(vec3(-9.0, 0.0, -9.0), vec3(8.0, 0.0, -9.0), 12.0)];

/// How far ahead of the sub the camera looks, where the cross in the middle
/// of the picture and the sub's own line meet.
pub const AIM_AHEAD: f32 = 130.0;

/// The share of its speed it makes with no power left.
const CRAWL: f32 = 0.4;

/// The sub's numbers. How fast it is, what its hull bears and what it holds
/// are `[vessels.pike]`'s, by what is fitted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubTuning {
    /// The share of the speed asked for that it gains a step.
    pub response: f32,
    /// Radians the view turns for one count of the mouse.
    pub sensitivity: f32,
    /// Radians the view tilts up or down from level, at most.
    pub tilt_most: f32,
    /// The ball it is to the floor and the rocks.
    pub radius: f32,
    /// The steps it sinks for once its hull is lost.
    pub sinks: u32,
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

/// Its nose, where a torpedo leaves and the laser starts.
pub fn nose(craft: &Craft) -> Vec3 {
    craft.pos + pointing(craft.heading, craft.tilt).apply(vec3(15.0, 0.0, -3.0))
}

/// Turn it so that it faces `at`.
pub fn face(craft: &mut Craft, at: Vec3, tuning: &SubTuning) {
    let (heading, tilt) = heading_tilt(at - craft.pos);
    craft.heading = wrapped(heading);
    craft.tilt = tilt.clamp(-tuning.tilt_most, tuning.tilt_most);
}

/// One step of the sub under a pilot's hand, or with none, when it comes to
/// rest and hangs there. With no power left it crawls.
pub fn steer(craft: &mut Craft, input: &Input, stats: &Stats, tuning: &SubTuning) {
    let share = if craft.hull.dark() { CRAWL } else { 1.0 };
    let stats = Stats { speed: stats.speed * share, lift: stats.lift * share, ..*stats };
    let (right, down) = input.look;
    craft.heading = wrapped(craft.heading + f32::from(right) * tuning.sensitivity);
    craft.tilt = (craft.tilt + f32::from(down) * tuning.sensitivity)
        .clamp(-tuning.tilt_most, tuning.tilt_most);

    let turned = vec2(f32::from(right), f32::from(down)) * (tuning.sensitivity * 9.0);
    let turned = vec2(turned.x.clamp(-0.5, 0.5), turned.y.clamp(-0.3, 0.3));
    craft.lean += (turned - craft.lean) * 0.12;

    let (drive, slide) = (-input.axis_y(), input.axis_x());
    let rise = f32::from(u8::from(input.a)) - f32::from(u8::from(input.b));
    let wanted = facing(craft.heading, craft.tilt) * (drive * stats.speed)
        + aside(craft.heading) * (slide * stats.speed * 0.7)
        + vec3(0.0, 0.0, rise * stats.lift);
    craft.vel = craft.vel + (wanted - craft.vel) * tuning.response;
    swim(craft, tuning.radius);
    let turned = (craft.vel.length() * 0.35) as u32;
    craft.prop = (craft.prop + turned) % 256;
}

/// One step of a sub with no hull: it sinks, slowly, to the floor.
pub fn sink(craft: &mut Craft, tuning: &SubTuning) {
    craft.vel = craft.vel + (vec3(0.0, 0.0, -14.0) - craft.vel) * 0.05;
    craft.lean *= 0.9;
    swim(craft, tuning.radius);
}

/// Move by its speed, along x, then y, then z, each stopped by what is in
/// the way. A move along the ground that the floor stops is tried again a
/// little higher, so the sub rides up a slope it meets.
fn swim(craft: &mut Craft, radius: f32) {
    let step = craft.vel * DT;
    for (axis, part) in [
        vec3(step.x, 0.0, 0.0),
        vec3(0.0, step.y, 0.0),
        vec3(0.0, 0.0, step.z),
    ]
    .into_iter()
    .enumerate()
    {
        let next = craft.pos + part;
        if !seabed::blocked(next, radius) {
            craft.pos = next;
            continue;
        }
        if axis < 2 {
            let floor = floor_height(next.x, next.y) + radius;
            let climb = floor - next.z;
            let over = vec3(next.x, next.y, floor);
            let most = part.length() * 1.5 + 0.25;
            if climb > 0.0 && climb <= most && !seabed::blocked(over, radius) {
                craft.pos = over;
                continue;
            }
        }
        match axis {
            0 => craft.vel.x = 0.0,
            1 => craft.vel.y = 0.0,
            _ => craft.vel.z = 0.0,
        }
    }
}

/// Where the camera stands: behind the sub along the view and above it,
/// lifted over the floor and nearer where the floor would stand between
/// them, and never above the surface.
pub fn eye(craft: &Craft, camera: &CameraTuning) -> Vec3 {
    let wanted = craft.pos - facing(craft.heading, craft.tilt) * camera.back + vec3(0.0, 0.0, camera.up);
    // Nearer along the same line, and lifted over the floor under it,
    // until the floor is not between the camera and the sub.
    let mut eye = wanted;
    for share in [1.0, 0.85, 0.7, 0.55] {
        eye = craft.pos + (wanted - craft.pos) * share;
        eye.z = eye.z.max(floor_height(eye.x, eye.y) + 8.0).min(CEILING + 6.0);
        if !seabed::floor_between(craft.pos, eye) {
            break;
        }
    }
    eye
}

/// The sub's part of the scene: its hull, leaning into its turn, and its
/// propeller turning, its lamps as strong as `shine` says.
pub fn draw(craft: &Craft, d: &mut DrawList, shine: &dyn Fn(Vec3) -> f32) {
    let turn = pointing(craft.heading + craft.lean.x, craft.tilt + craft.lean.y)
        * Turn3::about(vec3(1.0, 0.0, 0.0), craft.lean.x * 0.9);
    outside::draw(d, &craft.fits, &craft.look, (craft.pos, turn), craft.prop, shine, craft.id);
}
