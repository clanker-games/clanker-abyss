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

use crate::seabed::{self, CEILING, DEEPEST, Zone, floor_height, in_cave, mixed};
use crate::surface::{self, SEEN_BELOW, daylight, mix, sky_at};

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

/// The light's own color where it falls under the water and the shade's where
/// it does not, each with the most of it as its alpha.
pub const LIT: Color = Color::rgba(190, 255, 235, 34);
pub const SHADE: Color = Color::rgba(12, 40, 110, 72);
/// The same over the water.
const LIT_OVER: Color = Color::rgba(255, 236, 190, 40);
const SHADE_OVER: Color = Color::rgba(60, 90, 160, 56);

/// The water far off and overhead, just under the surface and at the
/// trench's floor.
const FAR_SHALLOW: Color = Color::rgb(34, 142, 176);
const FAR_DEEP: Color = Color::rgb(6, 18, 40);
const UP_SHALLOW: Color = Color::rgb(150, 226, 232);
const UP_DEEP: Color = Color::rgb(6, 24, 48);

/// What a zone does to the water's color far off, how much of it at the most,
/// and how far one sees there, of the usual.
const fn cast(zone: Zone) -> (Color, f32, f32) {
    match zone {
        Zone::Reef => (Color::rgb(52, 178, 196), 0.45, 1.1),
        Zone::Flats => (Color::rgb(40, 150, 178), 0.2, 1.0),
        Zone::Kelp => (Color::rgb(46, 118, 84), 0.62, 0.72),
        Zone::Graveyard => (Color::rgb(58, 92, 96), 0.5, 0.85),
        Zone::BlueHole => (Color::rgb(14, 58, 140), 0.6, 1.0),
        Zone::Wall => (Color::rgb(16, 74, 132), 0.35, 1.1),
        Zone::Hollows => (Color::rgb(58, 48, 120), 0.5, 0.9),
        Zone::Vents => (Color::rgb(150, 62, 40), 0.66, 0.85),
        Zone::Trench => (Color::rgb(10, 20, 66), 0.5, 0.95),
    }
}

/// How the water looks from one place.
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

/// How far round the eye the water takes its color from the zones.
const CAST_REACH: f32 = 150.0;

/// The water's look for an eye under it, at a step of the game.
pub fn look(eye: Vec3, tick: u32, tuning: &WaterTuning) -> Look {
    let depth = -eye.z;
    let share = (depth / DEEPEST).clamp(0.0, 1.0);
    // The dark closes in faster near the surface than it does far down.
    let dark = 1.0 - (1.0 - share) * (1.0 - share);
    let mut far = mix(FAR_SHALLOW, FAR_DEEP, dark);
    let mut full = tuning.murk_full_shallow
        + (tuning.murk_full_deep - tuning.murk_full_shallow) * share.sqrt();
    // The zones round the eye each lend their color, so it shifts as one goes.
    let (mut cast_r, mut cast_g, mut cast_b, mut most, mut sight) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let round = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.6, 0.6), (-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6)];
    let part = 1.0 / round.len() as f32;
    let (mut roofed, mut walls) = (0.0, 0.0);
    for (x, y) in round {
        let (color, much, sees) = cast(Zone::at(eye.ground() + vec2(x, y) * CAST_REACH));
        cast_r += f32::from(color.r) * part;
        cast_g += f32::from(color.g) * part;
        cast_b += f32::from(color.b) * part;
        most += much * part;
        sight += sees * part;
        if in_cave(eye + vec3(x, y, 0.0) * 40.0) {
            roofed += part;
        }
        walls += part;
    }
    let bright = 1.0 - dark * 0.75;
    let color = Color::rgb((cast_r * bright) as u8, (cast_g * bright) as u8, (cast_b * bright) as u8);
    far = mix(far, color, most);
    full *= sight;
    let mut up = mix(mix(UP_SHALLOW, UP_DEEP, dark), far, 0.25);
    // Under a tunnel's roof no light comes down.
    let roofed = roofed / walls;
    far = mix(far, Color::rgb(6, 8, 22), roofed * 0.72);
    up = mix(up, Color::rgb(4, 6, 16), roofed * 0.9);
    full += (tuning.murk_full_deep - full) * roofed * 0.8;
    // At night the upper water is dark too.
    let (day, _) = daylight(tick);
    let night = (1.0 - day) * (1.0 - share) * 0.68;
    Look {
        far: mix(far, Color::rgb(4, 12, 34), night),
        up: mix(up, Color::rgb(10, 20, 52), night),
        from: tuning.murk_from,
        full,
    }
}

