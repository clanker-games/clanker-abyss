//! The small life that harms nobody and is in no state: shoals of fish, each
//! kind in its zones, and the smoke of the vents. Nothing reads any of it.
//!
//! A shoal is strung out along a lane, a closed line through open water that is worked
//! once from the shape of the sea and keeps clear of the floor, the rocks and the roofs:
//! `src/lanes.txt` has them all, and `cargo run -q --release --example seabed` writes it.
//! Where each fish is on it comes from the count of steps alone. What swims among them
//! then pushes them aside ([`parted`]): a fish near a shark, a diver or a hull is moved
//! out of its way, more the nearer it is, so the shoal opens before it and closes behind.
//! What frightens them leaves the place it was empty for a while, and that needs to be
//! remembered: [`Alarms`], a `Decor` of the `World`, in no save and no hash.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use engine::prelude::*;

use crate::craft::{Craft, CraftKind};
use crate::crew::At;
use crate::life::{Kind, Way};
use crate::pieces;
use crate::puffs::{self, Stuff};
use crate::seabed::{EAST, MARGIN, SOUTH, Spot, Stands, Zone, floor_height, mixed, rocks_near, roof, solid_among, spots_near};
use crate::water::{self, Hides};
use crate::ways::{facing, heading_tilt, pointing, smooth, unit};
use crate::World;

/// The squares shoals live in, one or none to each.
const SQUARE: f32 = 300.0;
/// How many of them from west to east, and from north to south.
const SQUARES: (i32, i32) = ((EAST / SQUARE) as i32, (SOUTH / SQUARE) as i32);

/// How a kind of fish keeps together.
struct Habit {
    /// The gap from one to the next along the lane, and how wide and high the shoal is
    /// for each fish of it, by the square root of how many they are.
    gap: f32,
    wide: f32,
    high: f32,
    /// How fast it goes, in units a second.
    speed: f32,
}

const fn habit(fish: &str) -> Habit {
    match fish.as_bytes() {
        b"minnow" => Habit { gap: 2.1, wide: 2.3, high: 1.5, speed: 21.0 },
        b"fish_dart" => Habit { gap: 4.4, wide: 1.9, high: 1.0, speed: 30.0 },
        b"fish_disc" => Habit { gap: 3.4, wide: 3.0, high: 2.3, speed: 13.0 },
        b"fish_puff" => Habit { gap: 20.0, wide: 6.0, high: 3.0, speed: 7.0 },
        b"fish_lamp" => Habit { gap: 7.0, wide: 5.0, high: 3.0, speed: 9.0 },
        _ => Habit { gap: 3.2, wide: 2.8, high: 1.9, speed: 16.0 },
    }
}

/// A shoal: its lane and the rest of it, by its square.
struct Shoal {
    lane: Lane,
    fish: &'static str,
    count: u32,
    size: f32,
    salt: u32,
}

/// The kinds of a zone, how many to a shoal, and the share of the squares
/// that have one, of 100.
const fn kinds(zone: Zone) -> (&'static [&'static str], u32, u32) {
    match zone {
        Zone::Reef => (&["fish_disc", "fish_dart", "fish_blush", "minnow", "fish_puff"], 20, 100),
        Zone::Lantern => (&["fish_blush", "minnow", "fish_blush", "fish_disc", "fish_dart"], 22, 100),
        Zone::Flats => (&["minnow", "fish_dart", "minnow"], 20, 62),
        Zone::Kelp => (&["fish_disc", "minnow", "fish_blush"], 18, 80),
        Zone::Graveyard => (&["minnow", "fish_puff"], 15, 55),
        Zone::BlueHole => (&["fish_dart"], 22, 100),
        Zone::Wall => (&["fish_dart", "minnow"], 20, 50),
        Zone::Hollows | Zone::Trench => (&["fish_lamp"], 7, 60),
        Zone::Vents => (&["fish_lamp"], 6, 34),
    }
}

/// How many places a lane is worked from, and how many pieces it is measured in.
const STOPS: usize = 20;
const PIECES: usize = STOPS * 4;

/// How near the rocks a lane comes, and the floor, with what grows on it, and the highest
/// it goes.
const CLEAR: f32 = 9.0;
const OVER: f32 = 14.0;
const HIGHEST: f32 = -13.0;
/// How far over a lane the floor beside it may stand, as far off as a shoal is wide.
const CLIFF: f32 = 8.0;

