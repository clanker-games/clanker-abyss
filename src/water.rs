//! The water: its color by depth, and what drifts in it for show.
//!
//! The deeper the camera, the darker the water and the nearer its murk
//! closes in: the scene's haze and sky are worked from the camera's depth on
//! every frame. Specks that sink, schools of small fish and bubbles are drawn
//! from the game's count of steps; only the bubbles are in the state, and
//! nothing reads them.

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::seabed::{CEILING, DEEPEST, floor_height, mixed};

/// The water's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterTuning {
    /// Units from the eye where the murk starts, and where it hides
    /// everything, at the surface and at the trench's floor.
    pub murk_from: f32,
    pub murk_full_shallow: f32,
    pub murk_full_deep: f32,
    /// Units each way of what the camera looks at that shadows are cast in,
    /// and the steps down its ramp a pixel in shadow moves.
    pub shadow_reach: f32,
    pub shadow_steps: i32,
}

/// The way the light lies: from above, a little from the north-west. Its
/// length is the steps a face straight toward it gains under the soft light.
pub const LIGHT: Vec3 = vec3(-0.45, -0.3, 1.25);

/// The light's own color where it falls and the shade's where it does not,
/// each with the most of it as its alpha.
pub const LIT: Color = Color::rgba(190, 255, 235, 34);
pub const SHADE: Color = Color::rgba(12, 40, 110, 72);

/// The water far off and overhead, just under the surface and at the
/// trench's floor.
const FAR_SHALLOW: Color = Color::rgb(34, 136, 170);
const FAR_DEEP: Color = Color::rgb(3, 10, 24);
const UP_SHALLOW: Color = Color::rgb(150, 226, 232);
const UP_DEEP: Color = Color::rgb(6, 24, 48);

/// How the water looks from one depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The color far things fade into, whole at `full` units from the eye,
    /// which is as far as anything need be drawn.
    pub far: Color,
    /// The color straight overhead.
    pub up: Color,
    pub from: f32,
    pub full: f32,
}

fn mix(a: Color, b: Color, share: f32) -> Color {
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share + 0.5) as u8;
    Color::rgb(part(a.r, b.r), part(a.g, b.g), part(a.b, b.b))
}

/// The water's look for a camera `depth` units under the surface.
pub fn look(depth: f32, tuning: &WaterTuning) -> Look {
    let share = (depth / DEEPEST).clamp(0.0, 1.0);
    Look {
        far: mix(FAR_SHALLOW, FAR_DEEP, share),
        up: mix(UP_SHALLOW, UP_DEEP, share),
        from: tuning.murk_from,
        full: tuning.murk_full_shallow
            + (tuning.murk_full_deep - tuning.murk_full_shallow) * share,
    }
}

/// The air over the water: the sky overhead and at the horizon, and the
/// sun's color and the shade's on what stands in it.
pub const SKY_TOP: Color = Color::rgb(74, 146, 216);
pub const HORIZON: Color = Color::rgb(206, 232, 240);
pub const SUN: Color = Color::rgba(255, 238, 196, 40);
pub const COOL: Color = Color::rgba(60, 92, 160, 60);

/// The deep as it looks from over it, which hides what lies far down.
pub const FROM_ABOVE: Color = Color::rgb(16, 104, 138);
/// How far through the water a camera over it sees.
pub const ABOVE_REACH: f32 = 460.0;

/// The canvas's row of the horizon for a camera that stands at `eye`.
fn horizon_row(eye: Vec3, at: Vec3, angle: f32, high: f32) -> f32 {
    let way = at - eye;
    let up = way.z / way.ground().length().max(0.01);
    high / 2.0 + high / 2.0 / trig::tan(angle / 2.0) * up
}

