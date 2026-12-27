//! The calm ones, to meet and not to fight: the turtles of the reef and the
//! flats, and the whale shark that goes round the slope. They harm nobody,
//! nothing harms them, no sentry aims at them and nothing is left of them.
//!
//! Both are creatures of the state, [`crate::life`], as they give way to hulls,
//! bases and divers, and a mark follows them. Neither draws from the game's
//! dice: what a turtle chooses comes from its id and the step, so the rest of the
//! sea goes on as if they were not there.
//!
//! A turtle ([`glide`]) goes from place to place near its home in wide turns, and
//! up for a breath a little more than once a minute. It lets a diver swim beside
//! it, and flees only from a blow, or from a hull that comes at it fast.
//!
//! The whale shark ([`cruise`]) is on a round that is the same in every world,
//! worked once from the shape of the sea, [`round_at`]: over the wall and the
//! graveyard's edge one way and back by the open water, over seven minutes. Where
//! it is on it goes by the step alone, so it comes out of the murk and is never
//! put there. Near somebody it is stepped, and leaves its line for what the crew
//! has put on it: it rises over what stands, slides aside from what comes, and
//! then finds its place on the round again. It is a wall to a diver and a small
//! sub, who are put out of it, `World::out_of_the_giant`; and a diver's push moves
//! it only so far, or one could drive it up to the surface.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use engine::prelude::*;

use crate::{World, sub};
use crate::craft::CraftKind;
use crate::crew::{At, stops};
use crate::life::{Around, Breed, Creature, Kind, Mood, body, held, in_way, left, steer, sways};
use crate::seabed::{CEILING, ground_height, mixed, solid, solid_but_giants};
use crate::ways::{facing, heading_tilt, unit, wrapped};

/// A ball of something the crew has in the water: a diver, or a part of a hull.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bulk {
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    /// Whether it is a craft's.
    pub craft: bool,
}

// The turtle.

/// How high a turtle's middle comes, to breathe with its head out.
pub const BREATHES_AT: f32 = -3.4;
/// The steps from one breath to the next, how many of them it is on its way up and at
/// the top, and how many more for a unit it is down.
const BREATHS: u32 = 72 * 60;
const UP: u32 = 10 * 60;
const UP_FROM: u32 = 5;
/// The share of its whole speed it goes about at.
const EASY: f32 = 0.3;
/// How far from its home it goes, and how far from one place to the next.
const RANGE: f32 = 150.0;
const LEGS: (f32, f32) = (110.0, 190.0);
/// How fast a hull comes at it, in units a second, before it flees; and the
/// steps it flees for.
const RUSH: f32 = 34.0;
const BOLTS: u32 = 170;
/// The room it leaves a diver and a hull.
const ROOM: f32 = 15.0;
/// The deepest it goes, so that it is soon up for its breath: past the reef's edge
/// it swims on over the deep.
const SINKS: f32 = -90.0;

/// Whether a turtle is on its way up for a breath, or having it.
fn goes_up(creature: &Creature, tick: u32) -> bool {
    tick.wrapping_add(creature.id.wrapping_mul(1367)) % BREATHS + UP + (-creature.pos.z).clamp(0.0, 200.0) as u32 * UP_FROM >= BREATHS
}

