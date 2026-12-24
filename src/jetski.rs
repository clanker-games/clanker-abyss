//! The JETSKI: the first craft a crew buys, for one, quick on the water.
//!
//! She lies on the surface and never goes under it. Her rider sits astride and
//! is seen, by friends and from behind by themselves: up and down are the
//! throttle, left and right the bars, and the mouse looks round, as at the
//! boat's helm. She moves after every other craft, `World::step_vessels`, and
//! keeps clear of them all: she is what gives way.
//!
//! The boat's crane has a hook for her, [`hook`]: hooked, she hangs over the
//! boat's port side, goes where the boat goes and is mended there. Her solids
//! are the `jetski*` of `assets/jetski.mesh`, from `scripts/art_jetski.py`, to
//! the same measures: change both together.

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat;
use crate::craft::dock::{Berth, Host};
use crate::craft::fit::Stats;
use crate::craft::{Block, Craft, CraftKind, Crafts, Part, Pose, block};
use crate::pieces;
use crate::seabed;
use crate::surface::{riding, swell};
use crate::ways::{aside, facing, wrapped};

/// How the jetski handles. Her speed and her hull are `[vessels.jetski]`'s.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JetskiTuning {
    /// The share of the speed asked for that she gains a step.
    pub response: f32,
    /// Radians a second she turns at full speed, and at a stand.
    pub turn: f32,
    pub turn_still: f32,
    /// The share of a slide to the side that lasts a step.
    pub slides: f32,
    /// How far she leans into a turn at full speed, in radians.
    pub leans: f32,
}

/// Today's numbers, for a shared world made with v0.4 or before, whose tuning
/// has none: how she handles, and what she is.
pub(crate) fn handling_since_v0_4() -> JetskiTuning {
    crate::Tuning::default().jetski
}

pub(crate) fn since_v0_4() -> Stats {
    crate::Tuning::default().vessels.jetski
}

/// What stops a swimmer and other crafts: her hull and her saddle.
pub const BLOCKS: &[Block] = &[block((-13.0, 13.0), (-5.3, 5.3), (-2.8, 6.5))];

/// The line along her bottom that growth gives way to.
pub const BOTTOMS: &[(Vec3, Vec3, f32)] = &[(vec3(-9.0, 0.0, -4.0), vec3(9.0, 0.0, -4.0), 8.0)];

/// Where her rider's feet are, in her footwells, and the middle of her bars.
pub const SEAT: Vec3 = vec3(-2.6, 0.0, 2.5);
pub const BARS: Vec3 = vec3(4.0, 0.0, 8.3);
/// Where a hand holds the bars, from their middle, the right one.
const GRIP: Vec3 = vec3(-1.65, 3.2, 1.3);
/// How far the bars turn at the most, in radians.
const BARS_TURN: f32 = 0.42;

/// The places under her that the floor and the rocks stop. They reach deeper
/// than she does, so that there is always water for one who gets off her.
const KEEL: [Vec3; 5] = [
    vec3(11.0, 0.0, -5.0),
    vec3(3.0, -4.0, -5.0),
    vec3(3.0, 4.0, -5.0),
    vec3(-10.0, -4.0, -5.0),
    vec3(-10.0, 4.0, -5.0),
];
const KEEL_ROUND: f32 = 3.3;

/// The balls of her hull that other hulls stop.
const BALLS: [Vec3; 3] = [vec3(9.5, 0.0, 1.0), vec3(0.0, 0.0, 1.0), vec3(-9.0, 0.0, 1.0)];
const BALL: f32 = 5.0;
/// How much lower they are to a small sub, which lies awash with only its canopy
/// at the surface: higher ones would let the two go through one another.
const AWASH: f32 = 3.5;

/// The speed over which a stop is a knock that is heard.
const KNOCK: f32 = 45.0;
/// How far she gives way in a step in which she could not turn where she is.
const GIVES: f32 = 0.5;
/// How far she is shoved in a step by what comes over her: faster than any hull
/// goes, and no jump where one comes up right under her.
const SHOVED: f32 = 3.0;
/// How fast one let go of by the crane falls the more each second.
const FALLS: f32 = 70.0;
/// How fast she sinks once her hull is gone.
const SINKS: f32 = 13.0;

