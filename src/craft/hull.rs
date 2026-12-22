//! A craft's hull: its points, its power, the water in its rooms, and the
//! breaches that let the water in.
//!
//! Damage opens breaches as it adds up. Water comes in by them, faster the
//! deeper, levels out through open doors and falls down ladders. Pumps drain
//! every room while there is power. A diver welds a breach from inside.
//! Under its rating the hull is crushed.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::deck::{Deck, Shut, is_shut};
use super::fit::Stats;

/// The hull's numbers, the same for every kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullTuning {
    /// What the large sub's thick plates turn of each bite.
    pub thick: i32,
    /// The damage that opens one more breach, and the most open at once.
    pub breach_every: i32,
    pub breach_most: usize,
    /// The cubic units of water a second through a breach at the surface, and
    /// how many units of depth let in as much again.
    pub leak: f32,
    pub leak_depth: f32,
    /// The cubic units a second the pumps drain, all rooms together, and the
    /// power a second they take.
    pub pump: f32,
    pub pump_uses: f32,
    /// The share of the difference between two rooms that an open door lets
    /// through a second.
    pub level: f32,
    /// The steps of welding a breach takes.
    pub weld: u32,
    /// The steps between two hits of the crush, and the units under the
    /// rating that make each hit one worse.
    pub crush_every: u32,
    pub crush_depth: f32,
    /// The share of water, by volume, past which a craft sinks.
    pub swamped: f32,
    /// The power a second the lamps take.
    pub lamp_uses: f32,
    /// The steps a point of hull takes to mend at a dock, and by hand from
    /// the damage panel, and the power each by hand takes.
    pub mend_every: u32,
    pub patch_every: u32,
    pub patch_uses: f32,
}

/// A hole in a wall.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Breach {
    pub id: u32,
    pub room: u8,
    /// Where it is, in the craft's own frame, on the inside of the wall.
    pub at: Vec3,
    /// The steps it has been welded for.
    pub welded: u32,
}

/// A hull's part of a craft.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hull {
    pub points: i32,
    pub power: f32,
    /// The share of each room that is water, from 0 to 1. None for a craft
    /// with no inside.
    pub water: Vec<f32>,
    pub breaches: Vec<Breach>,
    /// The doors that are shut, a bit each.
    pub shut: Shut,
    /// Damage since the last breach opened.
    pub strain: i32,
    pub pumps: bool,
    /// Whether the power ran out and has not come back to [`WAKES`] yet.
    pub out: bool,
}

/// The share of its power that a hull with none needs before its lamps and
/// its drive come back, so that they do not come and go.
pub const WAKES: f32 = 0.05;

/// The craft a hull is of: its inside, and its numbers as it is fitted.
#[derive(Clone, Copy, Debug)]
pub struct Of<'a> {
    pub deck: &'a Deck<'a>,
    pub stats: &'a Stats,
    pub tuning: &'a HullTuning,
}

/// What the hull was asked to do in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Load {
    /// The share of full speed the drive is asked for, from 0 to 1.
    pub drive: f32,
    pub lamps: bool,
    /// Whether a dock feeds and mends it.
    pub docked: bool,
    /// How deep it is, in units.
    pub depth: f32,
    /// Power taken by other things this step.
    pub other: f32,
}

/// What came of a hit or a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Woe {
    /// A breach opened in this room.
    Breached { room: u8 },
    /// The hull was crushed by this much.
    Crushed { damage: i32 },
    /// The hull's last point is gone.
    Wrecked,
    /// The power ran out.
    Dark,
}

impl Hull {
    /// Whole, dry and charged.
    pub fn whole(stats: &Stats, rooms: usize) -> Hull {
        Hull {
            points: stats.hull,
            power: stats.power,
            water: vec![0.0; rooms],
            breaches: Vec::new(),
            shut: 0,
            strain: 0,
            pumps: true,
            out: false,
        }
    }

    pub fn wrecked(&self) -> bool {
        self.points <= 0
    }

    pub fn dark(&self) -> bool {
        self.out
    }

    /// The share of the whole inside that is water, by volume.
    pub fn flooded(&self, deck: &Deck) -> f32 {
        let (mut water, mut air) = (0.0, 0.0);
        for (room, share) in deck.rooms.iter().zip(&self.water) {
            water += share * room.volume();
            air += room.volume();
        }
        if air > 0.0 { water / air } else { 0.0 }
    }

    /// The height the water stands at in a room, in the craft's own frame.
    pub fn water_at(&self, deck: &Deck, room: usize) -> f32 {
        let share = self.water.get(room).copied().unwrap_or(0.0);
        let room = &deck.rooms[room];
        room.floor + (room.ceiling - room.floor) * share
    }

