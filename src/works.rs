//! What works by itself on the seabed: extractors, turrets, and the rig of a base.
//!
//! An *extractor* stands over a node of ore and cuts for as long as it is on, at
//! about a diver's own pace, and keeps what it cuts till somebody comes for it. A
//! *rig* is the large one: a part of a base, it cuts every node near it at once, on
//! the base's power, and what it cuts is in the stores. Neither uses its nodes up:
//! they go deeper than a hand does.
//!
//! What pays for that is the hum. While one cuts, waves of hunters are sent at it,
//! [`Life::send_wave`], each larger than the last and the harder the deeper; the crew
//! says when it is enough, by turning it off. Off, the hum dies away and the waves
//! grow small again. With nobody near it stands still: it works for a crew that
//! holds the ground, and not for one that is away.
//!
//! A *turret* is a gun that one diver sets on the floor, with no base: it shoots as
//! a base's sentry does, but its shots run out, and plate from the stores loads it.
//!
//! All of them can be bitten till they break, and mended by hand. They stand among
//! the crafts, `Crafts::works`, since a diver may not swim through them.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::base::Base;
use crate::base::build::{Ghost, Sight, Why, off_sight};
use crate::base::parts::Part;
use crate::base::sentry::{self, SentryTuning};
use crate::craft::deck::Frame;
use crate::craft::{CraftKind, grampus};
use crate::crew::Prompt;
use crate::life::{Prey, Quarry};
use crate::seabed::{self, Ore, Stands, all_spots};
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::vessels::kept::{piece_at, piece_id};
use crate::ways::{between, heading_tilt, pointing, unit, wrapped};
use crate::{Event, Place3, World, pieces, water};

/// The numbers of all of it, `[works]` of `tuning.toml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorksTuning {
    /// The most extractors the crew has out, and the most turrets.
    pub most: usize,
    pub most_turrets: usize,
    /// How near one of the crew has to be for an extractor to work.
    pub near: f32,
    /// How near a diver works one, and how near a sub's hull its hose reaches.
    pub reach: f32,
    pub hose: f32,
    /// The pieces an extractor keeps.
    pub holds: u32,
    /// The steps an extractor takes to a piece of each ore.
    pub ore: BTreeMap<Ore, u32>,
    /// The nodes a rig cuts at the most, how far off, and how much of an
    /// extractor's pace it has at each.
    pub rig_ores: usize,
    pub rig_reach: f32,
    pub rig_share: f32,
    /// The power a second it takes of its base while it is on.
    pub rig_uses: f32,
    /// The bites each takes, and the steps a hand takes to mend a point.
    pub extractor_hp: i32,
    pub turret_hp: i32,
    pub rig_hp: i32,
    pub mend: u32,
    /// The steps of humming to the first wave, from each to the next, and those of
    /// quiet after which the next is one less.
    pub first: u32,
    pub every: u32,
    pub forgets: u32,
    /// The hits the first wave takes, those each after it takes more, and the wave
    /// from which on they grow no more.
    pub strength: f32,
    pub grows: f32,
    pub worst: u32,
    /// The depth that brings as much again, how many times as much a rig brings,
    /// and what each of the crew near but the first brings, of what one does.
    pub deep: f32,
    pub rig_brings: f32,
    pub crowd: f32,
    /// A turret's gun, the shots it holds, and those one plate makes.
    pub turret: SentryTuning,
    pub shots: u32,
    pub plate_shots: u32,
}

/// Today's, for a shared world made before there was any.
pub(crate) fn since_v0_9() -> WorksTuning {
    crate::Tuning::default().works
}

/// An extractor, or the rig of a base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drill {
    pub id: u32,
    /// The piece of a base that it is, for a rig.
    pub rig: Option<u32>,
    /// Its foot, and the way it stands.
    pub at: Vec3,
    pub heading: f32,
    /// The nodes it cuts, by their spots.
    pub spots: Vec<u32>,
    pub on: bool,
    /// The pieces it has cut, whose turn it is by them, and how far it is with the
    /// next: a thousandth of a step at a time.
    pub pieces: u32,
    pub cut: u32,
    pub held: Stock,
    pub hp: i32,
    /// The steps of humming since the last wave, and how many have come of late.
    pub hum: u32,
    pub waves: u32,
}

/// A gun that stands by itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turret {
    pub id: u32,
    pub at: Vec3,
    pub heading: f32,
    pub shots: u32,
    pub hp: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Works {
    pub drills: Vec<Drill>,
    pub turrets: Vec<Turret>,
}

/// What happens to one of them. `works` is its id.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "does", rename_all = "snake_case")]
pub enum WorksEvent {
    Started { member: u8, works: u32, at: Place3 },
    Stopped { works: u32, at: Place3 },
    /// It holds all it can, and stands still.
    Full { works: u32, at: Place3 },
    /// Hunters were sent at it: how many, and which wave it is.
    Wave { works: u32, wave: u32, came: u32, at: Place3 },
    /// The load, or a part of it, went to a diver or a craft.
    Hauled { works: u32, pieces: u32, at: Place3 },
    Broke { works: u32, at: Place3 },
    Mended { member: u8, works: u32, at: Place3 },
    Loaded { member: u8, works: u32, at: Place3 },
}

impl WorksEvent {
    pub fn at(&self) -> Place3 {
        use WorksEvent as E;
        match *self {
            E::Started { at, .. }
            | E::Stopped { at, .. }
            | E::Full { at, .. }
            | E::Wave { at, .. }
            | E::Hauled { at, .. }
            | E::Broke { at, .. }
            | E::Mended { at, .. }
            | E::Loaded { at, .. } => at,
        }
    }

    pub fn sound(&self) -> &'static str {
        use WorksEvent as E;
        match self {
            E::Started { .. } | E::Mended { .. } => "drill_up",
            E::Stopped { .. } | E::Full { .. } => "drill_down",
            E::Wave { .. } => "wave_horn",
            E::Hauled { .. } => "banked",
            E::Broke { .. } => "breach",
            E::Loaded { .. } => "place",
        }
    }
}