/// The skin of the water seen from over it, laid on a picture of what is
/// under it: clear looking down and a mirror of the sky toward the horizon,
/// with the sky itself above.
pub fn draw_skin(d: &mut DrawList, eye: Vec3, at: Vec3, angle: f32, canvas: (u32, u32)) {
    let (wide, high) = (canvas.0 as f32, canvas.1 as f32);
    let row = horizon_row(eye, at, angle, high).clamp(0.0, high).round();
    const BAND: f32 = 5.0;
    let mut y = row;
    while y > 0.0 {
        let share = ((row - y) / (high * 0.9)).clamp(0.0, 1.0);
        let top = (y - BAND).max(0.0);
        d.rect(Rect::new(0.0, top, wide, y - top), mix(HORIZON, SKY_TOP, share)).tag("sky", 0);
        y = top;
    }
    let mut y = row;
    while y < high {
        let share = ((y - row) / (high * 0.55)).clamp(0.0, 1.0);
        // The mirror falls off fast at first, as it does on real water.
        let mirror = (1.0 - share) * (1.0 - share);
        let color = mix(Color::rgb(34, 150, 176), HORIZON, mirror * 0.75);
        let alpha = (70.0 + 185.0 * mirror) as u8;
        let next = (y + BAND).min(high);
        d.rect(Rect::new(0.0, y, wide, next - y), Color::rgba(color.r, color.g, color.b, alpha))
            .tag("skin", 0);
        y = next;
    }
}

/// Crests on the water round a camera over it: slivers that come and go, so
/// the sea is seen to move.
pub fn draw_crests(d: &mut DrawList, eye: Vec3, tick: u32) {
    const SQUARE: f32 = 34.0;
    let (ci, cj) = ((eye.x / SQUARE).floor() as i32, (eye.y / SQUARE).floor() as i32);
    for j in cj - 11..=cj + 11 {
        for i in ci - 11..=ci + 11 {
            let salt = mixed(i, j, 71);
            let phase = (tick / 2 + salt % 180) % 180;
            if phase >= 60 {
                continue;
            }
            let swell = 1.0 - (phase as f32 / 30.0 - 1.0).abs();
            let at = vec3(
                (i as f32 + (salt / 180 % 100) as f32 / 100.0) * SQUARE + phase as f32 * 0.12,
                (j as f32 + (salt / 18_000 % 100) as f32 / 100.0) * SQUARE,
                0.0,
            );
            if floor_height(at.x, at.y) > -2.0 {
                continue;
            }
            d.block(at, vec3(1.0 + 1.2 * swell, 3.0 + 13.0 * swell, 0.3), CREST)
                .turn(0.35)
                .no_shadow()
                .tag("crest", 0);
        }
    }
}

const CREST: Color = Color::rgb(222, 246, 246);

/// The underside of the surface, bright, over a camera in the water.
pub fn draw_ceiling(d: &mut DrawList, eye: Vec3, reach: f32) {
    d.block(vec3(eye.x, eye.y, 1.0), vec3(reach * 2.4, reach * 2.4, 2.0), UNDERSIDE)
        .no_shadow()
        .tag("surface", 0);
}

const UNDERSIDE: Color = Color::rgb(190, 244, 244);

/// A speck's color, and the side of the cube of water that holds one.
const SPECK: Color = Color::hex(0xaa_b1_bf);
const SPECK_CELL: i32 = 44;

/// Specks that sink slowly, one in each cube of water round the eye: they
/// are what shows the sub moving where there is nothing else to see.
pub fn draw_specks(d: &mut DrawList, eye: Vec3, tick: u32) {
    let cell = SPECK_CELL as f32;
    let sunk = (tick % 1760) as f32 * 0.025;
    let (cx, cy, cz) = (
        (eye.x / cell).floor() as i32,
        (eye.y / cell).floor() as i32,
        (eye.z / cell).floor() as i32,
    );
    let mut id = 0;
    for k in -1..=1 {
        for j in -2..=2 {
            for i in -2..=2 {
                let (gx, gy, gz) = (cx + i, cy + j, cz + k);
                let salt = gz as u32 & 0xff;
                let at = vec3(
                    (gx as f32 + (mixed(gx, gy, 40 + salt) % 100) as f32 / 100.0) * cell,
                    (gy as f32 + (mixed(gx, gy, 300 + salt) % 100) as f32 / 100.0) * cell,
                    gz as f32 * cell
                        + ((mixed(gx, gy, 600 + salt) % 100) as f32 / 100.0 * cell - sunk)
                            .rem_euclid(cell),
                );
                id += 1;
                let near = (at - eye).length() < 14.0;
                if near || at.z > CEILING || at.z < floor_height(at.x, at.y) + 1.0 {
                    continue;
                }
                d.block(at, vec3(0.8, 0.8, 0.8), SPECK)
                    .no_shadow()
                    .tag("speck", id);
            }
        }
    }
}

