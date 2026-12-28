//! Bases on the seabed, built by the crew a piece at a time.
//!
//! A base is a frame that does not move and a lattice of cells in it, each
//! [`CELL`] units a side and [`LEVEL`] high. [`parts`] is what there is to
//! build, [`build`] where a piece may go and what stands in its way, [`plan`]
//! the inside worked from the pieces, and [`draw`] how it looks. This file
//! holds the state and its step: strength, power, air and water, by the same
//! [`Hull`] a craft has.

pub mod build;
pub mod draw;
pub mod parts;
pub mod plan;
pub mod sentry;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::deck::Frame;
use crate::craft::fit::Stats;
use crate::craft::hull::{Hull, HullTuning, Load, Of, Woe};
use crate::craft::look::Paint;
use parts::{Goes, Part, PartTuning, PartTunings};

/// A cell of the lattice: its side, and from one floor to the next.
pub const CELL: f32 = 48.0;
pub const LEVEL: f32 = 26.0;

/// The bases' numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaseTuning {
    /// How far a builder reaches, and how near another base a new one is
    /// joined to it instead.
    pub reach: f32,
    pub apart: f32,
    /// How near a piece of a base what stands outside may be set by itself.
    #[serde(default = "near_since_v0_10")]
    pub near: f32,
    /// The most bases, the most pieces of one, and how many cells from its
    /// first a base goes, on the ground and up.
    pub most: usize,
    pub pieces: usize,
    pub wide: i8,
    pub tall: i8,
    /// How far over the ground a piece may stand on its legs.
    pub legs: f32,
    /// The points of a base with every part sound.
    pub points: i32,
    /// What a base with no parts to it bears, keeps and makes.
    pub bears: f32,
    pub keeps: f32,
    pub makes: f32,
    /// The seconds the air of one room lasts one diver, and the share of all
    /// the air a powered base makes a second.
    pub air_room: f32,
    pub air_makes: f32,
    /// How near a pool room a large sub is moored, lying stopped.
    pub moor: f32,
    pub sentry: sentry::SentryTuning,
    /// Every part's numbers.
    pub part: PartTunings,
}

fn near_since_v0_10() -> f32 {
    240.0
}

/// A part in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub id: u32,
    pub part: Part,
    /// Its cell, the least of them for one that fills more: along x, along y
    /// and the level.
    pub cell: [i8; 3],
    /// For what goes in a wall the side, and for what goes in a corner the
    /// corner, from 0 to 3.
    pub side: u8,
    /// Its foot, in whole units of the base's own frame, for what stands outside by
    /// itself: near the base, and on no cell.
    #[serde(default)]
    pub alone: Option<[i16; 3]>,
}

impl Piece {
    /// The middle of its floor, or its foot where it stands alone, in the base's own
    /// frame.
    pub fn foot(&self) -> Vec3 {
        match self.alone {
            Some([x, y, z]) => vec3(f32::from(x), f32::from(y), f32::from(z)),
            None => plan::middle(self.part, self.cell),
        }
    }

    /// The cells it fills. None for what goes in another's walls or corners, or stands
    /// alone.
    pub fn cells(&self) -> impl Iterator<Item = [i8; 3]> {
        let across = match self.part.goes() {
            Goes::Cell | Goes::Yard if self.alone.is_none() => self.part.across(),
            _ => 0,
        };
        let [x, y, level] = self.cell;
        (0..across).flat_map(move |i| (0..across).map(move |j| [x + i, y + j, level]))
    }

    pub fn fills(&self, cell: [i8; 3]) -> bool {
        self.cells().any(|own| own == cell)
    }

    /// Whether it has air inside.
    pub fn airy(&self) -> bool {
        self.part.goes() == Goes::Cell
    }
}

/// The middle of a cell's floor in the base's own frame.
pub fn cell_at(cell: [i8; 3]) -> Vec3 {
    vec3(
        f32::from(cell[0]) * CELL,
        f32::from(cell[1]) * CELL,
        f32::from(cell[2]) * LEVEL,
    )
}

/// A base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Base {
    pub id: u32,
    pub frame: Frame,
    pub pieces: Vec<Piece>,
    pub hull: Hull,
    /// The share of its air that is good, from 0 to 1.
    pub air: f32,
    pub trim: Paint,
}

/// What a base's parts add up to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sum {
    pub load: f32,
    pub bears: f32,
    pub makes: f32,
    pub takes: f32,
    pub keeps: f32,
}

impl Base {
    /// The pieces with air in them, in the order of the rooms of
    /// [`plan::inside`] and of the hull's water.
    pub fn airy(&self) -> impl Iterator<Item = &Piece> {
        self.pieces.iter().filter(|piece| piece.airy())
    }

