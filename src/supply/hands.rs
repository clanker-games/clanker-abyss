//! A diver's weapons, and what floats loose in the water: what a creature
//! leaves when it is killed, and the pack of a diver who was lost.
//!
//! The knife and the shock lance reach a little ahead of the diver. A bolt
//! flies and stops in the first thing it meets. The rail spear strikes
//! everything on its line at once, and the brimstone gun's slugs burst, which is
//! `src/arms.rs`. None needs anything loaded: what holds
//! them back is the wait between two strokes, and the noise, which calls
//! what is near.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::goods::Good;
use super::stock::Stock;
use super::{Kit, SupplyEvent, SupplyTuning};
use crate::squid::EYE_WIDE;
use crate::life::{Kind, Life, LifeTuning, Mood};
use crate::sub::{heading_tilt, pointing, unit};
use crate::water;

/// The numbers of one weapon.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponTuning {
    /// The hits it takes from what it strikes.
    pub damage: i32,
    /// How far it reaches, and how squarely the diver must face what is
    /// struck: the least cosine. A bolt and the spear go straight.
    pub reach: f32,
    pub aim: f32,
    /// The steps from one stroke to the next.
    pub wait: u32,
    /// The steps what is struck is thrown back for.
    pub stun: u32,
    /// How far it is heard.
    pub heard: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandsTuning {
    pub knife: WeaponTuning,
    pub bolt: WeaponTuning,
    pub lance: WeaponTuning,
    pub spear: WeaponTuning,
    /// From v0.9 on.
    #[serde(default = "brimstone_since_v0_9")]
    pub brimstone: WeaponTuning,
    /// How fast a bolt flies, in units a second.
    pub bolt_speed: f32,
    /// How near a diver takes up what floats loose, how fast it sinks, and
    /// the steps it lasts.
    pub take: f32,
    pub sinks: f32,
    pub lasts: u32,
    /// The health a medgel gives back, of 100, and the seconds of air a flask
    /// gives, for the diver's module to add.
    pub medgel: f32,
    pub flask: f32,
    /// The steps a flare burns, and how near it the smaller creatures will
    /// not come.
    pub flare: u32,
    pub flare_reach: f32,
}

fn brimstone_since_v0_9() -> WeaponTuning {
    WeaponTuning { damage: 4, reach: 300.0, aim: 1.0, wait: 52, stun: 20, heard: 150.0 }
}

impl HandsTuning {
    pub fn of(&self, weapon: Option<Good>) -> &WeaponTuning {
        match weapon {
            Some(Good::BoltGun) => &self.bolt,
            Some(Good::ShockLance) => &self.lance,
            Some(Good::RailSpear) => &self.spear,
            Some(Good::BrimstoneGun) => &self.brimstone,
            _ => &self.knife,
        }
    }
}

/// A bolt on its way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bolt {
    pub id: u32,
    pub by: u32,
    pub pos: Vec3,
    pub way: Vec3,
    pub left: f32,
}

/// A stroke, a shot's line or a hit, which only shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flash {
    pub from: Vec3,
    pub to: Vec3,
    pub kind: Option<Good>,
    pub born: u32,
}

/// The steps a flash shows for.
pub const FLASH_STEPS: u32 = 14;

/// Goods loose in the water.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loot {
    pub id: u32,
    pub at: Vec3,
    pub goods: Stock,
    pub born: u32,
    /// Whether it is a lost diver's pack, which lasts.
    pub pack: bool,
}

/// A flare, sinking and burning.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flare {
    pub id: u32,
    pub at: Vec3,
    pub born: u32,
}

/// The weapons' part of the state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hands {
    pub bolts: Vec<Bolt>,
    pub flashes: Vec<Flash>,
    pub loot: Vec<Loot>,
    pub flares: Vec<Flare>,
    /// The brimstone gun's slugs that left this step, for the rest of the game to
    /// take over: empty between steps.
    #[serde(default)]
    pub slugs: Vec<Slug>,
}

/// A slug on its way out of a diver's gun.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slug {
    pub by: u32,
    pub from: Vec3,
    pub way: Vec3,
}

/// A diver striking: who, from where, which way, with what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub by: u32,
    pub from: Vec3,
    /// Of length 1.
    pub way: Vec3,
    pub weapon: Option<Good>,
    /// The share of how far it is heard.
    pub quiet: f32,
}

/// What a step of the weapons works on.
pub struct Fight<'a> {
    pub life: &'a mut Life,
    pub breeds: &'a LifeTuning,
    pub tuning: &'a HandsTuning,
    pub ids: &'a mut Ids,
    pub tick: u32,
    pub events: &'a mut Vec<SupplyEvent>,
}