    /// Damage at `at`, a place in the craft's own frame. A breach opens in the
    /// room nearest it as damage adds up, on the wall on that side.
    pub fn hit(
        &mut self,
        damage: i32,
        at: Vec3,
        of: Of,
        ids: &mut Ids,
        woes: &mut Vec<Woe>,
    ) {
        let Of { deck, tuning, .. } = of;
        if damage <= 0 || self.wrecked() {
            return;
        }
        self.points = (self.points - damage).max(0);
        self.strain += damage;
        if self.wrecked() {
            woes.push(Woe::Wrecked);
        }
        while self.strain >= tuning.breach_every.max(1) {
            self.strain -= tuning.breach_every.max(1);
            if self.water.is_empty() || self.breaches.len() >= tuning.breach_most {
                continue;
            }
            let id = ids.next_id();
            let (room, at) = wall_near(deck, at, id);
            self.breaches.push(Breach {
                id,
                room,
                at,
                welded: 0,
            });
            woes.push(Woe::Breached { room });
        }
    }

    /// The breach nearest a diver at `feet` within `reach`, by its id.
    pub fn breach_near(&self, feet: Vec3, reach: f32) -> Option<u32> {
        let mut best: Option<(u32, f32)> = None;
        for breach in &self.breaches {
            // By the ground: a diver reaches up and down a wall.
            let far = (breach.at - feet).ground().length();
            let level = breach.at.z >= feet.z - 1.0 && breach.at.z <= feet.z + 24.0;
            if level && far <= reach && best.is_none_or(|(_, least)| far < least) {
                best = Some((breach.id, far));
            }
        }
        best.map(|(id, _)| id)
    }

    /// One step of welding a breach. Whether that closed it.
    pub fn weld(&mut self, id: u32, tuning: &HullTuning) -> bool {
        let Some(at) = self.breaches.iter().position(|breach| breach.id == id) else {
            return false;
        };
        self.breaches[at].welded += 1;
        if self.breaches[at].welded < tuning.weld {
            return false;
        }
        self.breaches.remove(at);
        true
    }

    /// One step of the hull's own: power made and used, the crush, and the
    /// water. The share of its drive it has power for.
    pub fn step(
        &mut self,
        load: Load,
        of: Of,
        ids: &mut Ids,
        tick: u32,
        woes: &mut Vec<Woe>,
    ) -> f32 {
        let Of { deck, stats, tuning } = of;
        // Power.
        let lit = !self.dark();
        // With none left, what draws it is off.
        let mut uses = if lit { load.other / DT } else { 0.0 };
        if lit {
            uses += stats.uses * load.drive.clamp(0.0, 1.0);
        }
        if load.lamps && lit {
            uses += tuning.lamp_uses;
        }
        let wet = self.water.iter().any(|share| *share > 0.0);
        let pumping = self.pumps && wet && lit;
        if pumping {
            uses += tuning.pump_uses;
        }
        // A dock feeds a craft full in half a minute.
        let makes = stats.makes + if load.docked { stats.power / 30.0 } else { 0.0 };
        self.power = (self.power + (makes - uses) * DT).clamp(0.0, stats.power);
        if self.power <= 0.0 && lit {
            self.out = true;
            woes.push(Woe::Dark);
        } else if self.power >= stats.power * WAKES {
            self.out = false;
        }

        // The crush, spread along the hull by the step it falls on.
        let under = load.depth - stats.rated;
        if under > 0.0 && !self.wrecked() && tick.is_multiple_of(tuning.crush_every.max(1)) {
            let damage = 1 + (under / tuning.crush_depth.max(1.0)) as i32;
            let turn = trig::sin_cos((tick / tuning.crush_every.max(1)) as f32 * 2.4);
            let at = vec3(turn.1 * 120.0, turn.0 * 40.0, 0.0);
            woes.push(Woe::Crushed { damage });
            self.hit(damage, at, of, ids, woes);
        }

        if load.docked && self.breaches.is_empty() && tick.is_multiple_of(tuning.mend_every.max(1))
        {
            self.points = (self.points + 1).min(stats.hull);
        }
        self.points = self.points.min(stats.hull);

        if !self.water.is_empty() {
            self.flow(load.depth, pumping, deck, tuning);
        }
        if self.dark() { 0.0 } else { 1.0 }
    }