    /// What fills a cell.
    pub fn at(&self, cell: [i8; 3]) -> Option<&Piece> {
        self.pieces.iter().find(|piece| piece.fills(cell))
    }

    pub fn has(&self, part: Part) -> bool {
        self.pieces.iter().any(|piece| piece.part == part)
    }

    /// Whether a room of one cell joins another piece on a side.
    pub fn joined(&self, piece: &Piece, side: usize) -> bool {
        let (_, way) = plan::SIDES[side % 4];
        let beside = [piece.cell[0] + way[0], piece.cell[1] + way[1], piece.cell[2]];
        self.at(beside).is_some_and(Piece::airy)
    }

    /// Whether an eye is in one of its rooms or passages. Where nothing is joined there
    /// is no passage but the sea, and an eye there has the lamps of the sea.
    pub fn within(&self, eye: Vec3) -> bool {
        let at = self.frame.to_local(eye);
        self.airy().any(|piece| {
            let middle = plan::middle(piece.part, piece.cell);
            let half = f32::from(piece.part.across()) * CELL / 2.0;
            let off = at - middle;
            // With what is over it there is no gap between them: one who climbs is never out.
            let level = off.z >= -2.0 && off.z <= plan::HIGH + 2.0;
            let inner = plan::half(piece.part) + 1.0;
            let (x, y) = (off.x.abs(), off.y.abs());
            let across = plan::TUBE_HALF;
            level
                && ((x < inner && y < inner)
                    || (x <= half && y < across && self.joined(piece, if off.x > 0.0 { 0 } else { 2 }))
                    || (y <= half && x < across && self.joined(piece, if off.y > 0.0 { 1 } else { 3 }))
                    || (piece.part == Part::DockPool && x <= half && y <= half))
        })
    }

    /// Whether one of its pieces stands over a place on the ground, or so near
    /// over it that what grows there would come through its floor.
    pub fn covers(&self, at: Vec3) -> bool {
        let at = self.frame.to_local(at);
        if at.ground().length() > CELL * 16.0 {
            return false;
        }
        self.pieces.iter().filter(|piece| matches!(piece.part.goes(), Goes::Cell | Goes::Yard)).any(|piece| {
            let off = at - piece.foot();
            let half = match piece.alone {
                Some(_) => piece.part.stands().0 + 3.0,
                None => f32::from(piece.part.across()) * CELL / 2.0 + 5.0,
            };
            off.x.abs() < half && off.y.abs() < half && off.z > -60.0 && off.z < LEVEL
        })
    }

    /// Whether what grows at `at`, so wide and so high, would come through the walls
    /// of its rooms.
    pub fn reached(&self, at: Vec3, wide: f32, high: f32) -> bool {
        let at = self.frame.to_local(at);
        self.airy().any(|piece| {
            let off = at - plan::middle(piece.part, piece.cell);
            let half = f32::from(piece.part.across()) * CELL / 2.0 - (CELL / 2.0 - plan::ROOM_HALF) + wide;
            off.x.abs() < half && off.y.abs() < half && off.z > -high && off.z < LEVEL
        })
    }

    /// Whether a ball at `at`, in the sea, is in one of its shells.
    pub fn holds(&self, at: Vec3, radius: f32) -> bool {
        let at = self.frame.to_local(at);
        self.pieces.iter().any(|piece| {
            if matches!(piece.part.goes(), Goes::Wall | Goes::Corner) {
                return false;
            }
            let off = at - piece.foot();
            let cell = f32::from(piece.part.across()) * CELL / 2.0;
            // Half its breadth, and its foot and its top.
            let (half, foot, top) = match piece.part {
                Part::Foundation => (cell, LEVEL - 6.0, LEVEL - 1.0),
                Part::Rig if piece.alone.is_some() => (20.0, -4.0, 26.0),
                Part::Turbine | Part::HeatTap | Part::Lamp | Part::Sentry => (piece.part.stands().0, 0.0, piece.part.stands().1),
                part => (plan::half(part) + 3.0, -4.0, plan::HIGH + 3.0),
            };
            if off.z < foot - radius || off.z > top + radius {
                return false;
            }
            let (x, y) = (off.x.abs(), off.y.abs());
            if x < half + radius && y < half + radius {
                return true;
            }
            // The joins to what is beside it.
            let across = plan::TUBE_HALF + 3.0 + radius;
            piece.airy()
                && ((x <= cell && y < across && self.joined(piece, if off.x > 0.0 { 0 } else { 2 }))
                    || (y <= cell && x < across && self.joined(piece, if off.y > 0.0 { 1 } else { 3 })))
        })
    }

