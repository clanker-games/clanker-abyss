//! What a save keeps of the craft and the bases past where they lie: what is
//! fitted, how they look, their hulls, and what is docked where. Ids are not
//! kept, so what names another thing names it by its place in the lists.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Tuning;
use crate::base::parts::Part;
use crate::base::{Base, Piece};
use crate::craft::deck::{Frame, Shut};
use crate::craft::dock::Host;
use crate::craft::fit::Fits;
use crate::craft::hull::{Breach, Hull};
use crate::craft::look::{Look, Paint};
use crate::craft::{Craft, Crafts};
use crate::hunt::Load;

/// A hull, its breaches with no ids.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptHull {
    pub points: i32,
    pub power: f32,
    pub water: Vec<f32>,
    /// The room, the place and the steps welded of each.
    pub breaches: Vec<(u8, Vec3, u32)>,
    pub shut: Shut,
    pub strain: i32,
    pub pumps: bool,
    #[serde(default)]
    pub out: bool,
}

/// What of a craft is not in `KeptCraft` itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptVessel {
    pub fits: Fits,
    pub look: Look,
    pub hull: KeptHull,
    pub lamps: bool,
    pub order: u8,
    pub dead: bool,
    /// The craft it is docked in, or the base and the piece of it, each by
    /// its place in the save's lists.
    pub docked: Option<KeptBerth>,
    /// What is on the line of a MARLIN's winch.
    #[serde(default)]
    pub load: Load,
    /// And in the tubes on her ball.
    #[serde(default)]
    pub tubes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeptBerth {
    Craft(usize),
    Pool(usize, usize),
}

/// A craft or a base by its place in the save's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeptHome {
    Craft(usize),
    Base(usize),
}

impl KeptHome {
    pub fn of(id: u32, crafts: &[&Craft], bases: &[Base]) -> Option<KeptHome> {
        let craft = crafts.iter().position(|craft| craft.id == id).map(KeptHome::Craft);
        craft.or_else(|| bases.iter().position(|base| base.id == id).map(KeptHome::Base))
    }

    pub fn id(self, crafts: &Crafts) -> Option<u32> {
        match self {
            KeptHome::Craft(at) => crafts.list.get(at).map(|craft| craft.id),
            KeptHome::Base(at) => crafts.bases.get(at).map(|base| base.id),
        }
    }
}

/// Where a diver was in the rooms or at the helm of something.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptPlace {
    pub home: KeptHome,
    pub pos: Vec3,
    pub heading: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptBase {
    pub frame: Frame,
    /// Each piece: what it is, its cell and its side.
    pub pieces: Vec<(Part, [i8; 3], u8)>,
    /// Those that stand alone: each one's place in that list, and its foot.
    #[serde(default)]
    pub alone: Vec<(usize, [i16; 3])>,
    pub hull: KeptHull,
    pub air: f32,
    pub trim: Paint,
}

impl KeptHull {
    pub fn of(hull: &Hull) -> KeptHull {
        KeptHull {
            points: hull.points,
            power: hull.power,
            water: hull.water.clone(),
            breaches: hull.breaches.iter().map(|b| (b.room, b.at, b.welded)).collect(),
            shut: hull.shut,
            strain: hull.strain,
            pumps: hull.pumps,
            out: hull.out,
        }
    }

    pub fn hull(self, ids: &mut Ids) -> Hull {
        Hull {
            points: self.points,
            power: self.power,
            water: self.water,
            breaches: (self.breaches.into_iter())
                .map(|(room, at, welded)| Breach { id: ids.next_id(), room, at, welded })
                .collect(),
            shut: self.shut,
            strain: self.strain,
            pumps: self.pumps,
            out: self.out,
        }
    }
}

