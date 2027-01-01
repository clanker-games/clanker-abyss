//! The GURNARD, the walking suit: a small craft for one that strides on the sea
//! floor, leaps on its jets, and fights and digs at arm's length.
//!
//! Its driver is shut up in it as in a PIKE: the mouse turns its hull, up and
//! down walk the way it faces and left and right to a side. `a` is its jets, for as
//! long as they have pressure, which comes back while it stands; let go, it sinks.
//! `b` braces it on the floor, where it turns most of a bite, and drops it like a
//! stone in the water: what is under it as it lands is hurt. `fire` strikes with
//! its fist and `mine` holds its drill to a node, or to whatever is before it. With a
//! launcher on its shoulder `build` fires a small torpedo.
//!
//! It stands on what a ball as wide as its foot finds under it, floor, rocks and
//! hulls alike, and its body is a ball over that. Its feet are in the state, each
//! where it was put down: a foot that stands does not move until it is lifted, so
//! it never slides, and the hips, knees and all the rest are worked from the feet
//! as it is drawn. The solids are the `walker*` of `assets/walker.mesh`, from
//! `scripts/art_walker.py`, to the same measures: change both together.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::arms;
use crate::craft::fit::{Fits, Fitting, Stats};
use crate::craft::look::Look;
use crate::craft::{Block, Craft, CraftKind, Crafts, block};
use crate::sub::SubTuning;
use crate::ways::{aside, between, facing, mix, pointing, smooth, unit, wrapped};
use crate::life::{Creature, Mood};
use crate::{Event, MINE, World, pieces, seabed};

/// What it is called: here for the consoles, and as orbit's list has it. Nothing
/// else in the code, and nothing in a save, knows its name.
pub const NAME: &str = "GURNARD";
pub const TITLE: &str = "Gurnard";
pub const PLATING: &str = "GURNARD PLATING";
pub const PLATING_TITLE: &str = "Gurnard plating";

/// The numbers of how it goes and fights. How fast it is, what its hull bears and
/// what it holds are `[vessels.walker]`'s, by what is fitted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WalkerTuning {
    /// The share of the speed asked for that it gains a step, on its feet and off them.
    pub response: f32,
    pub drifts: f32,
    /// Seconds its jets burn for, and seconds of standing that fill them again.
    pub burns: f32,
    pub fills: f32,
    /// How fast it goes on them, of its speed on foot.
    pub leaps: f32,
    /// Units a second it sinks, and drops with `b`.
    pub sinks: f32,
    pub drops: f32,
    /// What a bite loses on its plates, and what is left of one while it is braced.
    pub thick: i32,
    pub braced: f32,
    /// Its fist: the hits it takes, how far it reaches past the knuckles' place, and
    /// the steps between two blows.
    pub fist: i32,
    pub fist_reach: f32,
    pub fist_wait: u32,
    /// Its drill: how far its bit reaches, tenths of a step's cutting it does in one,
    /// and the steps in a creature that take a hit from it.
    pub drill_reach: f32,
    pub drill_power: u32,
    pub drill_every: u32,
    /// A landing after a drop: the hits it takes, and how far round.
    pub stomp: i32,
    pub stomp_reach: f32,
    /// How far a blow and a landing are heard.
    pub heard: f32,
    #[serde(default = "small_since")]
    pub small: SmallTuning,
}

/// The small torpedoes of its launcher, which fly and turn as a sub's do.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmallTuning {
    /// The steps one runs, and the steps between two.
    pub life: u32,
    pub wait: u32,
    pub burst: arms::Burst,
}

/// Today's, for a shared world made before there was a launcher.
fn small_since() -> SmallTuning {
    crate::Tuning::default().walker.small
}

/// How many of them one torpedo from the stores makes.
pub const SMALL_A_TORPEDO: u32 = 2;

/// Today's numbers, for a shared world made before there was one.
pub(crate) fn since_v0_9() -> WalkerTuning {
    crate::Tuning::default().walker
}

pub(crate) fn stats_since_v0_9() -> Stats {
    crate::Tuning::default().vessels.walker
}

/// How high its middle is over the soles of its feet.
pub const STANDS: f32 = 13.0;
/// How high its middle comes at the most: under the boat's keel, and well under the
/// skin of the water.
pub const TOP: f32 = -27.0;
/// The ball its body is, and the ball its feet feel for the ground with.
pub const ROUND: f32 = 7.0;
/// And its hull alone, which nothing solid may be nearer than.
const HULL: f32 = 5.6;
/// How fast it steps to a side, as a share of ahead.
const ASLANT: f32 = 0.7;
const SOLE: f32 = 3.5;
/// The ways it slips off a thing beside its feet, and how far in a step.
const SLIPS: [(f32, f32); 8] =
    [(0.8, 0.0), (0.0, 0.8), (-0.8, 0.0), (0.0, -0.8), (0.6, 0.6), (-0.6, 0.6), (-0.6, -0.6), (0.6, -0.6)];
/// How high a thing it steps up on, and how steep a floor it walks up: what it rises
/// for each unit of the way.
const STEP: f32 = 6.0;
const STEEP: f32 = 1.3;
/// How far its middle goes up and down in a step as it walks.
const RISES: f32 = 1.2;
const FALLS: f32 = 1.7;

/// The box a swimmer is stopped by.
pub const BLOCKS: &[Block] = &[block((-7.0, 7.0), (-9.0, 9.0), (-13.0, 11.0))];
/// Its feet, to what grows under it.
pub const BOTTOMS: &[(Vec3, Vec3, f32)] = &[(vec3(-4.0, 0.0, -11.0), vec3(4.0, 0.0, -11.0), 9.0)];

/// How far ahead of it the camera looks, where the cross and its own line meet.
pub const AIM_AHEAD: f32 = 60.0;
/// How far to its right the eye stands, and how much higher than behind a PIKE: over
/// its shoulder, or it would hide what it strikes.
pub const EYE_ASIDE: f32 = 17.0;
pub const EYE_OVER: f32 = 4.0;