    /// The water: in by the breaches, level through open doors, down the
    /// ladders, out by the pumps.
    fn flow(&mut self, depth: f32, pumping: bool, deck: &Deck, tuning: &HullTuning) {
        let leak = tuning.leak * (1.0 + depth.max(0.0) / tuning.leak_depth.max(1.0)) * DT;
        for breach in &self.breaches {
            let room = breach.room as usize;
            self.water[room] += leak / deck.rooms[room].volume();
        }
        if pumping {
            let wet: f32 = (deck.rooms.iter().zip(&self.water))
                .map(|(room, share)| room.volume() * share.min(1.0))
                .sum();
            let drained = (tuning.pump * DT / wet.max(1.0)).min(1.0);
            for share in &mut self.water {
                *share -= *share * drained;
            }
        }
        for (index, door) in deck.doors.iter().enumerate() {
            if is_shut(self.shut, index) {
                continue;
            }
            let (a, b) = door.rooms;
            let (high_a, high_b) = (self.water_at(deck, a), self.water_at(deck, b));
            // As much as brings the two half way to level, by the smaller.
            let (big_a, big_b) = (deck.rooms[a].volume(), deck.rooms[b].volume());
            let tall = deck.rooms[a].ceiling - deck.rooms[a].floor;
            let moved = (high_a - high_b) / tall.max(1.0) * tuning.level * DT * big_a.min(big_b);
            self.water[a] -= moved / big_a;
            self.water[b] += moved / big_b;
        }
        for ladder in deck.ladders {
            let (low, high) = ladder.rooms;
            let (big_low, big_high) = (deck.rooms[low].volume(), deck.rooms[high].volume());
            let room = (1.0 - self.water[low]).max(0.0) * big_low;
            let falls = (self.water[high] * big_high * tuning.level * 2.0 * DT).min(room);
            self.water[high] -= falls / big_high;
            self.water[low] += falls / big_low;
            // What a full room is given goes up the ladder.
            let over = (self.water[low] - 1.0).max(0.0) * big_low;
            self.water[low] -= over / big_low;
            self.water[high] += over / big_high;
        }
        for share in &mut self.water {
            // A film too thin to see is dry, so a hull does come dry.
            *share = if *share < 0.0005 && self.breaches.is_empty() {
                0.0
            } else {
                share.clamp(0.0, 1.0)
            };
        }
    }

    /// The first thing wrong with it.
    pub fn check(&self, deck: &Deck, stats: &Stats) -> Result<(), String> {
        if !(0..=stats.hull).contains(&self.points) {
            return Err(format!("{} points of {}", self.points, stats.hull));
        }
        if !(0.0..=stats.power).contains(&self.power) {
            return Err(format!("{} power of {}", self.power, stats.power));
        }
        if self.water.len() != deck.rooms.len() && !self.water.is_empty() {
            return Err(format!(
                "water in {} rooms of {}",
                self.water.len(),
                deck.rooms.len()
            ));
        }
        if let Some(room) = (self.water.iter()).position(|share| !(0.0..=1.0).contains(share)) {
            return Err(format!("room {room} is {} water", self.water[room]));
        }
        if let Some(breach) =
            (self.breaches.iter()).find(|breach| breach.room as usize >= self.water.len())
        {
            return Err(format!("breach {} is in no room", breach.id));
        }
        Ok(())
    }
}

/// The room nearest a place on the hull, and a spot for a breach on its outer
/// wall on that side, moved along the wall by `salt` so that two hits on one
/// place open two holes a diver can tell apart.
fn wall_near(deck: &Deck, at: Vec3, salt: u32) -> (u8, Vec3) {
    let mut best = (0, f32::MAX);
    for (index, room) in deck.rooms.iter().enumerate() {
        let near = vec3(
            at.x.clamp(room.x.0, room.x.1),
            at.y.clamp(room.y.0, room.y.1),
            at.z.clamp(room.floor, room.ceiling),
        );
        let far = (near - at).length();
        if far < best.1 {
            best = (index, far);
        }
    }
    let room = &deck.rooms[best.0];
    let along = (salt * 37 % 100) as f32 / 100.0;
    let long = room.x.1 - room.x.0;
    let near = at.x.clamp(room.x.0, room.x.1);
    let x = (near + (along - 0.5) * 30.0).clamp(room.x.0 + long * 0.1, room.x.1 - long * 0.1);
    let y = if at.y < (room.y.0 + room.y.1) / 2.0 {
        room.y.0
    } else {
        room.y.1
    };
    let z = room.floor + 4.0 + (salt * 53 % 11) as f32;
    (best.0 as u8, vec3(x, y, z))
}
