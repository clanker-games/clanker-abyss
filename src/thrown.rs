//! What a diver throws: a noise maker, which calls every hunter that hears it and is
//! what they go for; TNT, on a fuse; and a flare. They are thrown the way the diver
//! looks, by the button that drops a craft's decoy, from the water, the cay or a deck
//! under the sky.
//!
//! Each is state, in `World::arms.thrown`, and goes on by itself. A noise maker is
//! prey as a decoy is, [`Quarry::Lure`]: whatever goes for the one goes for the other.
//! None of it is kept in a save, as no shot is.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::arms::ArmsTuning;
use crate::craft::CraftKind;
use crate::crew::{At, Diver};
use crate::life::{Prey, Quarry};
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::ways::facing;
use crate::{Event, World, seabed, water};

/// What may be thrown, in the order a diver goes through them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Throw {
    #[default]
    Noise,
    Tnt,
    Flare,
}

impl Throw {
    pub const ALL: [Throw; 3] = [Throw::Noise, Throw::Tnt, Throw::Flare];

    pub const fn good(self) -> Good {
        match self {
            Throw::Noise => Good::NoiseMaker,
            Throw::Tnt => Good::Tnt,
            Throw::Flare => Good::Flare,
        }
    }

    /// Its name where there is little room.
    pub const fn title(self) -> &'static str {
        match self {
            Throw::Noise => "NOISE",
            Throw::Tnt => "TNT",
            Throw::Flare => "FLARE",
        }
    }

    pub const fn words(self) -> &'static str {
        match self {
            Throw::Noise => "throw noise",
            Throw::Tnt => "throw TNT",
            Throw::Flare => "throw a flare",
        }
    }

    pub const fn solid(self) -> &'static str {
        match self {
            Throw::Noise => "tool_noise",
            Throw::Tnt => "tool_tnt",
            Throw::Flare => "tool_flare",
        }
    }

    /// The one a diver would throw now: the one they chose while they have any of it,
    /// or else the first they have.
    pub fn of(chosen: Throw, pack: &Stock) -> Option<Throw> {
        let has = |what: &Throw| pack.count(what.good()) > 0;
        Some(chosen).filter(has).or(Throw::ALL.into_iter().find(has))
    }

    /// The next they have after this one: itself when it is all they have.
    pub fn next(self, pack: &Stock) -> Throw {
        let from = self as usize;
        let after = (1..Throw::ALL.len()).map(|by| Throw::ALL[(from + by) % Throw::ALL.len()]);
        after.into_iter().find(|what| pack.count(what.good()) > 0).unwrap_or(self)
    }
}

/// A thing thrown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thrown {
    pub id: u32,
    pub what: Throw,
    /// The member who threw it.
    pub by: u8,
    pub pos: Vec3,
    pub vel: Vec3,
    /// The steps until it is spent, or goes off.
    pub left: u32,
    /// The bites it takes yet.
    pub hp: i32,
}

/// The most out at once, all the crew's together.
const MOST: usize = 16;

/// The ball it is to rock, and a noise maker to a bite.
const BODY: f32 = 1.6;
const BITTEN: f32 = 4.0;

/// The share of its way it keeps from step to step in the water, and what a second
/// of falling adds over it.
const DRAG: f32 = 0.965;
const FALLS: f32 = 130.0;

/// The steps a thrown flare flies before it lights.
const FLARE_FLIES: u32 = 32;

/// The steps before a noise maker first calls: it is out of the hand by then.
const FIRST_CALL: u32 = 40;

impl Thrown {
    /// Whether it lies or drifts in the sea, and not in the air over it.
    pub fn wet(&self) -> bool {
        self.pos.z < 0.0
    }

    /// Whether it is a noise maker that rattles.
    pub fn calls(&self) -> bool {
        self.what == Throw::Noise && self.wet()
    }

    /// Whether the light on it is on: TNT's blinks, faster as its fuse runs out.
    pub fn blinks(&self, tick: u32) -> bool {
        match self.what {
            Throw::Tnt if self.left < 60 => self.left % 8 < 4,
            Throw::Tnt => self.left % 30 < 10,
            Throw::Noise => tick.wrapping_add(self.id * 7) % 24 < 10,
            Throw::Flare => false,
        }
    }