/// The tip of the boat's crane, in the boat's frame, and how far under it the
/// jetski hangs: her hull well over the waves, and clear of the boat's side.
const TIP: Vec3 = vec3(-38.4, -46.2, 34.2);
const HANGS: f32 = 26.0;
/// How high over her the hook holds the slings.
const SLINGS: f32 = 15.0;
/// How near the place under the crane she is hooked.
pub const HOOK_REACH: f32 = 34.0;
/// How much of the way to her place under the crane is left after a step, along
/// the water and up.
const DRAWN: f32 = 0.93;
const HOISTED: f32 = 0.965;

pub const PAINT: [&str; 8] = [
    "jetski_paint_0",
    "jetski_paint_1",
    "jetski_paint_2",
    "jetski_paint_3",
    "jetski_paint_4",
    "jetski_paint_5",
    "jetski_paint_6",
    "jetski_paint_7",
];

const FOAM: Color = Color::hex(0xf0_fb_ff);
const SPENT: Color = Color::hex(0x7c_c8_dc);
const ROPE: Color = Color::hex(0x2b_33_40);

/// How fast she goes, as a share of 180 units a second: what is only drawn is
/// told by it.
fn going(craft: &Craft) -> f32 {
    (craft.vel.ground().length() / 180.0).min(1.2)
}

/// Where she is on the waves. The faster she goes, the longer the waves she
/// answers to: she skims over the small ones.
pub fn pose(craft: &Craft, tick: u32) -> Pose {
    if craft.docked.is_some() {
        // Plumb under the hook, and never quite still.
        let (sin, cos) = trig::sin_cos(tick as f32 * 0.021);
        let turn = Turn3::about_z(craft.heading + sin * 0.035)
            * Turn3::about(vec3(1.0, 0.0, 0.0), craft.lean.x + cos * 0.02);
        return Pose { pos: craft.pos, turn };
    }
    let long = 34.0 + 50.0 * going(craft);
    let (lift, waves) = riding(craft.pos.ground(), craft.heading, long, tick);
    // The swell lets go of one that sinks.
    let held = (1.0 + craft.pos.z / 12.0).clamp(0.0, 1.0);
    let turn = Turn3::about_z(craft.heading)
        * Turn3::about(vec3(0.0, 1.0, 0.0), craft.tilt - craft.lean.y)
        * Turn3::about(vec3(1.0, 0.0, 0.0), craft.lean.x);
    Pose {
        pos: craft.pos + vec3(0.0, 0.0, lift * held + going(craft) * 0.9),
        turn: if held > 0.0 { waves * turn } else { turn },
    }
}

/// Whether she would be on the ground or in a rock.
pub fn aground(pos: Vec3, heading: f32) -> bool {
    let turn = Turn3::about_z(heading);
    KEEL.iter().any(|at| seabed::solid(pos.ground().at_height(0.0) + turn.apply(*at), KEEL_ROUND))
}

/// Whether she may not be at a place: on the ground, or in another craft or a
/// base.
fn stopped(crafts: &Crafts, own: u32, pos: Vec3, heading: f32, tick: u32) -> bool {
    aground(pos, heading) || {
        let turn = Turn3::about_z(heading);
        BALLS.iter().map(|at| pos + turn.apply(*at)).any(|at| {
            let to = |craft: &Craft| if craft.kind == CraftKind::Pike { at - vec3(0.0, 0.0, AWASH) } else { at };
            crafts.list.iter().any(|craft| craft.id != own && craft.holds(to(craft), BALL, tick))
                || crafts.bases.iter().any(|base| base.holds(at, BALL))
        })
    }
}

/// Whether one that hangs from the crane may be let down where she hangs.
pub fn may_drop(crafts: &Crafts, craft: &Craft, tick: u32) -> bool {
    !stopped(crafts, craft.id, craft.pos.ground().at_height(0.0), craft.heading, tick)
}

/// One step of a jetski that floats, after every other craft has moved, under
/// a hand at her bars or none. The speed she struck something with, if it was
/// a knock.
pub fn step(crafts: &mut Crafts, index: usize, input: &Input, tuning: &crate::Tuning, tick: u32) -> Option<f32> {
    let mut craft = crafts.list[index].clone();
    let stats = craft.stats(tuning);
    // What came over her shoves her aside, and she goes some of the way with it.
    if stopped(crafts, craft.id, craft.pos, craft.heading, tick) {
        craft.pos = shoved(crafts, &craft, tick);
        craft.vel = craft.vel * 0.5;
    }
    let knock = steer(&mut craft, input, &stats, &tuning.jetski, &|pos, heading| {
        stopped(crafts, crafts.list[index].id, pos, heading, tick)
    });
    crafts.list[index] = craft;
    knock
}

