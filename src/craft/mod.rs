//! Craft: whatever a diver boards, walks in or drives.
//!
//! Every craft is a [`Craft`] of a [`CraftKind`]. A kind gives its [`Block`]s,
//! the boxes a diver walks on and is stopped by, and its [`Station`]s, the
//! places where `use` does something, both in the craft's own frame: +x is
//! ahead, +y to its right, z up. A diver aboard is kept by a place in that
//! frame, so a craft that turns or moves carries everyone with it.
//!
//! To add a kind: a variant of [`CraftKind`], its blocks, stations and size in
//! the `match`es below, how it moves in [`Crafts::step`], and how it is drawn
//! in [`Craft::draw`].
//!
//! The large sub has rooms in place of boxes, a [`deck::Deck`], and so has a
//! base, which is no craft but a [`Base`] of [`Crafts::bases`]. What a diver
//! is aboard is either, an [`Aboard`]. What the two do in a step, and what a
//! diver does in them, is `src/vessels.rs`.

pub mod deck;
pub mod dock;
pub mod dress;
pub mod drive;
pub mod fit;
pub mod gear;
pub mod grampus;
pub mod hull;
pub mod interior;
pub mod look;
pub mod mender;
pub mod outside;
pub mod panel;
pub mod sight;
pub mod station;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::works::Works;
use crate::base::sentry::Bolt;
use crate::supply::stock::Stock;
use crate::base::{Base, plan};
use crate::hulls::Hull as Bottom;
use crate::ways::{pointing, wrapped};
use crate::work::boat_wheel;
use crate::hunt::Rig;
use crate::{Tuning, boat, jetski, marlin, rig, seabed, sub, walker, water};

use deck::{Deck, Frame};
use dock::Host;
use drive::{DriveTuning, STOP};
use fit::{Class, Effects, Fits, Fitting, Stats};
use gear::{Decoy, Gear, GearTuning};
use hull::{Hull, HullTuning};
use look::{Look, Paint};
use mender::MenderTuning;

/// The crafts' numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselTuning {
    pub hull: HullTuning,
    /// From v0.10 on.
    #[serde(default = "mender::since_v0_10")]
    pub mender: MenderTuning,
    pub drive: DriveTuning,
    pub gear: GearTuning,
    /// Each kind's own numbers, before what is fitted.
    pub tender: Stats,
    /// From v0.4 on: a shared world made before has today's.
    #[serde(default = "jetski::since_v0_4")]
    pub jetski: Stats,
    pub pike: Stats,
    pub grampus: Stats,
    /// From v0.9 on.
    #[serde(default = "marlin::stats_since")]
    pub marlin: Stats,
    #[serde(default = "walker::stats_since_v0_9")]
    pub walker: Stats,
    pub fitting: Effects,
}

impl VesselTuning {
    /// A sub's numbers with everything fitted.
    pub fn stats(&self, fits: &Fits) -> Stats {
        let own = match fits.class {
            Class::Tender => &self.tender,
            Class::Jetski => &self.jetski,
            Class::Pike => &self.pike,
            Class::Grampus => &self.grampus,
            Class::Marlin => &self.marlin,
            Class::Walker => &self.walker,
            Class::Rig => &rig::STATS,
        };
        fits.stats(own, &self.fitting)
    }
}

/// A kind of craft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CraftKind {
    /// The boat, the first a crew buys.
    Tender,
    /// The jetski: one rider astride her, on the water and never under it.
    Jetski,
    /// The small sub: one pilot, a laser and torpedoes.
    Pike,
    /// The large sub, with rooms to walk in.
    Grampus,
    /// The fishing boat: a deck of guns, and a winch to call up what they are for.
    Marlin,
    /// The walking suit: one driver, on the sea floor.
    Walker,
    /// The rig, where a crew begins, which never moves: [`crate::rig`].
    Rig,
}

/// A box in a craft's own frame, from its least corner to its greatest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub min: Vec3,
    pub max: Vec3,
}

/// A [`Block`] from its bounds: x from, x to, y from, y to, z from, z to.
pub const fn block(x: (f32, f32), y: (f32, f32), z: (f32, f32)) -> Block {
    Block {
        min: vec3(x.0, y.0, z.0),
        max: vec3(x.1, y.1, z.1),
    }
}