/// A closed line through open water.
#[derive(Clone, Debug)]
pub struct Lane {
    stops: [Vec3; STOPS],
    /// How far along it each piece begins, and at last how long it is.
    far: [f32; PIECES + 1],
}

impl Lane {
    /// The line that goes round `middle`, `wide` units from it, drawn in until none of
    /// it is in anything; or none, where there is no room for one.
    fn round(middle: Vec3, wide: f32, salt: u32) -> Option<Lane> {
        let rocks = rocks_near(middle.ground(), wide * 1.3);
        (0..8).find_map(|less| Lane::tried(&rocks, middle, wide * (1.0 - 0.14 * (less / 2) as f32), salt.wrapping_add(less)))
    }

    fn tried(rocks: &[&Spot], middle: Vec3, wide: f32, salt: u32) -> Option<Lane> {
        let own = |bits: u32| (mixed(salt as i32, bits as i32, 660) % 1000) as f32 / 1000.0;
        let (sin, cos) = trig::sin_cos(own(0) * TAU);
        let (flat, bulge, turn) = (0.62 + own(1) * 0.3, 0.06 + own(2) * 0.1, own(3) * TAU);
        let back = if own(4) < 0.5 { 1.0 } else { -1.0 };
        let mut stops = [middle; STOPS];
        for (n, stop) in stops.iter_mut().enumerate() {
            let angle = n as f32 / STOPS as f32 * TAU * back;
            let (up, along) = trig::sin_cos(angle);
            // Not a plain oval: it swings out and in, and rises and sinks.
            let (wave, _) = trig::sin_cos(crate::ways::wrapped(angle * 3.0 + turn));
            let (rise, _) = trig::sin_cos(crate::ways::wrapped(angle * 2.0 + turn));
            let (x, y) = (along * wide * (1.0 + wave * bulge), up * wide * flat * (1.0 + wave * bulge));
            let at = vec2(middle.x + x * cos - y * sin, middle.y + x * sin + y * cos);
            *stop = at.at_height(open_at(rocks, at, middle.z + rise * 7.0)?);
        }
        // Over what stands between two stops it is lifted at both.
        for _ in 0..8 {
            let lane = Lane { stops, far: [0.0; PIECES + 1] };
            let mut struck = [false; STOPS];
            for n in 0..STOPS * 9 {
                let (at, next) = (lane.by_stop(n as f32 / 9.0), lane.by_stop((n + 1) as f32 / 9.0));
                let way = unit((next - at).ground().at_height(0.0));
                let aside = vec3(-way.y, way.x, 0.0) * 6.0;
                // Nor a cliff beside it: the fish at the shoal's side would be thrown up it.
                let cliff = |side: Vec3| floor_height(at.x + side.x, at.y + side.y) > at.z + CLIFF;
                if [at, at + aside, at - aside].iter().any(|at| shut(rocks, *at, CLEAR * 0.7)) || cliff(aside * 2.5) || cliff(aside * -2.5) {
                    struck[n / 9] = true;
                    struck[(n / 9 + 1) % STOPS] = true;
                }
            }
            if !struck.contains(&true) {
                return Some(lane.measured());
            }
            for (stop, _) in stops.iter_mut().zip(struck).filter(|(_, struck)| *struck) {
                stop.z = open_at(rocks, stop.ground(), stop.z + 5.0)?;
            }
        }
        None
    }

