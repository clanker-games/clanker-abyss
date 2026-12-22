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
//! in [`Craft::draw`]. A thing that does not move, a base, is a craft whose
//! step does nothing.

pub mod deck;
pub mod dock;
pub mod drive;
pub mod fit;
pub mod gear;
pub mod grampus;
pub mod hull;
pub mod interior;
pub mod look;
pub mod outside;
pub mod panel;
pub mod station;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ways::{pointing, wrapped};
use crate::seabed::Ores;
use crate::{Tuning, boat, seabed, sub};

use drive::DriveTuning;
use fit::{Class, Effects, Fits, Stats};
use gear::GearTuning;
use hull::HullTuning;
/// The crafts' numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VesselTuning {
    pub hull: HullTuning,
    pub drive: DriveTuning,
    pub gear: GearTuning,
    /// Each sub's own numbers, before what is fitted.
    pub pike: Stats,
    pub grampus: Stats,
    pub fitting: Effects,
}

impl VesselTuning {
    /// A sub's numbers with everything fitted.
    pub fn stats(&self, fits: &Fits) -> Stats {
        let own = match fits.class {
            Class::Grampus => &self.grampus,
            _ => &self.pike,
        };
        fits.stats(own, &self.fitting)
    }
}


/// A kind of craft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CraftKind {
    /// The boat the crew starts on.
    Tender,
    /// The small sub: one pilot, a laser and torpedoes.
    Pike,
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
            CraftKind::Pike => "PIKE",
        }
    }

    /// The boxes a diver walks on and is stopped by.
    pub const fn blocks(self) -> &'static [Block] {
        match self {
            CraftKind::Tender => boat::BLOCKS,
            CraftKind::Pike => sub::BLOCKS,
        }
    }

    pub const fn stations(self) -> &'static [Station] {
        match self {
            CraftKind::Tender => boat::STATIONS,
            CraftKind::Pike => &[],
        }
    }

    /// The reach of the ball that holds all of it, from its middle.
    pub const fn bound(self) -> f32 {
        match self {
            CraftKind::Tender => 95.0,
            CraftKind::Pike => 22.0,
        }
    }

    /// Whether a diver walks about on it. One that has no deck is boarded
    /// straight to its helm.
    pub const fn walked(self) -> bool {
        matches!(self, CraftKind::Tender)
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
    pub hull: i32,
    pub torpedoes: u32,
    /// Steps until it may fire again.
    pub fire_wait: u32,
    /// The ore in its own hold, each by `Ore::index`.
    pub hold: Ores,
    /// Steps until it is gone after its hull was lost; 0 while it is whole.
    pub sinking: u32,
    /// How far its propeller has turned, in 256ths, and how it leans into a
    /// turn. They change nothing but the picture.
    pub prop: u32,
    pub lean: Vec2,
}

impl Craft {
    pub fn new(id: u32, kind: CraftKind, pos: Vec3, heading: f32, tuning: &Tuning) -> Craft {
        let (hull, torpedoes) = match kind {
            CraftKind::Tender => (tuning.boat.hull, 0),
            CraftKind::Pike => (tuning.sub.hull, tuning.sub.torpedoes),
        };
        Craft {
            id,
            kind,
            pos,
            vel: Vec3::ZERO,
            heading: wrapped(heading),
            tilt: 0.0,
            hull,
            torpedoes,
            fire_wait: 0,
            hold: Ores::default(),
            sinking: 0,
            prop: 0,
            lean: Vec2::ZERO,
        }
    }

    pub fn whole(&self) -> bool {
        self.sinking == 0
    }

    pub fn held(&self) -> u32 {
        self.hold.iter().sum()
    }

    /// Where it is at a step: a boat rides the swell.
    pub fn pose(&self, tick: u32) -> Pose {
        match self.kind {
            CraftKind::Tender => boat::pose(self, tick),
            CraftKind::Pike => Pose {
                pos: self.pos,
                turn: pointing(self.heading, self.tilt),
            },
        }
    }