/// One step of a turtle's mind: what it is doing, and the speed it asks for.
pub(crate) fn glide(creature: &mut Creature, breed: &Breed, around: &Around, tick: u32) {
    let from = creature.pos;
    let near = around.bulks.iter().map(|bulk| {
        let to = from - bulk.pos;
        (bulk, to, to.length() - bulk.radius)
    });
    // A hull that comes at it fast.
    let rushed = near.clone().find(|(bulk, to, off)| bulk.craft && *off < breed.sight && bulk.vel.dot(unit(*to)) > RUSH);
    if let Some((bulk, to, _)) = rushed
        && !matches!(creature.mood, Mood::Flee { .. })
    {
        // Off its line, on the side the turtle is on.
        let line = unit(bulk.vel);
        let aside = unit(to - line * to.dot(line));
        flee(creature, unit(aside + unit(to) * 0.5));
    }
    let mut push = Vec3::ZERO;
    for (bulk, to, off) in near {
        let room = ROOM + breed.radius * 0.5;
        if off < room {
            // Hardly at all from one beside it, and hard from one who would touch it.
            let much = 1.0 - off / room;
            push = push + unit(to) * (much * much * if bulk.craft { 130.0 } else { 105.0 }).min(130.0);
        }
    }
    let fast = match creature.mood {
        Mood::Flee { steps } => {
            creature.mood = left(steps, Mood::Roam, |steps| Mood::Flee { steps });
            if creature.mood == Mood::Roam {
                next(creature, breed, tick);
            }
            breed.speed
        }
        _ => {
            creature.mood = Mood::Roam;
            breed.speed * EASY
        }
    };
    let calm = creature.mood == Mood::Roam;
    let up = calm && goes_up(creature, tick);
    let to = creature.goal - creature.pos;
    let ahead = creature.pos + facing(creature.heading, 0.0) * 34.0;
    let looks = tick.wrapping_add(creature.id).is_multiple_of(8);
    let shut = |at: Vec3| in_way(at, breed.radius) || (around.walls)(at, breed.radius);
    if to.ground().length() < 24.0 || creature.stuck > 30 || looks && calm && shut(held(ahead, body(breed), Kind::Turtle.top())) {
        next(creature, breed, tick);
    }
    let mut way = creature.goal - creature.pos;
    if up {
        // On and up, however near the place is that it was on its way to.
        let level = way.ground();
        way = (level.normalized() * level.length().max(LEGS.0)).at_height(BREATHES_AT - creature.pos.z);
        // It has the last of the way up slowly, and lies there.
        way.z = way.z.min(way.ground().length() * 0.8);
        if way.z < 6.0 {
            way.z *= way.ground().length() * 0.05;
        }
    } else {
        // Never steeply: as a glide goes.
        let level = way.ground().length().max(20.0);
        way.z = way.z.clamp(-level * 0.55, level * 0.55);
    }
    // Each stroke drives it on, and it slows until the next.
    let drive = 1.0 + 0.24 * trig::sin((creature.beat % 256) as f32 / 256.0 * TAU + 2.4);
    // The way is turned to little by little, so it comes round in a curve.
    let now = unit(creature.vel);
    // One that is asked to turn right round goes round by a side: the straight way there
    // from its own is over its head or under it, and it dived too deep to be up again
    // for its breath.
    let (ahead, asked) = (now.ground(), way.ground().normalized());
    let way = if ahead.dot(asked) < -0.7 {
        let side = if vec2(-ahead.y, ahead.x).dot(asked) < 0.0 { vec2(ahead.y, -ahead.x) } else { vec2(-ahead.y, ahead.x) };
        (side.normalized() * way.ground().length()).at_height(way.z)
    } else {
        way
    };
    let turned = unit(now + (unit(way) - now) * if calm { 0.05 } else { 0.12 });
    let turned = if turned == Vec3::ZERO { facing(creature.heading, 0.0) } else { turned };
    steer(creature, turned * (fast * drive) + push, if calm { 0.09 } else { 0.12 });
}

/// Have a turtle flee a way.
fn flee(creature: &mut Creature, way: Vec3) {
    creature.mood = Mood::Flee { steps: BOLTS };
    let level = unit(way.ground().at_height(way.z.clamp(-0.25, 0.25)));
    let level = if level == Vec3::ZERO { facing(creature.heading, 0.0) } else { level };
    creature.goal = creature.pos + level * 420.0;
}

/// What a blow does to a calm one, whatever it was: a turtle's shell turns it, and
/// the turtle flees the way it was thrown; the giant does not feel it.
pub(crate) fn struck(creature: &mut Creature, thrown: Vec3) {
    if creature.kind == Kind::Turtle {
        creature.vel = creature.vel + (thrown - creature.vel) * 0.5;
        flee(creature, unit(thrown));
    }
}