/// How far it is folded down that stands in a cradle.
pub const CROUCHES: f32 = 4.0;

/// The share of its speed it makes with no power left, and braced.
const CRAWL: f32 = 0.4;
const BRACED: f32 = 0.3;
/// How fast it falls that lands with a thud, and with one that hurts.
const THUDS: f32 = 12.0;
pub const STOMPS: f32 = 55.0;

/// The step of a blow in which it lands, and the last of it.
const LANDS: u32 = 8;
const BLOW: u32 = 32;

/// One of its feet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Foot {
    /// The middle of its sole, in the world, and the way it points.
    pub at: Vec3,
    pub heading: f32,
    /// Where it was lifted from, and how far through its step it is: 0 for one that
    /// stands.
    pub from: (Vec3, f32),
    pub step: f32,
}

/// Its legs, its arms and its jets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Legs {
    /// The left foot and the right one.
    pub feet: [Foot; 2],
    /// The way its hips face: its hull turns on them.
    pub heading: f32,
    /// Whether it stands, which foot stepped last, and the steps since.
    pub stands: bool,
    pub last: u8,
    pub rests: u32,
    /// The pressure in its jets, of 1, and whether they burn.
    pub fuel: f32,
    pub jets: bool,
    /// How far down it is on its knees after a landing, and how fast it goes there.
    pub dip: (f32, f32),
    /// How far it is braced, and its drill held out, 0 to 1.
    pub brace: f32,
    pub drill: f32,
    /// The step of a blow it is in, 0 for none.
    pub blow: u32,
    /// How fast it came down in the step it landed in, and 0 in every other.
    pub landed: f32,
}

/// What it did in a step that is heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Did {
    /// A foot came down.
    Strode(Vec3),
    /// All of it did, this fast.
    Landed(f32),
}

/// What is under its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    /// Nothing so near.
    Water,
    /// Something higher than it steps.
    Wall,
    At(f32),
}

/// What there is under a place, for feet at `feet` and as far as `down` under them.
fn ground(at: Vec2, feet: f32, down: f32, solid: &dyn Fn(Vec3, f32) -> bool) -> Ground {
    let hits = |z: f32| solid(at.at_height(z), SOLE);
    let top = feet + STEP + SOLE;
    if hits(top) {
        return Ground::Wall;
    }
    let least = feet - down + SOLE;
    let (mut free, mut z) = (top, top);
    while z > least {
        z = (z - SOLE).max(least);
        if hits(z) {
            let (mut held, mut clear) = (z, free);
            while clear - held > 0.02 {
                let middle = (held + clear) / 2.0;
                if hits(middle) { held = middle } else { clear = middle }
            }
            return Ground::At(clear - SOLE);
        }
        free = z;
    }
    Ground::Water
}

/// Whether the floor there is too steep to walk up along `way`, of length 1.
fn steep(at: Vec2, way: Vec2, feet: f32) -> bool {
    let floor = |at: Vec2| seabed::floor_height(at.x, at.y);
    let here = floor(at);
    // On a rock or a hull the floor under it says nothing.
    (here - feet).abs() < STEP && floor(at + way * 5.0) - here > 5.0 * STEEP
}

/// Where its nose is, from which the drill reaches: before its left arm.
pub fn nose(craft: &Craft) -> Vec3 {
    let way = facing(craft.heading, craft.tilt);
    craft.pos + aside(craft.heading) * -5.0 + vec3(0.0, 0.0, 2.0) + way * 13.0
}

/// Where its launcher sits on it, over its left shoulder, and how far ahead of that
/// its tubes' mouths are.
const LAUNCHER: Vec3 = vec3(-1.6, -7.8, 12.4);
const MOUTHS: Vec3 = vec3(6.8, 0.0, 0.2);

/// Where its launcher is and how it is turned: it looks where its driver does.
fn launcher(craft: &Body, waist: Placed) -> Placed {
    (waist.0 + waist.1.apply(LAUNCHER), pointing(craft.heading, craft.tilt))
}

/// Where its jets' mouths are.
pub fn jets(craft: &Craft) -> [Vec3; 2] {
    let turn = Turn3::about_z(craft.heading);
    [-2.9, 2.9].map(|y| craft.pos + turn.apply(vec3(-8.3, y, -2.6)))
}

/// One step of a suit in the sea, after every craft that does not give way to it has
/// moved, under its driver's hand or none.
pub fn step(crafts: &mut Crafts, index: usize, input: &Input, tuning: &crate::Tuning, tick: u32) -> Vec<Did> {
    let mut craft = crafts.list[index].clone();
    let stats = craft.stats(tuning);
    let solid = |at: Vec3, radius: f32| seabed::solid(at, radius) || crafts.walls(at, radius, tick);
    let mut did = Vec::new();
    steer(&mut craft, input, &stats, (&tuning.walker, &tuning.sub), &solid, &mut did);
    stride(&mut craft, &solid, &mut did);
    crafts.list[index] = craft;
    did
}