    /// The piece of its lattice nearest a place in its own frame, by its middle, and how
    /// far that is. What stands alone is none.
    pub fn nearest(&self, at: Vec3) -> Option<(&Piece, f32)> {
        let far = |piece: &Piece| (piece.foot() - at).length();
        (self.pieces.iter().filter(|piece| piece.cells().next().is_some()))
            .map(|piece| (piece, far(piece)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// How deep its lowest floor lies. What stands alone bears no depth.
    pub fn depth(&self) -> f32 {
        let low = self.pieces.iter().filter(|piece| piece.alone.is_none()).map(|piece| piece.cell[2]).min().unwrap_or(0);
        -(self.frame.pos.z + f32::from(low) * LEVEL)
    }

    /// Its parts' numbers added up.
    pub fn sum(&self, tuning: &BaseTuning) -> Sum {
        let mut sum = Sum {
            load: 0.0,
            bears: tuning.bears,
            makes: tuning.makes,
            takes: 0.0,
            keeps: tuning.keeps,
        };
        for piece in &self.pieces {
            let part = part_of(tuning, piece.part);
            sum.load += part.load;
            sum.bears += part.bears;
            sum.makes += part.makes;
            sum.takes += part.takes;
            sum.keeps += part.keeps;
        }
        sum
    }

    /// Its numbers as a hull's: the depth it is rated for is where the load
    /// is all it bears.
    pub fn stats(&self, tuning: &BaseTuning) -> Stats {
        let sum = self.sum(tuning);
        Stats {
            speed: 0.0,
            lift: 0.0,
            hull: tuning.points,
            rated: 100.0 * sum.bears / sum.load.max(0.1),
            power: sum.keeps,
            makes: sum.makes,
            uses: 0.0,
            noise: 0.0,
            lamp: 0.0,
            sonar: 0.0,
            hold: 0,
            torpedoes: 0,
            tubes: 0,
        }
    }

    /// One step: strength, power, water and air. `divers` breathe inside, and
    /// `feeds` is the power a second docked subs draw.
    pub fn step(
        &mut self,
        (divers, feeds): (u32, f32),
        (tuning, hulls): (&BaseTuning, &HullTuning),
        ids: &mut Ids,
        tick: u32,
        woes: &mut Vec<Woe>,
    ) {
        if self.pieces.is_empty() {
            return;
        }
        let stats = self.stats(tuning);
        let inside = plan::inside(self);
        let deck = inside.deck();
        let load = Load {
            drive: 0.0,
            lamps: false,
            docked: false,
            depth: self.depth(),
            other: (self.sum(tuning).takes + feeds) * DT,
        };
        let of = Of {
            deck: &deck,
            stats: &stats,
            tuning: hulls,
        };
        self.hull.step(load, of, ids, tick, woes);
        // A sound base within its depth mends by itself, slowly.
        let sound = load.depth <= stats.rated && self.hull.breaches.is_empty();
        if sound && !self.hull.dark() && tick.is_multiple_of(hulls.mend_every.max(1) * 4) {
            self.hull.points = (self.hull.points + 1).min(stats.hull);
        }
        let rooms = deck.rooms.len().max(1) as f32;
        let made = if self.hull.dark() { 0.0 } else { tuning.air_makes };
        let used = divers as f32 / (tuning.air_room.max(1.0) * rooms);
        self.air = (self.air + (made - used) * DT).clamp(0.0, 1.0);
    }

    /// The first thing wrong with it.
    pub fn check(&self, tuning: &BaseTuning) -> Result<(), String> {
        let airy = self.airy().count();
        if self.hull.water.len() != airy {
            return Err(format!("base {}: water in {} rooms of {airy}", self.id, self.hull.water.len()));
        }
        for (index, piece) in self.pieces.iter().enumerate() {
            let twin = self.pieces[..index].iter().any(|other| {
                piece.cells().any(|cell| other.fills(cell))
                    || (piece.alone.is_some() && piece.alone == other.alone)
                    || (piece.part.goes() == other.part.goes()
                        && matches!(piece.part.goes(), Goes::Wall | Goes::Corner)
                        && (piece.cell, piece.side) == (other.cell, other.side))
            });
            if piece.alone.is_some() && !piece.part.stands_alone() {
                return Err(format!("base {}: a {} stands alone", self.id, piece.part.title()));
            }
            if twin {
                return Err(format!(
                    "base {}: {} {} stands where another does",
                    self.id,
                    piece.part.title(),
                    piece.id
                ));
            }
        }
        let inside = plan::inside(self);
        let deck = inside.deck();
        deck.check().map_err(|problem| format!("base {}: {problem}", self.id))?;
        (self.hull.check(&deck, &self.stats(tuning)))
            .map_err(|problem| format!("base {}: {problem}", self.id))
    }
}

/// A part's numbers; a part `tuning.toml` leaves out has none.
pub fn part_of(tuning: &BaseTuning, part: Part) -> PartTuning {
    tuning.part.get(&part).copied().unwrap_or_default()
}
