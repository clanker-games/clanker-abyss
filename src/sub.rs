//! The PIKE, the small sub: how it is steered, what stops it, and its camera.
//!
//! The mouse turns the view and the sub with it, with no end to a turn. Up
//! and down drive it the way the view faces, so a dive is a look down; left
//! and right slide it sideways, `a` rises and `b` sinks. It is a ball of
//! [`SubTuning::radius`] to the floor and the rocks.
//!
//! It comes up too. In the skin of the sea, over [`SKIN`], it floats up by
//! itself to [`AFLOAT`], where the top half of its hull is out of the water and
//! the swell lifts it, and drives level whichever way the pilot looks, but for a
//! look well down, [`DIVES`], or `b`, which take it under again. Its eye is over
//! the water while its canopy is, [`up`]. All of that follows from how high it
//! is, and is no state of its own.

use std::f32::consts::FRAC_PI_2;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::fit::Stats;
use crate::craft::{Block, Craft, CraftKind, Part, Pose, block, outside};
use crate::seabed::{self, CEILING, floor_height};
use crate::surface::riding_by;
use crate::walker;
use crate::ways::{between, mix, smooth};
pub use crate::ways::{aside, facing, heading_tilt, pointing, unit, wrapped};

/// The box a swimmer is stopped by.
pub const BLOCKS: &[Block] = &[block((-15.0, 14.0), (-7.0, 7.0), (-6.0, 6.0))];

/// Half its length, its width and its height, all that is fitted to it with it.
pub const SHAPE: Vec3 = vec3(19.0, 11.7, 9.9);

/// Its bottom, to what grows under it: its skids, as wide as its pods.
pub const BOTTOMS: &[(Vec3, Vec3, f32)] = &[(vec3(-9.0, 0.0, -9.0), vec3(8.0, 0.0, -9.0), 12.0)];

/// How high its middle lies when it floats: its canopy, its paint and the top of
/// its pods are out of the water.
pub const AFLOAT: f32 = 0.0;
/// Over this it floats up by itself, and the swell takes hold of it. At this or
/// under it, it hangs where it is left.
pub const SKIN: f32 = CEILING;
/// Where its canopy breaks the water, and the pilot sees over it: hard by the
/// [`SKIN`], so that one who only dips into the waves goes on seeing over them.
pub const BREAKS: f32 = -9.5;
/// How far down from level, in radians, the pilot looks who drives it under.
pub const DIVES: f32 = 0.4;
/// How high it hangs that has nothing in the water, and how high one is of which so
/// little is in it that it is drawn whole over it.
pub const CLEARS: f32 = 12.0;
const ALL_DRY: f32 = 5.8;
/// The highest a sub is that something has let go of over the water.
pub const HIGHEST: f32 = 40.0;

/// How fast one let go of over the water falls the more each second.
const FALLS: f32 = 70.0;
/// Its length, as the waves lift it.
const LONG: f32 = 34.0;
/// The share of its tilt it does not take on the water: it lies on its belly, and
/// only its nose follows the pilot's look a little.
const LEVELS: f32 = 0.85;

/// The balls of its hull, pods and propeller that the boat's hull stops, in its
/// own frame, a little wider than they are.
const BALLS: [(Vec3, f32); 7] = [
    (vec3(10.5, 0.0, 0.0), 7.5),
    (vec3(7.0, 4.5, 0.0), 8.0),
    (vec3(7.0, -4.5, 0.0), 8.0),
    (vec3(-6.0, 4.5, 0.0), 8.0),
    (vec3(-6.0, -4.5, 0.0), 8.0),
    (vec3(-12.5, 0.0, 3.0), 8.0),
    (vec3(0.0, 0.0, 3.5), 8.0),
];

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
pub fn nose(craft: &Craft, tick: u32) -> Vec3 {
    pose(craft, tick).to_world(vec3(15.0, 0.0, -3.0))
}