impl Fight<'_> {
    /// The nearest creature in reach that the diver faces.
    fn ahead(&self, stroke: &Stroke, tuning: &WeaponTuning) -> Option<u32> {
        let far = |at: Vec3, radius: f32| (at - stroke.from).length() - radius;
        (self.life.creatures.iter())
            .flat_map(|c| c.balls(self.breeds.breed(c.kind).radius).map(move |(at, wide)| (c, far(at, wide), at)))
            .filter(|&(_, far, at)| {
                let close = far <= 1.0;
                let faced = unit(at - stroke.from).dot(stroke.way) >= tuning.aim;
                far <= tuning.reach && (faced || close)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.id.cmp(&b.0.id)))
            .map(|(c, ..)| c.id)
    }

    /// Hurt a creature: true when it is killed.
    /// `at` is where it was hit. The great ones feel little of what a hand does, but
    /// for a hit in the eye.
    fn hurt(&mut self, id: u32, by: u32, from: Vec3, at: Vec3, tuning: &WeaponTuning) -> bool {
        let by_hand = self.breeds.leviathan.by_hand;
        let Some(creature) = self.life.creatures.iter_mut().find(|c| c.id == id) else {
            return false;
        };
        let thrown = creature.vel + unit(creature.pos - from) * 50.0;
        let much = if creature.kind.leviathan() { (tuning.damage as f32 * by_hand).ceil() as i32 } else { tuning.damage };
        creature.struck(much * creature.worth_at(at), thrown, tuning.stun.max(1));
        if creature.hp > 0 {
            let hp = creature.hp;
            self.events.push(SupplyEvent::Struck { by, creature: id, hp });
            return false;
        }
        let kind = creature.kind;
        self.events.push(SupplyEvent::Slain { by, creature: id, kind });
        true
    }
}

/// How far along a line from `from` a ball is met, if it is.
fn meets(from: Vec3, way: Vec3, ball: Vec3, radius: f32) -> Option<f32> {
    let to = ball - from;
    let along = to.dot(way);
    let off = (to - way * along).length();
    (along >= -radius && off <= radius).then_some(along.max(0.0))
}

impl Hands {
    /// One stroke of a diver's weapon.
    pub fn strike(&mut self, stroke: &Stroke, fight: &mut Fight) {
        let numbers = fight.tuning.of(stroke.weapon).clone();
        let mut to = stroke.from + stroke.way * numbers.reach;
        let mut dead = Vec::new();
        match stroke.weapon {
            Some(Good::BoltGun) => self.bolts.push(Bolt {
                id: fight.ids.next_id(),
                by: stroke.by,
                pos: stroke.from,
                way: stroke.way,
                left: numbers.reach,
            }),
            // Its slug bursts, so it is one of `World::arms`: `World::loose_slugs`.
            Some(Good::BrimstoneGun) => self.slugs.push(Slug { by: stroke.by, from: stroke.from, way: stroke.way }),
            Some(Good::RailSpear) => {
                // As far as the ground lets it.
                let mut far = 0.0;
                while far < numbers.reach && !crate::seabed::blocked(stroke.from + stroke.way * far, 0.5) {
                    far += 4.0;
                }
                to = stroke.from + stroke.way * far;
                let struck: Vec<(u32, Vec3)> = (fight.life.creatures.iter())
                    .filter_map(|c| {
                        let radius = fight.breeds.breed(c.kind).radius + 2.0;
                        let met = c.balls(radius).filter_map(|(at, wide)| meets(stroke.from, stroke.way, at, wide)).filter(|along| *along <= far);
                        // By an eye, where the line goes by one.
                        let eye = c.eyes().filter_map(|at| meets(stroke.from, stroke.way, at, EYE_WIDE * 0.8)).min_by(f32::total_cmp);
                        let along = met.min_by(f32::total_cmp)?;
                        Some((c.id, stroke.from + stroke.way * eye.unwrap_or(along)))
                    })
                    .collect();
                for (id, at) in struck {
                    if fight.hurt(id, stroke.by, stroke.from, at, &numbers) {
                        dead.push(id);
                    }
                }
            }
            _ => {
                if let Some(id) = fight.ahead(stroke, &numbers) {
                    if let Some(creature) = fight.life.creatures.iter().find(|c| c.id == id) {
                        to = creature.pos;
                    }
                    if fight.hurt(id, stroke.by, stroke.from, stroke.from + stroke.way * (numbers.reach * 0.6), &numbers) {
                        dead.push(id);
                    }
                }
            }
        }
        if !matches!(stroke.weapon, Some(Good::BoltGun | Good::BrimstoneGun)) {
            self.flashes.push(Flash {
                from: stroke.from,
                to,
                kind: stroke.weapon,
                born: fight.tick,
            });
        }
        fight.events.push(SupplyEvent::Stroke {
            by: stroke.by,
            weapon: stroke.weapon,
        });
        self.bury(&dead, fight);
        fight.life.alert(stroke.from, numbers.heard * stroke.quiet);
    }

