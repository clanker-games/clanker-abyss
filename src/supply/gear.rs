//! What a diver wears and carries, and what it comes to: how long the air
//! lasts, how deep the suit is good for, how fast they swim.
//!
//! Each place on a diver, a [`Slot`], takes one piece of gear, and each piece
//! is a level of its slot. The numbers a level gives are in `tuning.toml`,
//! under `[supply.gear]`, a list a slot from nothing worn upward.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::goods::Good;

/// A place on a diver that takes one piece of gear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Suit,
    Tank,
    Fins,
    Lamp,
    Straps,
    Tool,
    Weapon,
}

impl Slot {
    pub const ALL: [Slot; 7] = [
        Slot::Suit,
        Slot::Tank,
        Slot::Fins,
        Slot::Lamp,
        Slot::Straps,
        Slot::Tool,
        Slot::Weapon,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Slot::Suit => "SUIT",
            Slot::Tank => "TANK",
            Slot::Fins => "FINS",
            Slot::Lamp => "LAMP",
            Slot::Straps => "STRAPS",
            Slot::Tool => "TOOL",
            Slot::Weapon => "WEAPON",
        }
    }

    /// What a new diver has there, which is never taken off.
    pub const fn bare(self) -> &'static str {
        match self {
            Slot::Suit => "Shorty",
            Slot::Tank => "Pony bottle",
            Slot::Fins => "Bare feet",
            Slot::Lamp => "No lamp",
            Slot::Straps => "Belt",
            Slot::Tool => "Hand pick",
            Slot::Weapon => "Dive knife",
        }
    }

    /// The gear of the slot, the worst first. Its level is its place here,
    /// from 1; nothing worn is level 0.
    pub const fn gear(self) -> &'static [Good] {
        match self {
            Slot::Suit => &[
                Good::RibbedSuit,
                Good::PlatedSuit,
                Good::ThermalSuit,
                Good::AbyssalSuit,
            ],
            Slot::Tank => &[
                Good::SteelTank,
                Good::TwinTank,
                Good::CompositeTank,
                Good::Rebreather,
            ],
            Slot::Fins => &[Good::Fins, Good::JetFins],
            Slot::Lamp => &[Good::HandLamp, Good::ArcLamp],
            Slot::Straps => &[Good::Satchel, Good::CargoHarness],
            Slot::Tool => &[Good::Cutter, Good::HeavyCutter],
            Slot::Weapon => &[Good::BoltGun, Good::ShockLance, Good::BrimstoneGun, Good::RailSpear],
        }
    }

    /// The slot a good is worn in, if it is worn.
    pub fn of(good: Good) -> Option<Slot> {
        Slot::ALL.into_iter().find(|slot| slot.gear().contains(&good))
    }
}

/// The numbers of the gear: a list a slot, from level 0, nothing worn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearTuning {
    /// The seconds of air a tank holds, in warm water.
    pub air: [f32; 5],
    /// The units under the surface each suit is good for.
    pub depth: [f32; 5],
    /// The share of a bite that each suit stops.
    pub armor: [f32; 5],
    /// The share of the cold that each suit stops.
    pub warmth: [f32; 5],
    /// The share of the swimming speed with each pair of fins.
    pub speed: [f32; 3],
    /// How far each lamp lights, in units; 0 for none.
    pub lamp: [f32; 3],
    /// The places of a pack with each set of straps.
    pub pack: [u32; 3],
    /// How many times faster than the hand pick each tool cuts.
    pub cut: [f32; 3],
    /// The water is cold from here down, wholly so `cold_over` units deeper,
    /// and air in wholly cold water lasts one `cold_air`th as long.
    pub cold_from: f32,
    pub cold_over: f32,
    pub cold_air: f32,
    /// What the deep takes from a diver in a second, of 100, for each 10
    /// units past what the suit is good for.
    pub crush: f32,
}

/// What a diver's gear comes to. The diver's own module reads these.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    /// The steps the air lasts, in warm water.
    pub air: u32,
    /// The units under the surface the suit is good for.
    pub depth: f32,
    /// The share of a bite, and of the cold, that the suit stops.
    pub armor: f32,
    pub warmth: f32,
    /// The share of the swimming speed.
    pub speed: f32,
    /// How far the lamp lights; 0 for none.
    pub lamp: f32,
    /// The places of the pack.
    pub pack: u32,
    /// How many times faster than a hand pick the tool cuts.
    pub cut: f32,
    /// The weapon in hand; None is the knife.
    pub weapon: Option<Good>,
}

/// What a depth does to a diver in a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strain {
    /// The steps of air a step takes: 1 in warm water, more in cold.
    pub air: f32,
    /// What the deep takes from the diver this step, of 100.
    pub crush: f32,
}

impl Stats {
    /// What it is to be `depth` units under the surface with this gear.
    pub fn strain(&self, depth: f32, tuning: &GearTuning) -> Strain {
        let cold = ((depth - tuning.cold_from) / tuning.cold_over.max(1.0)).clamp(0.0, 1.0);
        let felt = cold * (1.0 - self.warmth);
        let past = (depth - self.depth).max(0.0);
        Strain {
            air: 1.0 + felt * (tuning.cold_air - 1.0).max(0.0),
            crush: past / 10.0 * tuning.crush * DT,
        }
    }
}

/// What one diver wears, a good a slot.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Worn(std::collections::BTreeMap<Slot, Good>);

impl Worn {
    pub fn at(&self, slot: Slot) -> Option<Good> {
        self.0.get(&slot).copied()
    }

    /// The level of what is worn in a slot: 0 for nothing.
    pub fn level(&self, slot: Slot) -> usize {
        self.at(slot)
            .and_then(|good| slot.gear().iter().position(|of| *of == good))
            .map_or(0, |place| place + 1)
    }

    /// Put a piece on: what came off for it. Nothing changes for a good that
    /// is not worn.
    pub fn wear(&mut self, good: Good) -> Option<Good> {
        let slot = Slot::of(good)?;
        self.0.insert(slot, good)
    }

    pub fn take_off(&mut self, slot: Slot) -> Option<Good> {
        self.0.remove(&slot)
    }

    pub fn stats(&self, tuning: &GearTuning) -> Stats {
        let suit = self.level(Slot::Suit);
        Stats {
            air: (tuning.air[self.level(Slot::Tank)] / DT).round() as u32,
            depth: tuning.depth[suit],
            armor: tuning.armor[suit],
            warmth: tuning.warmth[suit],
            speed: tuning.speed[self.level(Slot::Fins)],
            lamp: tuning.lamp[self.level(Slot::Lamp)],
            pack: tuning.pack[self.level(Slot::Straps)],
            cut: tuning.cut[self.level(Slot::Tool)],
            weapon: self.at(Slot::Weapon),
        }
    }
}