/// Where a turtle goes next: ahead of it rather than behind, not far from its
/// home, where nothing stands.
fn next(creature: &mut Creature, breed: &Breed, tick: u32) {
    creature.stuck = 0;
    let home = (creature.home - creature.pos).ground();
    let out = home.length() > RANGE;
    let (homeward, _) = heading_tilt(home.at_height(0.0));
    let from = creature.pos;
    let mut goal = creature.home.ground().at_height(creature.home.z.max(SINKS));
    for tries in 0..10_u32 {
        let draw = |salt: u32| (mixed(creature.id as i32, tick as i32, 710 + salt + tries * 4) % 1000) as f32 / 1000.0;
        let wide = 1.1 + tries as f32 * 0.25;
        let angle = if out { homeward } else { creature.heading } + (draw(0) * 2.0 - 1.0) * wide;
        let far = LEGS.0 + (LEGS.1 - LEGS.0) * draw(1);
        let to = |share: f32, up: f32| {
            let at = from.ground() + Vec2::from_angle(wrapped(angle)) * (far * share);
            held(at.at_height((ground_height(at.x, at.y) + up).max(SINKS)), body(breed), CEILING)
        };
        let at = to(1.0, 22.0 + 26.0 * draw(2));
        // Up no cliff: it swims along it.
        let steep = (1..=5).any(|n| {
            let share = n as f32 * 0.2;
            to(share, 8.0).z - from.z > far * share * 0.8 + 8.0
        });
        if !steep && (0..3).all(|n| !in_way(to(0.35 + n as f32 * 0.32, 24.0), breed.radius)) && !in_way(at, breed.radius) {
            goal = at;
            break;
        }
    }
    creature.goal = goal;
}

// The giant.

/// The balls of a whale shark, how far along it from its neck and how wide.
pub const SPINE: [(f32, f32); 7] = [(50.0, 15.0), (28.0, 16.0), (4.0, 17.0), (-20.0, 15.5), (-44.0, 12.0), (-66.0, 9.0), (-92.0, 12.0)];
/// How far of it is behind its neck, tail and all, more than is ahead.
pub const LONG: f32 = 130.0;

/// The corners its round is bent by, by the wall going east, over the graveyard's
/// edge, and back by the north of the hollows and the open water.
const ROUND: [(f32, f32); 18] = [
    (740.0, 2820.0),
    (1180.0, 3010.0),
    (1750.0, 2960.0),
    (2350.0, 2900.0),
    (2950.0, 3000.0),
    (3500.0, 2950.0),
    (3950.0, 3150.0),
    (4450.0, 3420.0),
    (5000.0, 3420.0),
    (5360.0, 3000.0),
    (5300.0, 2350.0),
    (4900.0, 1900.0),
    (4250.0, 1900.0),
    (3600.0, 2300.0),
    (2900.0, 2620.0),
    (2100.0, 2440.0),
    (1300.0, 2300.0),
    (740.0, 2380.0),
];
/// How fast it goes, in units a second; how far apart the places of the round are
/// worked; how far over the ground its middle goes at the least, and the highest it
/// ever goes.
pub const CRUISES: f32 = 25.0;
const APART: f32 = 12.0;
const OVER: f32 = 62.0;
const TOP: f32 = -64.0;
/// The deepest it goes, however far down the ground is.
const LOW: f32 = -320.0;
/// How fast it slides aside at the most, however many come at it.
const SLIDES: f32 = 42.0;
/// How far off its line a diver can push it.
const YIELDS: f32 = 46.0;
/// The ball a diver is to it: with room for their head, which is where they see from.
const DIVER: f32 = 8.5;
/// How far a step puts one out of it who is in it, at the most.
const OUT: f32 = 2.4;
/// How far from it on each side the ground is asked about.
const BESIDE: f32 = 48.0;