impl KeptVessel {
    /// Of a craft of `kept`, the craft the save has, in its order.
    pub fn of(craft: &Craft, kept: &[&Craft], bases: &[Base]) -> KeptVessel {
        let docked = craft.docked.and_then(|host| match host {
            Host::Craft(id) => kept.iter().position(|c| c.id == id).map(KeptBerth::Craft),
            Host::Pool(piece) => piece_at(bases, piece).map(|(base, at)| KeptBerth::Pool(base, at)),
        });
        KeptVessel {
            fits: craft.fits.clone(),
            look: craft.look,
            hull: KeptHull::of(&craft.hull),
            lamps: craft.lamps,
            order: craft.order,
            dead: craft.dead,
            docked,
            load: craft.rig.as_ref().map_or(Load::Nothing, |rig| rig.load),
            tubes: craft.rig.as_ref().map_or(0, |rig| rig.tubes),
        }
    }

    /// Put it in the craft made for it. What it is docked in is put in by
    /// [`redock`], once all are made.
    pub fn put_in(self, craft: &mut Craft, ids: &mut Ids, tuning: &Tuning) -> Result<(), String> {
        if self.fits.class != craft.kind.class() {
            return Err(format!("the save has a {} fitted as another", craft.kind.title()));
        }
        craft.fits = self.fits.grown();
        craft.look = self.look;
        craft.hull = self.hull.hull(ids);
        craft.lamps = self.lamps;
        craft.order = self.order.min(crate::craft::drive::ORDERS.len() as u8 - 1);
        craft.dead = self.dead;
        if let Some(rig) = &mut craft.rig {
            rig.put_on(self.load, &tuning.marlin.hunt);
            rig.tubes = self.tubes.min(tuning.vessels.stats(&craft.fits).tubes);
        }
        // A tuning that has changed since does not make an old save wrong.
        let stats = craft.stats(tuning);
        craft.hull.points = craft.hull.points.min(stats.hull);
        craft.hull.power = craft.hull.power.min(stats.power);
        craft.torpedoes = craft.torpedoes.min(stats.torpedoes);
        Ok(())
    }
}

/// Where a piece of an id is: its base's place in the list, and its own.
pub fn piece_at(bases: &[Base], id: u32) -> Option<(usize, usize)> {
    bases.iter().enumerate().find_map(|(at, base)| {
        base.pieces.iter().position(|piece| piece.id == id).map(|piece| (at, piece))
    })
}

/// The id of the piece at a place [`piece_at`] gave.
pub fn piece_id(bases: &[Base], (base, piece): (usize, usize)) -> Option<u32> {
    bases.get(base)?.pieces.get(piece).map(|piece| piece.id)
}

/// Dock again each craft of the list that was.
pub fn redock(crafts: &mut Crafts, docked: &[Option<KeptBerth>]) {
    let ids: Vec<u32> = crafts.list.iter().map(|craft| craft.id).collect();
    for (at, berth) in docked.iter().enumerate() {
        let host = berth.and_then(|berth| match berth {
            KeptBerth::Craft(at) => ids.get(at).copied().map(Host::Craft),
            KeptBerth::Pool(base, piece) => piece_id(&crafts.bases, (base, piece)).map(Host::Pool),
        });
        crafts.list[at].docked = host;
    }
}

impl KeptBase {
    pub fn of(base: &Base) -> KeptBase {
        KeptBase {
            frame: base.frame,
            pieces: base.pieces.iter().map(|p| (p.part, p.cell, p.side)).collect(),
            alone: base.pieces.iter().enumerate().filter_map(|(at, p)| Some((at, p.alone?))).collect(),
            hull: KeptHull::of(&base.hull),
            air: base.air,
            trim: base.trim,
        }
    }

    pub fn base(self, ids: &mut Ids) -> Base {
        let id = ids.next_id();
        let foot = |at: usize| self.alone.iter().find(|(own, _)| *own == at).map(|(_, foot)| *foot);
        Base {
            id,
            frame: self.frame,
            pieces: (self.pieces.into_iter().enumerate())
                .map(|(at, (part, cell, side))| Piece { id: ids.next_id(), part, cell, side, alone: foot(at) })
                .collect(),
            hull: self.hull.hull(ids),
            air: self.air,
            trim: self.trim,
        }
    }
}