fn steer(
    craft: &mut Craft,
    input: &Input,
    stats: &Stats,
    (tuning, look): (&WalkerTuning, &SubTuning),
    solid: &dyn Fn(Vec3, f32) -> bool,
    did: &mut Vec<Did>,
) {
    let dark = craft.hull.dark();
    let share = if dark { CRAWL } else { 1.0 };
    let (right, down) = input.look;
    craft.heading = wrapped(craft.heading + f32::from(right) * look.sensitivity);
    craft.tilt = (craft.tilt + f32::from(down) * look.sensitivity).clamp(-look.tilt_most, look.tilt_most);

    craft.legs.landed = 0.0;
    let stood = craft.legs.stands;
    let jets = input.a && !dark && craft.legs.fuel > 0.0 && craft.pos.z < TOP;
    let braces = input.b && stood && !jets;
    if jets {
        craft.legs.fuel = (craft.legs.fuel - DT / tuning.burns).max(0.0);
        craft.legs.stands = false;
    } else if stood && !input.a {
        craft.legs.fuel = (craft.legs.fuel + DT / tuning.fills).min(1.0);
    }
    craft.legs.jets = jets;
    let eased = |v: f32, on: bool, by: f32| if on { (v + by).min(1.0) } else { (v - by).max(0.0) };
    craft.legs.brace = eased(craft.legs.brace, braces, 0.12);
    craft.legs.drill = eased(craft.legs.drill, input.held(MINE) && !dark, 0.09);
    if craft.legs.drill > 0.5 {
        craft.prop = (craft.prop + 23) % 256;
    }
    if craft.legs.blow > 0 {
        craft.legs.blow = if craft.legs.blow < BLOW { craft.legs.blow + 1 } else { 0 };
    }

    // Along the ground, the way it is asked to.
    let way = facing(craft.heading, 0.0).ground() * -input.axis_y() + aside(craft.heading).ground() * input.axis_x();
    let way = way * (1.0 / way.length().max(1.0));
    // On its feet it goes slower to a side, where its legs reach less far.
    let slower = if craft.legs.stands { 1.0 - ASLANT } else { 0.0 };
    let way = way - aside(craft.heading).ground() * (way.dot(aside(craft.heading).ground()) * slower);
    let fast = if craft.legs.stands {
        if braces { BRACED } else { 1.0 }
    } else {
        tuning.leaps
    };
    let wanted = way * (stats.speed * share * fast);
    let gains = if craft.legs.stands { tuning.response } else { tuning.drifts };
    let now = craft.vel.ground();
    let now = now + (wanted - now) * gains;
    craft.vel = now.at_height(craft.vel.z);

    // What lies in the way of its body, or is too high a step for its feet. A thing it
    // is in already, as when a hull was driven over it, holds it from nowhere.
    let caught = solid(craft.pos, ROUND);
    let before = craft.pos;
    let step = now * DT;
    let goes = |pos: Vec3, by: Vec2| -> Option<Vec3> {
        let next = pos + by.at_height(0.0);
        let feet = pos.z - STANDS;
        if !caught && solid(next, ROUND) {
            return None;
        }
        if stood && !jets && steep(next.ground(), by * (1.0 / by.length().max(1e-4)), feet) {
            return None;
        }
        (caught || ground(next.ground(), feet, 0.0, solid) != Ground::Wall).then_some(next)
    };
    if step.length() > 1e-4 {
        if let Some(next) = goes(craft.pos, step) {
            craft.pos = next;
        } else {
            for (by, axis) in [(vec2(step.x, 0.0), 0), (vec2(0.0, step.y), 1)] {
                match goes(craft.pos, by) {
                    Some(next) => craft.pos = next,
                    None if axis == 0 => craft.vel.x = 0.0,
                    None => craft.vel.y = 0.0,
                }
            }
        }
    }

    // Up and down.
    let feet = craft.pos.z - STANDS;
    // Where it is after a rise or a fall: under a branch it rises no more, and what its
    // body comes down on beside its feet puts it aside.
    let room = |pos: Vec3, by: f32| {
        let next = vec3(pos.x, pos.y, (pos.z + by).min(TOP.max(pos.z)));
        if caught || !solid(next, ROUND) {
            return next;
        }
        let aside = SLIPS.iter().map(|&(x, y)| next + vec3(x, y, 0.0)).find(|&at| by < 0.0 && !solid(at, ROUND));
        aside.unwrap_or(pos)
    };
    if craft.legs.stands {
        craft.vel.z = 0.0;
        match ground(craft.pos.ground(), feet, STEP, solid) {
            Ground::At(z) => {
                let by = (z - feet).clamp(-FALLS, RISES);
                craft.pos = room(craft.pos, by);
            }
            Ground::Wall => craft.pos = room(craft.pos, RISES),
            Ground::Water => craft.legs.stands = false,
        }
    } else {
        let (wanted, by) = if jets {
            (stats.lift * share, 0.09)
        } else if input.b {
            (-tuning.drops, 0.07)
        } else {
            (-tuning.sinks, 0.045)
        };
        craft.vel.z += (wanted - craft.vel.z) * by;
        if craft.pos.z >= TOP {
            craft.vel.z = craft.vel.z.min(-4.0);
        }
        let by = craft.vel.z * DT;
        let next = craft.pos.z + by;
        let lands = |z: f32| z >= next - STANDS;
        match ground(craft.pos.ground(), feet, (-by).max(0.0) + 0.3, solid) {
            Ground::At(z) if !jets && lands(z) => {
                let fell = -craft.vel.z;
                craft.pos = room(craft.pos, (z + STANDS - craft.pos.z).clamp(by.min(0.0) - 0.3, RISES));
                (craft.legs.stands, craft.legs.landed) = (true, fell);
                craft.legs.dip.1 = fell * 0.8;
                craft.vel.z = 0.0;
                if fell > THUDS {
                    did.push(Did::Landed(fell));
                }
            }
            // On the slope of something: it slides up on it.
            Ground::Wall if !caught && !jets => {
                craft.vel.z = 0.0;
                craft.legs.stands = true;
            }
            _ => {
                let was = craft.pos;
                craft.pos = room(was, by);
                if craft.pos == was {
                    craft.vel.z = 0.0;
                }
            }
        }
    }

    // Something that leans over it, a root or an arch, holds it where it was.
    if solid(craft.pos, HULL) && !solid(before, HULL) {
        craft.pos = before;
        craft.vel = Vec3::ZERO;
    }

    // Its knees give as it lands, and it leans into the way it gains speed.
    let (dip, speed) = craft.legs.dip;
    let speed = speed + (-90.0 * dip - 15.0 * speed) * DT;
    craft.legs.dip = ((dip + speed * DT).clamp(-1.0, 5.0), speed);
    let turn = Turn3::about_z(-craft.heading);
    let gone = turn.apply((wanted - now).at_height(0.0)) * (1.0 / stats.speed.max(1.0));
    let leans = vec2(gone.y.clamp(-1.0, 1.0) * 0.16, gone.x.clamp(-1.0, 1.0) * 0.2);
    let drives = turn.apply(now.at_height(0.0)) * (1.0 / stats.speed.max(1.0));
    let leans = leans + if craft.legs.stands { vec2(0.0, drives.x * 0.07) } else { vec2(drives.y * 0.1, drives.x * 0.16) };
    craft.lean += (leans - craft.lean) * 0.09;
}