    /// One step of its way.
    fn moves(&mut self, tuning: &ArmsTuning, blocked: &impl Fn(Vec3) -> bool) {
        if self.wet() {
            self.vel = self.vel * DRAG - vec3(0.0, 0.0, tuning.throw_sinks * (1.0 - DRAG));
        } else {
            self.vel.z -= FALLS * DT;
        }
        let next = self.pos + self.vel * DT;
        if !blocked(next) {
            self.pos = next;
            return;
        }
        // Off a wall it falls, and on the floor it lies.
        self.vel = vec3(0.0, 0.0, self.vel.z.min(0.0) * 0.5);
        let down = self.pos + self.vel * DT;
        if blocked(down) {
            self.vel = Vec3::ZERO;
        } else {
            self.pos = down;
        }
    }
}

impl World {
    /// Where a diver throws from. None where they cannot: at a helm, in rooms.
    pub fn throws_from(&self, member: u8) -> Option<Vec3> {
        let diver = self.crew.get(member);
        let open = match diver.at {
            At::Water | At::Ashore => true,
            At::Deck { craft } => self.crafts.get(craft).is_some_and(|craft| matches!(craft.kind, CraftKind::Tender | CraftKind::Marlin | CraftKind::Rig)),
            At::Helm { .. } | At::Guns { .. } | At::Mount { .. } => false,
        };
        let head = if diver.at == At::Water { self.body(member) } else { self.head(member) };
        (open && diver.awake() && diver.build.is_none()).then_some(head)
    }

    /// What a diver would throw now, and how many of it they have.
    pub fn in_throwing_hand(&self, member: u8) -> Option<(Throw, u32)> {
        self.throws_from(member)?;
        let kit = &self.crew.get(member).kit;
        let what = Throw::of(kit.throws, &kit.pack)?;
        Some((what, kit.pack.count(what.good())))
    }

    /// The diver goes on to the next thing they have to throw.
    pub(crate) fn pick_throw(&mut self, member: u8) {
        if let Some((what, _)) = self.in_throwing_hand(member) {
            let kit = &mut self.crew.get_mut(member).kit;
            kit.throws = what.next(&kit.pack);
        }
    }

    /// The diver throws what they have chosen.
    pub(crate) fn throw(&mut self, member: u8, events: &mut Vec<Event>) {
        let Some(from) = self.throws_from(member) else {
            return;
        };
        let (heading, tilt) = self.view_of(member);
        let aim = facing(heading, tilt);
        let tuning = &self.tuning.arms;
        let diver = self.crew.get_mut(member);
        if diver.kit.throw_wait > 0 {
            return;
        }
        let Some(what) = Throw::of(diver.kit.throws, &diver.kit.pack) else {
            diver.kit.note("Nothing to throw: make a noise maker, scrap and wire");
            return;
        };
        if self.arms.thrown.len() >= MOST || !diver.kit.pack.take(what.good(), 1) {
            return;
        }
        diver.kit.throws = what;
        diver.kit.throw_wait = tuning.throw_wait;
        // Out of the hand, and never out of it into rock.
        let ahead = from + aim * 7.0;
        let pos = if seabed::solid(ahead, BODY) { from } else { ahead };
        let left = match what {
            Throw::Noise => tuning.noise_life,
            Throw::Tnt => tuning.tnt_fuse,
            Throw::Flare => FLARE_FLIES,
        };
        self.arms.thrown.push(Thrown {
            id: self.ids.next_id(),
            what,
            by: member,
            pos,
            vel: aim * tuning.throw_speed + diver.vel * 0.5 + vec3(0.0, 0.0, 12.0),
            left,
            hp: tuning.noise_hp,
        });
        events.push(Event::Threw { member, what, at: from.into() });
    }