/// What `use` does at a station.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Does {
    /// Take the wheel.
    Helm,
    /// Climb aboard from the water: the diver stands at [`Station::to`].
    Ladder,
    /// Put what is carried in the crew's store.
    Store,
    /// Open the panel that orders from orbit.
    Orders,
    /// Craft at the bench.
    Bench,
    /// Fit out and paint the craft here.
    Refit,
    /// Read the chart of the sea and set pins on it.
    Chart,
    /// Hook a jetski by her to the crane, or ride the one that hangs there.
    Crane,
    /// Lift a PIKE by her out of the water, or board the one that hangs there.
    Davit,
    /// Mend the hull here, while it is held.
    Mend,
    /// Stand to a gun of the deck, or to the winch, by its place in [`marlin::MOUNTS`].
    Mount(u8),
}

/// A place on a craft where `use` does something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub does: Does,
    /// Where it is, in the craft's frame, and how near a diver comes to it.
    pub at: Vec3,
    pub reach: f32,
    /// Where a diver stands who uses it.
    pub to: Vec3,
    /// From where it is used by looking at it, too.
    pub sight: Option<Sight>,
}

/// What of a station one looks at who uses it from farther off than its reach: a
/// thing as wide as a table is used from any side of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// The thing, seen from above, and how near its edge one stands.
    pub x: (f32, f32),
    pub y: (f32, f32),
    pub reach: f32,
    /// How far to a side of it one may look, in radians.
    pub aside: f32,
    /// Where one stands: the room it is in.
    pub from: Block,
}

impl Sight {
    /// Whether one there who looks so has it before them.
    pub fn takes(&self, at: Vec3, heading: f32) -> bool {
        let Block { min, max } = self.from;
        let within = at.x > min.x && at.x < max.x && at.y > min.y && at.y < max.y && at.z > min.z - 1.0 && at.z < max.z;
        let edge = vec2(at.x.clamp(self.x.0, self.x.1), at.y.clamp(self.y.0, self.y.1)) - at.ground();
        if !within || edge.length() > self.reach {
            return false;
        }
        let to = vec2((self.x.0 + self.x.1) / 2.0, (self.y.0 + self.y.1) / 2.0) - at.ground();
        let off = |to: Vec2| wrapped(trig::atan2(to.y, to.x) - heading).abs();
        off(edge).min(off(to)) < self.aside
    }
}

/// Where a craft is and how it is turned, the swell in it: the way between its
/// own frame and the world. ([`deck::Frame`] is the same for a thing that is
/// always level.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub pos: Vec3,
    pub turn: Turn3,
}

impl Pose {
    pub fn to_world(&self, at: Vec3) -> Vec3 {
        self.pos + self.turn.apply(at)
    }

    pub fn to_local(&self, at: Vec3) -> Vec3 {
        self.turn.inverse().apply(at - self.pos)
    }
}

/// How high a foot steps up without a jump.
pub const STEP_UP: f32 = 5.0;