/// How much of it is come up, from 0 under the [`SKIN`] to 1 afloat.
fn level(craft: &Craft) -> f32 {
    if craft.docked.is_some() { 0.0 } else { smooth((craft.pos.z - SKIN) / (AFLOAT - SKIN)) }
}

/// How much of a hold the swell has on it: none in the air, whence it meets it
/// little by little.
fn held(craft: &Craft) -> f32 {
    (level(craft) * (1.0 - craft.pos.z / 6.0)).clamp(0.0, 1.0)
}

/// Whether its canopy is out of the water: what its pilot sees over the waves by. So
/// is that of one on the boat's crane; a bay and a pool are far under it.
pub fn up(craft: &Craft) -> bool {
    craft.pos.z > BREAKS
}

/// Whether a small sub, a ball of `radius`, may not be at a place: in the floor,
/// a rock or the wreck, out of the sea, or out of the water.
pub fn stopped(at: Vec3, radius: f32) -> bool {
    at.z > AFLOAT || seabed::solid(at, radius)
}

/// The turn it lies at without the waves, leaning by `lean` as it turns.
fn turned(craft: &Craft, lean: Vec2) -> Turn3 {
    let tilt = craft.tilt * (1.0 - LEVELS * level(craft));
    pointing(craft.heading + lean.x, tilt + lean.y) * Turn3::about(vec3(1.0, 0.0, 0.0), lean.x * 0.9)
}

/// Where it lies, on the waves when it is up in them.
pub fn pose(craft: &Craft, tick: u32) -> Pose {
    lying(craft, Vec2::ZERO, tick)
}

fn lying(craft: &Craft, lean: Vec2, tick: u32) -> Pose {
    let own = turned(craft, lean);
    let share = held(craft);
    if share == 0.0 {
        return Pose { pos: craft.pos, turn: own };
    }
    let (lift, waves) = riding_by(craft.pos.ground(), craft.heading, LONG, tick, share);
    Pose { pos: craft.pos + vec3(0.0, 0.0, lift), turn: waves * own }
}

/// The balls of its hull in the world, with no swell in them: what the boat's
/// hull stops, whose own place has none either.
pub fn balls(craft: &Craft) -> [(Vec3, f32); 7] {
    let turn = turned(craft, Vec2::ZERO);
    BALLS.map(|(at, round)| (craft.pos + turn.apply(at), round))
}

/// Turn it so that it faces `at`.
pub fn face(craft: &mut Craft, at: Vec3, tuning: &SubTuning) {
    let (heading, tilt) = heading_tilt(at - craft.pos);
    craft.heading = wrapped(heading);
    craft.tilt = tilt.clamp(-tuning.tilt_most, tuning.tilt_most);
}

/// One step of the sub under a pilot's hand, or with none, when it comes to
/// rest and hangs there, or floats up in the skin of the sea. With no power left
/// it crawls.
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

    if craft.pos.z > AFLOAT {
        fall(craft, tuning.radius);
        return;
    }
    let (drive, slide) = (-input.axis_y(), input.axis_x());
    let rise = f32::from(u8::from(input.a)) - f32::from(u8::from(input.b));
    let way = facing(craft.heading, craft.tilt);
    let dives = input.b || way.z * drive < -trig::sin(DIVES) * drive.abs();
    let mut wanted = way * (drive * stats.speed)
        + aside(craft.heading) * (slide * stats.speed * 0.7)
        + vec3(0.0, 0.0, rise * stats.lift);
    if craft.pos.z > SKIN && !dives {
        let floats = stats.lift.min(1.5 - 2.0 * craft.pos.z);
        let ahead = facing(craft.heading, 0.0) * (drive * stats.speed) + aside(craft.heading) * (slide * stats.speed * 0.7);
        wanted = ahead.ground().at_height(floats.max(rise * stats.lift));
    }
    craft.vel = craft.vel + (wanted - craft.vel) * tuning.response;
    if craft.pos.z > BRAKES {
        // It comes up in the water and does not leap out of it.
        craft.vel.z = craft.vel.z.min(6.0 - 4.0 * craft.pos.z);
    }
    swim(craft, tuning.radius);
    let turned = (craft.vel.length() * 0.35) as u32;
    craft.prop = (craft.prop + turned) % 256;
}

