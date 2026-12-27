//! What the dark has of its own: the moon and the light it leaves on the water, and
//! the sparks that small life gives where something moves through it. All of it is
//! worked from the step and from where things are, and none of it is in the state.
//!
//! By day there is none of it. The moonlight in the water, its color and its net on
//! the floor, is [`crate::water`]'s, by the numbers of [`NightTuning`].

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::seabed::{floor_height, mixed};
use crate::surface::swell;
use crate::water::Hides;

/// How the upper water looks by the moon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NightTuning {
    /// What the light and the shade sink to, and how strongly each is laid on, of 255.
    pub color: [u8; 3],
    pub lit: f32,
    pub shade: f32,
    /// The color of the water far off, and where its murk starts, in units.
    pub far: [u8; 3],
    pub from: f32,
    /// How far down one sees from over the water, in units.
    pub seen: f32,
    /// How strong the moon's net on the floor is, and its shafts, of 1.
    pub net: f32,
    pub shafts: f32,
    /// How bright the sparks are where something moves, of 1; 0 for none.
    pub sparks: f32,
}

/// The way to the moon: over the side the light comes from, but lower than that.
const MOON: Vec3 = vec3(-0.70, -0.52, 0.49);
/// The way it seems to be from under the water, which bends its light down.
const MOON_UNDER: Vec3 = vec3(-0.52, -0.39, 0.76);

/// The moon in the sky of an eye over the water, `night` of 1 risen.
pub fn draw_moon(d: &mut DrawList, eye: Vec3, night: f32) {
    if night <= 0.0 {
        return;
    }
    // It comes up out of the haze, and goes down in it.
    let way = MOON + vec3(0.0, 0.0, (night - 1.0) * 0.6);
    let heading = trig::atan2(way.y, way.x);
    let turn = Turn3::about_z(heading) * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, way.ground().length()));
    d.solid("moon", eye + way * 4800.0)
        .orient(turn)
        .scale(330.0)
        .shine(night)
        .no_shadow()
        .tag("moon", 0);
}

/// The moon's path on the water before an eye over it: glints on the waves that face
/// both, thick along the way to the moon and none far aside of it.
pub fn draw_path(d: &mut DrawList, eye: Vec3, tick: u32, night: f32) {
    if night <= 0.0 {
        return;
    }
    let ahead = MOON.ground() * (1.0 / MOON.ground().length());
    // Two grids of places that stay where they are as one goes by: a fine one near,
    // and a coarse one out to where the sea is a line.
    for (cell, near, far) in [(13.0_f32, 30.0, 420.0), (44.0, 340.0, 1900.0)] {
        glints(eye.ground(), ahead, (cell, near, far), &mut |(i, j), off, along, share| {
            let at = vec2(i as f32, j as f32) * cell + nudged(i, j) * cell;
            let lit = share * twinkle(i, j, tick) * night;
            if lit < 0.12 {
                return;
            }
            let size = (2.6 + along * 0.016) * (0.55 + 0.45 * lit);
            d.solid("glint", at.at_height(swell(at, tick) + 0.5 + along * 0.002))
                .turn(trig::atan2(off.y, off.x) + TAU / 4.0)
                .scale(size)
                .shine(lit.min(1.0))
                .no_shadow()
                .tag("glint", spot(i, j).wrapping_add(cell as u32));
        });
    }
}

/// Goes through the places of a grid between `near` and `far` from `eye` that lie
/// along `ahead`, each with the way to it, how far it is, and how much in the middle.
fn glints(eye: Vec2, ahead: Vec2, (cell, near, far): (f32, f32, f32), each: &mut dyn FnMut((i32, i32), Vec2, f32, f32)) {
    /// How far to a side of its middle the path goes, a unit along it, and at its foot.
    const WIDE: f32 = 0.15;
    const FOOT: f32 = 20.0;
    let aside = vec2(-ahead.y, ahead.x);
    let end = ahead * far;
    let reach = aside * (far * WIDE + FOOT);
    let corners = [end + reach, end - reach, aside * FOOT, aside * -FOOT];
    let span = |of: &dyn Fn(Vec2) -> f32, from: f32| {
        let (low, high) = corners.iter().fold((f32::MAX, f32::MIN), |(low, high), &at| (low.min(of(at)), high.max(of(at))));
        ((from + low) / cell).floor() as i32..=((from + high) / cell).ceil() as i32
    };
    for j in span(&|at| at.y, eye.y) {
        for i in span(&|at| at.x, eye.x) {
            let off = vec2(i as f32 + 0.5, j as f32 + 0.5) * cell - eye;
            let along = off.dot(ahead);
            if along < near || along >= far {
                continue;
            }
            let out = off.dot(aside).abs() / (along * WIDE + FOOT);
            if out < 1.0 {
                // Each grid fades in and out over some way, so none comes at once.
                let ends = ((along - near) / (near * 0.4)).min((far - along) / (far * 0.15)).clamp(0.0, 1.0);
                each((i, j), off, along, (1.0 - out * out) * ends);
            }
        }
    }
}