    /// The place `at` stops along it, a smooth line through them all.
    fn by_stop(&self, at: f32) -> Vec3 {
        let whole = at.floor();
        let (n, t) = (whole as usize, at - whole);
        let [a, b, c, d] = [STOPS - 1, 0, 1, 2].map(|off| self.stops[(n + off) % STOPS]);
        (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5
    }

    fn measured(mut self) -> Lane {
        let (mut from, mut far) = (self.by_stop(0.0), 0.0);
        for n in 1..=PIECES {
            let to = self.by_stop(n as f32 * STOPS as f32 / PIECES as f32);
            far += (to - from).length();
            self.far[n] = far;
            from = to;
        }
        self
    }

    pub fn long(&self) -> f32 {
        self.far[PIECES]
    }

    /// The place so many units along it, round and round.
    pub fn at(&self, along: f32) -> Vec3 {
        let along = along.rem_euclid(self.long());
        let n = self.far.partition_point(|far| *far <= along).clamp(1, PIECES) - 1;
        let share = (along - self.far[n]) / (self.far[n + 1] - self.far[n]).max(1e-3);
        let at = self.by_stop((n as f32 + share.min(1.0)) * STOPS as f32 / PIECES as f32);
        vec3(at.x, at.y, at.z.min(HIGHEST + 3.0))
    }
}

/// Whether a ball is in something, of these rocks or the rest, or past the sea's margin.
fn shut(rocks: &[&Spot], at: Vec3, radius: f32) -> bool {
    let out = at.x < MARGIN || at.y < MARGIN || at.x > EAST - MARGIN || at.y > SOUTH - MARGIN;
    out || solid_among(rocks, at, radius)
}

/// The height nearest to `z` at which there is open water over a place, if any.
fn open_at(rocks: &[&Spot], at: Vec2, z: f32) -> Option<f32> {
    let top = roof(at.x, at.y).map_or(HIGHEST, |(under, _)| (under - CLEAR).min(HIGHEST));
    let low = floor_height(at.x, at.y) + OVER;
    let mut z = z.max(low);
    while z <= top {
        if !shut(rocks, at.at_height(z), CLEAR) {
            return Some(z);
        }
        z += 5.0;
    }
    None
}

/// What the squares have: how many shoals at most, and what each draws for itself.
fn parts(square: usize) -> impl Iterator<Item = (u32, Draw)> {
    let (i, j) = (square as i32 % SQUARES.0, square as i32 / SQUARES.0);
    let on_reef = Zone::at(vec2(i as f32 + 0.5, j as f32 + 0.5) * SQUARE).is_reef();
    // The reef is thick with fish: three shoals where others have one.
    (0..if on_reef { 3 } else { 1 }).map(move |part| (part, Draw { i, j, part }))
}

struct Draw {
    i: i32,
    j: i32,
    part: u32,
}

impl Draw {
    fn of(&self, salt: u32) -> u32 {
        mixed(self.i, self.j, 600 + salt + self.part * 20)
    }

    fn share(&self, salt: u32) -> f32 {
        (self.of(salt) % 1000) as f32 / 1000.0
    }

    /// Where in its square its lane is to go round: the first choice, and others.
    fn middle(&self, choice: u32) -> Vec2 {
        let share = |salt: u32| if choice == 0 { self.share(salt) } else { (mixed(self.i * 8 + self.part as i32, self.j, 700 + salt + choice * 2) % 1000) as f32 / 1000.0 };
        vec2(self.i as f32 + share(1), self.j as f32 + share(2)) * SQUARE
    }

    /// Its zone, and its fish.
    fn kind(&self) -> (Zone, &'static str) {
        let zone = Zone::at(self.middle(0));
        let (names, ..) = kinds(zone);
        (zone, names[self.of(5) as usize % names.len()])
    }