/// The steps a foot is off the ground for as it walks, and as it only turns or
/// shifts, and the steps both stand between two of them.
const LIFTED: f32 = 18.0;
const SHIFTED: f32 = 17.0;
const BOTH: u32 = 3;
/// How far to a side of its middle a foot stands.
const APART: f32 = 4.6;
/// How far a foot that stands may be from its place, and how far turned from the
/// hull, before it is put right.
const OFF: f32 = 2.4;
const TURNED: f32 = 0.55;
/// Slower than this it does not stride.
const STRIDES: f32 = 5.0;

/// The side a foot is on: the left one is first.
fn side(foot: usize) -> f32 {
    if foot == 0 { -1.0 } else { 1.0 }
}

/// Both feet side by side `under` its middle, as it is put anywhere at once.
fn stood(pos: Vec3, heading: f32, under: f32) -> [Foot; 2] {
    std::array::from_fn(|n| {
        let at = pos + aside(heading) * (APART * side(n)) - vec3(0.0, 0.0, under);
        Foot { at, heading, from: (at, heading), step: 0.0 }
    })
}

/// Its legs as it is held in a berth, folded down.
fn folded(pos: Vec3, heading: f32) -> Legs {
    Legs { feet: stood(pos, heading, STANDS - CROUCHES), heading, fuel: 1.0, ..Legs::default() }
}

/// Fold it in the berth that holds it.
pub fn berthed(craft: &mut Craft) {
    craft.legs = folded(craft.pos, craft.heading);
    craft.lean = Vec2::ZERO;
}

/// One step of its feet, wherever its body has gone.
fn stride(craft: &mut Craft, solid: &dyn Fn(Vec3, f32) -> bool, did: &mut Vec<Did>) {
    let gone = craft.legs.feet.iter().any(|foot| (foot.at - craft.pos).length() > 40.0);
    if gone {
        (craft.legs.feet, craft.legs.heading) = (stood(craft.pos, craft.heading, STANDS), craft.heading);
    }
    let vel = craft.vel.ground();
    let speed = vel.length();
    let strides = speed > STRIDES;
    // Its feet point the way it goes, or straight away from it, as near as they can to
    // the way its hull faces.
    let mut points = craft.heading;
    if strides {
        let way = wrapped(trig::atan2(vel.y, vel.x) - craft.heading);
        let way = if way.abs() > FRAC_PI_2 + 0.2 { wrapped(way + PI) } else { way };
        // Little by little as it sets off and stops, for a foot may be on its way.
        points = craft.heading + way.clamp(-0.75, 0.75) * smooth((speed - STRIDES) / 18.0);
    }
    let legs = &mut craft.legs;
    legs.rests = legs.rests.saturating_add(1);
    if !legs.stands {
        legs.heading = wrapped(legs.heading + wrapped(craft.heading - legs.heading) * 0.1);
        for (n, foot) in legs.feet.iter_mut().enumerate() {
            // They hang a little behind it, one lower than the other.
            let ahead = facing(legs.heading, 0.0);
            let trail = craft.vel * -0.035;
            let hangs = craft.pos + aside(legs.heading) * (side(n) * 4.0) + ahead * (if n == 0 { 1.0 } else { -1.6 })
                + trail.ground().at_height(0.0) - vec3(0.0, 0.0, STANDS - 0.9 - if n == 0 { 1.4 } else { 0.0 });
            let carried = foot.at + craft.vel * DT;
            foot.at = carried + (hangs - carried) * 0.14;
            foot.heading = wrapped(foot.heading + wrapped(legs.heading - foot.heading) * 0.14);
            (foot.from, foot.step) = ((foot.at, foot.heading), 0.0);
        }
        return;
    }
    let mut toward = wrapped(points);
    let feet = craft.pos.z - STANDS;
    let under = |at: Vec2, was: f32| match ground(at, feet, STEP + 2.0, solid) {
        Ground::At(z) => z,
        Ground::Wall => feet + STEP,
        Ground::Water => was.min(feet),
    };
    if legs.landed > 0.0 {
        // Down on both at once, where they are.
        for foot in &mut legs.feet {
            foot.at.z = under(foot.at.ground(), foot.at.z);
            (foot.from, foot.step) = ((foot.at, foot.heading), 0.0);
        }
        legs.rests = 0;
    }
    // Where a foot belongs, for a body that goes nowhere.
    let place = |n: usize, toward: f32| craft.pos.ground() + aside(toward).ground() * (APART * side(n));
    let long = if strides { LIFTED } else { SHIFTED };
    let lifted = legs.feet.iter().position(|foot| foot.step > 0.0);
    if lifted.is_none() && legs.rests >= if strides { BOTH } else { 2 } {
        let off = |n: usize| {
            let foot = &legs.feet[n];
            let far = (foot.at.ground() - place(n, toward)).length() / OFF;
            far.max(wrapped(foot.heading - toward).abs() / TURNED)
        };
        let next = 1 - usize::from(legs.last);
        let lifts = if strides {
            // It sets off with the foot that is the farther behind, and to a side with the
            // one on that side, or its body would be past it before its turn came.
            let behind = |n: usize| (legs.feet[n].at.ground() - craft.pos.ground()).dot(vel);
            let aslant = vel.dot(aside(toward).ground()) / speed;
            let first = if aslant.abs() > 0.5 { usize::from(aslant > 0.0) } else { usize::from(behind(0) > behind(1)) };
            Some(if legs.rests > 30 { first } else { next })
        } else if off(next) > 1.0 {
            Some(next)
        } else {
            (off(1 - next) > 1.0).then_some(1 - next)
        };
        if let Some(n) = lifts {
            let foot = &mut legs.feet[n];
            (foot.from, foot.step) = ((foot.at, foot.heading), 1e-3);
        }
    }
    if let Some(n) = legs.feet.iter().position(|foot| foot.step > 0.0) {
        let foot = &mut legs.feet[n];
        foot.step = (foot.step + 1.0 / long).min(1.0);
        // It is put down so far ahead that it is as far behind when it is lifted again,
        // or a little farther: the heel gives a leg behind more reach.
        let left = (1.0 - foot.step) * long * DT;
        let stands = (long + 2.0 * BOTH as f32) * DT;
        if !strides {
            toward = wrapped(craft.heading);
        }
        let to = place(n, toward) + vel * (left + stands * 0.43);
        let share = smooth(foot.step);
        let (from, was) = foot.from;
        let z = under(to, foot.at.z);
        let over = trig::sin(share * PI) * mix(2.2, 3.6, (speed / 40.0).min(1.0));
        let at = between(from, to.at_height(z), share);
        foot.at = at + vec3(0.0, 0.0, over);
        foot.heading = wrapped(was + wrapped(toward - was) * share);
        if foot.step >= 1.0 {
            foot.at = to.at_height(z);
            (foot.from, foot.step) = ((foot.at, foot.heading), 0.0);
            (legs.last, legs.rests) = (n as u8, 0);
            did.push(Did::Strode(foot.at));
        }
    }
    // Its hips face the way between its feet.
    let [left, right] = legs.feet.map(|foot| foot.heading);
    let middle = left + wrapped(right - left) / 2.0;
    legs.heading = wrapped(legs.heading + wrapped(middle - legs.heading) * 0.16);
}