/// The round: its places, the same way apart, one after another.
fn round() -> &'static [Vec3] {
    static PLACES: OnceLock<Vec<Vec3>> = OnceLock::new();
    PLACES.get_or_init(|| {
        // A smooth line by the corners, a cubic B-spline.
        let corner = |n: usize| vec2(ROUND[n % ROUND.len()].0, ROUND[n % ROUND.len()].1);
        const PARTS: usize = 64;
        let fine: Vec<Vec2> = (0..ROUND.len() * PARTS)
            .map(|n| {
                let (k, t) = (n / PARTS, (n % PARTS) as f32 / PARTS as f32);
                let u = 1.0 - t;
                let shares = [u * u * u, 3.0 * t * t * t - 6.0 * t * t + 4.0, -3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0, t * t * t];
                shares.iter().enumerate().fold(Vec2::ZERO, |at, (i, share)| at + corner(k + i) * (share / 6.0))
            })
            .collect();
        // The same line in steps of one length.
        let after = |n: usize| fine[(n + 1) % fine.len()];
        let whole: f32 = (0..fine.len()).map(|n| (after(n) - fine[n]).length()).sum();
        let count = (whole / APART) as usize;
        let step = whole / count as f32;
        let mut line = Vec::with_capacity(count);
        let (mut gone, mut next) = (0.0, 0.0);
        for (n, &from) in fine.iter().enumerate() {
            let to = after(n) - from;
            let long = to.length();
            while next < gone + long && line.len() < count {
                line.push(from + to * ((next - gone) / long));
                next += step;
            }
            gone += long;
        }
        // How high it has to be at each, over what is under it and beside it.
        let high: Vec<f32> = (line.iter())
            .map(|&at| {
                let ground = (0..9).map(|n| if n == 0 { at } else { at + Vec2::from_angle((n as f32 - 4.0) * TAU / 8.0) * BESIDE });
                let mut z = ground.map(|at| ground_height(at.x, at.y)).fold(f32::MIN, f32::max).max(LOW - OVER) + OVER;
                while z < TOP && solid_but_giants(at.at_height(z), BESIDE) {
                    z += 6.0;
                }
                z
            })
            .collect();
        // It has all of it behind it and before it to clear, and rises and sinks
        // slowly.
        let count = line.len();
        let round = |n: usize, by: usize, wide: usize| (n + count + by - wide) % count;
        let most: Vec<f32> = (0..count).map(|n| (0..=26).map(|by| high[round(n, by, 13)]).fold(f32::MIN, f32::max)).collect();
        let eased = |from: &[f32]| -> Vec<f32> {
            (0..count).map(|n| (0..=32).map(|by| from[round(n, by, 16)]).sum::<f32>() / 33.0).collect()
        };
        let z = eased(&eased(&most));
        line.iter().zip(z).map(|(at, z)| at.at_height(z.min(TOP))).collect()
    })
}

/// Whether the round goes by so near a place on the ground that what stands there, up to
/// a height, would be in the giant's way or in that of its fins.
pub(crate) fn goes_by(at: Vec2, top: f32) -> bool {
    round().iter().any(|place| (place.ground() - at).length() < 128.0 && place.z - 40.0 < top)
}

/// The steps one round takes.
pub fn round_steps() -> u32 {
    (round().len() as f32 * APART / (CRUISES * DT)) as u32
}

/// Where the whale shark's round has it on a step of the game, and the way it goes
/// there, a second of it.
pub fn round_at(tick: u32) -> (Vec3, Vec3) {
    let places = round();
    let steps = round_steps();
    let at = |step: u32| {
        let far = (step % steps) as f32 / steps as f32 * places.len() as f32;
        let n = (far as usize).min(places.len() - 1);
        let (a, b) = (places[n], places[(n + 1) % places.len()]);
        a + (b - a) * (far - n as f32)
    };
    // The way over a second and more, so that no corner of the line shows.
    let (pos, behind, before) = (at(tick % steps), at(tick % steps + steps - 40), at(tick % steps + 40));
    (pos, (before - behind) * (0.5 / 40.0 / DT))
}