    /// One step of all that has been thrown.
    pub(crate) fn step_thrown(&mut self, events: &mut Vec<Event>) {
        for diver in &mut self.crew.divers {
            diver.kit.throw_wait = diver.kit.throw_wait.saturating_sub(1);
        }
        if self.arms.thrown.is_empty() {
            return;
        }
        let tuning = self.tuning.arms.clone();
        let (crafts, tick) = (&self.crafts, self.tick);
        let blocked = |at: Vec3| seabed::solid(at, BODY) || crafts.walls(at, BODY, tick);
        let mut thrown = std::mem::take(&mut self.arms.thrown);
        for one in &mut thrown {
            one.moves(&tuning, &blocked);
            one.left = one.left.saturating_sub(1);
        }
        let mut calls: Vec<(Vec3, bool)> = Vec::new();
        for one in thrown.iter().filter(|one| one.calls() && one.hp > 0) {
            let age = tuning.noise_life.saturating_sub(one.left);
            if age >= FIRST_CALL && (age - FIRST_CALL).is_multiple_of(tuning.noise_every.max(1)) {
                calls.push((one.pos, age == FIRST_CALL));
            }
        }
        let (spent, on): (Vec<Thrown>, Vec<Thrown>) = thrown.into_iter().partition(|one| one.left == 0 || one.hp <= 0);
        self.arms.thrown = on;
        for (at, first) in calls {
            events.push(Event::Rattled { at: at.into() });
            water::bubble(&mut self.bubbles, at, self.tick);
            // By the boat nothing hunts, whatever it hears.
            if self.safe(at) {
                continue;
            }
            let count = self.life.alert(at, tuning.noise_heard);
            if first && count > 0 {
                events.push(Event::Alerted { count, at: at.into() });
            }
        }
        for one in spent {
            match one.what {
                Throw::Noise => water::bubble(&mut self.bubbles, one.pos, self.tick),
                Throw::Flare => self.supply.hands.light(&mut self.ids, one.pos, self.tick),
                Throw::Tnt => {
                    self.blast(one.pos, &tuning.tnt, None, events);
                }
            }
        }
    }

    /// The noise makers that rattle, as prey.
    pub(crate) fn rattlers(&self) -> impl Iterator<Item = Prey> {
        (self.arms.thrown.iter())
            .filter(|one| one.calls())
            .map(|one| Prey { who: Quarry::Lure(one.id), pos: one.pos, radius: BITTEN })
    }

    /// What has been thrown, in the water or in the air over it.
    pub(crate) fn draw_thrown(&self, d: &mut DrawList, eye: Vec3, reach: f32, wet: bool) {
        for one in self.arms.thrown.iter().filter(|one| one.wet() == wet && (one.pos - eye).length() < reach) {
            let still = one.vel.length() < 4.0;
            // It tumbles till it lies, and a rattler shivers.
            let turn = if still {
                Turn3::about_z(one.id as f32)
            } else {
                Turn3::about(vec3(0.3, 1.0, 0.2), one.left as f32 * 0.17)
            };
            let shiver = if one.calls() { trig::sin_cos(self.tick as f32 * 2.3).0 * 0.35 } else { 0.0 };
            let at = one.pos + vec3(shiver, -shiver, 0.0);
            d.solid(one.what.solid(), at).orient(turn).scale(1.25).tag("thrown", one.id);
            let shine = if wet { water::shine(at, eye, reach) } else { 1.0 };
            if one.blinks(self.tick) {
                d.block(at + vec3(0.0, 0.0, 2.6), vec3(1.5, 1.5, 1.5), if one.what == Throw::Tnt { FUSE } else { CALL })
                    .orient(turn)
                    .shine(shine)
                    .no_shadow()
                    .tag("thrown", one.id);
            }
            if one.calls() {
                // Its noise, seen: a ring of beads that runs out from it.
                let age = (self.tuning.arms.noise_life - one.left.min(self.tuning.arms.noise_life)) % 45;
                let out = 3.0 + age as f32 * 0.55;
                let wide = 0.7 * (1.0 - age as f32 / 45.0);
                for bead in 0..10_u32 {
                    let (sin, cos) = trig::sin_cos(bead as f32 / 10.0 * std::f32::consts::TAU);
                    d.block(at + vec3(cos * out, sin * out, 1.5), vec3(wide, wide, wide), CALL)
                        .shine(shine * 0.8)
                        .no_shadow()
                        .tag("thrown", one.id);
                }
            }
        }
    }

    /// Whether everything thrown is somewhere, and not over its time.
    pub(crate) fn check_thrown(&self) -> Result<(), String> {
        let wrong = self.arms.thrown.iter().find(|one| !one.pos.is_finite() || !one.vel.is_finite() || one.left == 0);
        match wrong {
            Some(one) => Err(format!("{:?} {} is nowhere or spent", one.what, one.id)),
            None if self.arms.thrown.len() > MOST => Err(format!("{} things thrown, more than {MOST}", self.arms.thrown.len())),
            None => Ok(()),
        }
    }
}

const FUSE: Color = Color::hex(0xff_3a_2a);
const CALL: Color = Color::hex(0x8a_ff_c8);

/// Whether a diver has anything to throw, for the hint bar.
pub fn may_pick(diver: &Diver) -> bool {
    Throw::ALL.iter().filter(|what| diver.kit.pack.count(what.good()) > 0).count() > 1
}