/// Start a blow of its fist, if it may.
pub fn strike(craft: &mut Craft, tuning: &WalkerTuning) -> bool {
    if craft.fire_wait > 0 || craft.legs.blow > 0 || craft.hull.dark() {
        return false;
    }
    (craft.fire_wait, craft.legs.blow) = (tuning.fist_wait, 1);
    true
}

/// Whether its fist lands in this step.
pub fn lands(craft: &Craft) -> bool {
    craft.legs.blow == LANDS
}

// How it is put together.

/// Its joints, from the waist or from the joint before.
const WAIST: f32 = -0.6;
const HIPS: f32 = -2.6;
const THIGH: f32 = 6.2;
const SHIN: f32 = 6.4;
const ANKLE: f32 = 1.6;
const HIP: f32 = 4.4;
const SHOULDER: Vec3 = vec3(0.4, 8.6, 7.0);
const UPPER: f32 = 5.4;
/// How large its forearms are drawn, and how far the bit is from the elbow.
const FISTS: f32 = 1.2;
const BIT: f32 = 6.2;
/// The most of its leg it stretches, for a knee that is all but straight snaps, and how far before the ankle its toes are.
const LEG: f32 = (THIGH + SHIN) * 0.945;
const TOES: f32 = 3.0;
/// And how far behind it its heel is.
const HEEL: f32 = 2.6;

/// Where a part of it is and how it is turned.
pub type Placed = (Vec3, Turn3);

/// A leg: its thigh, its shin and its foot.
#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub thigh: Placed,
    pub shin: Placed,
    pub foot: Placed,
}

/// Every part of it as it stands, for whoever draws it.
#[derive(Clone, Copy, Debug)]
pub struct Limbs {
    pub waist: Placed,
    pub hips: Placed,
    pub legs: [Leg; 2],
    /// The upper arm and the forearm of each side: the left one holds the drill.
    pub arms: [(Placed, Placed); 2],
    pub bit: Placed,
}

/// The turn of a limb that hangs along its own -z and lies along `way` instead, its
/// front as near as can be to `heading`.
fn hung(heading: f32, way: Vec3) -> Turn3 {
    let way = unit(Turn3::about_z(-heading).apply(way));
    let rolled = trig::atan2(way.y, (1.0 - way.y * way.y).max(0.0).sqrt());
    let pitched = trig::atan2(-way.x, -way.z);
    Turn3::about_z(heading) * Turn3::about(vec3(0.0, 1.0, 0.0), pitched) * Turn3::about(vec3(1.0, 0.0, 0.0), rolled)
}

/// Where the ankle is over a foot that is turned up so far: on its toes, or under 0 on
/// its heel.
fn ankle(foot: &Foot, lift: f32) -> Vec3 {
    let on = if lift < 0.0 { -HEEL } else { TOES };
    let (sin, cos) = trig::sin_cos(lift);
    let ahead = facing(foot.heading, 0.0);
    foot.at + ahead * (on - on * cos + ANKLE * sin) + vec3(0.0, 0.0, on * sin + ANKLE * cos)
}

/// How far a foot is turned up for its ankle to be in reach of the hip, and where the
/// ankle is then: on its toes, over 0, for one behind it, and else on its heel.
fn heel(foot: &Foot, joint: Vec3) -> (f32, Vec3) {
    let on = if (foot.at - joint).dot(facing(foot.heading, 0.0)) > 0.0 { -1.0 } else { 1.0 };
    let ankle = |lift: f32| ankle(foot, lift * on);
    let far = |lift: f32| (ankle(lift) - joint).length();
    if far(0.0) <= LEG {
        return (0.0, ankle(0.0));
    }
    let (mut short, mut long) = (0.9, 0.0);
    for _ in 0..12 {
        let middle = (short + long) / 2.0;
        if far(middle) <= LEG { short = middle } else { long = middle }
    }
    (short * on, ankle(short))
}