impl CraftKind {
    pub const fn title(self) -> &'static str {
        match self {
            CraftKind::Tender => "TENDER",
            CraftKind::Jetski => "JETSKI",
            CraftKind::Pike => "PIKE",
            CraftKind::Grampus => "GRAMPUS",
            CraftKind::Marlin => "MARLIN",
            CraftKind::Walker => walker::NAME,
            CraftKind::Rig => rig::NAME,
        }
    }

    /// The kind as fittings know it.
    pub const fn class(self) -> Class {
        match self {
            CraftKind::Tender => Class::Tender,
            CraftKind::Jetski => Class::Jetski,
            CraftKind::Pike => Class::Pike,
            CraftKind::Grampus => Class::Grampus,
            CraftKind::Marlin => Class::Marlin,
            CraftKind::Walker => Class::Walker,
            CraftKind::Rig => Class::Rig,
        }
    }

    /// The boxes a diver walks on and is stopped by. The large sub has none:
    /// inside she is a deck, and outside a row of balls.
    pub const fn blocks(self) -> &'static [Block] {
        match self {
            CraftKind::Tender => boat::BLOCKS,
            CraftKind::Jetski => jetski::BLOCKS,
            CraftKind::Pike => sub::BLOCKS,
            CraftKind::Grampus => &[],
            CraftKind::Marlin => marlin::BLOCKS,
            CraftKind::Walker => walker::BLOCKS,
            CraftKind::Rig => rig::BLOCKS,
        }
    }

    pub const fn stations(self) -> &'static [Station] {
        match self {
            CraftKind::Tender => boat::STATIONS,
            CraftKind::Marlin => marlin::STATIONS,
            CraftKind::Rig => rig::STATIONS,
            CraftKind::Jetski | CraftKind::Pike | CraftKind::Grampus | CraftKind::Walker => &[],
        }
    }

    /// The lines along its bottom that growth gives way to, each from and to in
    /// its own frame and how far to a side it reaches there: `src/hulls.rs`.
    pub(crate) const fn bottoms(self) -> &'static [(Vec3, Vec3, f32)] {
        match self {
            CraftKind::Tender => boat::BOTTOMS,
            CraftKind::Jetski => jetski::BOTTOMS,
            CraftKind::Pike => sub::BOTTOMS,
            CraftKind::Grampus => grampus::BOTTOMS,
            CraftKind::Marlin => marlin::BOTTOMS,
            CraftKind::Walker => walker::BOTTOMS,
            // What grows by its legs was there before them.
            CraftKind::Rig => &[],
        }
    }

    /// The reach of the ball that holds all of it, from its middle.
    pub const fn bound(self) -> f32 {
        match self {
            CraftKind::Tender => 112.0,
            CraftKind::Jetski => 18.0,
            CraftKind::Pike => 22.0,
            CraftKind::Grampus => 190.0,
            CraftKind::Marlin => 76.0,
            CraftKind::Walker => 18.0,
            CraftKind::Rig => rig::BOUND,
        }
    }

    /// Whether a diver walks about on it. One that has no deck is boarded
    /// straight to its helm.
    pub const fn walked(self) -> bool {
        !matches!(self, CraftKind::Pike | CraftKind::Jetski | CraftKind::Walker)
    }

    /// Whether its pilot is shut up inside it: they are not seen, they see out
    /// from behind it, and the mouse turns its hull and not their head.
    pub const fn closed(self) -> bool {
        matches!(self, CraftKind::Pike | CraftKind::Walker)
    }

    /// Whether it is one of the two small ones that a bay, a cradle or a pool
    /// carries, which a swimmer boards.
    pub const fn small(self) -> bool {
        self.closed()
    }
}

/// One craft.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Craft {
    pub id: u32,
    pub kind: CraftKind,
    pub pos: Vec3,
    pub vel: Vec3,
    /// The way it faces on the ground, from -pi to pi, and how far its nose is
    /// down from level.
    pub heading: f32,
    pub tilt: f32,
    pub hull: Hull,
    /// What is fitted, and how it looks.
    pub fits: Fits,
    pub look: Look,
    /// Its sonar, its shock and its decoys.
    pub gear: Gear,
    pub lamps: bool,
    /// The large sub's turn, radians a second, and the order that stands at
    /// her helm, by its place in [`drive::ORDERS`].
    pub turn: f32,
    pub order: u8,
    /// What it is docked in.
    pub docked: Option<Host>,
    /// How far what a crane of the boat has just taken still is from its place under
    /// it, in the boat's frame, and how far its nose is from the boat's.
    pub swing: (Vec3, f32),
    /// Whether it lies wrecked, till divers patch it enough to live.
    pub dead: bool,
    pub torpedoes: u32,
    /// Steps until it may fire again.
    pub fire_wait: u32,
    /// The goods in its own hold.
    pub hold: Stock,
    /// Steps until it is gone after its hull was lost; 0 while it is whole.
    pub sinking: u32,
    /// How far its propeller has turned, in 256ths, and how it leans into a
    /// turn. They change nothing but the picture.
    pub prop: u32,
    pub lean: Vec2,
    /// What is worked from the deck of a MARLIN: her guns, and the call on her winch.
    pub rig: Option<Rig>,
    /// The legs, the arms and the jets of one that walks.
    #[serde(default)]
    pub legs: walker::Legs,
}

