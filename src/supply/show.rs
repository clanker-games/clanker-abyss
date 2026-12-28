//! The drops in the scene: a pod falls on fire, hangs under its chute, hits
//! the water and floats with a buoy beside it; a vessel is let down by its
//! cradle on rockets, which then goes back up; a lifter climbs from the deck.

use std::f32::consts::TAU;

use engine::prelude::*;

use super::Supply;
use super::drops::{CRADLE_STEPS, Drop, DropTuning, Phase};
use super::goods::Good;
use crate::craft::fit::{Class, Fits};
use crate::craft::look::{Look, Paint};
use crate::craft::outside;
use crate::pieces;
use crate::water;

const FIRE: [Color; 3] = [
    Color::hex(0xff_f4_c8),
    Color::hex(0xff_c0_4d),
    Color::hex(0xf2_6a_2e),
];
const SMOKE: Color = Color::hex(0xb9_c4_cc);
const FOAM: Color = Color::hex(0xf0_fb_ff);
const LAMP: Color = Color::hex(0xff_5a_3c);
const ROPE: Color = Color::hex(0x2b_33_40);

/// How long the splash of a drop shows, in steps.
const SPLASH_STEPS: u32 = 70;

/// How large the cradle of a vessel is, and how far under its middle the
/// vessel's own origin hangs.
fn cradle_of(vessel: Good) -> (f32, Class) {
    match vessel {
        Good::Grampus => (6.2, Class::Grampus),
        Good::Jetski => (0.8, Class::Jetski),
        Good::Marlin => (2.6, Class::Marlin),
        Good::Tender => (2.9, Class::Tender),
        Good::Walker => (0.9, Class::Walker),
        _ => (1.0, Class::Pike),
    }
}

/// A block with no shadow, for fire, smoke and foam.
fn puff(d: &mut DrawList, at: Vec3, side: f32, color: Color, turn: f32, shine: f32, id: u32) {
    d.block(at, vec3(side, side, side), color)
        .turn(turn)
        .shine(shine)
        .no_shadow()
        .tag("drop_puff", id);
}

/// A flame that points down from `at`, `long` units, flickering by the step.
fn flame(d: &mut DrawList, at: Vec3, (long, wide): (f32, f32), shine: f32, tick: u32, id: u32) {
    let flicker = 1.0 + ((tick / 2 + id) % 3) as f32 * 0.18;
    for (place, color) in FIRE.into_iter().enumerate() {
        let share = place as f32 / 3.0;
        let side = wide * (1.0 - share * 0.55);
        let high = long * flicker / 3.0;
        let middle = at - vec3(0.0, 0.0, long * flicker * share + high / 2.0);
        d.block(middle, vec3(side, side, high), color)
            .turn(tick as f32 * 0.4 + share * 2.0)
            .shine(shine)
            .no_shadow()
            .tag("drop_puff", id);
    }
}

/// The splash of what landed `age` steps ago, `size` times a pod's.
fn splash(d: &mut DrawList, at: Vec2, age: u32, size: f32, id: u32) {
    if age >= SPLASH_STEPS {
        return;
    }
    let share = age as f32 / SPLASH_STEPS as f32;
    let time = age as f32 * DT;
    for drop in 0..18_u32 {
        let (sin, cos) = trig::sin_cos((drop * 7 % 18) as f32 / 18.0 * TAU + id as f32);
        let speed = (14.0 + (drop % 5) as f32 * 7.0) * size;
        let up = (46.0 + (drop % 4) as f32 * 16.0) * size.min(2.0);
        let z = up * time - 70.0 * time * time;
        if z > -2.0 {
            let place = vec3(at.x + cos * speed * time, at.y + sin * speed * time, z);
            let side = (3.4 - (drop % 3) as f32 * 0.7) * size.min(2.4) * (1.0 - share * 0.6);
            puff(d, place, side, FOAM, drop as f32, 0.0, id);
        }
    }
    // A ring of foam that widens and thins.
    for bit in 0..20_u32 {
        let (sin, cos) = trig::sin_cos(bit as f32 / 20.0 * TAU);
        let far = (8.0 + 42.0 * share) * size;
        let wide = (6.0 * size.min(3.0) * (1.0 - share)).max(0.4);
        d.block(
            vec3(at.x + cos * far, at.y + sin * far, 0.4),
            vec3(wide, wide * 1.8, 0.8),
            FOAM,
        )
        .turn(bit as f32 / 20.0 * TAU)
        .no_shadow()
        .tag("drop_puff", id);
    }
}

