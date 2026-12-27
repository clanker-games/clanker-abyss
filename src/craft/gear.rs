//! What a craft does beside swim and shoot: the sonar's ping, the arc ring's
//! shock, and decoys.
//!
//! A ping runs out from the craft; what it has passed shows on the picture
//! for a while, creature and ore, and what hears it may come. The shock hurts
//! and throws off whatever is within its reach of the hull, and takes no power when
//! nothing is. A decoy drifts and calls:
//! hunters go for it before they go for a craft.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::deck::Frame;
use crate::compass::clear_of;
use crate::life::{Creature, Life};
use crate::seabed;
use crate::sub::{heading_tilt, pointing, unit};
use crate::{pieces, water};

/// The numbers of all three.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearTuning {
    /// Units a second a ping runs out, the steps its marks show for after it
    /// has passed them, the steps between two, the power each takes, and the
    /// share of its reach it is heard within.
    pub ping_speed: f32,
    pub ping_shows: u32,
    pub ping_wait: u32,
    pub ping_uses: f32,
    pub ping_heard: f32,
    /// How far from the hull the shock reaches, the hits it takes from each,
    /// the steps between two, and the power each takes.
    pub arc_reach: f32,
    pub arc_damage: i32,
    pub arc_wait: u32,
    pub arc_uses: f32,
    /// The steps a decoy calls for, the most out at once, the bites it takes,
    /// how far it is heard, and the steps between two.
    pub decoy_life: u32,
    pub decoy_most: usize,
    pub decoy_hp: i32,
    pub decoy_heard: f32,
    pub decoy_wait: u32,
}

/// A ping on its way out, or its marks fading.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ping {
    pub at: Vec3,
    pub reach: f32,
    pub born: u32,
}

impl Ping {
    /// How far it has run by `tick`.
    pub fn ring(&self, tick: u32, tuning: &GearTuning) -> f32 {
        (tick.wrapping_sub(self.born) as f32 * DT * tuning.ping_speed).min(self.reach)
    }

    /// How brightly a thing at `at` shows, from 1 as the ping passes it down
    /// to nothing.
    pub fn shows(&self, at: Vec3, tick: u32, tuning: &GearTuning) -> f32 {
        let far = (at - self.at).length();
        let passed = tick.wrapping_sub(self.born) as f32 * DT * tuning.ping_speed - far;
        if far > self.reach || passed < 0.0 {
            return 0.0;
        }
        let since = passed / tuning.ping_speed / DT;
        (1.0 - since / tuning.ping_shows.max(1) as f32).max(0.0)
    }

    pub fn over(&self, tick: u32, tuning: &GearTuning) -> bool {
        let runs = self.reach / tuning.ping_speed.max(1.0) / DT;
        tick.wrapping_sub(self.born) as f32 > runs + tuning.ping_shows as f32
    }
}

/// A decoy in the water.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decoy {
    pub id: u32,
    pub pos: Vec3,
    pub left: u32,
    pub hp: i32,
}

/// How wide a decoy is to what bites it.
pub const DECOY_RADIUS: f32 = 4.0;
/// How far out a shock's rings run, about as far as it reaches, and the steps a
/// shock shows for.
const ARC_SHOWS: f32 = 104.0;
pub const ARC_STEPS: u32 = 34;

/// The steps before a ring that found nothing near may be tried again.
const ARC_TRIES: u32 = 30;

/// A craft's gear, as it stands.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gear {
    pub ping: Option<Ping>,
    pub ping_wait: u32,
    pub arc_wait: u32,
    /// The step of the last shock, while it shows, and where each creature was that
    /// it struck.
    pub arc: Option<u32>,
    #[serde(default)]
    pub arcs: Vec<Vec3>,
    pub decoy_wait: u32,
    /// Steps until the small sub's gun fires again.
    #[serde(default)]
    pub rivet_wait: u32,
}

/// What a shock did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shocked {
    /// How many it struck, and those of them it killed.
    pub struck: u32,
    pub killed: Vec<u32>,
}

/// Why the ring gives no shock. It takes no power for that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoShock {
    /// It charges, for this many steps more.
    Charging(u32),
    NoPower,
    /// Nothing is within its reach.
    NothingNear,
}

/// How far a place is from a hull that is a row of balls; under 0 inside it.
pub fn from_hull(frame: &Frame, balls: &[(f32, f32)], at: Vec3) -> f32 {
    let at = frame.to_local(at);
    (balls.iter())
        .map(|(along, radius)| (at - vec3(*along, 0.0, 0.0)).length() - radius)
        .fold(f32::MAX, f32::min)
}

impl Gear {
    /// One step of its waits.
    pub fn step(&mut self, tick: u32, tuning: &GearTuning) {
        for wait in [&mut self.ping_wait, &mut self.arc_wait, &mut self.decoy_wait, &mut self.rivet_wait] {
            *wait = wait.saturating_sub(1);
        }
        if self.ping.is_some_and(|ping| ping.over(tick, tuning)) {
            self.ping = None;
        }
        if self.arc.is_some_and(|born| tick.wrapping_sub(born) >= ARC_STEPS) {
            self.arc = None;
            self.arcs.clear();
        }
    }

