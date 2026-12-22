//! The sentry: a gun on a mast outside a base that shoots what hunts near it,
//! by itself, on the base's power.
//!
//! It keeps nothing: when it shoots is worked from the step and its piece's
//! id. A bolt is kept for as long as it shows.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::parts::Part;
use super::{Base, cell_at};
use crate::Event;
use crate::arms;
use crate::life::{Life, Mood};
use crate::seabed;
use crate::pieces;
use crate::water;
use crate::ways::{pointing, unit};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentryTuning {
    /// How far it shoots, the steps between two shots, the hits each takes
    /// and the power.
    pub reach: f32,
    pub wait: u32,
    pub damage: i32,
    pub uses: f32,
}

/// A shot on its way, which strikes as it leaves.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bolt {
    /// The sentry's piece.
    pub from: u32,
    pub at: Vec3,
    pub to: Vec3,
    pub born: u32,
}

/// The steps a bolt is kept, and shows for: it is where the gun still looks.
const KEPT: u32 = 90;
const SHOWS: u32 = 7;

/// How high its gun turns over its cell's floor.
const GUN: f32 = 22.0;

fn gun(base: &Base, cell: [i8; 3]) -> Vec3 {
    base.frame.to_world(cell_at(cell) + vec3(0.0, 0.0, GUN))
}

/// One step of a base's sentries. How many creatures they killed.
pub fn step(base: &mut Base, life: &mut Life, bolts: &mut Vec<Bolt>, tick: u32, tuning: &SentryTuning, events: &mut Vec<Event>) -> u32 {
    let mut killed = 0;
    let guns: Vec<(u32, Vec3)> = (base.pieces.iter())
        .filter(|piece| piece.part == Part::Sentry)
        .map(|piece| (piece.id, gun(base, piece.cell)))
        .collect();
    for (id, at) in guns {
        let ready = tick.wrapping_add(id * 17).is_multiple_of(tuning.wait.max(1));
        if !ready || base.hull.dark() || base.hull.power < tuning.uses {
            continue;
        }
        let far = |pos: Vec3| (pos - at).length();
        let target = (life.creatures.iter_mut())
            // What hunts now, and what would, nearer.
            .filter(|creature| {
                let reach = if creature.hunting() { tuning.reach } else { tuning.reach * 0.6 };
                creature.kind.hunts() && far(creature.pos) < reach
            })
            .filter(|creature| !seabed::floor_between(at, creature.pos))
            .min_by(|a, b| far(a.pos).total_cmp(&far(b.pos)));
        let Some(creature) = target else {
            continue;
        };
        base.hull.power -= tuning.uses;
        creature.hp -= tuning.damage;
        creature.mood = Mood::Recoil { steps: 30 };
        bolts.push(Bolt { from: id, at, to: creature.pos, born: tick });
        killed += arms::hurt(creature, events);
    }
    if killed > 0 {
        life.creatures.retain(|creature| creature.hp > 0);
    }
    killed
}

/// Forget the bolts that are over.
pub fn step_bolts(bolts: &mut Vec<Bolt>, tick: u32) {
    bolts.retain(|bolt| tick.wrapping_sub(bolt.born) < KEPT);
}

/// The guns' heads, each toward what it shot last or slowly round, and the
/// bolts.
pub fn draw(d: &mut DrawList, bases: &[Base], bolts: &[Bolt], eye: Vec3, reach: f32, tick: u32) {
    for base in bases {
        for piece in base.pieces.iter().filter(|piece| piece.part == Part::Sentry) {
            let at = gun(base, piece.cell);
            if (at - eye).length() > reach + 20.0 {
                continue;
            }
            let last = bolts.iter().rev().find(|bolt| bolt.from == piece.id);
            let (heading, tilt) = match last {
                Some(bolt) => crate::ways::heading_tilt(bolt.to - at),
                None => {
                    let turn = tick.wrapping_add(piece.id * 97) % 1200;
                    let (sin, _) = trig::sin_cos(turn as f32 / 1200.0 * std::f32::consts::TAU);
                    (base.frame.heading + sin * 2.2, 0.0)
                }
            };
            let kick = last.map_or(0.0, |bolt| {
                (1.0 - tick.wrapping_sub(bolt.born) as f32 / SHOWS as f32).max(0.0) * 2.5
            });
            let turn = pointing(heading, tilt);
            let shine = if base.hull.dark() { 0.0 } else { water::shine(at, eye, reach) };
            pieces::solid(d, "base_sentry_head", at + turn.apply(vec3(-kick, 0.0, 0.0)), shine)
                .orient(turn)
                .tag("base", piece.id);
        }
    }
    for bolt in bolts {
        let age = tick.wrapping_sub(bolt.born);
        if age >= SHOWS {
            continue;
        }
        let way = unit(bolt.to - bolt.at);
        let long = (bolt.to - bolt.at).length();
        // A line of light that thins from the gun outward.
        let thin = 1.6 * (1.0 - age as f32 / SHOWS as f32);
        let from = long * age as f32 / SHOWS as f32 * 0.6 + 12.0;
        let middle = bolt.at + way * ((from + long) * 0.5);
        let (heading, tilt) = crate::ways::heading_tilt(way);
        d.block(middle, vec3((long - from).max(1.0), thin, thin), Color::hex(0xff_e2_8a))
            .orient(pointing(heading, tilt))
            .shine(water::shine(bolt.at, eye, reach))
            .no_shadow()
            .tag("bolt", bolt.from);
    }
}
