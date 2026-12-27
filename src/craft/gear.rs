//! What a craft does beside swim and shoot: the sonar's ping, the arc ring's
//! shock, and decoys.
//!
//! A ping runs out from the craft; what it has passed shows on the picture
//! for a while, creature and ore, and what hears it may come. The shock hurts
//! and throws off whatever is close to the hull. A decoy drifts and calls:
//! hunters go for it before they go for a craft.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::deck::Frame;
use crate::compass::clear_of;
use crate::life::Life;
use crate::seabed;
use crate::sub::unit;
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
/// How far out a shock shows, and the steps it does for.
const ARC_SHOWS: f32 = 46.0;
pub const ARC_STEPS: u32 = 24;

/// A craft's gear, as it stands.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gear {
    pub ping: Option<Ping>,
    pub ping_wait: u32,
    pub arc_wait: u32,
    /// The step of the last shock, while it shows.
    pub arc: Option<u32>,
    pub decoy_wait: u32,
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
        for wait in [&mut self.ping_wait, &mut self.arc_wait, &mut self.decoy_wait] {
            *wait = wait.saturating_sub(1);
        }
        if self.ping.is_some_and(|ping| ping.over(tick, tuning)) {
            self.ping = None;
        }
        if self.arc.is_some_and(|born| tick.wrapping_sub(born) >= ARC_STEPS) {
            self.arc = None;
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

    /// Shock whatever is close to the hull. The creatures it killed, or None
    /// when it cannot yet.
    pub fn shock(
        &mut self,
        (frame, balls): (&Frame, &[(f32, f32)]),
        power: &mut f32,
        life: &mut Life,
        tick: u32,
        tuning: &GearTuning,
    ) -> Option<Vec<u32>> {
        if self.arc_wait > 0 || *power < tuning.arc_uses {
            return None;
        }
        *power -= tuning.arc_uses;
        self.arc_wait = tuning.arc_wait;
        self.arc = Some(tick);
        let mut killed = Vec::new();
        for creature in &mut life.creatures {
            // What has hold of her is shocked wherever the middle of it is.
            let holds = creature.grips().is_some();
            if from_hull(frame, balls, creature.pos) > tuning.arc_reach + if holds { 20.0 } else { 0.0 } {
                continue;
            }
            let axis = frame.to_world(vec3(frame.to_local(creature.pos).x, 0.0, 0.0));
            creature.struck(tuning.arc_damage, unit(creature.pos - axis) * 140.0, 90);
            creature.loosen();
            if creature.hp <= 0 {
                killed.push(creature.id);
            }
        }
        life.bury();
        Some(killed)
    }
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

/// The shock's part of the scene: rings of light that run out from the hull.
pub fn draw_arc(d: &mut DrawList, frame: &Frame, balls: &[(f32, f32)], born: u32, tick: u32, shine: f32) {
    let age = tick.wrapping_sub(born) as f32 / ARC_STEPS as f32;
    for (index, (along, radius)) in balls.iter().enumerate() {
        let out = radius + 6.0 + ARC_SHOWS * age;
        for bolt in 0..8 {
            let turn = (bolt as f32 + (index as f32 * 0.37) + (tick / 3 % 5) as f32 * 0.2) / 8.0;
            let (sin, cos) = trig::sin_cos(turn * std::f32::consts::TAU);
            let at = frame.to_world(vec3(along + (bolt % 3) as f32 * 9.0 - 9.0, cos * out, sin * out));
            d.block(at, vec3(9.0 * (1.2 - age), 2.0, 2.0), SPARK)
                .turn(frame.heading + bolt as f32)
                .shine(shine)
                .no_shadow()
                .tag("arc", index as u32);
        }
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
