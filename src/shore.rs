//! Walking ashore: a diver who swims into water too shallow to swim in stands
//! up and waddles out of it in their fins, over the sand cay and back into the
//! water. No key is pressed either way.
//!
//! They stand up where the water is less than [`STANDS`] deep, and swim again
//! where it is [`SWIMS`]: what is between keeps the two from flickering at the
//! edge. Neck deep a diver's middle is where a swimmer's is at the surface, so
//! they begin to swim with no jump, and as they stand up their figure and their
//! eye rise little by little (`motion.rs`).
//!
//! The ground is the floor itself, which is what `surface.rs` draws of the land
//! over the water. Ground too steep to walk, and the crater's rim, are a wall to
//! one on their feet, and a swimmer never stands up there. So whoever came
//! ashore can go back the way they came.

use std::sync::OnceLock;

use engine::prelude::*;

use crate::craft::Crafts;
use crate::crew::{At, DiverTuning, Diver, FIGURE, MIDDLE, SWIM_TOP, often, stops};
use crate::gait;
use crate::heights::on_the_rim;
use crate::landmarks::in_landmark;
use crate::seabed::{MARGIN, floor_height, in_rock, in_roof};
use crate::surface::{CAMP, HUT, ISLES, LIGHTHOUSE, stood};
use crate::ways::{aside, between, facing, mix};
use crate::{seabed, wreck};

/// How deep the water is where a swimmer stands up, and where one on their feet
/// begins to swim: up to the neck.
pub const STANDS: f32 = 7.0;
pub const SWIMS: f32 = MIDDLE - SWIM_TOP;
/// The steepest ground one walks on, as a rise over a way of 1.
pub const STEEP: f32 = 1.0;
/// Half how wide one on their feet is to a trunk or a stone: less than to a wall,
/// or they would stand on the air beside it.
const WIDE: f32 = 1.8;
/// Half how wide they are to a rock and a hull, and how high over their feet
/// they are asked about.
const ROUND: f32 = 2.6;
const COLUMN: [f32; 3] = [3.2, 7.0, 11.0];
/// The share of the way to the speed asked for that a walker gains in a step.
const GAINS: f32 = 0.22;
/// How much higher than their feet the land is that stops one who jumps off a
/// deck.
const LEDGE: f32 = 4.0;
/// How fast one falls in the water at the most, and how much of a jump is left
/// neck deep.
const SINKS: f32 = 26.0;
const HEAVY: f32 = 0.55;
/// The speed of a fall into deep water that makes a splash.
pub(crate) const SPLASH: f32 = 24.0;
/// How far a hull that comes over a walker pushes them in a step.
const PUSHED: f32 = 2.0;
/// How near the camp one is by it: what they are hurt by mends as fast there as
/// aboard, and by this much slower on the rest of the sand.
pub const BY_CAMP: f32 = 34.0;
pub const MENDS: u32 = 3;

/// A thing on the cay that stops a walker, or that they stand on: round about
/// the line from `a` to `b`, and level on top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub a: Vec2,
    pub b: Vec2,
    pub round: f32,
    pub top: f32,
}

impl Thing {
    fn off(&self, at: Vec2) -> f32 {
        let (way, to) = (self.b - self.a, at - self.a);
        let long = way.dot(way);
        let part = if long > 0.0 { (to.dot(way) / long).clamp(0.0, 1.0) } else { 0.0 };
        (to - way * part).length()
    }
}

/// What of a solid of the cay stops a walker, in its own frame: two ends of a
/// line, how round it is and how high its top is.
type Part = ((f32, f32), (f32, f32), f32, f32);

/// The trunk, which leans over whoever stands ahead of it.
const PALM: [Part; 1] = [((0.0, 0.0), (1.8, 0.0), 1.7, 60.0)];
/// The pole, the log, the crate and the stones, as `cay_camp` of
/// `scripts/art_reef.py` has them.
const CAMP_PARTS: [Part; 8] = [
    ((0.3, 0.0), (0.3, 0.0), 0.6, 60.0),
    ((-26.0, -8.0), (-12.0, -13.0), 1.6, 3.2),
    ((-12.0, -13.0), (4.0, -14.0), 1.6, 3.0),
    ((9.0, 4.0), (13.0, 6.0), 3.2, 4.4),
    ((-14.0, 10.0), (-14.0, 10.0), 3.2, 2.8),
    ((-20.0, 7.0), (-20.0, 7.0), 1.8, 1.8),
    ((-10.5, 14.0), (-10.5, 14.0), 1.4, 1.3),
    ((22.0, -9.0), (22.0, -9.0), 2.6, 2.3),
];