impl Craft {
    pub fn new(id: u32, kind: CraftKind, pos: Vec3, heading: f32, tuning: &Tuning) -> Craft {
        let fits = Fits::bare(kind.class());
        let stats = tuning.vessels.stats(&fits);
        let rooms = if kind == CraftKind::Grampus { grampus::ROOMS.len() } else { 0 };
        Craft {
            id,
            kind,
            pos,
            vel: Vec3::ZERO,
            heading: wrapped(heading),
            tilt: 0.0,
            hull: Hull::whole(&stats, rooms),
            fits,
            look: Look::fresh(if kind == CraftKind::Jetski { Paint::Coral } else { Paint::Amber }, Paint::Teal, id),
            gear: Gear::default(),
            lamps: true,
            turn: 0.0,
            order: STOP,
            docked: None,
            swing: (Vec3::ZERO, 0.0),
            dead: false,
            torpedoes: stats.torpedoes,
            fire_wait: 0,
            hold: Stock::new(),
            sinking: 0,
            prop: 0,
            lean: Vec2::ZERO,
            rig: (kind == CraftKind::Marlin).then(Rig::default),
            legs: walker::Legs { heading: wrapped(heading), fuel: 1.0, ..walker::Legs::default() },
        }
    }

    pub fn whole(&self) -> bool {
        self.sinking == 0 && !self.dead
    }

    /// Whether its lamps are on and have the power to be.
    pub fn lit(&self) -> bool {
        self.lamps && self.powered()
    }

    /// Whether it has the power for its screens.
    fn powered(&self) -> bool {
        self.whole() && !self.hull.dark()
    }

    /// Its numbers with everything fitted.
    pub fn stats(&self, tuning: &Tuning) -> Stats {
        tuning.vessels.stats(&self.fits)
    }

    /// Where it is, level.
    pub fn frame(&self) -> Frame {
        Frame::new(self.pos, self.heading)
    }

    /// Its rooms, for a kind that has them.
    pub fn deck(&self) -> Option<Deck<'static>> {
        (self.kind == CraftKind::Grampus).then(|| grampus::deck(self.fits.has(Fitting::DockingBay)))
    }

    pub fn held(&self) -> u32 {
        self.hold.bulk()
    }

    /// Where it is at a step: what floats rides the swell.
    pub fn pose(&self, tick: u32) -> Pose {
        match self.kind {
            CraftKind::Tender => boat::pose(self, tick),
            CraftKind::Jetski => jetski::pose(self, tick),
            CraftKind::Pike => sub::pose(self, tick),
            CraftKind::Marlin => marlin::pose(self, tick),
            CraftKind::Walker | CraftKind::Rig => Pose { pos: self.pos, turn: Turn3::about_z(self.heading) },
            CraftKind::Grampus => Pose {
                pos: self.pos,
                turn: pointing(self.heading, self.tilt),
            },
        }
    }

    /// Whether a ball at `at`, in the world, is in one of its boxes.
    pub fn holds(&self, at: Vec3, radius: f32, tick: u32) -> bool {
        let far = self.kind.bound() + radius;
        if self.docked.is_some() || (at - self.pos).length() > far {
            return false;
        }
        if self.kind == CraftKind::Grampus {
            return grampus::out_of(self.frame().to_local(at)) < radius;
        }
        let at = self.pose(tick).to_local(at);
        (self.kind.blocks().iter()).any(|b| {
            at.x > b.min.x - radius
                && at.x < b.max.x + radius
                && at.y > b.min.y - radius
                && at.y < b.max.y + radius
                && at.z > b.min.z - radius
                && at.z < b.max.z + radius
        })
    }

    /// One step of a diver on its deck, in its own frame.
    pub fn walk(&self, figure: Figure, at: Vec3, go: Vec2, fall: f32) -> Walked {
        walk(self.kind.blocks(), figure, at, go, fall)
    }

    /// The station one uses who stands at a place in its own frame and looks along
    /// `heading` there: what they look at within its [`Sight`], before the nearest.
    pub fn station_for(&self, at: Vec3, heading: f32) -> Option<&'static Station> {
        let seen = (self.kind.stations().iter()).find(|s| s.sight.is_some_and(|sight| sight.takes(at, heading)));
        seen.or_else(|| self.station_near(at))
    }

    /// The station nearest a place in its own frame, of those within reach.
    pub fn station_near(&self, at: Vec3) -> Option<&'static Station> {
        let far = |s: &Station| (s.at - at).length();
        (self.kind.stations().iter())
            .filter(|s| far(s) <= s.reach)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Its part of a scene, for a camera at `eye`. `steer` is how its wheel is
    /// held, to the right and up.
    pub fn draw(&self, d: &mut DrawList, part: Part, tick: u32, eye: Vec3, reach: f32, steer: Vec2) {
        let lamps = |at: Vec3| if self.lit() { water::shine(at, eye, reach) } else { 0.0 };
        match self.kind {
            CraftKind::Tender => {
                let screens = if self.powered() { water::shine(self.pos, eye, reach) } else { 0.0 };
                let eye = self.pose(tick).to_local(eye);
                let inside = eye.x.abs() < 45.0 && eye.x > 2.0 && eye.y.abs() < 17.0 && eye.z < 33.0;
                boat::draw(self, d, part, tick, inside, boat_wheel(steer), (lamps(self.pos), screens));
            }
            CraftKind::Jetski => jetski::draw(self, d, part, tick, steer, lamps(self.pos)),
            CraftKind::Pike => sub::draw(self, d, part, tick, &lamps),
            CraftKind::Marlin => marlin::draw(self, d, part, tick, self.pose(tick).to_local(eye), lamps(self.pos)),
            CraftKind::Walker => walker::draw(&walker::Body::of(self), (&self.fits, &self.look), d, tick, &lamps),
            CraftKind::Rig => rig::draw(self, d, part, tick, &lamps, eye),
            CraftKind::Grampus => {
                let at = (self.pos, pointing(self.heading, 0.0));
                outside::draw(d, &self.fits, &self.look, at, self.prop, &lamps, self.id, None);
            }
        }
    }
}