/// How much a foot that is `off` the hip lies before or behind it, 0 to 1, and not to its side.
fn along_it(foot: &Foot, off: Vec2) -> f32 {
    let ahead = facing(foot.heading, 0.0).ground();
    smooth(off.dot(ahead).abs() * 1.6 / off.length().max(1.0))
}

/// What of a suit says how it stands.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub id: u32,
    pub pos: Vec3,
    pub heading: f32,
    pub tilt: f32,
    pub lean: Vec2,
    pub prop: u32,
    pub legs: Legs,
    /// Whether it is held in a berth, and whether its hull is lost.
    pub docked: bool,
    pub lost: bool,
}

impl Body {
    pub fn of(craft: &Craft) -> Body {
        Body {
            id: craft.id,
            pos: craft.pos,
            heading: craft.heading,
            tilt: craft.tilt,
            lean: craft.lean,
            prop: craft.prop,
            legs: craft.legs,
            docked: craft.docked.is_some(),
            lost: craft.sinking > 0,
        }
    }

    /// One that is held folded, as in a berth.
    pub fn held(id: u32, pos: Vec3, heading: f32) -> Body {
        let legs = folded(pos, heading);
        Body { id, pos, heading, tilt: 0.0, lean: Vec2::ZERO, prop: 0, legs, docked: true, lost: false }
    }
}

/// Work every part of it from where its body and its feet are.
pub fn limbs(craft: &Body, tick: u32) -> Limbs {
    let legs = &craft.legs;
    let docked = craft.docked;
    // One that is lost goes down on its knees.
    let folds = if docked { 0.0 } else if craft.lost { 3.0 } else { legs.dip.0 + legs.brace * 2.4 };
    let hips_face = Turn3::about_z(legs.heading);
    let mut hips = craft.pos + vec3(0.0, 0.0, HIPS - folds);
    // Its weight is over the foot that stands.
    for (n, foot) in legs.feet.iter().enumerate() {
        let sways = trig::sin(foot.step * PI) * 0.8;
        hips = hips - aside(legs.heading) * (side(n) * sways);
    }
    let joint = |hips: Vec3, n: usize| hips + hips_face.apply(vec3(0.0, HIP * side(n), 0.0));
    // And low enough that both its legs reach.
    let mut lower: f32 = 0.0;
    for (n, foot) in legs.feet.iter().enumerate() {
        // A foot lets go of it, and takes hold, little by little.
        let share = (1.0 - smooth(foot.step / 0.65)).max(smooth((foot.step - 0.35) / 0.65));
        let share = if legs.stands { share } else { 0.0 };
        let at = joint(hips, n);
        let off = (foot.at - at).ground();
        // Turned up on its toes or its heel a foot reaches further, though not to its side.
        let reach = LEG + along_it(foot, off);
        let stands = foot.at.z + ANKLE + (reach * reach - off.dot(off)).max(9.0).sqrt();
        lower = lower.max((at.z - stands) * share);
    }
    hips.z -= lower.min(4.0);

    let made = std::array::from_fn(|n| {
        let foot = &legs.feet[n];
        let at = joint(hips, n);
        let (lift, ankle) = if foot.step > 0.0 {
            // Off its toes, then its toes up, then flat.
            let from = Foot { at: foot.from.0, ..*foot };
            let first = heel(&from, at).0 * along_it(&from, (from.at - at).ground());
            let swung = 0.35 * trig::sin((foot.step * 1.6).min(1.0) * PI) - 0.3 * trig::sin(((foot.step - 0.45) / 0.55).max(0.0) * PI);
            let share = smooth(foot.step / 0.45);
            let lift = mix(first, swung, share);
            let ahead = facing(foot.heading, 0.0);
            let (sin, cos) = trig::sin_cos(lift);
            // No longer on its toes, but turned about its middle.
            let hangs = foot.at + ahead * (ANKLE * sin) + vec3(0.0, 0.0, ANKLE * cos);
            (lift, between(ankle(foot, lift), hangs, share))
        } else if legs.stands || docked {
            heel(foot, at)
        } else {
            // They hang by their toes.
            (0.45, foot.at + vec3(0.0, 0.0, ANKLE + 0.6))
        };
        let way = ankle - at;
        let far = way.length().clamp(3.0, LEG);
        let along = unit(way);
        // The knee is before the line from the hip to the ankle.
        let before = facing(legs.heading, 0.0);
        let before = unit(before - along * before.dot(along));
        let upper = (THIGH * THIGH - SHIN * SHIN + far * far) / (2.0 * far);
        let out = (THIGH * THIGH - upper * upper).max(0.0).sqrt();
        let knee = at + along * upper + before * out;
        let ankle = at + along * far;
        Leg {
            thigh: (at, hung(legs.heading, knee - at)),
            shin: (knee, hung(legs.heading, ankle - knee)),
            foot: (ankle, Turn3::about_z(foot.heading) * Turn3::about(vec3(0.0, 1.0, 0.0), lift)),
        }
    });

    // The hull, which leans with its look and its way, and turns into a blow.
    let blow = legs.blow as f32;
    let wound = if legs.blow == 0 { 0.0 } else { smooth(blow / 5.0) * (1.0 - smooth((blow - 5.0) / 3.0)) };
    let struck = if legs.blow == 0 { 0.0 } else { smooth((blow - 5.0) / 3.0) * (1.0 - smooth((blow - 13.0) / 18.0)) };
    let shakes = if legs.drill > 0.5 { [0.0, 0.05, -0.04, 0.03][tick as usize % 4] } else { 0.0 };
    let rolls = craft.lean.x + (legs.feet[1].at.z - legs.feet[0].at.z).clamp(-4.0, 4.0) * 0.012;
    let turn = Turn3::about_z(craft.heading + 0.25 * wound - 0.3 * struck)
        * Turn3::about(vec3(0.0, 1.0, 0.0), craft.tilt.clamp(-0.9, 0.9) * 0.3 + craft.lean.y + 0.1 * struck - 0.06 * wound)
        * Turn3::about(vec3(1.0, 0.0, 0.0), rolls);
    let waist = hips + vec3(0.0, 0.0, WAIST - HIPS);
    let faces = turn.inverse().apply(facing(craft.heading, craft.tilt));

    // Its arms swing against its legs, and hang out from it in the water.
    let ahead = facing(legs.heading, 0.0);
    let swing = ((legs.feet[0].at - legs.feet[1].at).dot(ahead) / 18.0).clamp(-1.0, 1.0) * if legs.stands { 1.0 } else { 0.2 };
    let (sin, _) = trig::sin_cos(tick as f32 * 0.03 + craft.id as f32);
    let breathes = sin * 0.03;
    let arms = std::array::from_fn(|n| {
        let s = side(n);
        let swing = swing * s;
        let out = if legs.stands || docked { 0.14 } else { 0.42 } + 0.12 * legs.brace;
        let mut upper = unit(vec3(-0.12 + 0.4 * swing, out * s, -1.0));
        let mut fore = unit(vec3(0.62 + 0.28 * swing + 0.2 * legs.brace, -0.14 * s, -0.75 + 0.5 * legs.brace + breathes));
        let toward = |from: Vec3, to: Vec3, share: f32| unit(between(from, unit(to), share));
        if n == 1 {
            upper = toward(upper, vec3(-0.9, 0.42, -0.45), wound);
            fore = toward(fore, vec3(0.7, -0.1, -0.1), wound);
            upper = toward(upper, faces + vec3(0.0, -0.32, -0.12), struck);
            fore = toward(fore, faces + vec3(0.0, -0.3, 0.0), struck);
        } else {
            let share = smooth(legs.drill);
            upper = toward(upper, faces * 0.7 + vec3(0.0, 0.1, -0.75), share);
            fore = toward(fore, faces + vec3(0.0, 0.16 + shakes, shakes), share);
        }
        let shoulder = waist + turn.apply(vec3(SHOULDER.x, SHOULDER.y * s, SHOULDER.z));
        let elbow = shoulder + turn.apply(upper) * UPPER;
        ((shoulder, turn * hung(0.0, upper)), (elbow, turn * hung(0.0, fore)))
    });
    let (elbow, held): Placed = arms[0].1;
    let bit = elbow + held.apply(vec3(0.0, 0.0, -BIT * FISTS));
    Limbs {
        waist: (waist, turn),
        hips: (hips, hips_face),
        legs: made,
        arms,
        bit: (bit, held * Turn3::about_z(craft.prop as f32 / 256.0 * TAU)),
    }
}