/// Where she is a step on the way to the nearest place where nothing is in the
/// way, and where she is with none in reach. Over the ground she is there at once.
fn shoved(crafts: &Crafts, craft: &Craft, tick: u32) -> Vec3 {
    let free = free_by(crafts, craft, tick);
    let way = free - craft.pos;
    let part = craft.pos + way * (SHOVED / way.length().max(SHOVED));
    if aground(part, craft.heading) { free } else { part }
}

fn free_by(crafts: &Crafts, craft: &Craft, tick: u32) -> Vec3 {
    let far = (1..=24).chain((26..=60).step_by(2)).chain((65..=200).step_by(5));
    far.flat_map(|far| (0..16).map(move |way| Vec2::from_angle(way as f32 * TAU / 16.0) * far as f32))
        .map(|off| craft.pos + off.at_height(0.0))
        .find(|at| !stopped(crafts, craft.id, *at, craft.heading, tick))
        .unwrap_or(craft.pos)
}

fn steer(
    craft: &mut Craft,
    input: &Input,
    stats: &Stats,
    tuning: &JetskiTuning,
    stops: &dyn Fn(Vec3, f32) -> bool,
) -> Option<f32> {
    // One the crane has let go of falls on the water first.
    if craft.pos.z > 0.0 {
        craft.vel.z -= FALLS * DT;
        // On with the boat that lets her go, her nose down.
        let on = craft.vel.ground().at_height(0.0) * DT;
        if !stops(craft.pos + on, craft.heading) {
            craft.pos = craft.pos + on;
        }
        craft.lean.y += (-0.12 - craft.lean.y) * 0.08;
        craft.pos.z += craft.vel.z * DT;
        if craft.pos.z > 0.0 {
            return None;
        }
        craft.pos.z = 0.0;
    }
    craft.vel.z = 0.0;
    let ahead = facing(craft.heading, 0.0);
    let (way, throttle) = (craft.vel.dot(ahead), -input.axis_y());
    let wanted = stats.speed * if throttle < 0.0 { throttle / 5.0 } else { throttle };
    let way = way + (wanted - way) * tuning.response;
    let share = (way / stats.speed).clamp(-1.0, 1.0);
    // Her jet turns her: well at a stand, and best under way. Astern the bars
    // go the other way.
    let bite = tuning.turn_still + (tuning.turn - tuning.turn_still) * share.abs().min(1.0);
    let bite = if way < -3.0 { -bite } else { bite };
    let rudder = input.axis_x();
    craft.turn += (rudder * bite - craft.turn) * 0.12;
    if craft.turn.abs() < 0.002 {
        craft.turn = 0.0;
    }
    let heading = wrapped(craft.heading + craft.turn * DT);
    if craft.turn != 0.0 {
        // Where her nose or her stern would be in a rock she gives a little
        // way as she turns, or she would be held by the first one she met.
        let gives = (0..8).map(|way| (Vec2::from_angle(way as f32 * TAU / 8.0) * GIVES).at_height(0.0));
        match std::iter::once(Vec3::ZERO).chain(gives).find(|off| !stops(craft.pos + *off, heading)) {
            Some(off) => (craft.pos, craft.heading) = (craft.pos + off, heading),
            None => craft.turn = 0.0,
        }
    }
    // Into the turn, and her nose up as she gathers way, down as she loses it.
    let lean = -craft.turn / tuning.turn.max(0.1) * tuning.leans * share.abs().max(0.15);
    craft.lean.x += (lean - craft.lean.x) * 0.1;
    let nose = 0.035 * share.max(0.0) + 0.15 * (throttle.max(0.0) - share).clamp(-0.35, 1.0);
    craft.lean.y += (nose - craft.lean.y) * 0.06;

    let side = aside(craft.heading);
    let slip = craft.vel.dot(side) * tuning.slides;
    craft.vel = facing(craft.heading, 0.0) * way + side * slip;
    if craft.vel.length() < 0.05 {
        craft.vel = Vec3::ZERO;
        return None;
    }
    let step = craft.vel * DT;
    if !stops(craft.pos + step, craft.heading) {
        craft.pos = craft.pos + step;
        return None;
    }
    // Along what is in the way, the way nearest to hers, and else back off it.
    let along = [0.3, -0.3, 0.6, -0.6, 0.9, -0.9, 1.2, -1.2, 1.45, -1.45].into_iter().find_map(|angle: f32| {
        let (sin, cos) = trig::sin_cos(angle);
        let way = vec3(step.x * cos - step.y * sin, step.x * sin + step.y * cos, 0.0) * cos;
        (!stops(craft.pos + way, craft.heading)).then_some((way, cos))
    });
    let speed = craft.vel.length();
    match along {
        Some((way, cos)) => {
            craft.pos = craft.pos + way;
            craft.vel = craft.vel * (0.9 + 0.1 * cos);
        }
        None => craft.vel = craft.vel * -0.25,
    }
    (along.is_none() && speed > KNOCK).then_some(speed)
}