    /// The lane of its shoal, if it has one: round its first choice as wide as it may be,
    /// or round another, or a small one.
    fn lane(&self) -> Option<Lane> {
        let (zone, fish) = self.kind();
        if self.of(3) % 100 >= kinds(zone).2 {
            return None;
        }
        let room = |at: Vec2| {
            let floor = floor_height(at.x, at.y);
            let top = roof(at.x, at.y).map_or(-9.0, |(under, _)| under - 8.0);
            (top - floor >= 22.0).then(|| at.at_height(floor + (18.0 + self.share(4) * 44.0).min((top - floor) * 0.6)))
        };
        // Where there is no water for it there is none.
        room(self.middle(0))?;
        let widths = if fish == "fish_puff" { [50.0, 36.0] } else { [80.0 + self.share(7) * 50.0, 56.0] };
        (widths.into_iter().flat_map(|wide| (0..CHOICES).map(move |choice| (wide, choice))))
            .filter(|(_, choice)| *choice == 0 || Zone::at(self.middle(*choice)) == zone)
            .find_map(|(wide, choice)| Lane::round(room(self.middle(choice))?, wide, self.of(10)))
    }
}

/// How many places of its square a shoal is tried at.
const CHOICES: u32 = 14;

/// What is in `src/lanes.txt`: a line for each shoal of the sea, its square, which it is of
/// those there, and the stops of its lane in quarters of a unit.
pub fn lanes_file() -> String {
    let mut text = String::new();
    for (square, (part, draw)) in (0..(SQUARES.0 * SQUARES.1) as usize).flat_map(|square| parts(square).map(move |part| (square, part))) {
        let Some(lane) = draw.lane() else { continue };
        text += &format!("{square} {part}");
        for stop in lane.stops {
            text += &format!(" {},{},{}", (stop.x * 4.0).round(), (stop.y * 4.0).round(), (stop.z * 4.0).round());
        }
        text.push('\n');
    }
    text
}

/// A line of it: the square, the part and the lane.
fn read(line: &str) -> Option<(usize, u32, Lane)> {
    let mut words = line.split(' ');
    let (square, part) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
    let mut stops = [Vec3::ZERO; STOPS];
    for stop in &mut stops {
        let mut parts = words.next()?.split(',').map(|part| part.parse::<f32>().map(|quarters| quarters * 0.25));
        *stop = vec3(parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    }
    Some((square, part, Lane { stops, far: [0.0; PIECES + 1] }.measured()))
}

/// The shoals of a square.
fn shoals_of(square: usize) -> &'static [Shoal] {
    static SHOALS: OnceLock<Vec<Vec<Shoal>>> = OnceLock::new();
    let all = SHOALS.get_or_init(|| {
        let mut all: Vec<Vec<Shoal>> = (0..SQUARES.0 * SQUARES.1).map(|_| Vec::new()).collect();
        for (square, part, lane) in include_str!("lanes.txt").lines().filter_map(read) {
            let draw = Draw { i: square as i32 % SQUARES.0, j: square as i32 / SQUARES.0, part };
            let (zone, fish) = draw.kind();
            let most = kinds(zone).1;
            // A puffer goes about nearly alone, and the smallest are the most.
            let most = if fish == "minnow" { most * 2 } else { most };
            let count = if fish == "fish_puff" { 2 } else { most * 3 / 4 + draw.of(6) % most };
            all[square].push(Shoal { lane, fish, count, size: 0.75 + draw.share(9) * 0.4, salt: draw.of(10) });
        }
        all
    });
    &all[square]
}

impl Shoal {
    /// How long it is from its first fish to its last.
    fn long(&self) -> f32 {
        habit(self.fish).gap * self.count as f32
    }

    /// The steps it takes to go round its lane once.
    fn round(&self) -> u32 {
        ((self.lane.long() / habit(self.fish).speed * 60.0) as u32).max(1)
    }

    /// How far along its lane its first fish is at a step.
    fn head(&self, tick: u32) -> f32 {
        // Whole rounds of it, so that a game left on for days keeps its fish.
        let round = self.round();
        ((tick % round + self.salt % round) % round) as f32 / round as f32 * self.lane.long()
    }
}

/// Where the middle of each shoal of a part of the sea is at a step, with its fish.
pub fn middles(near: Vec2, reach: f32, tick: u32) -> Vec<(Vec3, &'static str)> {
    squares_near(near, reach).flat_map(shoals_of).map(|shoal| (shoal.lane.at(shoal.head(tick) - shoal.long() * 0.5), shoal.fish)).collect()
}

/// The lanes of the shoals of a part of the sea, each with its fish and how many they are.
pub fn lanes(near: Vec2, reach: f32) -> Vec<(&'static Lane, &'static str, u32)> {
    squares_near(near, reach).flat_map(shoals_of).map(|shoal| (&shoal.lane, shoal.fish, shoal.count)).collect()
}

fn squares_near(near: Vec2, reach: f32) -> impl Iterator<Item = usize> {
    let square = |v: f32, most: i32| ((v / SQUARE).floor() as i32).clamp(0, most - 1);
    let (west, east) = (square(near.x - reach, SQUARES.0), square(near.x + reach, SQUARES.0));
    (square(near.y - reach, SQUARES.1)..=square(near.y + reach, SQUARES.1))
        .flat_map(move |j| (west..=east).map(move |i| (j * SQUARES.0 + i) as usize))
}

/// Something fish give way to: where it is, how it moves in a step, how far off they
/// begin to, and how much it is so, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scare {
    pub at: Vec3,
    pub vel: Vec3,
    /// The way it goes, or went when it was there, of length 1, or none.
    pub on: Vec3,
    pub reach: f32,
    pub much: f32,
    /// Whether it is one they flee, and so turn from in haste.
    pub dread: bool,
    /// Of a long hull, half of it from its middle to its bow, and how far round that line
    /// it is: they go over and under it. None for what is only gone round.
    pub long: Vec3,
    pub round: f32,
}