fn pod(d: &mut DrawList, drop: &Drop, at: Vec3, shine: f32, tick: u32, tuning: &DropTuning) {
    let slow = tick as f32 * 0.012 + drop.id as f32;
    match drop.phase(tick, tuning) {
        Phase::Waiting => {}
        Phase::Falling => {
            // Its trail: where it was, step by step, hot then smoke.
            for back in 1..=16_u32 {
                let Some(was) = drop.pos(tick.saturating_sub(back * 3), tuning) else {
                    break;
                };
                let share = back as f32 / 16.0;
                let (color, burns) = match back {
                    1..=2 => (FIRE[0], shine),
                    3..=5 => (FIRE[1], shine),
                    6..=8 => (FIRE[2], shine),
                    _ => (SMOKE, 0.0),
                };
                let side = 15.0 * (1.0 - share * 0.65);
                puff(d, was, side, color, back as f32 + tick as f32 * 0.1, burns, drop.id);
            }
            pieces::solid(d, "pod", at, shine).turn(slow * 6.0).no_shadow().tag("drop", drop.id);
        }
        Phase::Gliding => {
            let open = opened(drop, tick, tuning);
            let scale = open.clamp(0.15, 1.0) * 1.7;
            let (swing, _) = trig::sin_cos(tick as f32 * 0.04 + 1.2);
            let turn = Turn3::about(vec3(0.0, 1.0, 0.0), swing * 0.14) * Turn3::about_z(slow);
            pieces::solid(d, "pod", at, shine).orient(turn).tag("drop", drop.id);
            d.solid("chute", at + turn.apply(vec3(0.0, 0.0, 10.0)))
                .scale(scale)
                .orient(turn)
                .tag("drop", drop.id);
        }
        Phase::Down => {
            let age = tick - drop.lands;
            splash(d, drop.at, age, 1.0, drop.id);
            let (rock, roll) = trig::sin_cos(tick as f32 * 0.035 + drop.id as f32);
            let turn = Turn3::about(vec3(1.0, 0.0, 0.0), rock * 0.12)
                * Turn3::about(vec3(0.0, 1.0, 0.0), roll * 0.1)
                * Turn3::about_z(slow * 0.3 + drop.id as f32);
            pieces::solid(d, "pod", at, shine).orient(turn).tag("drop", drop.id);
            // One on a cable goes down it, and has no buoy.
            if drop.cable.is_some() {
                return;
            }
            let beside = at.ground() + vec2(14.0, 5.0);
            let buoy = beside.at_height(crate::surface::swell(beside, tick) + rock * 0.8);
            pieces::solid(d, "beacon", buoy, shine).tag("drop", drop.id);
            if tick % 60 < 14 {
                d.block(buoy + vec3(0.0, 0.0, 14.0), vec3(3.0, 3.0, 3.0), LAMP)
                    .shine(shine)
                    .no_shadow()
                    .tag("drop", drop.id);
            }
        }
    }
}

/// How high a cradle climbs before it is gone.
pub(crate) const CLIMBS: f32 = 700.0;

/// How high the cradle has climbed that has let its vessel go.
pub(crate) fn climbed(drop: &Drop, tick: u32) -> f32 {
    let off = tick.saturating_sub(drop.lands) as f32 / CRADLE_STEPS as f32;
    CLIMBS * off * off
}

/// How far a pod's chute is open: 1 for wholly, and more after that.
pub(crate) fn opened(drop: &Drop, tick: u32, tuning: &DropTuning) -> f32 {
    ((tick - drop.seen) as f32 / (drop.lands - drop.seen) as f32 - tuning.chute_at) / 0.06
}