/// One step of one whose hull is gone: she goes down by the nose, to the floor.
pub fn sink(craft: &mut Craft) {
    craft.vel = craft.vel * 0.96;
    craft.vel.z += (-SINKS - craft.vel.z) * 0.03;
    let next = craft.pos + craft.vel * DT;
    if !seabed::solid(next.ground().at_height(next.z.min(-5.0)), 3.0) {
        craft.pos = next;
    }
    craft.tilt += (0.7 - craft.tilt) * 0.01;
    craft.lean *= 0.98;
}

// The hook.

/// Her place under the boat's crane: where she hangs, and where on the water
/// she is let go.
pub fn hook(boat: &Craft, tick: u32) -> Berth {
    let tip = boat::pose(boat, tick).to_world(TIP);
    Berth {
        host: Host::Craft(boat.id),
        takes: CraftKind::Jetski,
        hang: tip - vec3(0.0, 0.0, HANGS),
        heading: boat.heading,
        drop: tip.ground().at_height(0.0),
    }
}

/// Hook her: she goes on from where she lies, and is drawn up to her place.
pub fn take(craft: &mut Craft, berth: &Berth, tick: u32) {
    let off = Turn3::about_z(-berth.heading).apply(craft.pose(tick).pos - berth.hang);
    craft.swing = (off, wrapped(craft.heading - berth.heading));
    craft.docked = Some(berth.host);
    (craft.vel, craft.turn, craft.lean.y) = (Vec3::ZERO, 0.0, 0.0);
    hang(craft, berth);
}

/// One step of one that is hooked: where the crane is, less what is left of
/// the way up to it.
pub fn hang(craft: &mut Craft, berth: &Berth) {
    let (off, turned) = craft.swing;
    craft.pos = berth.hang + Turn3::about_z(berth.heading).apply(off);
    craft.heading = wrapped(berth.heading + turned);
    craft.lean *= 0.95;
    let left = vec3(off.x * DRAWN, off.y * DRAWN, off.z * HOISTED);
    craft.swing = if left.length() < 0.05 && turned.abs() < 0.005 { (Vec3::ZERO, 0.0) } else { (left, turned * DRAWN) };
}

// The rider.

/// Where the rider's hands are, the right one first, in her frame, with the
/// bars held to the side by `steer`.
pub fn grips(steer: Vec2) -> [Vec3; 2] {
    [1.0, -1.0].map(|side| BARS + bars(steer).apply(vec3(GRIP.x, GRIP.y * side, GRIP.z)))
}

fn bars(steer: Vec2) -> Turn3 {
    Turn3::about_z(steer.x * BARS_TURN)
}

/// How the rider is seen by themselves: the place the eye goes round, how far
/// back from it and how much over it; and how far the view lags as she turns.
pub fn seen_from(craft: &Craft) -> (Vec3, f32, f32, f32) {
    let from = craft.pos + vec3(0.0, 0.0, 10.0);
    (from, 60.0 + 14.0 * going(craft), 9.0, craft.lean.x * 0.3)
}

/// The places beside her where one who gets off comes up, the best first, in
/// the world: to her right, since the eye is over a diver's right shoulder, and to
/// her left it would be stopped by her hull, right at their back.
pub fn beside(craft: &Craft) -> impl Iterator<Item = Vec3> {
    let (pos, turn) = (craft.pos.ground().at_height(-4.5), Turn3::about_z(craft.heading));
    let first = [vec3(-3.0, 11.0, 0.0), vec3(-3.0, -11.0, 0.0), vec3(-19.0, 0.0, 0.0)];
    let round = (3..=16).flat_map(|far| {
        (0..12).map(move |way| (Vec2::from_angle(way as f32 * TAU / 12.0) * (far as f32 * 5.0)).at_height(0.0))
    });
    first.into_iter().chain(round).map(move |off| pos + turn.apply(off))
}

// Drawing.