/// The moon as it breaks on the waves over an eye under them: bright scraps of it that
/// come and go about the place it stands behind. `share` of its light comes so deep.
pub fn draw_moon_under(d: &mut DrawList, eye: Vec3, tick: u32, share: f32, hides: Hides) {
    let up = -eye.z;
    if share <= 0.02 || up <= 2.0 {
        return;
    }
    let middle = eye.ground() + MOON_UNDER.ground() * (up / MOON_UNDER.z);
    let round = 14.0 + up * 0.36;
    let cell = 5.0 + up * 0.075;
    // The grid's step goes by the depth in wide steps, so places stay as one rises.
    let cell = if cell < 10.0 { 5.0 } else if cell < 18.0 { 9.0 } else { 16.0 };
    let reach = (round / cell).ceil() as i32;
    let (ci, cj) = ((middle.x / cell).floor() as i32, (middle.y / cell).floor() as i32);
    for j in cj - reach..=cj + reach {
        for i in ci - reach..=ci + reach {
            let at = vec2(i as f32, j as f32) * cell + nudged(i, j) * cell;
            let out = (at - middle).length() / round;
            let lit = (1.0 - out * out) * 1.25 * twinkle(i, j, tick) * share;
            let place = at.at_height(swell(at, tick) - 0.6);
            if out >= 1.0 || lit < 0.12 || hides(place, cell) {
                continue;
            }
            let off = at - eye.ground();
            d.solid("glint", place)
                .turn(trig::atan2(off.y, off.x) + TAU / 4.0)
                .scale(cell * 0.5 * (0.5 + 0.5 * lit.min(1.0)))
                .shine(lit.min(1.0))
                .no_shadow()
                .tag("glint", spot(i, j).wrapping_add(cell as u32));
        }
    }
}

/// Where in its cell a glint lies, from 0 to 1 each way.
fn nudged(i: i32, j: i32) -> Vec2 {
    vec2((mixed(i, j, 460) % 100) as f32, (mixed(i, j, 461) % 100) as f32) * 0.01
}

/// How a glint comes and goes: lit for a part of its round, each with a round and a
/// start of its own.
fn twinkle(i: i32, j: i32, tick: u32) -> f32 {
    let round = 70 + mixed(i, j, 462) % 90;
    let at = (tick.wrapping_add(mixed(i, j, 463)) % round) as f32 / round as f32;
    let lit = trig::sin(at * TAU);
    (lit * 1.5).clamp(0.0, 1.0)
}

/// A number for a place of a grid, to tell one from another.
fn spot(i: i32, j: i32) -> u32 {
    mixed(i, j, 464)
}

/// Something that goes through the water: where it is, the way it goes in units a
/// second, and how far from its middle it stirs the water.
#[derive(Clone, Copy, Debug)]
pub struct Stir {
    pub at: Vec3,
    pub vel: Vec3,
    pub round: f32,
}

/// The side of the cube of water that holds a spark, and the most in a frame.
const SPARK_CELL: f32 = 3.4;
const MOST_SPARKS: u32 = 220;
/// How many seconds of its way a thing leaves lit behind it, and the speeds at which
/// it wakes the first spark and all of them.
const LEFT: f32 = 0.9;
const SLOW: f32 = 7.0;
const FAST: f32 = 34.0;
/// How far from the eye sparks are seen.
const SPARKS_SEEN: f32 = 260.0;

/// The sparks about what moves in dark water, for a scene of what is under it: small
/// life that lights as it is touched and goes out behind. Each has a place of its own
/// in the sea, so they stay and what stirs them goes. `dark` is how dark it is at a
/// place, from 0 to 1.
pub fn draw_sparks(d: &mut DrawList, eye: Vec3, tick: u32, stirs: &[Stir], share: f32, dark: &dyn Fn(Vec3) -> f32) {
    let mut left = MOST_SPARKS;
    for stir in stirs {
        let speed = stir.vel.length();
        let woken = ((speed - SLOW) / (FAST - SLOW)).clamp(0.0, 1.0) * share * dark(stir.at);
        if woken <= 0.05 || (stir.at - eye).length() > SPARKS_SEEN + stir.round {
            continue;
        }
        let tail = stir.at - stir.vel * LEFT;
        let (round, way) = (stir.round, tail - stir.at);
        let low = |a: f32, b: f32| ((a.min(b) - round) / SPARK_CELL).floor() as i32;
        let high = |a: f32, b: f32| ((a.max(b) + round) / SPARK_CELL).floor() as i32;
        // One place in so many has any, the fewer the more water is stirred.
        let every = 3 + (round * round * (way.length() + round) / 1400.0) as u32;
        for k in low(stir.at.z, tail.z)..=high(stir.at.z, tail.z) {
            for j in low(stir.at.y, tail.y)..=high(stir.at.y, tail.y) {
                for i in low(stir.at.x, tail.x)..=high(stir.at.x, tail.x) {
                    let salt = 470 + (k & 0xff) as u32 * 3;
                    let draw = mixed(i, j, salt);
                    if !draw.is_multiple_of(every) || left == 0 {
                        continue;
                    }
                    let part = |n: u32| (mixed(i, j, salt + n) % 100) as f32 * 0.01;
                    let at = vec3(i as f32 + part(1), j as f32 + part(2), k as f32 + part(1) * 0.5) * SPARK_CELL;
                    let along = ((at - stir.at).dot(way) / way.dot(way).max(1.0)).clamp(0.0, 1.0);
                    let out = (at - stir.at - way * along).length() / round;
                    let blink = 0.7 + 0.3 * trig::sin(((tick + draw % 60) % 30) as f32 / 30.0 * TAU);
                    let lit = (1.0 - out * out) * (1.0 - along * along) * woken * blink;
                    if out >= 1.0 || lit < 0.08 || at.z > swell(at.ground(), tick) - 1.0 || at.z < floor_height(at.x, at.y) + 0.5 {
                        continue;
                    }
                    left -= 1;
                    d.solid("spark", at)
                        .scale(0.16 + 0.3 * lit)
                        .shine((lit * 1.6).min(1.0))
                        .no_shadow()
                        .tag("spark", spot(i, j ^ (k << 8)));
                }
            }
        }
    }
}