fn cradle(d: &mut DrawList, drop: &Drop, vessel: Good, at: Vec3, shine: f32, tick: u32, tuning: &DropTuning) {
    let (scale, class) = cradle_of(vessel);
    let down = drop.phase(tick, tuning) == Phase::Down;
    let age = tick.saturating_sub(drop.lands);
    // Once it has let go, it climbs away.
    let up = if down { climbed(drop, tick) } else { 0.0 };
    let place = if down { drop.at.at_height(up) } else { at };
    let turn = Turn3::about_z(drop.heading());
    pieces::solid(d, "cradle", place, shine)
        .scale(scale)
        .orient(turn)
        .tag("drop", drop.id);
    if !down {
        let fits = Fits::bare(class);
        let look = Look::fresh(Paint::ALL[1], Paint::ALL[0], drop.id);
        outside::draw(d, &fits, &look, (place, turn), 0, &|_| shine, drop.id, None);
    }
    let low = place.z < 900.0;
    for (corner, (x, y)) in [(26.0, 13.0), (26.0, -13.0), (-26.0, 13.0), (-26.0, -13.0)]
        .into_iter()
        .enumerate()
        .filter(|_| low)
    {
        let nozzle = place + turn.apply(vec3(x, y, 8.0) * scale);
        flame(d, nozzle, (34.0 * scale.min(3.0), 5.0 * scale.min(3.0)), shine, tick, corner as u32);
    }
    if down {
        splash(d, drop.at, age, scale.min(4.0) * 1.6, drop.id);
    } else if place.z < 130.0 * scale.min(2.5) {
        // The rockets blow the water about as it comes near.
        splash(d, drop.at, (tick * 2) % 50 + 10, scale.min(4.0), drop.id + 7);
    }
}

/// Every drop and every lifter, and the lines from the boat that haul a pod
/// in. `reach` is how far off anything is worth drawing on the water; what is
/// in the sky is seen from anywhere.
pub fn draw(
    d: &mut DrawList,
    supply: &Supply,
    boats: &[Vec3],
    eye: Vec3,
    reach: f32,
    tick: u32,
    tuning: &DropTuning,
) {
    for drop in &supply.drops {
        let Some(at) = drop.pos(tick, tuning) else {
            continue;
        };
        if at.z < 60.0 && (at - eye).length() > reach + 200.0 {
            continue;
        }
        let shine = water::shine(at, eye, reach);
        match drop.vessel {
            Some(vessel) => cradle(d, drop, vessel, at, shine, tick, tuning),
            None => pod(d, drop, at, shine, tick, tuning),
        }
        if drop.hauled > 0 && drop.cable.is_none() {
            let from = (boats.iter())
                .min_by(|a, b| (**a - at).length().total_cmp(&(**b - at).length()));
            if let Some(from) = from {
                line(d, *from, at + vec3(0.0, 0.0, 8.0), drop.id);
            }
        }
    }
    for (id, lift) in supply.lifts.iter().enumerate() {
        let id = id as u32;
        let at = lift.pos(tick);
        d.solid("lifter", at).tag("lifter", id);
        flame(d, at, (17.0, 3.4), water::shine(at, eye, reach), tick, id);
        for back in 1..=10_u32 {
            let age = tick.wrapping_sub(lift.born);
            if age <= back * 4 {
                break;
            }
            let was = lift.pos(tick.wrapping_sub(back * 4));
            let side = 3.0 + back as f32 * 0.7;
            puff(d, was - vec3(0.0, 0.0, 14.0), side, SMOKE, back as f32, 0.0, id);
        }
    }
}

/// A thin line between two places.
fn line(d: &mut DrawList, from: Vec3, to: Vec3, id: u32) {
    let along = to - from;
    let (heading, tilt) = crate::sub::heading_tilt(along);
    d.block(from + along * 0.5, vec3(along.length().max(0.5), 0.8, 0.8), ROPE)
        .orient(crate::sub::pointing(heading, tilt))
        .no_shadow()
        .tag("drop_line", id);
}