/// Her part of a scene, her bars turned as `steer` holds them and her lamps as
/// strong as `shine`.
pub fn draw(craft: &Craft, d: &mut DrawList, part: Part, tick: u32, steer: Vec2, shine: f32) {
    let pose = pose(craft, tick);
    let tag = ("jetski", craft.id);
    for name in ["jetski", PAINT[craft.look.paint as usize]] {
        pieces::draw(d, name, pose.pos, pose.turn, 1.0, shine, tag);
    }
    pieces::draw(d, "jetski_bars", pose.to_world(BARS), pose.turn * bars(steer), 1.0, shine, tag);
    if part != Part::Under && craft.docked.is_none() && craft.sinking == 0 {
        draw_spray(craft, d, &pose, tick);
    }
}

/// A piece of foam: a block with no shadow, the more like the water the
/// `older` it is, from 0 to 1.
fn foam(d: &mut DrawList, at: Vec3, size: Vec3, turn: f32, older: f32, id: u32) {
    let of = |new: u8, old: u8| crate::ways::mix(f32::from(new), f32::from(old), older) as u8;
    let color = Color::rgb(of(FOAM.r, SPENT.r), of(FOAM.g, SPENT.g), of(FOAM.b, SPENT.b));
    d.block(at, size, color).turn(turn).no_shadow().tag("foam", id);
}

/// A number from 0 to 1 that is as good as thrown, for show.
fn thrown(a: u32, b: u32) -> f32 {
    let mixed = (a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35);
    ((mixed ^ (mixed >> 15)) % 1024) as f32 / 1023.0
}

/// The steps between two rows of the wake's foam, how many rows there are, and so
/// the steps each lasts.
const ROW: u32 = 3;
const ROWS: u32 = 26;
const LASTS: u32 = ROW * ROWS;

/// A row of the foam a jetski has left on the water: where, which way she went
/// and how fast.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    laid: u32,
    at: Vec2,
    heading: f32,
    going: f32,
}

/// The foam behind every jetski: a white road from her jet that breaks up, and
/// an arm on each side that spreads. It stays where it was laid as she turns
/// and stops. Only drawn, a `Decor` as `motion.rs` is.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Wakes(Vec<Row>);

impl Wakes {
    /// One step on: what is spent is gone, and each one under way lays a row.
    pub(crate) fn follow(&mut self, crafts: &[Craft], tick: u32) {
        self.0.retain(|row| row.lies(tick));
        if !tick.is_multiple_of(ROW) {
            return;
        }
        let afloat = |craft: &&Craft| craft.docked.is_none() && craft.sinking == 0 && craft.pos.z <= 0.0;
        for craft in crafts.iter().filter(|craft| craft.kind == CraftKind::Jetski).filter(afloat) {
            let going = going(craft);
            if going >= 0.08 {
                let at = craft.pos.ground() - facing(craft.heading, 0.0).ground() * 11.0;
                self.0.push(Row { laid: tick, at, heading: trig::atan2(craft.vel.y, craft.vel.x), going });
            }
        }
    }

    pub(crate) fn draw(&self, d: &mut DrawList, tick: u32) {
        // Copies of a world share this, so one drawn at an earlier step than the last
        // may find rows it has not laid yet.
        for row in self.0.iter().filter(|row| row.lies(tick)) {
            row.draw(d, tick);
        }
    }
}

impl Row {
    /// Whether it is laid at a step, and not spent.
    fn lies(&self, tick: u32) -> bool {
        tick.wrapping_sub(self.laid) < LASTS
    }

    fn draw(&self, d: &mut DrawList, tick: u32) {
        let age = tick.wrapping_sub(self.laid) as f32 / LASTS as f32;
        let (left, id) = ((1.0 - age) * self.going.min(1.0), self.laid / ROW);
        let side = vec2(-trig::sin(self.heading), trig::cos(self.heading));
        let mut lay = |off: f32, long: f32, wide: f32, salt: u32| {
            let place = self.at + side * off;
            let turn = self.heading + (thrown(id, salt) - 0.5) * 0.35 + off.signum() * if salt > 20 { 0.2 } else { 0.0 };
            // Thin on the water, and sunk in it as it goes.
            let high = swell(place, tick) + 0.1 - 0.35 * age;
            foam(d, place.at_height(high), vec3(long, wide, 0.7), turn, age * 0.9, id);
        };
        for piece in 0..2 {
            let off = (thrown(id, piece) - 0.5) * (4.0 + 9.0 * age);
            lay(off, (7.0 + 8.0 * thrown(id, piece + 4)) * left, (3.4 - 1.2 * age) * left, piece + 8);
        }
        for arm in [-1.0, 1.0] {
            let out = 5.0 + 30.0 * age + 1.5 * thrown(id, 20);
            let starts = (0.3 + age * 5.0).min(1.0);
            lay(out * arm, 10.0 * left * starts, 1.7 * left * starts, 21);
        }
    }
}