/// Which side of the water's surface things are drawn for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// What is under the water: the seabed, creatures, divers and subs.
    Under,
    /// What floats on it or is over it: boats, pods and those on deck.
    Over,
}

/// The whole of a frame's scene: the sky and the waves or the murk, and
/// between them what `things` draws of each side, none of it farther from the
/// eye than the reach it is given. An eye over the water sees down into it.
pub fn draw_scene(
    d: &mut DrawList,
    camera: Camera3,
    eye: Vec3,
    tick: u32,
    tuning: &WaterTuning,
    things: &dyn Fn(&mut DrawList, Side, f32),
) {
    let (day, _) = daylight(tick);
    if over_water(eye, tick) {
        let sky = sky_at(tick);
        let light = LIGHT * (0.45 + 0.55 * day);
        let (lit, shade) = tints(LIT, SHADE, 1.0 - day);
        let (lit_over, shade_over) = tints(LIT_OVER, SHADE_OVER, 1.0 - day);
        surface::sky(d, camera, eye, &sky, light, (lit_over, shade_over), tick);
        d.scene(camera)
            .light(light)
            .soft()
            .tint(lit, shade)
            .haze(sky.water, 0.0, SEEN_BELOW);
        seabed::draw(d, eye, SEEN_BELOW, tick);
        things(d, Side::Under, SEEN_BELOW);
        d.end_scene();
        d.scene(camera)
            .light(light)
            .shadows(tuning.shadow_reach)
            .shadow_steps(tuning.shadow_steps)
            .soft()
            .tint(lit_over, shade_over)
            .haze(mix(sky.sea, sky.horizon, 0.35), 300.0, 2600.0);
        surface::draw_over(d, eye, tick);
        things(d, Side::Over, 2600.0);
        d.end_scene();
        return;
    }
    let look = look(eye, tick, tuning);
    // Night is only near the surface: the deep has none of the day either way.
    let night = (1.0 - day) * (1.0 + eye.z / 420.0).clamp(0.0, 1.0);
    let (lit, shade) = tints(LIT, SHADE, night * 0.85);
    d.clear(look.far);
    d.scene(camera)
        .light(LIGHT)
        .shadows(tuning.shadow_reach)
        .shadow_steps(tuning.shadow_steps)
        .soft()
        .tint(lit, shade)
        .haze(look.far, look.from, look.full)
        .sky(look.up, look.far);
    seabed::draw(d, eye, look.full, tick);
    surface::draw_under(d, eye, look.full, tick);
    things(d, Side::Under, look.full);
    things(d, Side::Over, look.full);
    draw_schools(d, eye, look.full, tick);
    draw_specks(d, eye, tick);
    d.end_scene();
}

/// A light's two tints as they are by day, sunk toward the night's blue by
/// `night`, from 0 to 1: the only thing that dims what is near.
fn tints(lit: Color, shade: Color, night: f32) -> (Color, Color) {
    let sunk = |by_day: Color, most: f32| {
        let color = mix(by_day, Color::rgb(8, 22, 56), night);
        let alpha = f32::from(by_day.a) + (most - f32::from(by_day.a)) * night;
        Color::rgba(color.r, color.g, color.b, alpha as u8)
    };
    (sunk(lit, 176.0), sunk(shade, 196.0))
}

/// Whether an eye is over the water, on the waves of a step.
pub fn over_water(eye: Vec3, tick: u32) -> bool {
    eye.z > surface::swell(eye.ground(), tick)
}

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
