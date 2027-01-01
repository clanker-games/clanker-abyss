//! Puffs: silt, blood, smoke and foam that hang in the water, swell and thin out.
//!
//! One is a few ragged discs turned to the eye, each seen through (the engine's A212,
//! `.glass`) and each smaller than the one behind it, so that it is thick in its middle
//! and has no hard edge. [`cloud`] draws one for whoever knows where it is, as the smoke
//! of a vent is worked from the step alone. [`Puff`] is one that was let go at a step;
//! `src/stirs.rs` lets them go and keeps them.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::seabed::mixed;
use crate::water;
use crate::ways::{heading_tilt, pointing, smooth};

/// What one is of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stuff {
    /// The pale floor's, and the dark one's of the vents and the trench.
    Sand,
    Mud,
    Blood,
    Smoke,
    /// The squid's.
    Ink,
    Foam,
    /// No puff: one bubble, which rises.
    Bubble,
}

/// The ragged discs of each, whose meshes `surface_mesh` makes.
pub const SAND: [&str; 4] = ["puff_sand_0", "puff_sand_1", "puff_sand_2", "puff_sand_3"];
pub const MUD: [&str; 4] = ["puff_mud_0", "puff_mud_1", "puff_mud_2", "puff_mud_3"];
pub const BLOOD: [&str; 4] = ["puff_blood_0", "puff_blood_1", "puff_blood_2", "puff_blood_3"];
pub const SMOKE: [&str; 4] = ["puff_smoke_0", "puff_smoke_1", "puff_smoke_2", "puff_smoke_3"];
pub const INK: [&str; 4] = ["puff_ink_0", "puff_ink_1", "puff_ink_2", "puff_ink_3"];
pub const FOAM: [&str; 4] = ["puff_foam_0", "puff_foam_1", "puff_foam_2", "puff_foam_3"];

/// The discs by name, from the widest, which is the darkest so that a puff is round to
/// the eye, to the one in its middle, and the color of each: a palette's key and a nudge of it.
pub const DISCS: [([&str; 4], [&str; 4]); 6] = [
    (SAND, ["c nudge 0 -14", "c nudge 0 -10", "c nudge 0 -5", "c"]),
    (MUD, ["K", "K nudge 4 6", "L nudge 8 2", "M nudge 6 -2"]),
    (BLOOD, ["u nudge 15 5", "u nudge 15 3", "u nudge 14 1", "u nudge 12 -1"]),
    (SMOKE, ["K nudge 0 -8", "K nudge 0 -3", "K nudge 4 3", "L nudge 0 -2"]),
    (INK, ["9 nudge 0 4", "9", "9 nudge 0 -2", "9 nudge 0 -4"]),
    (FOAM, ["7", "7 nudge 0 4", "8 nudge 0 -4", "8"]),
];

/// The layers of one: which disc, how wide it is, and its share of the cover.
const ALL: [(u32, f32, f32); 7] =
    [(0, 1.0, 0.06), (0, 0.9, 0.09), (1, 0.79, 0.12), (1, 0.68, 0.16), (2, 0.56, 0.2), (2, 0.44, 0.24), (3, 0.31, 0.28)];
/// Ink's, which is to be seen through nowhere but at its rim.
const DENSE: [(u32, f32, f32); 5] = [(0, 1.0, 0.25), (1, 0.9, 0.4), (1, 0.8, 0.55), (2, 0.69, 0.65), (3, 0.57, 0.75)];
const FEW: [(u32, f32, f32); 2] = [(1, 0.92, 0.4), (3, 0.6, 0.55)];

/// What hides less than this is not drawn.
const LEAST: f32 = 0.025;

impl Stuff {
    const fn discs(self) -> [&'static str; 4] {
        match self {
            Stuff::Sand => SAND,
            Stuff::Mud => MUD,
            Stuff::Blood => BLOOD,
            Stuff::Smoke => SMOKE,
            Stuff::Ink => INK,
            Stuff::Foam | Stuff::Bubble => FOAM,
        }
    }
}

/// One let go at a step: where, how it goes, and how it swells and thins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    /// Its own number, for its shape: `Stirs` gives it.
    pub id: u32,
    pub stuff: Stuff,
    pub at: Vec3,
    /// Its speed as it is let go, which the water soon takes, and how fast it rises or
    /// sinks all the while.
    pub vel: Vec3,
    pub rises: f32,
    pub born: u32,
    pub lasts: u32,
    /// How wide it is at first and at last, and how much it hides at the most.
    pub wide: (f32, f32),
    pub cover: f32,
}