    /// Send a ping, if there is a sonar, the power and the time for one. How
    /// many creatures heard it and hunt.
    pub fn send_ping(
        &mut self,
        (at, reach): (Vec3, f32),
        power: &mut f32,
        life: &mut Life,
        tick: u32,
        tuning: &GearTuning,
    ) -> Option<u32> {
        if reach <= 0.0 || self.ping_wait > 0 || *power < tuning.ping_uses {
            return None;
        }
        *power -= tuning.ping_uses;
        self.ping_wait = tuning.ping_wait;
        self.ping = Some(Ping {
            at,
            reach,
            born: tick,
        });
        Some(life.alert(at, reach * tuning.ping_heard))
    }

    /// Shock whatever is within the ring's reach of the hull. With nothing there it
    /// only crackles, and costs nothing.
    pub fn shock(
        &mut self,
        (frame, balls): (&Frame, &[(f32, f32)]),
        power: &mut f32,
        life: &mut Life,
        tick: u32,
        tuning: &GearTuning,
    ) -> Result<Shocked, NoShock> {
        if self.arc_wait > 0 {
            return Err(NoShock::Charging(self.arc_wait));
        }
        if *power < tuning.arc_uses {
            return Err(NoShock::NoPower);
        }
        self.arc = Some(tick);
        self.arcs.clear();
        if in_shock((frame, balls), life, tuning).next().is_none() {
            self.arc_wait = ARC_TRIES;
            return Err(NoShock::NothingNear);
        }
        *power -= tuning.arc_uses;
        self.arc_wait = tuning.arc_wait;
        let mut shocked = Shocked::default();
        for creature in &mut life.creatures {
            if !shocks((frame, balls), creature, tuning) {
                continue;
            }
            let axis = frame.to_world(vec3(frame.to_local(creature.pos).x, 0.0, 0.0));
            creature.struck(tuning.arc_damage, unit(creature.pos - axis) * 140.0, 90);
            self.arcs.push(creature.pos);
            shocked.struck += 1;
            creature.loosen();
            if creature.hp <= 0 {
                shocked.killed.push(creature.id);
            }
        }
        life.bury();
        Ok(shocked)
    }
}

/// The creatures a shock would strike now.
pub fn in_shock<'a>((frame, balls): (&'a Frame, &'a [(f32, f32)]), life: &'a Life, tuning: &'a GearTuning) -> impl Iterator<Item = &'a Creature> {
    (life.creatures.iter()).filter(move |creature| shocks((frame, balls), creature, tuning))
}

/// Whether the arc ring reaches a creature. What has hold of her it does wherever the
/// middle of it is.
fn shocks((frame, balls): (&Frame, &[(f32, f32)]), creature: &Creature, tuning: &GearTuning) -> bool {
    let reach = tuning.arc_reach + if creature.grips().is_some() { 20.0 } else { 0.0 };
    !creature.kind.calm() && from_hull(frame, balls, creature.pos) <= reach
}

/// Let a decoy go at `at`, if fewer than the most are out.
pub fn drop_decoy(
    decoys: &mut Vec<Decoy>,
    gear: &mut Gear,
    at: Vec3,
    ids: &mut Ids,
    tuning: &GearTuning,
) -> Option<u32> {
    if gear.decoy_wait > 0 || decoys.len() >= tuning.decoy_most {
        return None;
    }
    gear.decoy_wait = tuning.decoy_wait;
    let id = ids.next_id();
    decoys.push(Decoy {
        id,
        pos: at,
        left: tuning.decoy_life,
        hp: tuning.decoy_hp,
    });
    Some(id)
}

/// One step of the decoys: each sinks a little and calls until it is spent.
pub fn step_decoys(decoys: &mut Vec<Decoy>) {
    decoys.retain_mut(|decoy| {
        let next = decoy.pos - vec3(0.0, 0.0, 3.0 * DT);
        if !seabed::blocked(next, DECOY_RADIUS) {
            decoy.pos = next;
        }
        decoy.left = decoy.left.saturating_sub(1);
        decoy.left > 0 && decoy.hp > 0
    });
}

const SPARK: Color = Color::hex(0xb8_ff_f2);