    /// A shoulder gun's shot at a creature: it stings and does not stop it.
    pub fn shoot(&mut self, by: u32, from: Vec3, id: u32, tuning: &WeaponTuning, fight: &mut Fight) {
        let Some(creature) = fight.life.creatures.iter_mut().find(|c| c.id == id) else {
            return;
        };
        creature.nicked(tuning.damage);
        let (hp, kind, to) = (creature.hp, creature.kind, creature.pos);
        self.flashes.push(Flash { from, to, kind: Some(Good::ShoulderGun), born: fight.tick });
        if hp > 0 {
            fight.events.push(SupplyEvent::Struck { by, creature: id, hp });
            return;
        }
        fight.events.push(SupplyEvent::Slain { by, creature: id, kind });
        self.bury(&[id], fight);
    }

    /// A jolt coil's shock at what bit its wearer.
    pub fn jolt(&mut self, by: u32, from: Vec3, id: u32, tuning: &WeaponTuning, fight: &mut Fight) {
        let Some(to) = fight.life.creatures.iter().find(|c| c.id == id).map(|c| c.pos) else {
            return;
        };
        self.flashes.push(Flash { from, to, kind: Some(Good::JoltCoil), born: fight.tick });
        if fight.hurt(id, by, from, to, tuning) {
            self.bury(&[id], fight);
        }
    }

    /// Take the dead out of the sea, each leaving its goods.
    fn bury(&mut self, dead: &[u32], fight: &mut Fight) {
        for id in dead {
            let Some(creature) = fight.life.creatures.iter().find(|c| c.id == *id) else {
                continue;
            };
            self.leave(fight.ids, creature.pos, fight.breeds.leaves(creature.kind), fight.tick, false);
        }
        fight.life.bury();
    }

    /// Let goods go in the water at a place. Nothing for none.
    pub fn leave(&mut self, ids: &mut Ids, at: Vec3, goods: Stock, tick: u32, pack: bool) {
        if !goods.is_empty() {
            self.loot.push(Loot {
                id: ids.next_id(),
                at,
                goods,
                born: tick,
                pack,
            });
        }
    }

    /// Let a flare go at a place.
    pub fn light(&mut self, ids: &mut Ids, at: Vec3, tick: u32) {
        self.flares.push(Flare {
            id: ids.next_id(),
            at,
            born: tick,
        });
    }

    /// One step of the bolts and of what floats loose.
    pub fn step(&mut self, fight: &mut Fight) {
        let tick = fight.tick;
        self.flashes.retain(|flash| tick.wrapping_sub(flash.born) < FLASH_STEPS);
        let numbers = fight.tuning.bolt.clone();
        let flies = fight.tuning.bolt_speed * DT;
        let mut dead = Vec::new();
        let mut bolts = std::mem::take(&mut self.bolts);
        bolts.retain_mut(|bolt| {
            // The first creature on this step's way.
            let struck = (fight.life.creatures.iter())
                .filter(|c| !dead.contains(&c.id))
                .filter_map(|c| {
                    let radius = fight.breeds.breed(c.kind).radius + 1.0;
                    let along = c.balls(radius).filter_map(|(at, wide)| meets(bolt.pos, bolt.way, at, wide)).min_by(f32::total_cmp);
                    along.map(|along| (along, c.id))
                })
                .filter(|(along, _)| *along <= flies)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if let Some((along, id)) = struck {
                let at = bolt.pos + bolt.way * along;
                if fight.hurt(id, bolt.by, bolt.pos, at, &numbers) {
                    dead.push(id);
                }
                self.flashes.push(Flash {
                    from: at,
                    to: at,
                    kind: Some(Good::BoltGun),
                    born: tick,
                });
                return false;
            }
            bolt.pos = bolt.pos + bolt.way * flies;
            bolt.left -= flies;
            bolt.left > 0.0 && !crate::seabed::blocked(bolt.pos, 0.5)
        });
        self.bolts = bolts;
        self.bury(&dead, fight);
        let tuning = fight.tuning;
        self.flares.retain(|flare| tick.wrapping_sub(flare.born) < tuning.flare);
        for flare in &mut self.flares {
            let floor = crate::seabed::floor_height(flare.at.x, flare.at.y) + 2.0;
            flare.at.z = (flare.at.z - tuning.sinks * 2.0 * DT).max(floor);
            // The great ones of the trench do not care.
            for creature in fight.life.creatures.iter_mut().filter(|c| !c.kind.takes_on_large() && c.kind != Kind::GreatShark) {
                let near = (creature.pos - flare.at).length() <= tuning.flare_reach;
                if near && creature.mood == Mood::Hunt {
                    creature.mood = Mood::Recoil { steps: 40 };
                }
            }
        }
        let (sinks, lasts) = (fight.tuning.sinks, fight.tuning.lasts);
        for loot in &mut self.loot {
            let floor = crate::seabed::floor_height(loot.at.x, loot.at.y) + 4.0;
            loot.at.z = (loot.at.z - sinks * DT).max(floor);
        }
        self.loot.retain(|loot| loot.pack || tick.wrapping_sub(loot.born) < lasts);
    }

