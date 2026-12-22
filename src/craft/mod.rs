//! Whatever a diver boards, drives or walks about in.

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

use serde::{Deserialize, Serialize};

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