/// A scare at a place, that goes at a speed in units a second.
pub fn scare(at: Vec3, vel: Vec3, reach: f32, dread: bool) -> Scare {
    // One that hardly moves goes no way, and there is no sudden turn from the one to the other.
    let on = unit(vel) * smooth(vel.length() / 12.0);
    Scare { at, vel: vel * DT, on, reach, much: 1.0, dread, long: Vec3::ZERO, round: 0.0 }
}

/// Where a fish that would be at `at` is for what it gives way to. What is on the rim of
/// a scare stays, and the farther in it is the more it is pushed, but less again right at
/// its middle: there the way out changes from one side to the other, and a fish would be
/// over there in a step. What several of them push is put together from where it would be,
/// and has an end. `own` is the fish's own, so no two go the same way.
pub fn parted(at: Vec3, scares: &[Scare], ahead: f32, own: Vec3) -> Vec3 {
    let push = scares.iter().filter(|scare| scare.round == 0.0).fold(Vec3::ZERO, |push, scare| {
        let off = at - scare.at - scare.vel * ahead;
        let far = off.length();
        if far >= scare.reach {
            return push;
        }
        let much = scare.much * (1.0 - far / scare.reach) * (1.0 - far / scare.reach) * 0.62 * scare.reach;
        // Nearly all of it is aside: what comes straight at them would push them along, and
        // they would be thrown from before it to behind it as it came by.
        let off = off - scare.on * off.dot(scare.on) * 0.85 + own * (0.1 * scare.reach);
        push + off * (much / (off.dot(off) + (SOFT * scare.reach) * (SOFT * scare.reach)).sqrt())
    });
    let past = scares.iter().filter(|scare| scare.round > 0.0).fold(0.0, |past, hull| past + over_or_under(at, hull, ahead, own));
    at + push * (1.0 / (1.0 + push.length() / MOST_PUSHED)) + vec3(0.0, 0.0, past)
}

/// How far up or down a fish goes to pass a long hull. Each has a side of its own, so none
/// changes from one to the other as it goes over her middle line.
fn over_or_under(at: Vec3, hull: &Scare, ahead: f32, own: Vec3) -> f32 {
    let off = at - hull.at - hull.vel * ahead;
    let along = (off.dot(hull.long) / hull.long.dot(hull.long)).clamp(-1.0, 1.0);
    let off = off - hull.long * along;
    let most = hull.round * hull.much * smooth((ROUND - off.ground().length() / hull.round) / (ROUND - 1.0));
    let z = off.z + own.z.signum() * 0.9 * most;
    z * (1.0 + most * most / (z * z + 256.0)).sqrt() - off.z
}

/// How many times as far from her line as her side they begin to rise or sink, and the
/// most they do.
const ROUND: f32 = 2.2;
const MOST_LIFTED: f32 = 70.0;

/// How much of a scare's reach is its middle, and what no push comes up to.
const SOFT: f32 = 0.22;
const MOST_PUSHED: f32 = 70.0;

/// The steps the place of something they dread stays empty for, and those between two
/// places of it that are remembered.
const SHUNNED: u32 = 110;
const BETWEEN: u32 = 9;

/// The steps till what has come is given way to in full, and till one that is gone is not.
const COMES: f32 = 24.0;
const GOES: f32 = 50.0;

/// How much of the turn to where a thing goes now the fish take in a step. All of it at once
/// would throw them aside and back as one swims against a rock, or as a hunter charges.
const TURNS: f32 = 0.06;

/// How near one of the crew something is for it to matter to any fish they see.
const MATTERS: f32 = 900.0;

/// What scares the fish, as it was over the last steps.
#[derive(Clone, Debug, Default)]
pub(crate) struct Alarms {
    list: Vec<Alarm>,
    tick: u32,
}

/// What an alarm is of: its kind, its id and the part of it.
type Of = (u8, u32, u8);