/// From how deep the water over it slows one that comes up.
const BRAKES: f32 = -40.0;

/// One step of a sub in the air: down on the water, and on the way it went. It goes on
/// only over water that it may lie on, and falls all the way where it has that under
/// it: in the air nobody can steer it.
fn fall(craft: &mut Craft, radius: f32) {
    let on = craft.vel.ground().at_height(0.0) * DT;
    let lies = |at: Vec3| !stopped(at.ground().at_height(AFLOAT), radius);
    if seabed::solid(craft.pos + on, radius) || !lies(craft.pos + on) {
        craft.vel = vec3(0.0, 0.0, craft.vel.z);
    } else {
        craft.pos = craft.pos + on;
    }
    craft.vel.z -= FALLS * DT;
    let down = craft.pos.ground().at_height((craft.pos.z + craft.vel.z * DT).max(AFLOAT));
    if seabed::solid(down, radius) && !lies(down) {
        craft.vel.z = 0.0;
        return;
    }
    craft.pos = down;
    if craft.pos.z == AFLOAT {
        craft.vel.z = 0.0;
    }
}

/// One step of a sub with no hull: it sinks, slowly, to the floor.
pub fn sink(craft: &mut Craft, tuning: &SubTuning) {
    if craft.pos.z > AFLOAT {
        fall(craft, tuning.radius);
        return;
    }
    craft.vel = craft.vel + (vec3(0.0, 0.0, -14.0) - craft.vel) * 0.05;
    craft.lean *= 0.9;
    swim(craft, tuning.radius);
}