/// Which part of a thing at the surface a scene shows. Seen from over the
/// water, what is under it is drawn first, through the water, and what is over
/// it after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Under,
    Over,
    All,
}

/// How a diver on a deck stands after a step of walking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walked {
    pub at: Vec3,
    /// The speed up or down it is left with.
    pub fall: f32,
    /// Whether it stands on something.
    pub stands: bool,
}

/// The body of whoever walks: how wide and how high.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    pub radius: f32,
    pub high: f32,
}

/// One step on a craft's boxes, in its frame: `go` along x and y, each
/// stopped by a box higher than a step, then up or down by `fall`.
pub fn walk(blocks: &[Block], figure: Figure, at: Vec3, go: Vec2, fall: f32) -> Walked {
    let within = |b: &Block, at: Vec3, reach: f32| {
        at.x > b.min.x - reach && at.x < b.max.x + reach && at.y > b.min.y - reach && at.y < b.max.y + reach
    };
    let holds = |b: &Block, at: Vec3| {
        within(b, at, figure.radius) && b.max.z > at.z + STEP_UP && b.min.z < at.z + figure.high
    };
    // One that is in a box already, as one is who comes down from a jump by a
    // rail, may leave it and go no deeper, and is stopped by every other. What
    // only their head is in, a roof over a desk, holds nobody.
    let deep = |b: &Block, at: Vec3| {
        let sides = [at.x - b.min.x, b.max.x - at.x, at.y - b.min.y, b.max.y - at.y];
        sides.into_iter().fold(f32::MAX, f32::min)
    };
    let stopped = |from: Vec3, at: Vec3| {
        let leaves = |b: &Block| b.min.z > from.z + STEP_UP || deep(b, at) <= deep(b, from) + 1e-4;
        blocks.iter().any(|b| holds(b, at) && !(holds(b, from) && leaves(b)))
    };
    let mut at = at;
    for part in [vec3(go.x, 0.0, 0.0), vec3(0.0, go.y, 0.0)] {
        // Less than a whole step where that is stopped: right up to it, so a
        // stair whose next step is in the way is stood on first.
        for share in [1.0, 0.5, 0.25] {
            if !stopped(at, at + part * share) {
                at = at + part * share;
                break;
            }
        }
    }
    let floor = (blocks.iter())
        .filter(|b| within(b, at, figure.radius * 0.5) && b.max.z <= at.z + STEP_UP + 0.01)
        .map(|b| b.max.z)
        .fold(f32::MIN, f32::max);
    let roof = (blocks.iter())
        .filter(|b| within(b, at, figure.radius * 0.5) && b.min.z >= at.z + figure.high - 0.01)
        .map(|b| b.min.z)
        .fold(f32::MAX, f32::min);
    let mut fall = fall;
    let mut z = at.z + fall * DT;
    if z + figure.high > roof {
        z = roof - figure.high;
        fall = fall.min(0.0);
    }
    let stands = z <= floor && fall <= 0.0;
    if z < floor {
        z = floor;
    }
    if stands {
        fall = 0.0;
    }
    Walked {
        at: vec3(at.x, at.y, z),
        fall,
        stands,
    }
}

