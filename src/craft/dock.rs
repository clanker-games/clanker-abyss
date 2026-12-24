//! Where a small sub docks: the bay of a large sub, and a base's pool. And
//! where a jetski is hooked, under the boat's crane: `src/jetski.rs`.
//!
//! A docked sub hangs in its berth and goes where its host goes. It is fed
//! and mended there, and boarded from inside. Let go, it is put just under
//! the opening, in open water.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::CraftKind;
use super::deck::Frame;
use super::fit::{Fits, Fitting};
use super::grampus::{BAY_DROP, BAY_HANG};
use crate::base::parts::Part;
use crate::base::{Base, plan};

/// What a sub is docked in, by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "in", content = "id", rename_all = "snake_case")]
pub enum Host {
    Craft(u32),
    /// A base's pool, by the piece it is.
    Pool(u32),
}

/// A place to dock, in the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    pub host: Host,
    /// The kind of craft it holds.
    pub takes: CraftKind,
    /// Where the sub hangs, which way it faces, and where it is let go.
    pub hang: Vec3,
    pub heading: f32,
    pub drop: Vec3,
}

/// How near where it is let go a sub takes hold of a berth.
pub const DOCK_REACH: f32 = 46.0;

/// The bay of a large sub, if she is fitted with one.
pub fn bay(id: u32, frame: &Frame, fits: &Fits) -> Option<Berth> {
    fits.has(Fitting::DockingBay).then(|| Berth {
        host: Host::Craft(id),
        takes: CraftKind::Pike,
        hang: frame.to_world(BAY_HANG),
        heading: frame.heading,
        drop: frame.to_world(BAY_DROP),
    })
}

/// The pools of a base.
pub fn pools(base: &Base) -> impl Iterator<Item = Berth> {
    let frame = base.frame;
    (base.pieces.iter())
        .filter(|piece| piece.part == Part::DockPool)
        .map(move |piece| {
            let middle = plan::middle(piece.part, piece.cell);
            Berth {
                host: Host::Pool(piece.id),
                takes: CraftKind::Pike,
                hang: frame.to_world(middle + vec3(0.0, 0.0, plan::HANG)),
                heading: frame.heading,
                drop: frame.to_world(middle + vec3(0.0, 0.0, plan::DROP)),
            }
        })
}

/// The nearest berth a sub at `pos` can take hold of that is not `taken`.
pub fn berth_near(
    berths: impl Iterator<Item = Berth>,
    pos: Vec3,
    taken: &[Host],
) -> Option<Berth> {
    berths
        .filter(|berth| berth.takes == CraftKind::Pike && !taken.contains(&berth.host))
        .map(|berth| ((berth.drop - pos).length().min((berth.hang - pos).length()), berth))
        .filter(|(far, _)| *far <= DOCK_REACH)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, berth)| berth)
}