/// What a hand does to one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Start,
    Stop,
    Take,
    Load,
    /// Held.
    Mend,
}

impl Work {
    pub const fn words(self) -> &'static str {
        match self {
            Work::Start => "start the extractor",
            Work::Stop => "stop the extractor",
            Work::Take => "take the ore",
            Work::Load => "load the turret with plate",
            Work::Mend => "hold: mend it",
        }
    }
}

/// How high and how wide an extractor and a turret stand, as what stops a diver.
pub(crate) const TALL: f32 = 34.0;
pub(crate) const WIDE: f32 = 8.0;
pub(crate) const TURRET_TALL: f32 = 18.0;
pub(crate) const TURRET_WIDE: f32 = 4.0;
/// How high its gun turns, and how high the middle of an extractor is.
const GUN: f32 = 15.0;
const MIDDLE: f32 = 17.0;
/// How near two of them stand at the least.
const APART: f32 = 22.0;
/// The share of what it can take under which a hand mends first of all.
const HURT: f32 = 0.6;
/// The steps between two pieces that go up a hose.
const HOSE_EVERY: u32 = 8;
/// So many of the last wave still about, and the next one waits for them.
const CROWDED: usize = 10;

impl Drill {
    pub fn is_rig(&self) -> bool {
        self.rig.is_some()
    }

    pub fn name(&self) -> &'static str {
        if self.is_rig() { "drill rig" } else { "extractor" }
    }

    pub fn broken(&self) -> bool {
        self.hp <= 0
    }

    pub fn most_hp(&self, tuning: &WorksTuning) -> i32 {
        if self.is_rig() { tuning.rig_hp } else { tuning.extractor_hp }
    }

    /// The middle of it, which is what bites go for and a hand reaches for.
    pub fn middle(&self) -> Vec3 {
        self.at + vec3(0.0, 0.0, if self.is_rig() { 13.0 } else { MIDDLE })
    }

    /// The ore it cuts now: its nodes take turns.
    pub fn ore(&self) -> Option<Ore> {
        let spot = self.spots.get(self.pieces as usize % self.spots.len().max(1))?;
        ore_of(*spot)
    }

    /// The pieces it keeps yet.
    pub fn load(&self) -> u32 {
        self.held.lines().map(|(_, count)| count).sum()
    }

    /// The steps to its next wave while it hums.
    pub fn next_wave(&self, tuning: &WorksTuning) -> u32 {
        let wait = if self.waves == 0 { tuning.first } else { tuning.every };
        wait.saturating_sub(self.hum)
    }

    /// The hits its next wave takes, with so many of the crew near.
    pub fn strength(&self, crew: u32, tuning: &WorksTuning) -> u32 {
        let wave = self.waves.min(tuning.worst) as f32;
        let deep = 1.0 + (-self.at.z).max(0.0) / tuning.deep.max(1.0);
        let size = if self.is_rig() { tuning.rig_brings } else { 1.0 };
        let crowd = 1.0 + tuning.crowd * crew.saturating_sub(1) as f32;
        ((tuning.strength + tuning.grows * wave) * deep * size * crowd).round().max(1.0) as u32
    }

    /// The thousandths of a step it does in one.
    fn pace(&self, tuning: &WorksTuning) -> u32 {
        if self.is_rig() { (tuning.rig_share * 1000.0 * self.spots.len() as f32) as u32 } else { 1000 }
    }

    /// The pieces a minute it cuts.
    pub fn a_minute(&self, tuning: &WorksTuning) -> f32 {
        let steps = |spot: &u32| ore_of(*spot).map_or(0, |ore| ore_steps(tuning, ore)) as f32;
        let round: f32 = self.spots.iter().map(steps).sum();
        3600.0 * self.spots.len() as f32 / round.max(1.0) * self.pace(tuning) as f32 / 1000.0
    }
}

/// The ore of a node that a drill can stand on: no loose thing, and no torn hull.
fn ore_of(spot: u32) -> Option<Ore> {
    match all_spots().get(spot as usize)?.stands {
        Stands::Node(ore) => Some(ore),
        _ => None,
    }
}

/// Whether there is water enough over a node for an extractor to stand on it.
pub fn deep_enough(node: Vec3) -> bool {
    node.z + TALL < -2.0
}

/// The node whose foot is at a place.
fn node_at(at: Vec3) -> Option<u32> {
    (seabed::spots_near(at.ground(), 4.0)).find(|(id, spot)| ore_of(*id).is_some() && (spot.pos() - at).length() < 1.0).map(|(id, _)| id)
}

fn ore_steps(tuning: &WorksTuning, ore: Ore) -> u32 {
    tuning.ore.get(&ore).copied().unwrap_or(600).max(1)
}

impl Works {
    pub fn drill(&self, id: u32) -> Option<&Drill> {
        self.drills.iter().find(|drill| drill.id == id)
    }

    /// Whether a ball is in one that stands by itself. A rig is a part of its base.
    pub fn holds(&self, at: Vec3, radius: f32) -> bool {
        let inside = |foot: Vec3, wide: f32, tall: f32| {
            (at - foot).ground().length() < wide + radius && at.z > foot.z - radius && at.z < foot.z + tall + radius
        };
        self.drills.iter().any(|drill| !drill.is_rig() && inside(drill.at, WIDE, TALL))
            || self.turrets.iter().any(|turret| inside(turret.at, TURRET_WIDE, TURRET_TALL))
    }

    /// Whether a node has one on it.
    pub fn taken(&self, spot: u32) -> bool {
        self.drills.iter().any(|drill| drill.spots.contains(&spot))
    }

    /// The nodes a rig at a place would cut: the nearest that no other has, by the
    /// ground, and not far over it or under it.
    pub fn rig_spots(&self, at: Vec3, tuning: &WorksTuning) -> Vec<u32> {
        let far = |spot: &seabed::Spot| (spot.pos() - at).ground().length();
        let mut near: Vec<(f32, u32)> = seabed::spots_near(at.ground(), tuning.rig_reach)
            .filter(|(id, spot)| matches!(spot.stands, Stands::Node(_)) && far(spot) <= tuning.rig_reach && !self.taken(*id))
            .filter(|(_, spot)| (spot.pos().z - at.z).abs() < tuning.rig_reach)
            .map(|(id, spot)| (far(spot), id))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(tuning.rig_ores);
        near.into_iter().map(|(_, id)| id).collect()
    }