/// The share of its speed one loses in a second.
const SLOWS: f32 = 2.4;

impl Puff {
    /// Whether it is not spent at a step, or is yet to come.
    pub fn lies(&self, tick: u32) -> bool {
        tick < self.born || tick - self.born < self.lasts
    }

    /// Where it is at a step, how wide, and how much it hides.
    pub fn now(&self, tick: u32) -> (Vec3, f32, f32) {
        let age = tick.wrapping_sub(self.born) as f32;
        let (seconds, t) = (age * DT, age / self.lasts.max(1) as f32);
        // What is left of its speed falls off as 1 / (1 + x) squared, which needs no exp.
        let gone = seconds / (1.0 + SLOWS * seconds);
        let swells = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
        let wide = self.wide.0 + (self.wide.1 - self.wide.0) * swells;
        // Silt swells up off the floor and not into it.
        let lift = if matches!(self.stuff, Stuff::Sand | Stuff::Mud) { (wide - self.wide.0) * 0.32 } else { 0.0 };
        let at = self.at + self.vel * gone + vec3(0.0, 0.0, self.rises * seconds + lift);
        (at, wide, self.cover * smooth(age / 7.0) * (1.0 - t) * (1.0 - t * 0.4))
    }

    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32) {
        let id = self.id;
        let (at, wide, cover) = self.now(tick);
        if tick < self.born || at.z > -1.0 || (at - eye).length() > reach {
            return;
        }
        if self.stuff == Stuff::Bubble {
            let wobble = trig::sin((tick.wrapping_sub(self.born) + id % 40 * 7 % 40) as f32 * 0.3);
            d.solid("bubble", at + vec3(wobble * 0.6, 0.0, 0.0)).scale(wide).glass(water::BUBBLE).no_shadow().tag("bubble", id);
            return;
        }
        let salt = self.born.wrapping_mul(31).wrapping_add(id);
        cloud(d, self.stuff, at, eye, (wide, cover), salt, tick, ("puff", id));
    }
}

/// One puff as it is now: `wide` across, hiding `cover` of what is behind its middle.
/// `salt` is its own number, for its shape.
#[allow(clippy::too_many_arguments)]
pub fn cloud(
    d: &mut DrawList,
    stuff: Stuff,
    at: Vec3,
    eye: Vec3,
    (wide, cover): (f32, f32),
    salt: u32,
    tick: u32,
    tag: (&'static str, u32),
) {
    let far = (at - eye).length();
    // One that the eye is in would hide everything: it is gone before that.
    // What lies on the floor goes sooner, for an eye that comes along behind meets it all.
    let near = match stuff {
        Stuff::Sand | Stuff::Mud => (far - wide) / (wide * 1.2 + 4.0),
        _ => (far - wide * 0.5) / (wide * 0.6 + 4.0),
    };
    let cover = cover * smooth(near);
    if cover < LEAST || wide < 0.2 {
        return;
    }
    let (heading, tilt) = heading_tilt(eye - at);
    let face = pointing(heading, tilt);
    let discs = stuff.discs();
    // Far off two do for the four.
    let layers: &[(u32, f32, f32)] = match stuff {
        Stuff::Ink => &DENSE,
        _ if wide < far * 0.06 => &FEW,
        _ => &ALL,
    };
    for (n, &(disc, size, share)) in (0_u32..).zip(layers) {
        let own = mixed(salt as i32, n as i32, 731);
        // Each turns its own way, slowly, in its own plane.
        let way = if own.is_multiple_of(2) { 1.0 } else { -1.0 };
        let roll = (own % 628) as f32 / 100.0 + way * (tick % 3770) as f32 * (TAU / 3770.0);
        // A little nearer than the one behind it, or the two would be laid in no order, and
        // off its middle, or the edges would be rings round one place.
        let (sin, cos) = trig::sin_cos((own / 7 % 628) as f32 / 100.0);
        let off = wide * (1.0 - size) * 0.3;
        let place = at + face.apply(vec3(wide * 0.04 * n as f32, cos * off, sin * off));
        d.solid(discs[disc as usize], place)
            .orient(face * Turn3::about(vec3(1.0, 0.0, 0.0), roll))
            .scale(wide * size)
            .glass((cover * share).min(1.0))
            .no_shadow()
            .tag(tag.0, tag.1);
    }
}

/// How far off a puff this wide is still worth a drawing.
pub fn seen(at: Vec3, wide: f32, eye: Vec3, reach: f32, hides: water::Hides) -> bool {
    let far = (at - eye).length();
    far < reach && wide > far * 0.006 && !hides(at, wide)
}