/// What her jet and her bow throw up: a plume astern the higher the faster,
/// and sheets to the outside of a turn.
fn draw_spray(craft: &Craft, d: &mut DrawList, pose: &Pose, tick: u32) {
    const FALLS_IN: u32 = 34;
    let going = going(craft);
    if going < 0.15 {
        return;
    }
    let level = Turn3::about_z(craft.heading);
    let mut throw = |from: Vec3, way: Vec3, size: f32, seed: u32| {
        let at = tick.wrapping_add(seed * 37);
        let (round, age) = (at / FALLS_IN, (at % FALLS_IN) as f32 / 60.0);
        let dice = |salt: u32| thrown(round * 64 + seed, craft.id * 8 + salt);
        let own = way * (0.7 + 0.6 * dice(0)) + vec3((dice(1) - 0.5) * 14.0, (dice(2) - 0.5) * 16.0, 0.0);
        // It hangs in the air where it was thrown while she goes on.
        let place = pose.to_world(from) + level.apply(own) * age - craft.vel * (age * 0.85) - vec3(0.0, 0.0, 85.0 * age * age);
        let sea = swell(place.ground(), tick);
        if place.z > sea - 0.5 {
            let side = size * (0.6 + 0.8 * dice(3)) * (1.0 - age * 60.0 / FALLS_IN as f32 * 0.6);
            foam(d, place, vec3(side, side, side), dice(4) * 3.0, age * 0.8, craft.id);
        }
    };
    let strong = going.min(1.0);
    for drop in 0..18 {
        throw(vec3(-14.0, 0.0, 0.5), vec3(0.0, 0.0, 34.0) * strong, 1.4 * strong, drop);
    }
    // Off the chines, more of it on the side she leans to.
    let leans = craft.lean.x / 0.5;
    for (side, more) in [(1.0, -leans), (-1.0, leans)] {
        let much = ((0.35 + more.clamp(-0.3, 1.0)) * strong).max(0.0);
        for drop in 0..(18.0 * much) as u32 {
            let from = vec3(7.0 - drop as f32 * 0.9, side * 4.6, 0.6);
            let way = vec3(0.0, side * (26.0 + 30.0 * much), 20.0 + 16.0 * much);
            throw(from, way, 0.9 + 0.6 * much, drop + if side > 0.0 { 20 } else { 46 });
        }
    }
}

/// The crane's hook and its line, and the slings of the jetski that hangs from
/// it: for the scene of what is over the water.
pub fn draw_hook(boat: &Craft, held: Option<&Craft>, d: &mut DrawList, tick: u32) {
    let pose = boat::pose(boat, tick);
    let tip = pose.to_world(TIP);
    let hook = match held {
        Some(craft) => craft.pose(tick).to_world(vec3(0.0, 0.0, SLINGS)),
        // With nothing on it, it swings a little.
        None => {
            let (sin, cos) = trig::sin_cos(tick as f32 * 0.03);
            tip + vec3(sin * 0.5, cos * 0.4, -8.0)
        }
    };
    let mut line = |a: Vec3, b: Vec3, wide: f32| {
        let way = b - a;
        if way.length() > 0.1 {
            let (heading, tilt) = crate::ways::heading_tilt(way);
            d.block(a + way * 0.5, vec3(way.length(), wide, wide), ROPE)
                .orient(crate::ways::pointing(heading, tilt))
                .no_shadow()
                .tag("hook", boat.id);
        }
    };
    line(tip, hook + vec3(0.0, 0.0, 3.0), 0.5);
    if let Some(craft) = held {
        let pose = craft.pose(tick);
        for at in [vec3(8.5, 3.6, 3.0), vec3(8.5, -3.6, 3.0), vec3(-10.8, 4.4, 3.0), vec3(-10.8, -4.4, 3.0)] {
            line(pose.to_world(at), hook - vec3(0.0, 0.0, 4.6), 0.4);
        }
    }
    pieces::draw(d, "boat_hook", hook, Turn3::about_z(boat.heading), 1.0, 0.0, ("hook", boat.id));
}