    /// A diver at `pos` takes up what floats near them, as far as it fits:
    /// the goods taken.
    pub fn take_near(&mut self, pos: Vec3, kit: &mut Kit, tuning: &SupplyTuning) -> Vec<(Good, u32)> {
        let mut taken = Vec::new();
        for loot in &mut self.loot {
            if (loot.at - pos).length() > tuning.hands.take {
                continue;
            }
            for (good, count) in loot.goods.lines().collect::<Vec<_>>() {
                let fits = kit.gather(good, count, tuning);
                if fits > 0 && loot.goods.take(good, fits) {
                    kit.note_goods(good, fits);
                    taken.push((good, fits));
                }
            }
        }
        self.loot.retain(|loot| !loot.goods.is_empty());
        taken
    }

    pub fn check(&self) -> Result<(), String> {
        if let Some(bolt) = self.bolts.iter().find(|bolt| !bolt.pos.is_finite()) {
            return Err(format!("bolt {} is nowhere", bolt.id));
        }
        for loot in &self.loot {
            if !loot.at.is_finite() || loot.goods.is_empty() {
                return Err(format!("loot {} is nowhere, or nothing", loot.id));
            }
        }
        Ok(())
    }

    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32) {
        for bolt in &self.bolts {
            let (heading, tilt) = heading_tilt(bolt.way);
            d.block(bolt.pos, vec3(7.0, 0.7, 0.7), BOLT)
                .orient(pointing(heading, tilt))
                .shine(water::shine(bolt.pos, eye, reach))
                .no_shadow()
                .tag("bolt", bolt.id);
        }
        for (id, flash) in self.flashes.iter().enumerate() {
            let left = 1.0 - tick.wrapping_sub(flash.born) as f32 / FLASH_STEPS as f32;
            draw_flash(d, flash, left, water::shine(flash.from, eye, reach), tick, id as u32);
        }
        for flare in self.flares.iter().filter(|flare| (flare.at - eye).length() < reach) {
            let flicker = 1.0 + ((tick + flare.id) / 2 % 3) as f32 * 0.25;
            let shine = water::shine(flare.at, eye, reach);
            for (side, color) in [(3.2, FLARE), (1.8, RAIL)] {
                let side = side * flicker;
                d.block(flare.at, vec3(side, side, side), color)
                    .orient(Turn3::about(vec3(0.4, 1.0, 0.7), tick as f32 * 0.21))
                    .shine(shine)
                    .no_shadow()
                    .tag("flare", flare.id);
            }
            d.solid("tool_flare", flare.at - vec3(3.0, 0.0, 0.0)).no_shadow().tag("flare", flare.id);
            // Its smoke, rising in beads.
            for bead in 0..8_u32 {
                let age = (tick + bead * 12) % 96;
                let up = age as f32 * 0.55;
                let (sway, _) = trig::sin_cos(up * 0.3 + bead as f32);
                let side = 0.5 + age as f32 * 0.012;
                d.block(flare.at + vec3(sway * 1.5, 0.0, up + 2.0), vec3(side, side, side), FLARE)
                    .shine(shine * 0.5 * (1.0 - age as f32 / 96.0))
                    .no_shadow()
                    .tag("flare", flare.id);
            }
        }
        for loot in self.loot.iter().filter(|loot| (loot.at - eye).length() < reach) {
            let (bob, _) = trig::sin_cos((tick + loot.id * 13) as f32 * 0.05);
            let at = loot.at + vec3(0.0, 0.0, bob);
            let turn = (tick + loot.id * 40) as f32 * 0.02;
            if loot.pack {
                d.solid("crate_a", at).turn(turn).tag("loot", loot.id);
                continue;
            }
            let size = 1.8 + loot.goods.bulk().min(8) as f32 * 0.25;
            for (scale, color, spin) in [(1.0, GEL, 1.0), (0.62, GEL_LIT, -1.6)] {
                let side = size * scale;
                d.block(at + vec3(0.0, 0.0, side * 0.3), vec3(side, side, side * 1.3), color)
                    .orient(Turn3::about(vec3(1.0, 0.3, 0.2), turn * spin))
                    .no_shadow()
                    .tag("loot", loot.id);
            }
        }
    }
}

