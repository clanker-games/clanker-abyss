//! What a base is built of: the parts, where each goes, and its numbers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A part, bought as a kit and set in place by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// A platform on legs: bears the base, and holds what stands outside.
    Foundation,
    Room,
    /// A passage that joins whatever is beside it, on any side.
    Tube,
    /// A passage with a ladder, joined to the shaft over or under it.
    Shaft,
    /// A room with walls of glass.
    Dome,
    /// A pool room, two cells a side, that takes a sub from below.
    DockPool,
    /// The way in and out, in a room's wall.
    Hatch,
    Window,
    /// Ribs on a room's wall, which bear the depth.
    Brace,
    Locker,
    Fabricator,
    Bunk,
    /// Cells that keep power.
    Cells,
    /// Outside, on a cell of its own: power from the current.
    Turbine,
    /// Power from hot ground.
    HeatTap,
    Lamp,
    /// Outside: a gun that shoots what hunts near it, by itself.
    Sentry,
    /// A room with the rig that fits things to a diver's suit.
    SuitBay,
    /// Set over a node of ore, with no base: it cuts by itself, `src/works.rs`.
    Extractor,
    /// A gun set on the floor with no base.
    Turret,
    /// Outside: a large extractor on the base's power, that cuts all the ore near.
    Rig,
    /// A console with a cable up to the surface: orders and sales from under it.
    Uplink,
}

/// Where a part goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// It fills a cell of the lattice, with air inside.
    Cell,
    /// It fills a cell, outside in the water.
    Yard,
    /// In a wall of a room that joins nothing.
    Wall,
    /// In a corner of a room.
    Corner,
    /// On the seabed by itself: a part of no base.
    Ground,
}

impl Part {
    pub const ALL: [Part; 22] = [
        Part::Foundation,
        Part::Room,
        Part::Tube,
        Part::Shaft,
        Part::Dome,
        Part::DockPool,
        Part::Hatch,
        Part::Window,
        Part::Brace,
        Part::Locker,
        Part::Fabricator,
        Part::Bunk,
        Part::Cells,
        Part::Turbine,
        Part::HeatTap,
        Part::Lamp,
        Part::Sentry,
        Part::SuitBay,
        Part::Extractor,
        Part::Turret,
        Part::Rig,
        Part::Uplink,
    ];

    pub const fn goes(self) -> Goes {
        match self {
            Part::Room | Part::Tube | Part::Shaft | Part::Dome | Part::DockPool | Part::SuitBay => Goes::Cell,
            Part::Foundation | Part::Turbine | Part::HeatTap | Part::Lamp | Part::Sentry | Part::Rig => Goes::Yard,
            Part::Hatch | Part::Window | Part::Brace => Goes::Wall,
            Part::Locker | Part::Fabricator | Part::Bunk | Part::Cells | Part::Uplink => Goes::Corner,
            Part::Extractor | Part::Turret => Goes::Ground,
        }
    }

    /// The cells a side it fills.
    pub const fn across(self) -> i8 {
        match self {
            Part::DockPool => 2,
            _ => 1,
        }
    }

    /// Whether it may stand by itself near a base, on no cell of it.
    pub const fn stands_alone(self) -> bool {
        matches!(self, Part::Turbine | Part::HeatTap | Part::Lamp | Part::Sentry | Part::Rig)
    }

    /// Half how wide what stands outside is, and how high.
    pub const fn stands(self) -> (f32, f32) {
        match self {
            Part::Turbine => (5.0, 40.0),
            Part::HeatTap => (10.0, 20.0),
            Part::Lamp => (2.0, 28.0),
            Part::Sentry => (5.0, 26.0),
            _ => (20.0, 34.0),
        }
    }

    /// Its name, the same as the good Supply sells.
    pub const fn title(self) -> &'static str {
        match self {
            Part::Foundation => "FOUNDATION",
            Part::Room => "ROOM",
            Part::Tube => "TUBE",
            Part::Shaft => "SHAFT",
            Part::Dome => "DOME",
            Part::DockPool => "DOCK POOL",
            Part::Hatch => "HATCH",
            Part::Window => "WINDOW",
            Part::Brace => "BRACE",
            Part::Locker => "LOCKER",
            Part::Fabricator => "FABRICATOR",
            Part::Bunk => "BUNK",
            Part::Cells => "POWER CELLS",
            Part::Turbine => "TURBINE",
            Part::HeatTap => "HEAT TAP",
            Part::Lamp => "LAMP",
            Part::Sentry => "SENTRY",
            Part::SuitBay => "SUIT BAY",
            Part::Extractor => "EXTRACTOR",
            Part::Turret => "TURRET",
            Part::Rig => "DRILL RIG",
            Part::Uplink => "UPLINK",
        }
    }

    /// What it is for, in a line.
    pub const fn note(self) -> &'static str {
        match self {
            Part::Foundation => "bears the base; things stand on it",
            Part::Room => "four walls to fit out",
            Part::Tube => "joins whatever is beside it",
            Part::Shaft => "a ladder to the shaft above",
            Part::Dome => "glass all round, weak in the deep",
            Part::DockPool => "takes a sub from below, feeds and mends it",
            Part::Hatch => "the way in and out",
            Part::Window => "a view, for some strength",
            Part::Brace => "strength against the depth",
            Part::Locker => "the crew's stores",
            Part::Fabricator => "crafting",
            Part::Bunk => "wake here after a loss",
            Part::Cells => "keeps more power",
            Part::Turbine => "power from the current",
            Part::HeatTap => "much power, on hot ground only",
            Part::Lamp => "light round the base",
            Part::Sentry => "shoots what hunts near it, on power",
            Part::SuitBay => "fits a gun, a booster and more to your suit",
            Part::Extractor => "cuts ore by itself; its hum calls hunters",
            Part::Turret => "shoots what hunts near it; plate loads it",
            Part::Rig => "cuts all ore near it, on much power",
            Part::Uplink => "order and sell here; pods come down its cable",
        }
    }
}

/// A part's numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PartTuning {
    /// How hard the depth presses on it, and how much it bears.
    pub load: f32,
    pub bears: f32,
    /// The power a second it makes and takes, and what it keeps.
    pub makes: f32,
    pub takes: f32,
    pub keeps: f32,
}

pub type PartTunings = BTreeMap<Part, PartTuning>;