    /// Whether a ball at `at`, in the world, is in one of its boxes.
    pub fn holds(&self, at: Vec3, radius: f32, tick: u32) -> bool {
        let far = self.kind.bound() + radius;
        if (at - self.pos).length() > far {
            return false;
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

    /// The station nearest a place in its own frame, of those within reach.
    pub fn station_near(&self, at: Vec3) -> Option<&'static Station> {
        let far = |s: &Station| (s.at - at).length();
        (self.kind.stations().iter())
            .filter(|s| far(s) <= s.reach)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Its part of a scene, for a camera at `eye`.
    pub fn draw(&self, d: &mut DrawList, part: Part, tick: u32, eye: Vec3) {
        match self.kind {
            CraftKind::Tender => {
                let eye = self.pose(tick).to_local(eye);
                let inside = eye.x.abs() < 45.0 && eye.x > 2.0 && eye.y.abs() < 17.0 && eye.z < 33.0;
                boat::draw(self, d, part, tick, inside);
            }
            CraftKind::Pike => sub::draw(self, d),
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
    let stopped = |at: Vec3| {
        blocks.iter().any(|b| {
            within(b, at, figure.radius) && b.max.z > at.z + STEP_UP && b.min.z < at.z + figure.high
        })
    };
    let mut at = at;
    // One that is in a box already, a craft having come over it, may leave.
    let was = stopped(at);
    for part in [vec3(go.x, 0.0, 0.0), vec3(0.0, go.y, 0.0)] {
        if was || !stopped(at + part) {
            at = at + part;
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
}

impl Crafts {
    pub fn get(&self, id: u32) -> Option<&Craft> {
        self.list.iter().find(|craft| craft.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Craft> {
        self.list.iter_mut().find(|craft| craft.id == id)
    }

    /// The boat the crew lives on: the first there is.
    pub fn home(&self) -> &Craft {
        (self.list.iter().find(|craft| craft.kind == CraftKind::Tender))
            .expect("the crew always has its boat")
    }

    /// Whether a ball at `at` is in any craft.
    pub fn hold(&self, at: Vec3, radius: f32, tick: u32) -> bool {
        self.list.iter().any(|craft| craft.holds(at, radius, tick))
    }

    /// One step of every craft. `helm` is the input of whoever is at a craft's
    /// helm, and `Input::NONE` for one nobody drives.
    pub fn step(&mut self, helm: impl Fn(u32) -> Input, tuning: &Tuning) {
        for craft in &mut self.list {
            craft.fire_wait = craft.fire_wait.saturating_sub(1);
            if craft.sinking > 0 {
                craft.sinking -= 1;
                sub::sink(craft, &tuning.sub);
                continue;
            }
            let input = helm(craft.id);
            match craft.kind {
                CraftKind::Tender => boat::steer(craft, &input, &tuning.boat),
                CraftKind::Pike => sub::steer(craft, &input, &tuning.sub),
            }
        }
        self.list.retain(|craft| craft.whole() || craft.sinking > 1);
    }

    pub fn check(&self, tuning: &Tuning) -> Result<(), String> {
        for craft in &self.list {
            let at = craft.pos;
            if !(at.is_finite() && craft.vel.is_finite() && craft.heading.is_finite() && craft.tilt.is_finite()) {
                return Err(format!("craft {} is at ({}, {}, {})", craft.id, at.x, at.y, at.z));
            }
            if craft.hull < 0 || craft.whole() == (craft.hull == 0) {
                return Err(format!(
                    "craft {} has {} hull and {} steps to its end: one and only one is 0",
                    craft.id, craft.hull, craft.sinking
                ));
            }
            if craft.kind == CraftKind::Pike && seabed::blocked(at, tuning.sub.radius) {
                return Err(format!(
                    "craft {} at ({}, {}, {}) is in the floor, a rock or the dock, above the surface or out of the basin",
                    craft.id, at.x, at.y, at.z
                ));
            }
        }
        if !self.list.iter().any(|craft| craft.kind == CraftKind::Tender) {
            return Err("the crew has no boat".into());
        }
        Ok(())
    }
}