const BOLT: Color = Color::hex(0xff_d8_6a);
const ARC: Color = Color::hex(0xb4_ff_f0);
const RAIL: Color = Color::hex(0xff_ff_ff);
const FLARE: Color = Color::hex(0xff_5a_3c);
const STEEL: Color = Color::hex(0xd6_e6_ee);
const GEL: Color = Color::hex(0x8a_4f_c0);
const GEL_LIT: Color = Color::hex(0xe0_b0_ff);

/// A stroke by its weapon: a sweep of the knife, a crooked spark of the
/// lance, the spear's line, a bolt's spark.
fn draw_flash(d: &mut DrawList, flash: &Flash, left: f32, shine: f32, tick: u32, id: u32) {
    let along = flash.to - flash.from;
    let long = along.length();
    let (heading, tilt) = heading_tilt(along);
    match flash.kind {
        Some(Good::RailSpear) => {
            for (wide, color) in [(2.6 * left, ARC), (1.1 * left, RAIL)] {
                d.block(flash.from + along * 0.5, vec3(long.max(1.0), wide.max(0.1), wide.max(0.1)), color)
                    .shine(shine)
                    .orient(pointing(heading, tilt))
                    .no_shadow()
                    .tag("flash", id);
            }
        }
        Some(Good::ShockLance | Good::JoltCoil) => {
            let mut from = flash.from;
            for bit in 1..=6_u32 {
                let share = bit as f32 / 6.0;
                let jag = |salt: u32| {
                    let mixed = crate::seabed::mixed((tick / 2 + bit) as i32, id as i32, salt);
                    (mixed % 100) as f32 / 100.0 - 0.5
                };
                let jagged = vec3(jag(1), jag(2), jag(3)) * (7.0 * (1.0 - share) + 1.0);
                let to = flash.from + along * share + jagged;
                let part = to - from;
                let (heading, tilt) = heading_tilt(part);
                let wide = (1.2 * left).max(0.2);
                d.block(from + part * 0.5, vec3(part.length().max(0.5), wide, wide), ARC)
                    .shine(shine)
                    .orient(pointing(heading, tilt))
                    .no_shadow()
                    .tag("flash", id);
                from = to;
            }
        }
        // A thin line that is gone at once, and a spark where it struck.
        Some(Good::ShoulderGun) => {
            let gone = 1.0 - left;
            let from = flash.from + along * (gone * 1.6).min(1.0);
            let part = flash.to - from;
            if part.length() > 1.0 {
                d.block(from + part * 0.5, vec3(part.length(), 0.5, 0.5), BOLT)
                    .orient(pointing(heading, tilt))
                    .shine(shine)
                    .no_shadow()
                    .tag("flash", id);
            }
            let side = (2.2 * left).max(0.1);
            d.block(flash.to, vec3(side, side, side), BOLT)
                .orient(Turn3::about(vec3(1.0, 0.4, 0.2), tick as f32 * 0.7))
                .shine(shine)
                .no_shadow()
                .tag("flash", id);
        }
        Some(_) => {
            for bit in 0..5_u32 {
                let (sin, cos) = trig::sin_cos(bit as f32 * 1.26 + id as f32);
                let far = 7.0 * (1.0 - left);
                let at = flash.from + vec3(cos * far, sin * far, (bit as f32 - 2.0) * far * 0.3);
                let side = (1.4 * left).max(0.1);
                d.block(at, vec3(side, side, side), BOLT).shine(shine).no_shadow().tag("flash", id);
            }
        }
        None => {
            // A blade's sweep from one side to the other.
            let swing = (0.5 - left) * 1.6;
            let turn = pointing(heading, tilt) * Turn3::about_z(swing);
            d.block(flash.from + turn.apply(vec3(9.0, 0.0, 0.0)), vec3(9.0, 1.6 * left + 0.1, 0.4), STEEL)
                .orient(turn)
                .no_shadow()
                .tag("flash", id);
        }
    }
}