#[derive(Clone, Debug)]
struct Alarm {
    of: Of,
    now: Scare,
    /// Where it was, which way it went, and when.
    was: Vec<(Vec3, Vec3, u32)>,
}

impl Alarms {
    /// One step: what there is now, and what there was fades.
    pub fn follow(&mut self, world: &World) {
        let tick = world.tick;
        // A world that was just loaded shows its fish out of the way of all there is.
        let begins = if self.tick == 0 { 1.0 } else { 1.0 / COMES };
        self.tick = tick;
        let there = present(world);
        for alarm in &mut self.list {
            alarm.was.retain(|(_, _, when)| tick.saturating_sub(*when) < SHUNNED);
            // One that is put elsewhere is another.
            let same = |(of, scare): &&(Of, Scare)| *of == alarm.of && (scare.at - alarm.now.at).length() < 10.0 + 3.0 * scare.vel.length();
            match there.iter().find(same) {
                Some((_, scare)) => {
                    let much = (alarm.now.much + 1.0 / COMES).min(scare.much);
                    let on = alarm.now.on + (scare.on - alarm.now.on) * TURNS;
                    alarm.now = Scare { much, on, ..*scare };
                    if scare.dread && tick.is_multiple_of(BETWEEN) {
                        alarm.was.push((scare.at, on, tick));
                    }
                }
                None => {
                    alarm.now.much -= 1.0 / GOES;
                    alarm.now.vel = Vec3::ZERO;
                    alarm.of.0 = GONE;
                }
            }
        }
        self.list.retain(|alarm| alarm.now.much > 0.0 || !alarm.was.is_empty());
        for (of, scare) in there {
            if !self.list.iter().any(|alarm| alarm.of == of) {
                self.list.push(Alarm { of, now: Scare { much: scare.much * begins, ..scare }, was: Vec::new() });
            }
        }
    }

    /// All the fish give way to, the places it was in first.
    fn scares(&self) -> Vec<Scare> {
        let was = self.list.iter().flat_map(|alarm| {
            alarm.was.iter().map(|&(at, on, when)| {
                let age = self.tick.saturating_sub(when) as f32;
                // A place counts only as what was there leaves it, and then less and less.
                let much = smooth(age / 20.0) * smooth((SHUNNED as f32 - age) / 80.0);
                Scare { at, vel: Vec3::ZERO, on, much, ..alarm.now }
            })
        });
        let now = self.list.iter().filter(|alarm| alarm.now.much > 0.0).map(|alarm| alarm.now);
        was.chain(now).collect()
    }
}

/// What is gone fades under this kind, and what comes in its place is not taken for it.
const GONE: u8 = 255;

/// What scares fish in a world as it is.
fn present(world: &World) -> Vec<(Of, Scare)> {
    let who: Vec<Vec3> = world.crew.here().iter().map(|&member| world.body(member)).collect();
    let near = |at: Vec3| who.iter().any(|one| (*one - at).length() < MATTERS);
    let mut list = Vec::new();
    for one in world.life.creatures.iter().filter(|one| near(one.pos)) {
        let radius = world.tuning.life.breed(one.kind).radius;
        // What drifts or lies on the floor is only gone round, and so are the gentle.
        let dread = one.kind.hunts() && one.kind != Kind::Clamper;
        let reach = match one.kind.way() {
            Way::Drift | Way::Spring => radius + 10.0,
            _ if !dread => radius * 1.5 + 16.0,
            _ => 44.0 + radius * 2.4,
        };
        for (part, (at, _)) in one.balls(radius).enumerate() {
            let scare = scare(at, one.vel, reach, dread);
            list.push(((0, one.id, part as u8), scare));
        }
    }
    for diver in world.crew.divers.iter().filter(|diver| diver.at == At::Water) {
        let scare = scare(diver.pos, diver.vel, 46.0, false);
        list.push(((1, u32::from(diver.member), 0), scare));
    }
    for craft in world.crafts.list.iter().filter(|craft| craft.kind != CraftKind::Rig && near(craft.pos)) {
        for (part, scare) in hull(craft).enumerate() {
            list.push(((2, craft.id, part as u8), scare));
        }
    }
    for shot in world.arms.torpedoes.iter().filter(|shot| shot.shot.tracks() && near(shot.pos)) {
        let scare = scare(shot.pos, shot.way * world.tuning.torpedo.speed, 40.0, true);
        list.push(((3, shot.id, 0), scare));
    }
    for blast in world.arms.blasts.iter().filter(|blast| near(blast.pos)) {
        let scare = scare(blast.pos, Vec3::ZERO, 60.0 + blast.reach * 1.3, true);
        let whole = (blast.pos.x * 7.0 + blast.pos.y) as i32;
        list.push(((4, blast.born, (whole & 0xff) as u8), scare));
    }
    list
}