/// The point of its drill, as it is drawn.
pub fn point(craft: &Craft, tick: u32) -> Vec3 {
    let (at, turn) = limbs(&Body::of(craft), tick).bit;
    at + turn.apply(vec3(0.0, 0.0, -5.0 * FISTS))
}

const PAINT: [&str; 8] = [
    "walker_paint_0",
    "walker_paint_1",
    "walker_paint_2",
    "walker_paint_3",
    "walker_paint_4",
    "walker_paint_5",
    "walker_paint_6",
    "walker_paint_7",
];
const GUARDS: [&str; 8] = [
    "walker_guard_0",
    "walker_guard_1",
    "walker_guard_2",
    "walker_guard_3",
    "walker_guard_4",
    "walker_guard_5",
    "walker_guard_6",
    "walker_guard_7",
];

/// What burns at the mouths of its jets.
const BURNS: Color = Color::hex(0xb8_ff_f2);

/// It as it stands, its lamps as strong as `shine` says of where each is.
pub fn draw(craft: &Body, (fits, look): (&Fits, &Look), d: &mut DrawList, tick: u32, shine: &dyn Fn(Vec3) -> f32) {
    let limbs = limbs(craft, tick);
    let tag = ("walker", craft.id);
    let mut part = |name: &'static str, (at, turn): Placed, scale: f32| {
        pieces::draw(d, name, at, turn, scale, shine(at), tag);
    };
    for name in ["walker", "walker_2", "walker_pack", "walker_pack_2", PAINT[look.paint as usize]] {
        part(name, limbs.waist, 1.0);
    }
    if fits.has(Fitting::WalkerPlating) {
        part("walker_plate", limbs.waist, 1.0);
    }
    if fits.has(Fitting::Launcher) {
        part("walker_launcher", launcher(craft, limbs.waist), 1.0);
    }
    part("walker_hips", limbs.hips, 1.0);
    for leg in limbs.legs {
        part("walker_thigh", leg.thigh, 1.0);
        part("walker_shin", leg.shin, 1.0);
        part(GUARDS[look.trim as usize], leg.shin, 1.0);
        part("walker_foot", leg.foot, 1.0);
    }
    for (n, (upper, fore)) in limbs.arms.into_iter().enumerate() {
        part("walker_arm", upper, 1.0);
        part(if n == 0 { "walker_drill" } else { "walker_fist" }, fore, FISTS);
    }
    part("walker_bit", limbs.bit, FISTS);
    if craft.legs.jets {
        let (at, turn) = limbs.waist;
        for side in [-2.9, 2.9] {
            let mouth = at + turn.apply(vec3(-8.5, side, -2.3));
            let long = 2.6 + ((tick / 2 + craft.id) % 3) as f32 * 0.8;
            let down = turn.apply(vec3(-0.35, 0.0, -1.0));
            d.block(mouth + down * (long / 2.0), vec3(1.5, 1.5, long), BURNS)
                .orient(turn * Turn3::about(vec3(0.0, 1.0, 0.0), 0.34))
                .shine(shine(mouth))
                .no_shadow()
                .tag("walker_jet", craft.id);
        }
    }
}