/// Move by its speed, along x, then y, then z, each stopped by what is in
/// the way. A move along the ground that the floor stops is tried again a
/// little higher, so the sub rides up a slope it meets. It rises no higher than
/// it floats.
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
        let mut next = craft.pos + part;
        if axis == 2 && next.z >= AFLOAT {
            next.z = AFLOAT;
            craft.vel.z = 0.0;
        }
        if !stopped(next, radius) {
            craft.pos = next;
            continue;
        }
        if axis < 2 {
            let floor = floor_height(next.x, next.y) + radius;
            let climb = floor - next.z;
            let over = vec3(next.x, next.y, floor);
            let most = part.length() * 1.5 + 0.25;
            if climb > 0.0 && climb <= most && !stopped(over, radius) {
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

/// How high the eye is that has just come over the water with the canopy: over
/// every wave. And how high one under it comes: under every trough.
const OVER: f32 = 6.0;
const UNDER: f32 = -5.5;
/// How deep a sub is whose eye begins to come up to [`UNDER`], so that it hops as
/// little as it can as the canopy breaks the water, however the pilot looks.
const COMES_UP: f32 = -22.0;
/// How far up from level the eye swings down behind one afloat, in radians: any
/// farther would take it into the sea.
const SWINGS: f32 = 0.25;

/// The most the eye is lifted over a floor that rises behind the sub, and how much of
/// that it goes up or down in a step.
const LIFTS: f32 = 60.0;
pub const LIFTS_BY: f32 = 2.0;

/// Where over a sub on the water its pilot's eye is drawn to, when something is close
/// behind it. Under the water that is the sub's middle.
const OVER_SUB: Vec3 = vec3(0.0, 0.0, 14.0);

/// Where the camera would stand in open water: behind the sub along the view and above
/// it, and over the shoulder of a walking suit.
fn behind(craft: &Craft, camera: &CameraTuning) -> Vec3 {
    let tilt = craft.tilt.max(mix(-FRAC_PI_2, -SWINGS, level(craft)));
    let over = if craft.kind == CraftKind::Walker { aside(craft.heading) * walker::EYE_ASIDE + vec3(0.0, 0.0, walker::EYE_OVER) } else { Vec3::ZERO };
    craft.pos - facing(craft.heading, tilt) * camera.back + vec3(0.0, 0.0, camera.up) + over
}

/// How far the floor there lifts it. It goes there by [`LIFTS_BY`] a step, or it would
/// leap wherever a wall goes by behind the sub.
pub fn lift(craft: &Craft, camera: &CameraTuning) -> f32 {
    let eye = behind(craft, camera);
    (floor_height(eye.x, eye.y) + 8.0 - eye.z).clamp(0.0, LIFTS)
}

/// The line the camera stands on: from the sub to where it is with nothing in the
/// way, behind it and above it, and lifted by `lift` over the floor there. That end is
/// under the water while the canopy is, and over it once that is out, [`up`]: never in
/// the waves, and not by them, or it would bob in and out.
pub fn eye_line(craft: &Craft, camera: &CameraTuning, lift: f32) -> (Vec3, Vec3) {
    let mut eye = behind(craft, camera);
    let up = up(craft);
    let share = smooth(if up { (craft.pos.z - BREAKS) / (AFLOAT - BREAKS) } else { (craft.pos.z - COMES_UP) / (BREAKS - COMES_UP) });
    let floor = if lift > 0.0 { eye.z + lift } else { f32::MIN };
    eye.z = if up {
        mix(OVER, eye.z.max(OVER), share).max(floor)
    } else if craft.docked.is_some() {
        eye.z.max(floor).min(UNDER)
    } else {
        mix(eye.z.max(floor).min(UNDER), UNDER, share)
    };
    (if up { craft.pos + OVER_SUB } else { craft.pos }, eye)
}

/// Where the camera stands that is a share of the way back on its line, [`eye_line`]:
/// all of it, 1, or less for what stands behind the sub, `World::free_sub`.
pub fn eye(craft: &Craft, (from, to): (Vec3, Vec3), share: f32) -> Vec3 {
    let at = between(from, to, share);
    if up(craft) { at.ground().at_height(at.z.max(EYE_LOW)) } else { at }
}

/// How low the eye comes that something stands behind: over the waves.
const EYE_LOW: f32 = OVER;

/// Whether it stands between an eye over the water and a place under it. Its lower half
/// is seen through the water alone, so what is drawn over that and is behind it would
/// lie on it.
pub fn covers(craft: &Craft, eye: Vec3, at: Vec3, tick: u32) -> bool {
    if craft.pos.z > CLEARS || (craft.pos - eye).length() > (at - eye).length() + SHAPE.x {
        return false;
    }
    let pose = pose(craft, tick);
    let (from, to) = (pose.to_local(eye), pose.to_local(at));
    let way = to - from;
    let (mut enters, mut leaves) = (0.0_f32, 1.0_f32);
    for (from, way, half) in [(from.x, way.x, SHAPE.x), (from.y, way.y, SHAPE.y), (from.z, way.z, SHAPE.z)] {
        if way.abs() < 1e-4 {
            if from.abs() > half {
                return false;
            }
            continue;
        }
        let (a, b) = ((-half - from) / way, (half - from) / way);
        (enters, leaves) = (enters.max(a.min(b)), leaves.min(a.max(b)));
    }
    enters < leaves
}

/// The sub's part of a scene: its hull, leaning into its turn, and its
/// propeller turning, its lamps as strong as `shine` says. Of one that lies in
/// the surface, only what is out of the water is drawn over it: the rest is seen
/// through the water, as a boat's keel is.
pub fn draw(craft: &Craft, d: &mut DrawList, part: Part, tick: u32, shine: &dyn Fn(Vec3) -> f32) {
    let pose = lying(craft, craft.lean, tick);
    let wet = (part == Part::Over && craft.pos.z < ALL_DRY).then_some(craft.pos.z);
    outside::draw(d, &craft.fits, &craft.look, (pose.pos, pose.turn), craft.prop, shine, craft.id, wet);
}