    /// Give each rig that is built its works, and forget those that are taken away.
    fn tie(&mut self, bases: &[Base], ids: &mut Ids, tuning: &WorksTuning) {
        self.drills.retain(|drill| drill.rig.is_none_or(|piece| piece_at(bases, piece).is_some()));
        for base in bases {
            for piece in base.pieces.iter().filter(|piece| piece.part == Part::Rig) {
                if self.drills.iter().any(|drill| drill.rig == Some(piece.id)) {
                    continue;
                }
                let at = base.frame.to_world(piece.foot());
                let spots = self.rig_spots(at, tuning);
                self.drills.push(Drill { rig: Some(piece.id), ..drill(ids.next_id(), at, base.frame.heading, spots, tuning.rig_hp) });
            }
        }
    }

    /// The one a hand at `at` works, which looks along `way`: the nearest in reach,
    /// and one before them first.
    fn in_hand(&self, at: Vec3, way: Vec3, reach: f32) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        let drills = self.drills.iter().map(|drill| {
            // Anywhere along it, and a rig fills its cell.
            let (foot, tall, wide) = if drill.is_rig() { (drill.at, 26.0, 18.0) } else { (drill.at, TALL, WIDE) };
            (drill.id, foot, tall, wide)
        });
        let turrets = self.turrets.iter().map(|turret| (turret.id, turret.at, TURRET_TALL, TURRET_WIDE));
        for (id, foot, tall, wide) in drills.chain(turrets) {
            let hold = vec3(foot.x, foot.y, at.z.clamp(foot.z, foot.z + tall));
            let far = ((hold - at).length() - wide).max(0.0);
            let rank = far - unit(hold - at).dot(way) * 6.0;
            if far <= reach && best.is_none_or(|(least, _)| rank < least) {
                best = Some((rank, id));
            }
        }
        best.map(|(_, id)| id)
    }

    /// What of it a creature may bite: what hums, what is not broken, and turrets.
    pub(crate) fn prey(&self) -> impl Iterator<Item = Prey> {
        let drills = (self.drills.iter())
            .filter(|drill| drill.on && !drill.broken())
            .map(|drill| Prey { who: Quarry::Works(drill.id), pos: drill.middle(), radius: if drill.is_rig() { 22.0 } else { 11.0 } });
        let turrets = (self.turrets.iter())
            .filter(|turret| turret.hp > 0)
            .map(|turret| Prey { who: Quarry::Works(turret.id), pos: turret.at + vec3(0.0, 0.0, 10.0), radius: 7.0 });
        drills.chain(turrets)
    }

    /// Whether what [`World::check_invariants`] holds is so.
    pub(crate) fn check(&self, tuning: &WorksTuning) -> Result<(), String> {
        for drill in &self.drills {
            let wrong = !drill.at.is_finite()
                || drill.hp > drill.most_hp(tuning)
                || (!drill.is_rig() && drill.load() > tuning.holds)
                || (drill.on && drill.broken())
                || (drill.on && drill.spots.is_empty());
            if wrong {
                return Err(format!("the {} {} is wrong: {drill:?}", drill.name(), drill.id));
            }
        }
        if self.turrets.iter().any(|turret| turret.shots > tuning.shots || turret.hp > tuning.turret_hp) {
            return Err("a turret has more than it holds".into());
        }
        Ok(())
    }
}

fn drill(id: u32, at: Vec3, heading: f32, spots: Vec<u32>, hp: i32) -> Drill {
    Drill {
        id,
        rig: None,
        at,
        heading,
        spots,
        on: false,
        pieces: 0,
        cut: 0,
        held: Stock::new(),
        hp,
        hum: 0,
        waves: 0,
    }
}

/// Where a wind comes from, in a word, by the way there: north is up on the chart.
pub(crate) fn wind(way: Vec2) -> &'static str {
    const WINDS: [&str; 8] = ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"];
    let eighth = (trig::atan2(way.y, way.x) / TAU * 8.0).round() as i32;
    WINDS[eighth.rem_euclid(8) as usize]
}

impl World {
    /// How many of the crew are near enough a drill for it to work, and to be what
    /// comes for it.
    pub fn near_works(&self, at: Vec3) -> u32 {
        let near = self.tuning.works.near;
        self.crew.here().iter().filter(|&&member| (self.body(member) - at).length() < near).count() as u32
    }

    /// Whether a drill cuts at this step: it is on, somebody is near, and a rig has
    /// the power.
    pub fn drills_now(&self, drill: &Drill) -> bool {
        let lit = drill.rig.is_none_or(|piece| {
            let base = self.crafts.bases.iter().find(|base| base.pieces.iter().any(|own| own.id == piece));
            base.is_some_and(|base| !base.hull.dark())
        });
        drill.on && !drill.broken() && lit && self.near_works(drill.at) > 0
    }

    /// The power a second the rigs of a base take of it now.
    pub(crate) fn rigs_take(&self, base: u32) -> f32 {
        let of = |drill: &&Drill| drill.rig.is_some_and(|piece| self.crafts.base(base).is_some_and(|base| base.pieces.iter().any(|own| own.id == piece)));
        self.crafts.works.drills.iter().filter(of).filter(|drill| self.drills_now(drill)).count() as f32 * self.tuning.works.rig_uses
    }