const DT: f32 = 1.0 / 60.0;

/// What of a hull the fish go round: balls, and of the large sub one line, or they would
/// go between two balls and through her plates.
fn hull(craft: &Craft) -> impl Iterator<Item = Scare> + '_ {
    let bound = craft.kind.bound();
    let (balls, reach) = match craft.kind {
        CraftKind::Grampus => (1, 145.0 + 46.0 * ROUND),
        CraftKind::Tender | CraftKind::Marlin => (3, 62.0),
        _ => (1, bound + 34.0),
    };
    let way = facing(craft.heading, 0.0);
    (0..balls).map(move |n| {
        let along = if balls == 1 { 0.0 } else { (n as f32 / (balls - 1) as f32 - 0.5) * 1.5 * bound };
        let ball = scare(craft.pos + way * along, craft.vel, reach, false);
        if craft.kind == CraftKind::Grampus { Scare { long: way * 145.0, round: 46.0, ..ball } } else { ball }
    })
}

impl World {
    /// What the fish give way to now, for a picture.
    pub fn scares(&self) -> Vec<Scare> {
        let mut list = None;
        self.alarms.show(&mut list, |alarms, list| *list = Some(alarms.scares()));
        // A world that was only just loaded has no steps behind it.
        list.unwrap_or_else(|| present(self).into_iter().map(|(_, scare)| scare).collect())
    }
}

/// How near the eye itself fish come: a picture is never full of one.
const BY_EYE: f32 = 26.0;

/// How many steps on a fish looks for the way it faces.
const AHEAD: f32 = 4.0;

/// The shoals within sight, each fish in its place along the lane of its shoal and out of
/// the way of `scares`. `unseen` says what is out of the picture, by which a whole shoal is
/// left out, and `stands` what is in something too, which is asked of each fish alone.
pub fn draw(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, scares: &[Scare], (unseen, stands): (Hides, Hides)) {
    for shoal in squares_near(eye.ground(), reach + SQUARE).flat_map(shoals_of) {
        let (lane, habit) = (&shoal.lane, habit(shoal.fish));
        let (long, head) = (shoal.long(), shoal.head(tick));
        let (middle, thick) = (lane.at(head - long * 0.5), (shoal.count as f32).sqrt());
        let about = long * 0.5 + habit.wide * thick + 8.0;
        if (middle - eye).length() > reach + about || unseen(middle, about + MOST_PUSHED + MOST_LIFTED) {
            continue;
        }
        let near: Vec<Scare> = (scares.iter().copied())
            .chain([scare(eye, Vec3::ZERO, BY_EYE, false)])
            .filter(|scare| (scare.at - middle).length() < scare.reach + about)
            .collect();
        for fish in 0..shoal.count {
            let own = mixed(fish as i32, shoal.salt as i32, 640);
            let part = |by: u32| (own / by % 97) as f32 / 48.0 - 1.0;
            let (side, high) = (part(1), part(97));
            let back = (fish as f32 + 0.45 * part(9409)) / shoal.count as f32;
            // Thick in the middle of it and thin at both ends.
            let (bulge, _) = trig::sin_cos((0.12 + 0.8 * back.clamp(0.0, 1.0)) * TAU * 0.5);
            let place = |ahead: f32| {
                let on = head + ahead * habit.speed * DT - back * long;
                let (at, next) = (lane.at(on), lane.at(on + 3.0));
                let way = unit((next - at).ground().at_height(0.0));
                let aside = vec3(-way.y, way.x, 0.0);
                // Each drifts a little in its place.
                let wanders = |slow: u32, by: u32| {
                    trig::sin_cos((((tick + own % (slow * 7)) % slow) as f32 + ahead) / slow as f32 * TAU + by as f32).0
                };
                let out = (side + 0.3 * wanders(260 + own % 90, 0)) * bulge * thick * habit.wide * shoal.size;
                let up = (high + 0.3 * wanders(310 + own % 70, 2)) * bulge * thick * habit.high * shoal.size;
                at + aside * out + vec3(0.0, 0.0, up)
            };
            let (now, then) = (place(0.0), place(AHEAD));
            let bias = vec3(part(31), part(53), part(71) * 0.6);
            let (pushed, to) = (parted(now, &near, 0.0, bias), parted(then, &near, AHEAD, bias));
            let mut at = pushed;
            // Down only as far as there is water under its own place: one pushed deep into the
            // ground would be set on each step of it as it goes by.
            let room = (now.z - floor_height(now.x, now.y) - 4.0).max(0.0);
            at.z = at.z.max(now.z - room).max(floor_height(at.x, at.y) + 4.0).min(-6.0);
            let off = (at - eye).length();
            if off > reach || stands(at, 12.0) {
                continue;
            }
            // It faces along with the rest, and the way it is pushed.
            let along = lane.at(head - back * long + 3.0) - lane.at(head - back * long - 1.0);
            let (heading, tilt) = heading_tilt(along + ((to - then) - (pushed - now)) * 1.5);
            let hurry = ((at - now).length() / 20.0).min(1.0);
            let (wag, _) = trig::sin_cos(((tick + own % 64) % 20) as f32 / 20.0 * TAU);
            let solid = pieces::solid(d, shoal.fish, at, water::shine(at, eye, reach))
                .scale(shoal.size * (0.88 + 0.24 * (own % 11) as f32 / 10.0))
                .orient(pointing(heading + wag * (0.13 + 0.14 * hurry), tilt.clamp(-0.6, 0.6)));
            // One far off is a speck, and so is its shadow.
            let solid = if off > CASTS { solid.no_shadow() } else { solid };
            solid.tag("fish", shoal.salt);
        }
    }
}