/// The old lighthouse's foot, and of the keeper's hut its room, its porch, its bench
/// and its two steps, as `scripts/art_atoll.py` has them.
const TOWER: [Part; 1] = [((0.0, 0.0), (0.0, 0.0), 11.6, 120.0)];
pub const HUT_PARTS: [Part; 5] = [
    ((-6.0, -2.0), (-6.0, 2.0), 8.6, 60.0),
    ((6.5, -6.5), (6.5, 6.5), 4.6, 4.8),
    ((7.4, 4.0), (7.4, 8.0), 1.4, 7.4),
    ((14.4, -5.0), (14.4, -1.0), 1.4, 3.1),
    ((17.0, -5.0), (17.0, -1.0), 1.4, 1.3),
];

/// The things on the cay and on the atoll's isle.
pub fn things() -> &'static [Thing] {
    static THINGS: OnceLock<Vec<Thing>> = OnceLock::new();
    THINGS.get_or_init(|| {
        let stood = stood().iter().flat_map(|&(name, at, heading, size)| {
            let parts: &[Part] = match name {
                CAMP => &CAMP_PARTS,
                HUT => &HUT_PARTS,
                LIGHTHOUSE => &TOWER,
                _ => &PALM,
            };
            let place = move |(x, y): (f32, f32)| {
                at.ground() + Turn3::about_z(heading).apply(vec3(x, y, 0.0)).ground() * size
            };
            parts.iter().map(move |&(a, b, round, high)| Thing {
                a: place(a),
                b: place(b),
                round: round * size,
                top: at.z + high * size,
            })
        });
        stood.collect()
    })
}

/// Whether something of the cay is at a place, or within `near` of it.
pub fn in_thing(at: Vec3, near: f32) -> bool {
    at.z > 0.0 && things().iter().any(|thing| at.z < thing.top + near && thing.off(at.ground()) < thing.round + near)
}

/// Whether a place is by one of the isles, on it or off its beach.
pub(crate) fn by_the_cay(at: Vec3) -> bool {
    ISLES.iter().any(|isle| (at.ground() - *isle).length() < 160.0)
}

/// How far back from `from` to `to` an eye may be for what stands on the cay, as
/// a share of the way.
pub(crate) fn clear(from: Vec3, to: Vec3) -> f32 {
    if !by_the_cay(from) {
        return 1.0;
    }
    let free = (1..=24).take_while(|part| !in_thing(between(from, to, *part as f32 / 24.0), 1.5));
    free.last().map_or(0.0, |part| part as f32 / 24.0)
}

/// Whether a place is by the old camp or the keeper's hut.
pub fn by_camp(at: Vec2) -> bool {
    stood().iter().any(|(name, camp, ..)| matches!(*name, CAMP | HUT) && (camp.ground() - at).length() < BY_CAMP)
}

/// How the floor rises at a place, ahead along x and along y.
pub fn grade(at: Vec2) -> Vec2 {
    let rise = |by: Vec2| {
        let (a, b) = (at + by, at - by);
        (floor_height(a.x, a.y) - floor_height(b.x, b.y)) / (2.0 * by.length())
    };
    vec2(rise(vec2(1.0, 0.0)), rise(vec2(0.0, 1.0)))
}

/// The same of what one with their feet there stands on, for their figure.
pub(crate) fn lies(feet: Vec3) -> Vec2 {
    let on = feet.z > floor_height(feet.x, feet.y) + 0.5;
    if on { Vec2::ZERO } else { grade(feet.ground()) }
}

/// The floor at a place where one may be on their feet; None where it is too
/// steep, past the sea's margin or on the crater's rim, whatever its depth.
pub fn footing(at: Vec2) -> Option<f32> {
    let within = |v: f32, far: f32| (MARGIN..=far - MARGIN).contains(&v);
    let floor = floor_height(at.x, at.y);
    let walked = within(at.x, seabed::EAST) && within(at.y, seabed::SOUTH) && grade(at).length() <= STEEP;
    (walked && !on_the_rim(at)).then_some(floor)
}

/// What one with their feet at height `z` stands on at a place: the floor, or a
/// thing they are over.
fn ground(at: Vec2, z: f32) -> Option<f32> {
    let floor = footing(at)?;
    if floor < 0.0 {
        return Some(floor);
    }
    let tops = things().iter().filter(|thing| thing.top <= z + 0.01 && thing.off(at) < thing.round + WIDE);
    Some(tops.map(|thing| thing.top).fold(floor, f32::max))
}

/// Whether a rock, or a thing of the cay that they are not over, stops one with
/// their feet there.
fn stopped(feet: Vec3) -> bool {
    let body = feet + vec3(0.0, 0.0, COLUMN[0] + 0.8);
    let thing = |thing: &Thing| feet.z < thing.top - 0.01 && thing.off(feet.ground()) < thing.round + WIDE;
    things().iter().any(thing)
        || in_rock(body, ROUND)
        || in_roof(body, ROUND)
        || in_landmark(body, ROUND)
        || wreck::in_wreck(body, ROUND)
}