/// The hits a creature has that a blow does not throw back: it is too heavy.
const HEAVY: i32 = 30;

/// Take `damage` of a creature, and throw it back by `force` units a second if it is
/// not one of the great ones.
fn hit(creature: &mut Creature, most: i32, damage: i32, thrown: Vec3, stun: u32) {
    // What holds somebody feels it as a hit to let go for, and so do the leviathans.
    // One that lies dazed takes it as such a one does, and what is calm is only pushed.
    let own_way = creature.grips().is_some() || creature.kind.leviathan() || matches!(creature.mood, Mood::Dazed { .. });
    if most >= HEAVY && !own_way {
        creature.nicked(damage);
        creature.vel = creature.vel * 0.6 + thrown * 0.3;
    } else {
        creature.struck(damage, thrown, stun);
    }
}

impl World {
    /// Fire a small torpedo from the launcher of the suit a member drives, if it has one.
    pub(crate) fn launch(&mut self, member: u8, events: &mut Vec<Event>) {
        let Some(craft) = self.crew.get(member).helm().and_then(|id| self.crafts.get_mut(id)) else { return };
        if !craft.fits.has(Fitting::Launcher) || craft.fire_wait > 0 {
            return;
        }
        let body = Body::of(craft);
        let (at, turn) = launcher(&body, limbs(&body, self.tick).waist);
        let from = at + turn.apply(MOUTHS);
        let numbers = self.tuning.walker.small;
        craft.fire_wait = numbers.wait;
        if craft.torpedoes == 0 {
            events.push(Event::Dry { member, at: from.into() });
            return;
        }
        craft.torpedoes -= 1;
        // It meets the line under the cross some way off.
        let to = craft.pos + facing(craft.heading, craft.tilt) * 200.0;
        // In rock or a wall at its shoulder it would burst there.
        let from = if seabed::solid(from, 1.5) { craft.pos + vec3(0.0, 0.0, 4.0) } else { from };
        let from = from.ground().at_height(from.z.min(arms::RUNS));
        let shot = arms::Torpedo { id: 0, shot: arms::Shot::Small, by: member, pos: from, way: unit(to - from), left: numbers.life };
        self.arms.fire(&mut self.ids, shot, events);
    }

    /// The point of the drill of a member who drives a walking suit.
    pub(crate) fn drill_point(&self, member: u8) -> Option<Vec3> {
        let craft = self.crafts.get(self.crew.get(member).helm()?)?;
        (craft.kind == CraftKind::Walker).then(|| point(craft, self.tick))
    }

    /// What every walking suit does in this step to the creatures by it: with its fist,
    /// its drill, and its feet as it comes down on them.
    pub(crate) fn walker_blows(&mut self, events: &mut Vec<Event>) {
        let World { crafts, life, tuning, tick, .. } = self;
        let (numbers, breeds) = (&tuning.walker, &tuning.life);
        let mut killed = Vec::new();
        for craft in crafts.list.iter().filter(|craft| craft.kind == CraftKind::Walker && craft.docked.is_none() && craft.whole()) {
            let way = facing(craft.heading, craft.tilt);
            // The nearest that is before it, from its shoulders.
            let from = craft.pos + vec3(0.0, 0.0, 4.0);
            let before = |life: &crate::life::Life, reach: f32, aim: f32| {
                let far = |c: &Creature| {
                    let balls = c.balls(breeds.breed(c.kind).radius);
                    let near = balls.filter_map(|(at, wide)| {
                        let far = (at - from).length() - wide;
                        let faced = far <= ROUND || unit(at - from).dot(way) >= aim;
                        (faced && far <= reach).then_some(far)
                    });
                    near.min_by(f32::total_cmp)
                };
                let near = life.creatures.iter().filter_map(|c| Some((far(c)?, c.id)));
                near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, id)| id)
            };
            let mut blows: Vec<(u32, i32, Vec3, u32)> = Vec::new();
            if lands(craft) {
                if let Some(id) = before(life, numbers.fist_reach, 0.55) {
                    blows.push((id, numbers.fist, way * 90.0 + vec3(0.0, 0.0, 12.0), 34));
                }
                life.alert(craft.pos, numbers.heard);
            }
            if craft.legs.drill > 0.6
                && tick.is_multiple_of(numbers.drill_every.max(1))
                && let Some(id) = before(life, numbers.drill_reach + 4.0, 0.75)
            {
                blows.push((id, 1, way * 14.0, 8));
            }
            if craft.legs.landed > STOMPS {
                let feet = craft.pos - vec3(0.0, 0.0, STANDS);
                let near = life.creatures.iter().filter(|c| {
                    (c.pos - feet).length() - breeds.breed(c.kind).radius <= numbers.stomp_reach
                });
                blows.extend(near.map(|c| (c.id, numbers.stomp, unit(c.pos - feet) * 110.0, 40)));
                life.alert(feet, numbers.heard);
            }
            for (id, damage, thrown, stun) in blows {
                if let Some(creature) = life.creatures.iter_mut().find(|c| c.id == id && c.hp > 0) {
                    let most = breeds.breed(creature.kind).hp;
                    hit(creature, most, damage, thrown, stun);
                    if !creature.kind.calm() && arms::hurt(creature, events) > 0 {
                        killed.push((creature.kind, creature.pos));
                    }
                }
            }
        }
        life.bury();
        for (kind, at) in killed {
            self.slain(kind, at);
        }
    }
}