/// Every craft there is, in the order they came, each with its id.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crafts {
    pub list: Vec<Craft>,
    /// The bases on the seabed.
    pub bases: Vec<Base>,
    pub decoys: Vec<Decoy>,
    /// The sentries' shots, and the turrets'.
    pub bolts: Vec<Bolt>,
    /// The extractors, the rigs and the turrets.
    #[serde(default)]
    pub works: Works,
}

/// What a diver is aboard.
#[derive(Clone, Copy, Debug)]
pub enum Aboard<'a> {
    Craft(&'a Craft),
    Base(&'a Base),
}

impl Aboard<'_> {
    pub fn pose(&self, tick: u32) -> Pose {
        match self {
            Aboard::Craft(craft) => craft.pose(tick),
            Aboard::Base(base) => Pose {
                pos: base.frame.pos,
                turn: Turn3::about_z(base.frame.heading),
            },
        }
    }

    pub fn heading(&self) -> f32 {
        match self {
            Aboard::Craft(craft) => craft.heading,
            Aboard::Base(base) => base.frame.heading,
        }
    }

    pub fn vel(&self) -> Vec3 {
        match self {
            Aboard::Craft(craft) => craft.vel,
            Aboard::Base(_) => Vec3::ZERO,
        }
    }

    pub fn walked(&self) -> bool {
        !matches!(self, Aboard::Craft(craft) if !craft.kind.walked())
    }

    /// Whether its pilot is shut up inside it, [`CraftKind::closed`].
    pub fn closed(&self) -> bool {
        matches!(self, Aboard::Craft(craft) if craft.kind.closed())
    }

    /// Whether it has rooms, where a diver sees by their own eyes.
    /// Whether it is the large sub.
    pub fn is_large(&self) -> bool {
        matches!(self, Aboard::Craft(craft) if craft.kind == CraftKind::Grampus)
    }

    pub fn roomy(&self) -> bool {
        !matches!(self, Aboard::Craft(craft) if craft.kind != CraftKind::Grampus)
    }

    /// Do something with its rooms, if it has them: they, its stations, and
    /// its hull.
    pub fn rooms<T>(&self, work: impl FnOnce(&Deck, &[station::Station], &Hull) -> T) -> Option<T> {
        match self {
            Aboard::Craft(craft) => {
                let deck = craft.deck()?;
                Some(work(&deck, &grampus::stations(&craft.fits), &craft.hull))
            }
            Aboard::Base(base) => {
                let inside = plan::inside(base);
                Some(work(&inside.deck(), &inside.stations, &base.hull))
            }
        }
    }

    /// How high the water stands over the feet of one who stands at `feet`.
    pub fn wet(&self, feet: Vec3) -> f32 {
        let over = self.rooms(|deck, _, hull| {
            deck.room_of(feet).map_or(0.0, |room| hull.water_at(deck, room) - feet.z)
        });
        over.unwrap_or(0.0).max(0.0)
    }
}