/// Whether a hull is where one with their feet there would be.
fn held(crafts: &Crafts, feet: Vec3, tick: u32) -> bool {
    COLUMN.iter().any(|up| crafts.hold(feet + vec3(0.0, 0.0, *up), ROUND, tick))
}

/// Where the middle of one is who begins to swim from their feet, if there is
/// room.
fn afloat(crafts: &Crafts, feet: Vec3, tick: u32) -> Option<Vec3> {
    let floor = floor_height(feet.x, feet.y) + FIGURE.radius + 0.01;
    let middle = feet.ground().at_height((feet.z + MIDDLE).max(floor).min(SWIM_TOP));
    (!stops(crafts, middle, tick)).then_some(middle)
}

/// Where the feet of one in the water at a place are who stands up there: where
/// it is too shallow to swim, and there is room.
pub(crate) fn stands_up(crafts: &Crafts, at: Vec2, tick: u32) -> Option<Vec3> {
    // Nearly everywhere the floor alone says no.
    let feet = at.at_height(floor_height(at.x, at.y));
    let shallow = feet.z > -STANDS && footing(at).is_some();
    (shallow && !stopped(feet) && !held(crafts, feet, tick)).then_some(feet)
}

/// Whether the land at a place is a wall to one who jumps there off a deck:
/// higher over their feet than a beach they could come down on.
pub(crate) fn is_wall(feet: Vec3) -> bool {
    floor_height(feet.x, feet.y) - feet.z.max(-STANDS) > LEDGE
}

/// The place nearest `at` with room for one who dives there: between a hull and
/// a cliff there may be none right under them.
pub(crate) fn room_by(crafts: &Crafts, at: Vec3, tick: u32) -> Vec3 {
    if !stops(crafts, at, tick) {
        return at;
    }
    let ring = |far: u32| (0..16).map(move |way| Vec2::from_angle(way as f32 * std::f32::consts::TAU / 16.0) * (far as f32 * 2.0));
    let near = (1..=60).flat_map(ring).map(|off| at + off.at_height(0.0));
    near.into_iter().find(|near| !stops(crafts, *near, tick)).unwrap_or(at)
}

/// Whether one may be on their feet at a place they were at before.
pub(crate) fn may_stand(crafts: &Crafts, feet: Vec3, tick: u32) -> bool {
    let on = feet.is_finite() && feet.z > -SWIMS && ground(feet.ground(), feet.z + 0.5).is_some_and(|ground| (ground - feet.z).abs() < 0.5);
    on && !stopped(feet) && !held(crafts, feet, tick)
}

/// The first thing that must never be true of one ashore.
pub(crate) fn check(feet: Vec3) -> Result<(), &'static str> {
    let Some(ground) = ground(feet.ground(), feet.z + 0.02) else {
        return Err("is where nobody walks");
    };
    if feet.z < ground - 0.02 {
        return Err("is in the ground");
    }
    // One who jumps off a ledge falls past it first.
    if feet.z < -SWIMS - 1.5 {
        return Err("is on their feet in deep water");
    }
    if stopped(feet + vec3(0.0, 0.0, 0.02)) { Err("is in what stands there") } else { Ok(()) }
}

/// What came of a step ashore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Went {
    On,
    /// A fin came down.
    Stepped,
    /// They swim again, or have jumped in.
    Swam,
    Dived,
}

/// Where a part of a step takes one on their feet.
enum To {
    Feet(f32),
    /// Off a ledge that is too steep to stand on, where it is deep enough.
    Water(Vec3),
    Nowhere,
}