/// How far off a fish still casts its shadow.
const CASTS: f32 = 160.0;

const SPARK: Color = Color::hex(0xff_9a_3c);

/// The smoke over each vent within sight, rising and spreading, and sparks in
/// it by the mouth.
pub fn draw_smoke(d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides) {
    for (id, spot) in spots_near(eye.ground(), reach) {
        let (high, puffs) = match spot.stands {
            Stands::Vent => (45.0, 18),
            Stands::SmallVent => (19.0, 10),
            _ => continue,
        };
        if hides(spot.pos() + vec3(0.0, 0.0, high * 1.7), high * 2.6) {
            continue;
        }
        let mouth = spot.pos() + vec3(1.0, 1.0, high) * spot.scale();
        for puff in 0..puffs {
            let life = 36 * puffs;
            let age = (tick + puff * 36 + id * 13) % life;
            let t = age as f32 / life as f32;
            let own = mixed(id as i32, puff as i32, 650);
            let (sin, cos) = trig::sin_cos((own % 628) as f32 / 100.0);
            // The whole plume sways as one, more the higher it is, and each
            // lump lies half in the next, so it is a column and not a stack.
            let (wave, _) = trig::sin_cos(t * 5.0 - (tick % 754) as f32 / 120.0 + id as f32);
            let lean = t * t * high * 0.9;
            let side = wave * t * high * 0.22;
            let at = mouth + vec3(cos * (0.6 + t * 4.0) + lean - side * 0.4, sin * (0.6 + t * 4.0) + lean * 0.4 + side, t * high * 2.5);
            let wide = high / 45.0;
            let size = (4.0 + t * 22.0) * wide.max(0.6) * (1.0 - (t - 0.72).max(0.0) * 3.4);
            if size < 0.6 || at.z > -6.0 {
                continue;
            }
            // Thick at the mouth, and thinner the more it has spread.
            let cover = 0.95 - 0.45 * t;
            puffs::cloud(d, Stuff::Smoke, at, eye, (size * 1.7, cover), own, tick, ("smoke", id));
            if t < 0.35 {
                let at = mouth + vec3(sin * t * 26.0, cos * t * 26.0, t * high * 3.4);
                let size = 1.6 * (1.0 - t * 2.6);
                d.block(at, vec3(size, size, size), SPARK).shine(water::shine(at, eye, reach)).no_shadow().tag("smoke", id);
            }
        }
    }
}