/// A school of small fish: its middle on the ground, how high over the floor
/// it circles, how many it is and how wide its circle.
const SCHOOLS: [(f32, f32, f32, u32, f32); 7] = [
    (420.0, 1000.0, 26.0, 9, 30.0),
    (650.0, 930.0, 34.0, 12, 38.0),
    (860.0, 1060.0, 22.0, 8, 26.0),
    (300.0, 1090.0, 30.0, 7, 24.0),
    (980.0, 950.0, 28.0, 10, 32.0),
    (600.0, 760.0, 40.0, 8, 34.0),
    (820.0, 700.0, 46.0, 9, 36.0),
];

/// The schools, each fish on its round by the game's count of steps.
pub fn draw_schools(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32) {
    for (school, &(x, y, over, count, wide)) in SCHOOLS.iter().enumerate() {
        if (x - eye.x).abs() > reach || (y - eye.y).abs() > reach {
            continue;
        }
        let middle = vec3(x, y, floor_height(x, y) + over);
        for fish in 0..count {
            let round = (tick.wrapping_mul(3) + fish * (1024 / count) + school as u32 * 97) % 1024;
            let angle = round as f32 / 1024.0 * TAU;
            let (sin, cos) = trig::sin_cos(angle);
            let (bob, _) = trig::sin_cos(angle * 2.0 + fish as f32);
            let at = middle + vec3(cos * wide, sin * wide * 0.7, bob * 4.0 + (fish % 3) as f32 * 3.0);
            d.solid("minnow", at)
                .scale(0.9)
                .turn(trig::atan2(cos * 0.7, -sin))
                .no_shadow()
                .tag("minnow", school as u32);
        }
    }
}

/// The steps a bubble lives, the units a second it rises, and the most kept.
pub const BUBBLE_STEPS: u32 = 80;
const BUBBLE_RISE: f32 = 16.0;
pub const MAX_BUBBLES: usize = 96;

/// A bubble, where it was let go and on which step. It only shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bubble {
    pub pos: Vec3,
    pub born: u32,
}

/// Let a bubble go at `at`, the oldest forgotten for it when there are the
/// most.
pub fn bubble(bubbles: &mut Vec<Bubble>, at: Vec3, tick: u32) {
    if bubbles.len() >= MAX_BUBBLES {
        bubbles.remove(0);
    }
    bubbles.push(Bubble {
        pos: at,
        born: tick,
    });
}

/// Forget the bubbles that have burst.
pub fn step_bubbles(bubbles: &mut Vec<Bubble>, tick: u32) {
    bubbles.retain(|bubble| tick.wrapping_sub(bubble.born) < BUBBLE_STEPS);
}

/// The bubbles, each risen by its age and wobbling.
pub fn draw_bubbles(d: &mut DrawList, bubbles: &[Bubble], tick: u32) {
    for (id, bubble) in bubbles.iter().enumerate() {
        let age = tick.wrapping_sub(bubble.born);
        let (wobble, _) = trig::sin_cos((age + bubble.born % 16) as f32 * 0.3);
        let at = bubble.pos + vec3(wobble * 1.2, 0.0, age as f32 * BUBBLE_RISE * DT);
        if at.z > CEILING + 8.0 {
            continue;
        }
        d.solid("bubble", at)
            .scale(0.35 + (bubble.born % 5) as f32 * 0.12)
            .no_shadow()
            .tag("bubble", id as u32);
    }
}