/// The giant, put on its round: how it is as it wakes.
pub(crate) fn begin(creature: &mut Creature, tick: u32) {
    let (pos, way) = round_at(tick);
    (creature.pos, creature.vel) = (pos, way);
    (creature.heading, creature.tilt) = heading_tilt(way);
}

/// How much higher than its round it goes, over a base or a large sub that is on
/// it: over the highest it will come to within ten seconds, or has just passed.
fn lift(walls: &dyn Fn(Vec3, f32) -> bool, tick: u32) -> f32 {
    (0..13_u32)
        .map(|n| {
            let (at, _) = round_at(tick.wrapping_add(n * 80).wrapping_sub(320));
            let clear = |high: f32| !walls(at + vec3(0.0, 0.0, high), 30.0);
            (0..14).map(|n| n as f32 * 14.0).find(|high| clear(*high)).unwrap_or(0.0)
        })
        .fold(0.0, f32::max)
}

/// One step of the whale shark, its place, its speed and the way it faces.
pub(crate) fn cruise(creature: &mut Creature, around: &Around, tick: u32) {
    creature.mood = Mood::Roam;
    let (line, way) = round_at(tick);
    let high = lift(around.walls, tick);
    let off_line = line + vec3(0.0, 0.0, high) - creature.pos;
    let yields = ((YIELDS - off_line.length()) / 16.0).clamp(0.0, 1.0);
    let mut back = off_line * 0.35;
    let far = back.length();
    if far > 26.0 {
        back = back * (26.0 / far);
    }
    back.z = back.z.clamp(-12.0, 20.0);
    // Aside from who comes near any part of it, the harder the nearer they are.
    let mut push = Vec3::ZERO;
    for bulk in around.bulks {
        let nearest = creature.balls(0.0).map(|(at, wide)| (at - bulk.pos, wide)).min_by(|a, b| {
            (a.0.length() - a.1).total_cmp(&(b.0.length() - b.1))
        });
        let Some((to, wide)) = nearest else { continue };
        let room = if bulk.craft { 34.0 } else { 9.0 };
        let off = to.length() - wide - bulk.radius;
        if off < room {
            // Hardly along itself: it neither stops nor is driven on.
            let line = facing(creature.heading, creature.tilt);
            let aside = unit(to - line * (to.dot(line) * 0.8));
            push = push + aside * ((1.0 - off / room).min(1.6) * if bulk.craft { 60.0 } else { 34.0 * yields });
        }
    }
    let hard = push.length();
    if hard > SLIDES {
        push = push * (SLIDES / hard);
    }
    let wanted = way + back + push;
    creature.vel = creature.vel + (wanted - creature.vel) * if push == Vec3::ZERO { 0.025 } else { 0.07 };
    let here = |creature: &Creature| {
        creature.balls(0.0).any(|(at, wide)| solid(at, wide) || (around.walls)(at, wide))
    };
    let (from, was) = (creature.pos, here(creature));
    creature.pos = from + creature.vel * DT;
    if !was && here(creature) {
        // Pushed against rock, or over it: up along it.
        creature.vel = way * 0.6 + vec3(0.0, 0.0, 16.0);
        creature.pos = from + creature.vel * DT;
        if here(creature) {
            creature.pos = from + vec3(0.0, 0.0, 16.0 * DT);
        }
    }
    creature.pos.z = creature.pos.z.min(TOP + 24.0);
    // So long a body comes round slowly, whichever way it slides.
    let slides = creature.vel - way;
    let (heading, tilt) = heading_tilt(way + slides * 0.35);
    let turned = (wrapped(heading - creature.heading) * 0.03).clamp(-0.004, 0.004);
    creature.heading = wrapped(creature.heading + turned);
    creature.tilt += ((tilt.clamp(-0.4, 0.4) - creature.tilt) * 0.03).clamp(-0.003, 0.003);
    sways(creature, turned * 420.0, 0.015);
}