/// One step of a diver on their feet ashore.
pub(crate) fn walk(diver: &mut Diver, crafts: &Crafts, tuning: &DiverTuning, tick: u32) -> Went {
    let input = diver.moves();
    let deep = (-diver.pos.z / SWIMS).clamp(0.0, 1.0);
    let go = facing(diver.heading, 0.0).ground() * -input.axis_y() + aside(diver.heading).ground() * input.axis_x();
    let go = if go.length() > 0.0 { go.normalized() * mix(tuning.waddle, tuning.wade, deep) } else { Vec2::ZERO };
    let mut vel = diver.vel.ground();
    vel = vel + (go - vel) * GAINS;
    if go == Vec2::ZERO && vel.length() < 1.0 {
        vel = Vec2::ZERO;
    }
    // One who stands has no speed up or down at all.
    let mut fall = diver.vel.z;
    if fall == 0.0 && input.a && !diver.prev.a {
        fall = tuning.jump * (1.0 - HEAVY * deep);
    }

    let from = diver.pos;
    let mut pos = from;
    // One whom a hull has come over is not held by it.
    let was = held(crafts, pos, tick);
    // Straight on, or along what is in the way, always some of the way ahead: so
    // nobody goes to and fro in a corner.
    if vel != Vec2::ZERO {
        let ways = [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2].into_iter().map(|angle: f32| turned(vel, angle) * trig::cos(angle));
        let went = ways.map(|way| (way, step(crafts, pos, way * DT, fall == 0.0, was, tick))).find(|(_, to)| !matches!(to, To::Nowhere));
        match went {
            Some((way, To::Water(middle))) => {
                (diver.at, diver.pos, diver.vel) = (At::Water, middle, way.at_height(0.0));
                return Went::Swam;
            }
            Some((way, To::Feet(z))) => (vel, pos) = (way, (pos.ground() + way * DT).at_height(z)),
            _ => vel = Vec2::ZERO,
        }
    }
    if held(crafts, pos, tick) {
        pos = pushed(crafts, pos, tick);
    }

    let floor = ground(pos.ground(), pos.z).unwrap_or(pos.z);
    if fall == 0.0 && floor < pos.z {
        // Off the edge of what they stood on.
        fall = -0.01;
    }
    if fall != 0.0 {
        fall -= tuning.gravity * DT;
        if pos.z < -FIGURE.radius {
            fall = fall.max(-SINKS);
        }
        let down = pos.ground().at_height((pos.z + fall * DT).max(floor));
        // On top of a rock they stand as on the ground.
        if fall < 0.0 && stopped(down) {
            fall = 0.0;
        } else {
            pos = down;
            fall = if fall == 0.0 { -0.01 } else { fall };
        }
        if pos.z <= floor && fall < 0.0 {
            fall = 0.0;
        }
    }

    let made = (pos - from).ground().length();
    if fall == 0.0 && made > 0.0 {
        let rounds = made / gait::waddled(made / DT);
        let was = diver.stride;
        diver.stride = (was + often(rounds * 256.0, tick)) % 256;
        if was / 128 != diver.stride / 128 {
            (diver.pos, diver.vel) = (pos, vel.at_height(fall));
            return Went::Stepped;
        }
    }
    (diver.pos, diver.vel) = (pos, vel.at_height(fall));
    if floor <= -SWIMS
        && pos.z <= -SWIMS
        && let Some(middle) = afloat(crafts, pos, tick)
    {
        (diver.at, diver.pos) = (At::Water, middle);
        return if fall < -SPLASH { Went::Dived } else { Went::Swam };
    }
    Went::On
}

fn turned(way: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = trig::sin_cos(angle);
    vec2(way.x * cos - way.y * sin, way.x * sin + way.y * cos)
}

/// Where a part of a step along the ground takes one from `pos`.
fn step(crafts: &Crafts, pos: Vec3, part: Vec2, stands: bool, was: bool, tick: u32) -> To {
    let at = pos.ground() + part;
    let floor = floor_height(at.x, at.y);
    let Some(ground) = ground(at, pos.z) else {
        // Where it is too steep to stand it may be deep enough to swim.
        let swims = floor < SWIM_TOP - FIGURE.radius - 0.02;
        return match afloat(crafts, at.at_height(pos.z), tick).filter(|_| swims && pos.z < 0.0) {
            Some(middle) => To::Water(middle),
            None => To::Nowhere,
        };
    };
    let along = part.length() * STEEP * 1.6 + 0.05;
    // Down with the ground, and off what ends under them.
    let z = if stands && pos.z - ground <= along { ground } else { pos.z.max(ground) };
    let feet = at.at_height(z);
    let deep = ground <= -SWIMS && afloat(crafts, at.at_height(ground), tick).is_none();
    if ground - pos.z > along || deep || stopped(feet) || (!was && held(crafts, feet, tick)) {
        return To::Nowhere;
    }
    To::Feet(z)
}

/// One whom a hull has come over, out of its way: from it, or along it.
fn pushed(crafts: &Crafts, pos: Vec3, tick: u32) -> Vec3 {
    let over = crafts.list.iter().find(|craft| COLUMN.iter().any(|up| craft.holds(pos + vec3(0.0, 0.0, *up), ROUND, tick)));
    let Some(craft) = over else { return pos };
    let away = (pos - craft.pos).ground();
    let away = if away.length() > 0.01 { away.normalized() } else { vec2(1.0, 0.0) };
    [0.0, 0.6, -0.6, 1.2, -1.2, 1.6, -1.6].into_iter().find_map(|angle: f32| {
        let part = turned(away, angle) * PUSHED;
        match step(crafts, pos, part, true, true, tick) {
            To::Feet(z) => Some((pos.ground() + part).at_height(z)),
            _ => None,
        }
    }).unwrap_or(pos)
}