impl Crafts {
    pub fn get(&self, id: u32) -> Option<&Craft> {
        self.list.iter().find(|craft| craft.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Craft> {
        self.list.iter_mut().find(|craft| craft.id == id)
    }

    /// The craft or the base of an id.
    pub fn aboard(&self, id: u32) -> Option<Aboard<'_>> {
        let craft = self.get(id).map(Aboard::Craft);
        craft.or_else(|| self.base(id).map(Aboard::Base))
    }

    pub fn base(&self, id: u32) -> Option<&Base> {
        self.bases.iter().find(|base| base.id == id)
    }

    pub fn base_mut(&mut self, id: u32) -> Option<&mut Base> {
        self.bases.iter_mut().find(|base| base.id == id)
    }

    /// The hull of a craft or a base.
    pub fn hull_mut(&mut self, id: u32) -> Option<&mut Hull> {
        if let Some(at) = self.list.iter().position(|craft| craft.id == id) {
            return Some(&mut self.list[at].hull);
        }
        self.base_mut(id).map(|base| &mut base.hull)
    }

    /// The craft or the base an eye is inside, in its rooms.
    pub fn within(&self, eye: Vec3) -> Option<u32> {
        let craft = self.list.iter().find(|craft| {
            (craft.kind == CraftKind::Grampus && (eye - craft.pos).length() < 170.0)
                && grampus::within(craft.frame().to_local(eye))
        });
        let base = || self.bases.iter().find(|base| base.within(eye));
        craft.map(|craft| craft.id).or_else(|| base().map(|base| base.id))
    }

    /// Whether nothing of the sea may be drawn at a place: in dry rooms, or
    /// where a base stands over it.
    pub fn hides(&self, at: Vec3) -> bool {
        self.bases.iter().any(|base| base.covers(at)) || self.within(at).is_some()
    }

    /// What of the crafts presses on what grows, as they lie at a step.
    pub fn hulls(&self, tick: u32) -> Vec<Bottom> {
        let mut hulls = Vec::new();
        // Not what is in a large sub's bay. What hangs from the boat's crane is over
        // the water, and growth gives way to it little by little as it is let down.
        for craft in self.list.iter().filter(|craft| !matches!(craft.docked, Some(Host::Craft(_))) || self.on_crane(craft).is_some()) {
            let pose = craft.pose(tick);
            hulls.extend(craft.kind.bottoms().iter().map(|&(a, b, round)| Bottom {
                ends: (pose.to_world(a), pose.to_world(b)),
                round,
            }));
            // And the ball under a MARLIN, which is let down among what grows.
            if let Some(rig) = craft.rig.as_ref().filter(|rig| rig.drop > 1.0) {
                let at = pose.to_world(marlin::ball_at(rig.drop));
                let half = vec3(4.0, 0.0, 0.0);
                hulls.push(Bottom { ends: (at - half - vec3(0.0, 0.0, marlin::BALL_ROUND), at + half - vec3(0.0, 0.0, marlin::BALL_ROUND)), round: marlin::BALL_ROUND + 5.0 });
            }
        }
        hulls
    }

    /// What the crew lives on: its boat, and the rig until it has one. Never take it for
    /// a boat: ask [`Crafts::tender`] for her.
    pub fn home(&self) -> &Craft {
        self.tender().unwrap_or_else(|| self.rig())
    }

    /// Whether a ball at `at` is in any craft or base.
    pub fn hold(&self, at: Vec3, radius: f32, tick: u32) -> bool {
        self.list.iter().any(|craft| craft.holds(at, radius, tick))
            || self.bases.iter().any(|base| base.holds(at, radius))
            || self.works.holds(at, radius)
    }

    /// The level way, 1 long, off the hull that is nearest a place on it: to the side of the
    /// large sub, and from the middle of a base.
    pub fn off_hull(&self, at: Vec3) -> Vec3 {
        let subs = self.list.iter().filter(|craft| craft.kind == CraftKind::Grampus).map(|craft| {
            let side = if craft.frame().to_local(at).y < 0.0 { -1.0 } else { 1.0 };
            (craft.pos, vec3(-trig::sin(craft.heading), trig::cos(craft.heading), 0.0) * side)
        });
        let bases = self.bases.iter().map(|base| {
            let off = (at - base.frame.pos).ground();
            let far = off.length();
            (base.frame.pos, if far > 0.1 { (off * (1.0 / far)).at_height(0.0) } else { vec3(1.0, 0.0, 0.0) })
        });
        let nearest = subs.chain(bases).min_by(|(a, _), (b, _)| (*a - at).length().total_cmp(&(*b - at).length()));
        nearest.map_or(vec3(1.0, 0.0, 0.0), |(_, way)| way)
    }

    /// Whether a ball is in what a creature goes round: a base, or the large
    /// sub. What is smaller it bites, and swims over.
    pub fn walls(&self, at: Vec3, radius: f32, tick: u32) -> bool {
        self.bases.iter().any(|base| base.holds(at, radius))
            || (self.list.iter())
                .filter(|craft| craft.kind == CraftKind::Grampus)
                .any(|craft| craft.holds(at, radius, tick))
    }

    /// Whether the large sub or a base stands between two places, or round one
    /// of them: the line between them, tried every 8 units or so.
    pub fn between(&self, a: Vec3, b: Vec3, tick: u32) -> bool {
        if self.bases.is_empty() && self.list.iter().all(|craft| craft.kind != CraftKind::Grampus) {
            return false;
        }
        let steps = ((b - a).length() / 8.0) as i32 + 1;
        (0..steps).any(|step| self.walls(a + (b - a) * (step as f32 / steps as f32), 0.0, tick))
    }

    /// One step of every craft. `helm` is the input of whoever is at a craft's
    /// helm, and `Input::NONE` for one nobody drives. The large sub, what is
    /// docked, the MARLINs, the walking suits and the jetskis, who keep clear of all the rest, move in
    /// `World::step_vessels`.
    pub fn step(&mut self, helm: impl Fn(u32) -> Input, tuning: &Tuning) {
        let hung: Vec<(Vec3, f32)> = (self.list.iter())
            .filter(|craft| self.on_crane(craft).is_some())
            .flat_map(|craft| dock::hung(craft.kind))
            .collect();
        for craft in &mut self.list {
            craft.fire_wait = craft.fire_wait.saturating_sub(1);
            if craft.sinking > 0 {
                craft.sinking -= 1;
                match craft.kind {
                    CraftKind::Jetski => jetski::sink(craft),
                    CraftKind::Marlin => marlin::sink(craft),
                    _ => sub::sink(craft, &tuning.sub),
                }
                continue;
            }
            if craft.docked.is_some() || matches!(craft.kind, CraftKind::Rig | CraftKind::Grampus | CraftKind::Jetski | CraftKind::Marlin | CraftKind::Walker) {
                continue;
            }
            let input = helm(craft.id);
            let stats = craft.stats(tuning);
            match craft.kind {
                CraftKind::Tender => boat::steer(craft, &input, &stats, &tuning.boat, &hung),
                _ => sub::steer(craft, &input, &stats, &tuning.sub),
            }
        }
        self.list.retain(|craft| craft.sinking != 1);
    }

    pub fn check(&self, tuning: &Tuning) -> Result<(), String> {
        for craft in &self.list {
            let at = craft.pos;
            if !(at.is_finite() && craft.vel.is_finite() && craft.heading.is_finite() && craft.tilt.is_finite()) {
                return Err(format!("craft {} is at ({}, {}, {})", craft.id, at.x, at.y, at.z));
            }
            if craft.whole() == craft.hull.wrecked() && !craft.dead {
                return Err(format!(
                    "craft {} has {} hull and {} steps to its end: one and only one is 0",
                    craft.id, craft.hull.points, craft.sinking
                ));
            }
            let deck = craft.deck().unwrap_or(deck::NONE);
            (craft.fits.check().and_then(|()| craft.hull.check(&deck, &craft.stats(tuning))))
                .map_err(|problem| format!("craft {}: {problem}", craft.id))?;
            if craft.docked.is_some() {
                continue;
            }
            if craft.kind == CraftKind::Grampus
                && drive::touching(&craft.frame(), &grampus::BALLS, &tuning.vessels.drive).is_some()
            {
                return Err(format!(
                    "craft {} at ({}, {}, {}) is in the floor or a rock, or out of the water",
                    craft.id, at.x, at.y, at.z
                ));
            }
            if craft.kind == CraftKind::Marlin && craft.whole() && marlin::aground(at, craft.heading) {
                return Err(format!("craft {} at ({}, {}, {}) is on the ground or in a rock", craft.id, at.x, at.y, at.z));
            }
            if craft.kind == CraftKind::Jetski && craft.whole() && jetski::aground(at, craft.heading) {
                return Err(format!("craft {} at ({}, {}, {}) is on the ground or in a rock", craft.id, at.x, at.y, at.z));
            }
            // One let go of over the water is in the air for a moment.
            if craft.kind == CraftKind::Pike && (at.z > sub::HIGHEST || seabed::solid(at, tuning.sub.radius)) {
                return Err(format!(
                    "craft {} at ({}, {}, {}) is in the floor, a rock or the dock, up in the air or out of the basin",
                    craft.id, at.x, at.y, at.z
                ));
            }
        }
        for craft in self.list.iter().filter(|craft| craft.kind == CraftKind::Walker && craft.docked.is_none()) {
            let feet = craft.legs.feet.iter().all(|foot| foot.at.is_finite());
            if !feet || craft.pos.z > 0.0 || craft.pos.z < seabed::floor_height(craft.pos.x, craft.pos.y) {
                let at = craft.pos;
                return Err(format!("craft {} at ({}, {}, {}) is out of the water or under the floor", craft.id, at.x, at.y, at.z));
            }
        }
        if self.list.iter().filter(|craft| craft.kind == CraftKind::Rig).count() != 1 {
            return Err("there is no rig, or more than one".into());
        }
        for base in &self.bases {
            base.check(&tuning.base)?;
        }
        Ok(())
    }
}