    /// One step of all of it: what is cut, what comes for it, and what is shot.
    pub(crate) fn step_works(&mut self, events: &mut Vec<Event>) {
        let tuning = self.tuning.works.clone();
        {
            let World { crafts, ids, .. } = self;
            crafts.works.tie(&crafts.bases, ids, &tuning);
        }
        for index in 0..self.crafts.works.drills.len() {
            let working = self.drills_now(&self.crafts.works.drills[index]);
            if working {
                self.drill_on(index, &tuning, events);
            } else {
                let drill = &mut self.crafts.works.drills[index];
                // One that is on with nobody near waits as it is.
                if !drill.on {
                    (drill.hum, drill.waves) = match (drill.hum, drill.waves) {
                        (0, 0) => (0, 0),
                        (0, waves) => (tuning.forgets, waves - 1),
                        (hum, waves) => (hum - 1, waves),
                    };
                }
            }
            self.hose(index, &tuning, events);
        }
        self.shoot_turrets(&tuning, events);
    }

    /// One step of a drill at work.
    fn drill_on(&mut self, index: usize, tuning: &WorksTuning, events: &mut Vec<Event>) {
        let drill = &mut self.crafts.works.drills[index];
        let Some(ore) = drill.ore() else {
            drill.on = false;
            return;
        };
        let (id, at, place) = (drill.id, drill.at, drill.middle().into());
        drill.cut += drill.pace(tuning);
        let mut full = false;
        if drill.cut >= ore_steps(tuning, ore) * 1000 {
            drill.cut = 0;
            drill.pieces += 1;
            self.mined += 1;
            if drill.is_rig() {
                self.supply.stores.add(Good::of_ore(ore), 1);
            } else {
                drill.held.add(Good::of_ore(ore), 1);
                full = drill.load() >= tuning.holds;
            }
        }
        drill.hum += 1;
        if full {
            drill.on = false;
            events.push(Event::Works(WorksEvent::Full { works: id, at: place }));
            self.tell("The extractor is full: fetch the ore");
        } else if drill.next_wave(tuning) == 0 {
            self.wave(index, tuning, events);
        }
        if self.tick.is_multiple_of(12) {
            water::bubble(&mut self.bubbles, at + vec3(0.0, 0.0, 6.0), self.tick);
        }
    }

    /// Send the next wave at a drill, if the last is not mostly there yet.
    fn wave(&mut self, index: usize, tuning: &WorksTuning, events: &mut Vec<Event>) {
        let eyes: Vec<Vec3> = self.crew.here().iter().map(|&member| self.body(member)).collect();
        let drill = &self.crafts.works.drills[index];
        let (id, at, name) = (drill.id, drill.middle(), drill.name());
        if self.life.raiders_at(at) >= CROWDED {
            return;
        }
        let strength = drill.strength(self.near_works(drill.at), tuning);
        let came = self.life.send_wave(at, strength, &eyes, &self.tuning.life, &mut self.rng, &mut self.ids);
        let drill = &mut self.crafts.works.drills[index];
        drill.hum = 0;
        drill.waves += 1;
        let wave = drill.waves;
        let Some(first) = came.first().and_then(|(first, _)| self.life.creatures.iter().find(|creature| creature.id == *first)) else {
            return;
        };
        let from = wind((first.pos - at).ground());
        events.push(Event::Works(WorksEvent::Wave { works: id, wave, came: came.len() as u32, at: at.into() }));
        self.tell(&format!("{} come for the {name} from the {from}", came.len()));
    }

    /// A sub that lies by an extractor with room in her hold takes its load, a piece
    /// at a time.
    fn hose(&mut self, index: usize, tuning: &WorksTuning, events: &mut Vec<Event>) {
        if !self.tick.is_multiple_of(HOSE_EVERY) {
            return;
        }
        let drill = &self.crafts.works.drills[index];
        let Some((good, _)) = drill.held.lines().next() else {
            return;
        };
        let Some(craft) = self.hosed(drill, tuning) else {
            return;
        };
        let drill = &mut self.crafts.works.drills[index];
        drill.held.take(good, 1);
        let (works, at, left) = (drill.id, drill.middle().into(), drill.load());
        if let Some(craft) = self.crafts.get_mut(craft) {
            craft.hold.add(good, 1);
        }
        if left == 0 {
            events.push(Event::Works(WorksEvent::Hauled { works, pieces: 1, at }));
        }
    }

