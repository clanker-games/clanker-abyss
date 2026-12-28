//! The GRAMPUS's self-repair, a fitting for one of her room slots: it welds her breaches
//! one after another, and gives back her points when none is open.
//!
//! It is for the way home and not for the fight. By hand a breach is closed seven times
//! as fast, and only hands close two at once; a dock and the damage console mend her
//! faster too. It takes her power and leaves her enough to get away by, and it can do
//! nothing for plates that are deeper than they are rated for.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::VesselTuning;
use super::fit::Stats;
use super::hull::{Breach, Hull};

/// How it works.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenderTuning {
    /// The steps it takes for each step a hand welds, and the power a second.
    pub weld_every: u32,
    pub weld_uses: f32,
    /// The steps a point of the hull takes, and the power of each.
    pub point_every: u32,
    pub point_uses: f32,
    /// The share of all her power that it leaves her.
    pub keeps: f32,
}

/// Those of a shared world that was made before there was one.
pub(crate) fn since_v0_10() -> MenderTuning {
    MenderTuning { weld_every: 7, weld_uses: 1.5, point_every: 30, point_uses: 0.5, keeps: 0.25 }
}

/// What it does now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mends<'a> {
    /// The hull is sound.
    Rests,
    /// It welds this one.
    Welds(&'a Breach),
    Mends,
    /// There is work, and too little power for it.
    NoPower,
    /// There is work, and she lies deeper than she is rated for.
    TooDeep,
}

impl Mends<'_> {
    /// It in a line of a panel, and whether that is a worry.
    pub const fn said(self) -> (&'static str, bool) {
        match self {
            Mends::Rests => ("SELF-REPAIR: READY", false),
            Mends::Welds(_) => ("SELF-REPAIR: WELDING", false),
            Mends::Mends => ("SELF-REPAIR: MENDING", false),
            Mends::NoPower => ("SELF-REPAIR: NO POWER", true),
            Mends::TooDeep => ("SELF-REPAIR: TOO DEEP", true),
        }
    }
}

/// What it does for a hull at a depth: the oldest breach first.
pub fn now<'a>(hull: &'a Hull, depth: f32, stats: &Stats, tuning: &MenderTuning) -> Mends<'a> {
    if hull.wrecked() || (hull.breaches.is_empty() && hull.points >= stats.hull) {
        return Mends::Rests;
    }
    if hull.dark() || hull.power <= stats.power * tuning.keeps {
        return Mends::NoPower;
    }
    if depth > stats.rated {
        return Mends::TooDeep;
    }
    hull.breaches.first().map_or(Mends::Mends, Mends::Welds)
}

/// One step of it. Where the breach was that it closed, if it did.
pub fn step(hull: &mut Hull, depth: f32, (stats, tuning): (&Stats, &VesselTuning), tick: u32) -> Option<Vec3> {
    let own = &tuning.mender;
    match now(hull, depth, stats, own) {
        Mends::Welds(breach) => {
            let (id, at) = (breach.id, breach.at);
            hull.power = (hull.power - own.weld_uses * DT).max(0.0);
            let closed = tick.is_multiple_of(own.weld_every.max(1)) && hull.weld(id, &tuning.hull);
            closed.then_some(at)
        }
        Mends::Mends => {
            if tick.is_multiple_of(own.point_every.max(1)) {
                hull.points = (hull.points + 1).min(stats.hull);
                hull.power = (hull.power - own.point_uses).max(0.0);
            }
            None
        }
        _ => None,
    }
}
