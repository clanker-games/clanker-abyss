//! The places aboard where a diver does something: the helm, the consoles,
//! the hatches.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// What a station is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Post {
    /// Drives the craft.
    Helm,
    /// Aims and fires what is in the weapon slots.
    Guns,
    /// Fittings, paint and name.
    Refit,
    /// Pumps, doors and patching the hull.
    Damage,
    /// The crew's stores.
    Stores,
    /// Crafting.
    Bench,
    /// Mends a diver.
    Medbay,
    /// Dive suits and gear.
    Suits,
    /// The way out into the water, and in.
    Hatch,
    /// Boards the craft in the docking bay.
    Bay,
    /// A base's own console: its power, air and strength.
    Control,
    /// Where a diver wakes after a loss.
    Bunk,
    /// The chart of the sea, and the crew's pins on it.
    Chart,
    /// The rig of a suit bay, which fits things to a suit.
    Rig,
    /// Boards the walking suit in its cradle.
    Cradle,
    /// A base's uplink to orbit.
    Uplink,
}

impl Post {
    pub const fn title(self) -> &'static str {
        match self {
            Post::Helm => "HELM",
            Post::Guns => "WEAPONS",
            Post::Refit => "REFIT",
            Post::Damage => "DAMAGE CONTROL",
            Post::Stores => "STORES",
            Post::Bench => "WORKBENCH",
            Post::Medbay => "MEDBAY",
            Post::Suits => "SUIT RACK",
            Post::Hatch => "DIVE HATCH",
            Post::Bay => "DOCKED SUB",
            Post::Control => "BASE CONTROL",
            Post::Bunk => "BUNK",
            Post::Chart => "CHART",
            Post::Rig => "SUIT RIG",
            Post::Cradle => "SUIT CRADLE",
            Post::Uplink => "UPLINK",
        }
    }

    /// Whether a diver stays at it, their input its own, till they leave it.
    pub const fn held(self) -> bool {
        matches!(self, Post::Helm | Post::Guns)
    }
}

/// A station: where a diver stands to use it, and the way they face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub post: Post,
    pub feet: Vec3,
    pub facing: f32,
}

/// How near its feet a diver uses a station from.
pub const STATION_REACH: f32 = 9.0;

/// The station a diver at `feet` would use: the nearest on their floor, one
/// they look toward before one behind them.
pub fn station_near(stations: &[Station], feet: Vec3, look: f32) -> Option<&Station> {
    let mut best: Option<(&Station, f32)> = None;
    for station in stations {
        let to = station.feet - feet;
        if to.z.abs() > 1.0 || to.ground().length() > STATION_REACH {
            continue;
        }
        let away = crate::sub::wrapped(station.facing - look).abs();
        let far = to.ground().length() + away * 3.0;
        if best.is_none_or(|(_, least)| far < least) {
            best = Some((station, far));
        }
    }
    best.map(|(station, _)| station)
}