    /// The sub that an extractor's hose is on: the nearest with room.
    pub fn hosed(&self, drill: &Drill, tuning: &WorksTuning) -> Option<u32> {
        if drill.load() == 0 {
            return None;
        }
        let top = drill.at + vec3(0.0, 0.0, TALL);
        (self.crafts.list.iter())
            .filter(|craft| craft.whole() && craft.docked.is_none() && craft.held() < craft.stats(&self.tuning).hold)
            .filter_map(|craft| {
                let far = match craft.kind {
                    CraftKind::Pike | CraftKind::Walker => (craft.pos - top).length() - craft.kind.bound(),
                    CraftKind::Grampus => grampus::out_of(craft.frame().to_local(top)),
                    CraftKind::Tender | CraftKind::Jetski | CraftKind::Marlin | CraftKind::Rig => return None,
                };
                (far <= tuning.hose).then_some((far, craft.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    /// The turrets' shots.
    fn shoot_turrets(&mut self, tuning: &WorksTuning, events: &mut Vec<Event>) {
        let World { crafts, life, tick, .. } = self;
        let before = events.len();
        for turret in crafts.works.turrets.iter_mut().filter(|turret| turret.hp > 0 && turret.shots > 0) {
            let gun = turret.at + vec3(0.0, 0.0, GUN);
            if sentry::shoot(turret.id, gun, life, &mut crafts.bolts, *tick, &tuning.turret, events).is_some() {
                turret.shots -= 1;
            }
        }
        self.fell(before, events);
    }

    /// What falls to a turret is counted, for a hunt too, but leaves no biogel: the kills
    /// among the events from `before` on.
    fn fell(&mut self, before: usize, events: &[Event]) {
        for event in &events[before..] {
            if let Event::Killed { kind, at, .. } = event {
                self.kills += 1;
                self.supply.requests.slain(*kind);
                let left = self.tuning.life.leaves_alone(*kind);
                self.supply.hands.leave(&mut self.ids, vec3(at[0], at[1], at[2]), left, self.tick, false);
            }
        }
    }

    /// A bite of one of them.
    pub(crate) fn hurt_works(&mut self, id: u32, damage: i32, events: &mut Vec<Event>) {
        let works = &mut self.crafts.works;
        let (hp, at, name) = if let Some(drill) = works.drills.iter_mut().find(|drill| drill.id == id) {
            let (at, name) = (drill.middle(), drill.name());
            (&mut drill.hp, at, name)
        } else if let Some(turret) = works.turrets.iter_mut().find(|turret| turret.id == id) {
            (&mut turret.hp, turret.at + vec3(0.0, 0.0, 10.0), "turret")
        } else {
            return;
        };
        if *hp <= 0 {
            return;
        }
        *hp = (*hp - damage).max(0);
        if *hp > 0 {
            return;
        }
        if let Some(drill) = works.drills.iter_mut().find(|drill| drill.id == id) {
            drill.on = false;
        }
        events.push(Event::Works(WorksEvent::Broke { works: id, at: at.into() }));
        self.tell(&format!("The {name} is broken: mend it by hand"));
    }

    /// What `use` does for a diver at `at` in the water who looks along `way`, by one
    /// of them.
    pub(crate) fn works_prompt(&self, member: u8, at: Vec3, way: Vec3) -> Option<Prompt> {
        let (tuning, works) = (&self.tuning.works, &self.crafts.works);
        let id = works.in_hand(at, way, tuning.reach)?;
        let offer = |does: Work| Some(Prompt::Work { works: id, does });
        if let Some(turret) = works.turrets.iter().find(|turret| turret.id == id) {
            let hurt = (turret.hp as f32) < tuning.turret_hp as f32 * HURT;
            let short = turret.shots + tuning.plate_shots <= tuning.shots;
            return if hurt {
                offer(Work::Mend)
            } else if short && self.stored(Good::Plate) > 0 {
                offer(Work::Load)
            } else {
                None
            };
        }
        let drill = works.drill(id)?;
        if (drill.hp as f32) < drill.most_hp(tuning) as f32 * HURT {
            return offer(Work::Mend);
        }
        if drill.load() > 0 && self.room(member) > 0 {
            return offer(Work::Take);
        }
        match drill.on {
            true => offer(Work::Stop),
            false if drill.load() < tuning.holds => offer(Work::Start),
            false => None,
        }
    }

    /// Do that, once, as `use` is pressed.
    pub(crate) fn use_works(&mut self, member: u8, id: u32, does: Work, events: &mut Vec<Event>) {
        let tuning = self.tuning.works.clone();
        let room = self.room(member);
        if does == Work::Load {
            let Some(at) = self.crafts.works.turrets.iter().position(|turret| turret.id == id) else {
                return;
            };
            let short = (tuning.shots - self.crafts.works.turrets[at].shots) / tuning.plate_shots.max(1);
            let plates = short.min(self.stored(Good::Plate));
            if plates > 0 && self.supply.stores.take(Good::Plate, plates) {
                let turret = &mut self.crafts.works.turrets[at];
                turret.shots = (turret.shots + plates * tuning.plate_shots).min(tuning.shots);
                events.push(Event::Works(WorksEvent::Loaded { member, works: id, at: turret.at.into() }));
            }
            return;
        }
        let Some(drill) = self.crafts.works.drills.iter_mut().find(|drill| drill.id == id) else {
            return;
        };
        let at = drill.middle().into();
        match does {
            Work::Start => {
                if drill.spots.is_empty() {
                    self.crew.get_mut(member).kit.note("There is no ore in its reach");
                    return;
                }
                drill.on = true;
                events.push(Event::Works(WorksEvent::Started { member, works: id, at }));
            }
            Work::Stop => {
                drill.on = false;
                events.push(Event::Works(WorksEvent::Stopped { works: id, at }));
            }
            Work::Take => {
                let kit = &mut self.crew.get_mut(member).kit;
                let mut left = room;
                let mut pieces = 0;
                for (good, count) in drill.held.lines().collect::<Vec<_>>() {
                    let took = kit.gather(good, count.min(left), &self.tuning.supply);
                    drill.held.take(good, took);
                    kit.note_goods(good, took);
                    left -= took;
                    pieces += took;
                }
                events.push(Event::Works(WorksEvent::Hauled { works: id, pieces, at }));
            }
            Work::Load | Work::Mend => {}
        }
    }

    /// Mend what a diver holds `use` by, if it is hurt: a point every few steps.
    /// Whether they are at it.
    pub(crate) fn mend_works(&mut self, member: u8, events: &mut Vec<Event>) -> bool {
        let Some(Prompt::Work { works: id, does }) = self.prompt(member) else {
            return false;
        };
        let tuning = &self.tuning.works;
        let works = &mut self.crafts.works;
        let (hp, most, at) = if let Some(drill) = works.drills.iter_mut().find(|drill| drill.id == id) {
            let (most, at) = (drill.most_hp(tuning), drill.middle());
            (&mut drill.hp, most, at)
        } else if let Some(turret) = works.turrets.iter_mut().find(|turret| turret.id == id) {
            (&mut turret.hp, tuning.turret_hp, turret.at)
        } else {
            return false;
        };
        if *hp >= most {
            return false;
        }
        if self.tick.is_multiple_of(tuning.mend.max(1)) {
            *hp += 1;
            if *hp == most {
                events.push(Event::Works(WorksEvent::Mended { member, works: id, at: at.into() }));
            }
        }
        does == Work::Mend
    }

    /// Where the extractor or the turret in a builder's hands would go. An extractor
    /// goes on the node nearest the line of sight, a turret on the ground there.
    pub(crate) fn aim_works(&self, part: Part, sight: &Sight, busy: &dyn Fn(Vec3, Vec3) -> bool) -> Option<Ghost> {
        let (tuning, works) = (&self.tuning.works, &self.crafts.works);
        let reach = self.tuning.base.reach;
        if sight.room.is_some() {
            return None;
        }
        let heading = wrapped(trig::atan2(sight.way.y, sight.way.x));
        let ghost = |at: Vec3, ok: Result<(), Why>| Some(Ghost { base: None, frame: Frame::new(at, heading), part, cell: [0; 3], side: 0, alone: None, ok });
        if part == Part::Extractor {
            let node = (self.mining.near(sight.eye.ground(), reach))
                .filter(|node| node.left > 0 && ore_of(node.spot).is_some())
                .filter_map(|node| Some((off_sight(sight, node.heart(), reach)?, node)))
                .filter(|(off, _)| *off < 0.5)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.spot.cmp(&b.1.spot)));
            if let Some((_, node)) = node {
                let at = node.pos();
                let near = |other: &Vec3| (*other - at).length() < APART;
                let feet = works.drills.iter().filter(|drill| !drill.is_rig()).map(|drill| drill.at);
                let ok = if works.taken(node.spot) {
                    Err(Why::HasOne)
                } else if feet.clone().count() >= tuning.most {
                    Err(Why::Enough)
                } else if !deep_enough(at) {
                    Err(Why::Surface)
                } else if feet.chain(works.turrets.iter().map(|turret| turret.at)).any(|other| near(&other))
                    || self.crafts.bases.iter().any(|base| base.holds(at + vec3(0.0, 0.0, MIDDLE), WIDE))
                    || busy(at + vec3(0.0, 0.0, MIDDLE), vec3(WIDE, WIDE, MIDDLE))
                {
                    Err(Why::Occupied)
                } else {
                    Ok(())
                };
                return ghost(at, ok);
            }
        }
        // Where the line of sight meets the floor, or the floor under its end.
        let steps = (reach / 4.0) as i32;
        let floor = |at: Vec3| at.ground().at_height(seabed::floor_height(at.x, at.y));
        let met = (1..=steps).map(|step| sight.eye + sight.way * (step as f32 * 4.0)).find(|at| at.z <= floor(*at).z);
        let at = floor(met.unwrap_or(sight.eye + sight.way * 60.0));
        if (at - sight.eye).length() > reach {
            return None;
        }
        if part == Part::Extractor {
            return ghost(at, Err(Why::NeedsOre));
        }
        let level = [(6.0, 0.0), (-6.0, 0.0), (0.0, 6.0), (0.0, -6.0)]
            .into_iter()
            .all(|(x, y)| (seabed::floor_height(at.x + x, at.y + y) - at.z).abs() < 6.0);
        let others = works.drills.iter().filter(|drill| !drill.is_rig()).map(|drill| drill.at).chain(works.turrets.iter().map(|turret| turret.at));
        let ok = if works.turrets.len() >= tuning.most_turrets {
            Err(Why::Enough)
        } else if at.z + TURRET_TALL > -2.0 {
            Err(Why::Surface)
        } else if !level || seabed::solid(at + vec3(0.0, 0.0, 12.0), TURRET_WIDE) {
            Err(Why::Ground)
        } else if others.into_iter().any(|other| (other - at).length() < APART * 0.8)
            || self.crafts.bases.iter().any(|base| base.holds(at + vec3(0.0, 0.0, 9.0), TURRET_WIDE))
            || busy(at + vec3(0.0, 0.0, 9.0), vec3(TURRET_WIDE, TURRET_WIDE, 9.0))
        {
            Err(Why::Occupied)
        } else {
            Ok(())
        };
        ghost(at, ok)
    }

    /// What an extractor or a rig would cut where its ghost stands, for its builder.
    pub(crate) fn would_cut(&self, ghost: &Ghost) -> Option<String> {
        let tuning = &self.tuning.works;
        if ghost.ok.is_err() {
            return None;
        }
        let at = ghost.middle();
        let (rig, spots) = match ghost.part {
            Part::Rig => (Some(0), self.crafts.works.rig_spots(at, tuning)),
            Part::Extractor => (None, node_at(ghost.frame.pos).into_iter().collect()),
            _ => return None,
        };
        let would = Drill { rig, ..drill(0, at, 0.0, spots, 1) };
        let ore = Good::of_ore(would.ore()?).title().to_uppercase();
        let a_minute = would.a_minute(tuning);
        Some(match rig {
            Some(_) => format!("{} ORES IN REACH, {a_minute:.0} A MINUTE", would.spots.len()),
            None => format!("{ore}, {a_minute:.0} A MINUTE"),
        })
    }

    /// Set what [`World::aim_works`] says may be.
    pub(crate) fn place_works(&mut self, ghost: &Ghost) {
        let tuning = &self.tuning.works;
        let id = self.ids.next_id();
        let (at, heading) = (ghost.frame.pos, ghost.frame.heading);
        match ghost.part {
            Part::Extractor => {
                let spots = node_at(at).into_iter().collect();
                self.crafts.works.drills.push(drill(id, at, heading, spots, tuning.extractor_hp));
            }
            Part::Turret => {
                let turret = Turret { id, at, heading, shots: tuning.shots, hp: tuning.turret_hp };
                self.crafts.works.turrets.push(turret);
            }
            _ => {}
        }
    }

    /// The one that stands by itself that a builder looks at, with how far off their
    /// line it is, and whether they may take it away: not with ore in it.
    pub(crate) fn pointed_works(&self, sight: &Sight) -> Option<(f32, u32, Result<(), Why>)> {
        if sight.room.is_some() {
            return None;
        }
        let works = &self.crafts.works;
        let empty = |drill: &Drill| if drill.load() > 0 { Err(Why::NotEmpty) } else { Ok(()) };
        let drills = works.drills.iter().filter(|drill| !drill.is_rig()).map(|drill| (drill.id, drill.middle(), empty(drill)));
        let turrets = works.turrets.iter().map(|turret| (turret.id, turret.at + vec3(0.0, 0.0, 9.0), Ok(())));
        (drills.chain(turrets))
            .filter_map(|(id, at, may)| Some((off_sight(sight, at, self.tuning.base.reach)?, id, may)))
            .filter(|(off, ..)| *off < 0.45)
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Take one away: the part it was.
    pub(crate) fn take_works(&mut self, id: u32) -> Option<Part> {
        let works = &mut self.crafts.works;
        if let Some(at) = works.drills.iter().position(|drill| drill.id == id && !drill.is_rig()) {
            works.drills.remove(at);
            return Some(Part::Extractor);
        }
        let at = works.turrets.iter().position(|turret| turret.id == id)?;
        works.turrets.remove(at);
        Some(Part::Turret)
    }

    /// The drill a player reads about: the nearest that hums or has a load, or that
    /// they are right by.
    pub fn watched(&self, member: u8) -> Option<&Drill> {
        let at = self.body(member);
        let far = |drill: &Drill| (drill.middle() - at).length();
        (self.crafts.works.drills.iter())
            .filter(|drill| far(drill) < if drill.on || drill.load() > 0 { self.tuning.works.near } else { 70.0 })
            .min_by(|a, b| b.on.cmp(&a.on).then(far(a).total_cmp(&far(b))))
    }

    /// All of it in the scene.
    pub(crate) fn draw_works(&self, d: &mut DrawList, eye: Vec3, reach: f32, hides: water::Hides) {
        let tick = self.tick;
        for drill in &self.crafts.works.drills {
            let round = if drill.is_rig() { self.tuning.works.rig_reach } else { 30.0 };
            if (drill.at - eye).length() > reach + round || hides(drill.middle(), round) {
                continue;
            }
            let works = self.drills_now(drill);
            let tag = ("works", drill.id);
            let turn = Turn3::about_z(drill.heading);
            let shine = water::shine(drill.at, eye, reach);
            // It turns as it cuts, and shakes.
            let spun = if works { (tick % 48) as f32 / 48.0 * TAU } else { 0.0 };
            let lamp = match (drill.broken(), works) {
                (true, _) if tick % 40 < 20 => RED,
                (true, _) => DARK,
                (false, true) => GREEN,
                (false, false) => AMBER,
            };
            let lit = if lamp == DARK { 0.0 } else { shine };
            if drill.is_rig() {
                let dip = if works { trig::sin(spun) * 1.6 } else { -1.6 };
                pieces::solid(d, "rig_beam", drill.at + vec3(0.0, 0.0, 24.0), shine)
                    .orient(turn * Turn3::about(vec3(0.0, 1.0, 0.0), dip * 0.12))
                    .tag(tag.0, tag.1);
                d.block(drill.at + turn.apply(vec3(-15.0, 13.0, 33.2)), vec3(2.6, 2.6, 2.2), lamp).shine(lit).tag(tag.0, tag.1);
                for &spot in &drill.spots {
                    self.draw_pipe(d, drill, spot, (eye, reach), works, tag);
                }
                continue;
            }
            for half in ["extractor", "extractor_2"] {
                pieces::draw(d, half, drill.at, turn, 1.0, shine, tag);
            }
            let bob = if works { trig::sin(spun * 2.0) * 0.5 } else { 0.0 };
            pieces::solid(d, "extractor_bit", drill.at + vec3(0.0, 0.0, 24.0 + bob), shine)
                .orient(Turn3::about_z(drill.heading + spun))
                .tag(tag.0, tag.1);
            d.block(drill.at + turn.apply(vec3(0.0, 0.0, 35.4)), vec3(2.2, 2.2, 1.8), lamp).shine(lit).tag(tag.0, tag.1);
            // How full it is, by the lamps down its tank, on both sides.
            let marks = (drill.load() * 6).div_ceil(self.tuning.works.holds.max(1));
            let color = drill.ore().map_or(AMBER, Ore::glint);
            for mark in 0..6 {
                let on = mark < marks;
                for side in [-1.0, 1.0] {
                    let at = drill.at + turn.apply(vec3(0.0, side * 5.3, 20.6 + mark as f32 * 1.9));
                    d.block(at, vec3(3.4, 0.7, 1.2), if on { color } else { DARK })
                        .turn(drill.heading)
                        .shine(if on { shine } else { 0.0 })
                        .no_shadow()
                        .tag(tag.0, tag.1);
                }
            }
            if let Some(craft) = self.hosed(drill, &self.tuning.works).and_then(|id| self.crafts.get(id)) {
                let (from, to) = (drill.at + vec3(0.0, 0.0, TALL), craft.pose(tick).to_world(vec3(0.0, 0.0, -craft.kind.bound().min(10.0))));
                line(d, from, to, 1.4, IRON, tag);
            }
        }
        for turret in &self.crafts.works.turrets {
            if (turret.at - eye).length() > reach + 20.0 || hides(turret.at, 24.0) {
                continue;
            }
            let shine = if turret.hp > 0 && turret.shots > 0 { water::shine(turret.at, eye, reach) } else { 0.0 };
            let tag = ("works", turret.id);
            pieces::draw(d, "turret", turret.at, Turn3::about_z(turret.heading), 1.0, shine, tag);
            let gun = turret.at + vec3(0.0, 0.0, GUN);
            // Broken or empty it hangs its head.
            let down = turret.hp <= 0 || turret.shots == 0;
            sentry::draw_head(d, "turret_head", (turret.id, gun), (turret.heading, down), &self.crafts.bolts, shine, tick, tag);
        }
    }

    /// The pipe from a rig to one of its nodes, along the floor, and the cap on it.
    fn draw_pipe(&self, d: &mut DrawList, drill: &Drill, spot: u32, (eye, reach): (Vec3, f32), works: bool, tag: (&'static str, u32)) {
        let node = all_spots()[spot as usize].pos();
        let way = (node - drill.at).ground();
        let out = way.normalized();
        let from = drill.at + (out * 14.0).at_height(3.0);
        let to = node - (out * 7.0).at_height(-3.0);
        let parts = ((to - from).ground().length() / 26.0).ceil().max(1.0) as u32;
        let lies = |n: u32| {
            let at = between(from, to, n as f32 / parts as f32);
            if n == 0 || n == parts { at } else { at.ground().at_height(seabed::floor_height(at.x, at.y) + 2.2) }
        };
        for n in 0..parts {
            let (a, b) = (lies(n), lies(n + 1));
            if ((a + b) * 0.5 - eye).length() < reach + 20.0 {
                line(d, a, b, 2.4, IRON, tag);
            }
        }
        if (node - eye).length() < reach + 12.0 {
            let shine = if works { water::shine(node, eye, reach) } else { 0.0 };
            let turn = if works { (self.tick % 90) as f32 / 90.0 * TAU } else { 0.0 };
            pieces::solid(d, "rig_cap", node, shine).orient(Turn3::about_z(turn)).tag(tag.0, tag.1);
        }
    }

    /// The lines about the drill a player watches: what it has, and what comes.
    pub(crate) fn works_lines(&self, member: u8) -> Vec<(String, Color)> {
        let Some(drill) = self.watched(member) else {
            return Vec::new();
        };
        let tuning = &self.tuning.works;
        let ore = drill.ore().map_or("", |ore| Good::of_ore(ore).title()).to_uppercase();
        let name = drill.name().to_uppercase();
        let mut lines = Vec::new();
        if drill.is_rig() {
            lines.push((format!("{name}  {} ORES, {:.0} A MINUTE", drill.spots.len(), drill.a_minute(tuning)), INK));
        } else {
            lines.push((format!("{name}  {ore} {} OF {}", drill.load(), tuning.holds), INK));
        }
        let whole = drill.hp as f32 / drill.most_hp(tuning).max(1) as f32;
        if drill.broken() {
            lines.push(("BROKEN: HOLD {use} TO MEND IT".into(), WARN));
            return lines;
        }
        if whole < 1.0 {
            lines.push((format!("HEALTH {:.0}%", whole * 100.0), if whole < HURT { WARN } else { AMBER }));
        }
        let still = self.life.raiders_at(drill.middle());
        if still > 0 {
            lines.push((format!("{still} STILL COME FOR IT"), WARN));
        }
        if self.drills_now(drill) {
            let left = drill.next_wave(tuning) / 60;
            lines.push((format!("WAVE {} IN {}:{:02}", drill.waves + 1, left / 60, left % 60), if left < 10 { WARN } else { AMBER }));
        } else if drill.on {
            lines.push(("NO POWER".into(), WARN));
        } else if drill.load() >= tuning.holds {
            lines.push(("FULL: FETCH THE ORE".into(), GREEN));
        } else {
            lines.push(("IT STANDS STILL".into(), DIM));
        }
        lines
    }
}

const INK: Color = Color::hex(0xcf_f6_ee);
const DIM: Color = Color::hex(0x7f_b8_c0);
const WARN: Color = Color::hex(0xff_5a_4a);
const RED: Color = Color::hex(0xff_5a_4a);
const AMBER: Color = Color::hex(0xff_c0_3a);
const GREEN: Color = Color::hex(0x6a_e0_a0);
const DARK: Color = Color::hex(0x2c_31_40);
const IRON: Color = Color::hex(0x43_4a_5c);

/// A straight bar between two places.
fn line(d: &mut DrawList, from: Vec3, to: Vec3, thick: f32, color: Color, tag: (&'static str, u32)) {
    let along = to - from;
    let (heading, tilt) = heading_tilt(along);
    d.block(from + along * 0.5, vec3(along.length() + thick * 0.5, thick, thick), color).orient(pointing(heading, tilt)).tag(tag.0, tag.1);
}

/// What a save keeps of one: a rig by its base's place in the list and its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptDrill {
    #[serde(default)]
    pub rig: Option<(usize, usize)>,
    pub at: Vec3,
    pub heading: f32,
    pub spots: Vec<u32>,
    pub on: bool,
    pub pieces: u32,
    pub cut: u32,
    pub held: Stock,
    pub hp: i32,
    pub hum: u32,
    pub waves: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptWorks {
    pub drills: Vec<KeptDrill>,
    /// Each turret: its foot, the way it stands, its shots and its hp.
    pub turrets: Vec<(Vec3, f32, u32, i32)>,
}

impl KeptWorks {
    pub fn of(works: &Works, bases: &[Base]) -> KeptWorks {
        KeptWorks {
            drills: (works.drills.iter())
                // A rig that was taken away in this step has nothing to keep.
                .filter_map(|drill| {
                    let rig = match drill.rig {
                        Some(piece) => Some(piece_at(bases, piece)?),
                        None => None,
                    };
                    Some(KeptDrill {
                        rig,
                        at: drill.at,
                        heading: drill.heading,
                        spots: drill.spots.clone(),
                        on: drill.on,
                        pieces: drill.pieces,
                        cut: drill.cut,
                        held: drill.held.clone(),
                        hp: drill.hp,
                        hum: drill.hum,
                        waves: drill.waves,
                    })
                })
                .collect(),
            turrets: works.turrets.iter().map(|turret| (turret.at, turret.heading, turret.shots, turret.hp)).collect(),
        }
    }

    pub fn works(self, bases: &[Base], ids: &mut Ids, tuning: &WorksTuning) -> Works {
        let mut works = Works::default();
        // What stood on the reef went down with it.
        let settled = |at: Vec3| at.ground().at_height(seabed::settled(at));
        for kept in self.drills {
            // The sea may have changed since: a node that is none now is left out.
            let spots: Vec<u32> = kept.spots.into_iter().filter(|spot| ore_of(*spot).is_some()).collect();
            let rig = match kept.rig {
                Some(at) => match piece_id(bases, at) {
                    Some(piece) => Some(piece),
                    None => continue,
                },
                None => None,
            };
            let on = kept.on && !spots.is_empty() && kept.hp > 0;
            let mut made = Drill {
                id: ids.next_id(),
                at: if rig.is_some() { kept.at } else { settled(kept.at) },
                rig,
                heading: kept.heading,
                spots,
                on,
                pieces: kept.pieces,
                cut: kept.cut,
                held: kept.held,
                hp: kept.hp,
                hum: kept.hum,
                waves: kept.waves,
            };
            made.hp = made.hp.min(made.most_hp(tuning));
            works.drills.push(made);
        }
        for (at, heading, shots, hp) in self.turrets {
            works.turrets.push(Turret { id: ids.next_id(), at: settled(at), heading, shots: shots.min(tuning.shots), hp: hp.min(tuning.turret_hp) });
        }
        works
    }
}