/// The shortest way out of the giant for a ball that is in it.
fn way_out(giant: &Creature, at: Vec3, radius: f32) -> Option<Vec3> {
    (giant.balls(0.0))
        .map(|(ball, wide)| (at - ball, wide + radius - (at - ball).length()))
        .filter(|(_, deep)| *deep > 0.0)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(to, deep)| if to == Vec3::ZERO { vec3(0.0, 0.0, deep) } else { unit(to) * deep })
}

/// One step of what is pushed out: where it goes, and its speed with none left
/// that is into the giant faster than that goes.
fn put_out(out: Vec3, pos: Vec3, vel: Vec3, giant: Vec3, stops: impl Fn(Vec3) -> bool) -> (Vec3, Vec3) {
    let way = unit(out);
    let deep = out.length().min(OUT);
    // Where the short way is shut, under it or to its side.
    let ways = [way, unit(way.ground().at_height(0.0)), unit(way.ground().at_height(-0.6)), unit(way.ground().at_height(0.6))];
    let pos = ways.into_iter().map(|way| pos + way * deep).find(|at| !stops(*at)).unwrap_or(pos);
    (pos, vel - way * (vel - giant).dot(way).min(0.0))
}

impl World {
    fn giants(&self) -> impl Iterator<Item = &Creature> {
        self.life.creatures.iter().filter(|creature| creature.kind == Kind::WhaleShark)
    }

    /// Nobody swims into the giant, and no small sub drives into it: they are put
    /// out of it, each where they can be.
    pub(crate) fn out_of_the_giant(&mut self) {
        let Some(giant) = self.giants().next().cloned() else { return };
        for index in 0..self.crew.divers.len() {
            let diver = &self.crew.divers[index];
            if !(diver.here() && diver.at == At::Water) {
                continue;
            }
            if let Some(out) = way_out(&giant, diver.pos, DIVER) {
                let (pos, vel) = put_out(out, diver.pos, diver.vel, giant.vel, |at| stops(&self.crafts, at, self.tick));
                let diver = &mut self.crew.divers[index];
                (diver.pos, diver.vel) = (pos, vel);
            }
        }
        let radius = self.tuning.sub.radius;
        for index in 0..self.crafts.list.len() {
            let craft = &self.crafts.list[index];
            if craft.kind != CraftKind::Pike || craft.docked.is_some() || craft.sinking > 0 {
                continue;
            }
            if let Some(out) = way_out(&giant, craft.pos, radius) {
                let shut = |at: Vec3| sub::stopped(at, radius) || self.crafts.walls(at, radius, self.tick);
                let (pos, vel) = put_out(out, craft.pos, craft.vel, giant.vel, shut);
                let craft = &mut self.crafts.list[index];
                (craft.pos, craft.vel) = (pos, vel);
            }
        }
    }

    /// How far back from `from` to `to` an eye may be for the giant, as a share of
    /// the way.
    pub(crate) fn clear_of_the_giant(&self, from: Vec3, to: Vec3) -> f32 {
        let line = to - from;
        let long = line.length();
        if long == 0.0 {
            return 1.0;
        }
        let way = line * (1.0 / long);
        let balls = self.giants().flat_map(|giant| giant.balls(0.0));
        balls.fold(1.0, |clear: f32, (ball, wide)| {
            let (to, wide) = (ball - from, wide + 1.5);
            let along = to.dot(way);
            let within = wide * wide - (to.length() * to.length() - along * along);
            // It looks away from the ball, or goes by it.
            if along <= 0.0 || within <= 0.0 {
                return clear;
            }
            clear.min(((along - within.sqrt()) / long).max(0.0))
        })
    }
}

/// The small fish that go with the giant, by its head and under it: each its place
/// from its neck.
pub(crate) const PILOTS: [(f32, f32, f32); 6] = [(74.0, 5.0, -3.0), (69.0, -8.0, 3.0), (60.0, 9.0, -13.0), (38.0, -10.0, -18.0), (30.0, 7.0, -19.0), (-26.0, 12.0, 17.0)];