/// The shock's part of the scene: rings of light that run out from the hull as far as
/// it reaches, and a crooked bolt to each creature it struck.
pub fn draw_arc(d: &mut DrawList, frame: &Frame, balls: &[(f32, f32)], gear: &Gear, tick: u32, shine: f32) {
    let Some(born) = gear.arc else {
        return;
    };
    let age = tick.wrapping_sub(born) as f32 / ARC_STEPS as f32;
    // One that struck nothing is only a crackle on the plates.
    let struck = !gear.arcs.is_empty();
    let left = (1.0 - age).max(0.0);
    let shine = shine * if struck { 1.0 } else { 0.6 };
    let grown = 1.0 - left * left;
    for (index, (along, radius)) in balls.iter().enumerate() {
        let out = radius + 6.0 + grown * if struck { ARC_SHOWS } else { 10.0 };
        for bolt in 0..12 {
            let turn = (bolt as f32 + (index as f32 * 0.37) + (tick / 3 % 5) as f32 * 0.2) / 12.0;
            let (sin, cos) = trig::sin_cos(turn * std::f32::consts::TAU);
            let at = frame.to_world(vec3(along + (bolt % 3) as f32 * 9.0 - 9.0, cos * out, sin * out));
            let wide = 0.4 + 2.2 * left;
            // Water carries it and air does not.
            if at.z > -3.0 {
                continue;
            }
            d.block(at, vec3(6.0 + 10.0 * left, wide, wide), SPARK)
                .turn(frame.heading + bolt as f32)
                .shine(shine * left)
                .no_shadow()
                .tag("arc", index as u32);
        }
    }
    // It crawls over her bow, where the helm looks out.
    for fork in 0..9_u32 {
        let (sin, cos) = trig::sin_cos(fork as f32 * 0.7 + born as f32);
        let near = frame.to_world(vec3(178.0, cos * 26.0, sin * 20.0));
        let far = frame.to_world(vec3(196.0 + 26.0 * grown, cos * (40.0 + 60.0 * grown), sin * (30.0 + 46.0 * grown)));
        draw_bolt(d, (near, far), if struck { 1.5 } else { 0.6 } * left, shine, tick, 200 + fork);
    }
    for (index, &to) in gear.arcs.iter().enumerate() {
        // From the plates nearest it.
        let local = frame.to_local(to);
        let from = (balls.iter())
            .map(|&(along, radius)| (vec3(along, 0.0, 0.0), radius))
            .min_by(|a, b| ((local - a.0).length() - a.1).total_cmp(&((local - b.0).length() - b.1)))
            .map(|(middle, radius)| frame.to_world(middle + unit(local - middle) * radius));
        if let Some(from) = from {
            draw_bolt(d, (from, to), 3.4 * left, shine, tick, index as u32);
        }
    }
}

/// A crooked bolt of light between two places, another way every other step.
fn draw_bolt(d: &mut DrawList, (from, to): (Vec3, Vec3), wide: f32, shine: f32, tick: u32, id: u32) {
    if wide < 0.1 {
        return;
    }
    let along = to - from;
    let bits = ((along.length() / 14.0) as u32).clamp(3, 12);
    let mut was = from;
    for bit in 1..=bits {
        let share = bit as f32 / bits as f32;
        let jag = |salt: u32| (seabed::mixed((tick / 2 + bit) as i32, id as i32, salt) % 100) as f32 / 100.0 - 0.5;
        let off = if bit == bits { 0.0 } else { 13.0 };
        let next = from + along * share + vec3(jag(1), jag(2), jag(3)) * off;
        let part = next - was;
        let (heading, tilt) = heading_tilt(part);
        if was.z.max(next.z) > -1.0 {
            was = next;
            continue;
        }
        d.block(was + part * 0.5, vec3(part.length().max(0.5), wide, wide), SPARK)
            .orient(pointing(heading, tilt))
            .shine(shine)
            .no_shadow()
            .tag("arc", 100 + id);
        was = next;
    }
}

pub fn draw_decoys(d: &mut DrawList, decoys: &[Decoy], eye: Vec3, reach: f32, tick: u32) {
    for decoy in decoys {
        let beat = (tick % 24) as f32 / 24.0;
        pieces::solid(d, "beacon", decoy.pos, water::shine(decoy.pos, eye, reach)).turn(tick as f32 * 0.05).scale(0.7).tag("decoy", decoy.id);
        d.solid("bubble", decoy.pos + vec3(0.0, 0.0, 4.0))
            .scale(1.0 + beat * 6.0)
            .no_shadow()
            .tag("decoy", decoy.id);
    }
}

/// A thing a ping can find: a creature or ore, its mark's color and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub id: u32,
    pub at: Vec3,
    pub color: Color,
    pub size: f32,
}

/// The ping's marks over the scene, brighter the newer.
pub fn draw_ping(
    d: &mut DrawList,
    ping: &Ping,
    (camera, canvas): (&Camera3, (u32, u32)),
    found: &[Found],
    tick: u32,
    tuning: &GearTuning,
) {
    let on = |at: Vec2| {
        at.x >= 0.0 && at.y >= 0.0 && at.x < canvas.0 as f32 && at.y < canvas.1 as f32
    };
    let mut mark = |id: u32, at: Vec3, color: Color, size: f32| {
        let bright = ping.shows(at, tick, tuning);
        if bright <= 0.0 {
            return;
        }
        // It is drawn after the HUD, and what is under the compass is not shown.
        let clear = |place: &Vec2| {
            let mark = Rect::centered(*place, size, size);
            clear_of(mark) == mark
        };
        if let Some(place) = camera.project(at, canvas).filter(|place| on(*place) && clear(place)) {
            let color = Color::rgba(color.r, color.g, color.b, (bright * 230.0) as u8);
            d.rect_outline(Rect::centered(place, size, size), color).tag("ping", id);
            d.rect(Rect::centered(place, 2.0, 2.0), color).tag("ping", id);
        }
    };
    for thing in found {
        mark(thing.id, thing.at, thing.color, thing.size);
    }
}
