//! The giant squid: how it comes at what it hunts, how it holds it, and how its
//! arms go. And the holding itself, [`Grip`], which a coiler does too, with its
//! whole body.
//!
//! It is seen before it strikes. Once it has found somebody it goes round them at a
//! distance with its lights running ([`Hunt::grapple`]), stops, flings its arms wide
//! with every light lit, and comes. What it reaches it holds: a diver before its
//! beak, a small sub in its arms, and the large sub by the ring of her hull. It
//! squeezes until it is made to let go, by blows, by a shock, or by a diver who
//! struggles. Hurt enough, it leaves a cloud of ink and swims home, once.
//!
//! +x of its own frame is where its arms point. It hunts with them ahead, and
//! swims any distance the other way round, its point first.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::beasts::Rig;
use crate::leviathans::Does;
use crate::life::{Breed, Creature, Hunt, Kind, Life, Mood, Prey, Quarry, body, held, in_way, left, steer};
use crate::seabed::rock_between;
use crate::ways::{between, facing, heading_tilt, mix, pointing, smooth, unit, wrapped};

/// What a creature that can hold is at with its arms, or its coils.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Grip {
    /// Whom it holds.
    pub who: Option<Quarry>,
    /// The middle of what it holds, or last held, the line it is long by, and how
    /// wide it is.
    pub pos: Vec3,
    pub axis: Vec3,
    pub wide: f32,
    /// The way from that to the one that holds it.
    pub side: Vec3,
    /// The steps it has held it, and the hits it has taken meanwhile.
    pub steps: u32,
    pub hurt: i32,
    /// How far round it the arms are, how wide they are flung, how far the two long
    /// ones are out to `pos`, and how brightly it is lit, each from 0 to 1 and moved
    /// to little by little.
    pub share: f32,
    pub flare: f32,
    pub reach: f32,
    pub flash: f32,
    /// Whether it has fled once from its wounds: the next time it fights on.
    pub fled: bool,
}

/// The numbers of what holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GripTuning {
    /// How far off the squid stops to fling its arms wide, the steps it does, and how
    /// many times its speed it then comes at, for how many steps at the most.
    pub from: f32,
    pub wind: u32,
    pub speed: f32,
    pub steps: u32,
    /// The steps from when it finds somebody to its first strike, and from one to the
    /// next.
    pub warns: u32,
    pub wait: u32,
    /// How far its long arms catch a diver from, and what is no diver.
    pub catches: f32,
    pub catches_hull: f32,
    /// The steps between two squeezes of a diver, and of a hull.
    pub squeeze: u32,
    pub squeeze_hull: u32,
    /// What makes it let go, 3 for a hit and 1 for a pull of who is held: of a diver, of a small craft and of a large one,
    /// and the steps it holds a craft at the most.
    pub frees: i32,
    pub frees_craft: i32,
    pub frees_large: i32,
    pub most: u32,
    /// The share of its hits left at which it flees, once.
    pub flees: f32,
    /// The steps for which it turns a diver to face it.
    pub turns: u32,
    /// The share of its speed a small craft and a large one keep each step in its arms.
    pub drags: f32,
    pub drags_large: f32,
    /// A coiler: what frees a diver of it, the steps it holds, and those
    /// between two squeezes.
    pub coil_frees: i32,
    pub coil_most: u32,
    pub coil_squeeze: u32,
}

pub(crate) fn grip_since_v0_9() -> GripTuning {
    GripTuning {
        from: 210.0,
        wind: 54,
        speed: 2.7,
        steps: 62,
        warns: 330,
        wait: 260,
        catches: 62.0,
        catches_hull: 34.0,
        squeeze: 60,
        squeeze_hull: 90,
        frees: 18,
        frees_craft: 36,
        frees_large: 72,
        most: 1080,
        flees: 0.35,
        turns: 45,
        drags: 0.93,
        drags_large: 0.985,
        coil_frees: 8,
        coil_most: 260,
        coil_squeeze: 50,
    }
}

/// Where a held diver is, ahead of its middle: before its beak.
const MOUTH: f32 = 27.0;
/// How far from the hull it holds its middle is.
const OFF_HULL: f32 = 25.0;
/// How far behind a diver in its arms their eye is.
pub(crate) const SEEN_FROM: f32 = 118.0;
/// How far a diver is drawn in a step.
const REELS: f32 = 1.5;
/// How far a coiler's middle is from the diver it is round.
const COILS: f32 = 7.0;
/// The steps it flees for with its ink behind it.
const LEAVES: u32 = 540;

/// Its eyes: where each is in its own frame, how wide the ball is that counts as a hit
/// in one, and how many times a hit there is worth.
pub const EYES: [Vec3; 2] = [vec3(3.0, 14.0, 2.4), vec3(3.0, -14.0, 2.4)];
pub const EYE_WIDE: f32 = 9.0;
pub const EYE_WORTH: i32 = 3;

/// The balls it is to what strikes it, along it and how wide: the head, and the
/// mantle behind it.
pub const SPINE: [(f32, f32); 5] = [(6.0, 14.5), (-18.0, 18.5), (-44.0, 18.5), (-70.0, 14.0), (-94.0, 9.0)];
/// How far of it there is from its middle, arms and all.
pub const LONG: f32 = 260.0;

impl Grip {
    pub fn holds(&self) -> bool {
        self.who.is_some()
    }

    /// Let go of whatever it holds.
    pub fn loose(&mut self) {
        self.who = None;
        self.steps = 0;
        self.hurt = 0;
    }

    fn take(&mut self, prey: &Prey, side: Vec3, axis: Vec3) {
        self.who = Some(prey.who);
        self.pos = prey.pos;
        self.wide = prey.radius;
        self.side = side;
        self.axis = axis;
        self.steps = 0;
        self.hurt = 0;
    }

    /// Move what shows a part of the way to what it is at.
    fn ease(&mut self, flare: f32, reach: f32, flash: f32) {
        let to = |now: &mut f32, then: f32, share: f32| *now += (then - *now) * share;
        to(&mut self.share, if self.who.is_some() { 1.0 } else { 0.0 }, 0.09);
        to(&mut self.flare, flare, 0.1);
        let goes = if reach > self.reach { 0.16 } else { 0.06 };
        to(&mut self.reach, reach, goes);
        to(&mut self.flash, flash, 0.12);
    }
}

impl Creature {
    /// Whom it holds.
    pub fn grips(&self) -> Option<Quarry> {
        self.grip.as_ref().and_then(|grip| grip.who)
    }

    /// Where a diver it holds is kept.
    pub(crate) fn keeps_at(&self) -> Vec3 {
        match self.kind {
            Kind::Squid => self.pos + facing(self.heading, self.tilt) * MOUTH,
            _ => self.grip.as_ref().map_or(self.pos, |grip| grip.pos),
        }
    }

    /// A diver it holds struggles.
    pub(crate) fn struggled(&mut self) {
        if let Some(grip) = &mut self.grip {
            grip.hurt += 1;
        }
    }

    /// A shock, which no arm holds on through.
    pub fn loosen(&mut self) {
        if let Some(grip) = &mut self.grip {
            grip.hurt += 1000;
        }
    }

    /// Where its eyes are, for one whose eyes are worth a hit.
    pub fn eyes(&self) -> impl Iterator<Item = Vec3> {
        let turn = pointing(self.heading, self.tilt);
        let eyes: &'static [Vec3] = if self.kind == Kind::Squid { &EYES } else { &[] };
        let pos = self.pos;
        eyes.iter().map(move |eye| pos + turn.apply(*eye))
    }

    /// How many times what a hit at a place is worth: more in the squid's eye.
    pub fn worth_at(&self, at: Vec3) -> i32 {
        if self.eyes().any(|eye| (eye - at).length() <= EYE_WIDE) { EYE_WORTH } else { 1 }
    }
}

/// Turn one that holds or hunts with its arms ahead toward a way, a part of the way.
fn look(creature: &mut Creature, way: Vec3, share: f32) {
    if way.length() < 1e-3 {
        return;
    }
    let (heading, tilt) = heading_tilt(way);
    let turned = (wrapped(heading - creature.heading) * share).clamp(-0.09, 0.09);
    creature.heading = wrapped(creature.heading + turned);
    creature.tilt += ((tilt.clamp(-1.45, 1.45) - creature.tilt) * share).clamp(-0.05, 0.05);
    creature.bend += ((turned * 14.0).clamp(-1.0, 1.0) - creature.bend) * 0.08;
}

/// How far aside of its head a diver in its arms may look for their stroke to go where
/// they look: as far as its eyes are.
const AIMS: f32 = 0.8;

impl Life {
    /// The way a stroke of a diver goes: of one who is held, to what has them, unless
    /// they look at its head or an eye of it themself.
    pub fn struck_from_its_arms(&self, member: u8, from: Vec3, aim: Vec3) -> Vec3 {
        let holder = self.creatures.iter().find(|creature| creature.grips() == Some(Quarry::Diver(member)));
        let Some(holder) = holder else { return aim };
        let to = unit(holder.pos - from);
        if aim.dot(to) > AIMS { aim } else { to }
    }
}

impl Hunt<'_> {
    /// One step of the giant squid's mind. Whether it has moved itself, as one does that
    /// holds: else it goes by its speed.
    pub(crate) fn grapple(&mut self, creature: &mut Creature) -> bool {
        let tuning = self.tuning;
        let numbers = &tuning.grip;
        let breed = tuning.breed(creature.kind);
        let mut grip = creature.grip.take().unwrap_or_default();
        // Hurt enough it goes, once, and leaves its ink.
        if !grip.fled && (creature.hp as f32) < breed.hp as f32 * numbers.flees {
            grip.fled = true;
            grip.loose();
            creature.mood = Mood::Flee { steps: LEAVES };
            creature.raids = None;
            self.ink.push(creature.pos + facing(creature.heading, creature.tilt) * 20.0);
            self.tell(creature, Does::Inks);
        }
        if grip.holds() {
            let on = self.hold(creature, &mut grip, breed);
            creature.grip = Some(grip);
            return on;
        }
        let picked = self.pick(creature);
        // What it is lit by and how its arms are, by what it is at.
        let (flare, reach, flash) = match creature.mood {
            Mood::Wind { .. } => (1.0, 0.0, 1.0),
            Mood::Charge { .. } => (0.25, 1.0, 1.0),
            Mood::Hunt => (0.12, 0.0, 0.45 + 0.3 * trig::sin((self.tick % 64) as f32 / 64.0 * TAU)),
            Mood::Recoil { .. } => (0.45, 0.0, 0.2),
            _ => (0.0, 0.0, 0.08),
        };
        grip.ease(flare, reach, flash);
        let Some((index, far, toward)) = picked else {
            self.prowl(creature, breed);
            creature.grip = Some(grip);
            return false;
        };
        let prey = self.prey[index];
        let looks = self.tick.wrapping_add(creature.id).is_multiple_of(8);
        let clear = |creature: &Creature| !rock_between(creature.pos, prey.pos);
        match creature.mood {
            Mood::Flee { steps } => {
                // Down and away, point first.
                let home = creature.home - creature.pos;
                let away = if home.length() > 200.0 { unit(unit(home) - toward * 0.8) } else { toward * -1.0 };
                steer(creature, vec3(away.x, away.y, away.z.min(0.1)) * (breed.speed * 1.6), 0.05);
                look(creature, creature.vel * -1.0, 0.12);
                creature.mood = left(steps, Mood::Roam, |steps| Mood::Flee { steps });
            }
            Mood::Roam => {
                if looks && far <= breed.sight && clear(creature) {
                    creature.mood = Mood::Hunt;
                    creature.bite_wait = numbers.warns;
                    creature.unseen = 0;
                    self.events.push(Event::Spotted { creature: creature.id, kind: creature.kind, at: creature.pos.into() });
                    self.tell(creature, Does::Stirs);
                } else {
                    self.prowl(creature, breed);
                }
            }
            Mood::Hunt => {
                if self.gives_up(creature, far, looks && !clear(creature), looks) {
                    creature.mood = Mood::Roam;
                    creature.goal = creature.home;
                } else if creature.bite_wait == 0 && far <= numbers.from && clear(creature) {
                    creature.mood = Mood::Wind { steps: numbers.wind.max(1) };
                } else {
                    self.goes_round(creature, &prey, far, toward, breed);
                }
            }
            Mood::Wind { steps } => {
                steer(creature, toward * (breed.speed * -0.12), 0.1);
                look(creature, toward, 0.14);
                creature.goal = prey.pos;
                creature.mood = left(steps, Mood::Charge { steps: numbers.steps }, |steps| Mood::Wind { steps });
            }
            Mood::Charge { steps } => {
                // It bends after its prey at first, and then goes on along its line.
                if steps + 22 > numbers.steps {
                    creature.goal = prey.pos + toward * 60.0;
                }
                grip.pos = prey.pos;
                steer(creature, unit(creature.goal - creature.pos) * (breed.speed * numbers.speed), 0.2);
                look(creature, creature.goal - creature.pos, 0.2);
                let catches = if matches!(prey.who, Quarry::Diver(_)) { numbers.catches } else { numbers.catches_hull };
                let ahead = facing(creature.heading, creature.tilt).dot(toward) > 0.6;
                if far <= catches && ahead && clear(creature) {
                    self.seize(creature, &mut grip, index);
                } else {
                    creature.mood = left(steps, Mood::Recoil { steps: 40 }, |steps| Mood::Charge { steps });
                    if matches!(creature.mood, Mood::Recoil { .. }) || creature.stuck > 6 {
                        creature.mood = Mood::Recoil { steps: 40 };
                        creature.bite_wait = numbers.wait;
                    }
                }
            }
            Mood::Dazed { steps } | Mood::Recoil { steps } => {
                let round = vec3(-toward.y, toward.x, 0.15) * if creature.id.is_multiple_of(2) { 1.0 } else { -1.0 };
                steer(creature, unit(toward * -0.8 + round * 0.6) * (breed.speed * 0.9), 0.06);
                look(creature, toward, 0.06);
                creature.mood = left(steps, Mood::Hunt, |steps| Mood::Recoil { steps });
            }
        }
        creature.grip = Some(grip);
        false
    }

    /// Whether a leviathan gives a prey up: it is far off, or has been out of its sight
    /// for long, in a cave too narrow for it.
    pub(crate) fn gives_up(&self, creature: &mut Creature, far: f32, hid: bool, looks: bool) -> bool {
        let numbers = &self.tuning.leviathan;
        if hid {
            creature.unseen += 8;
        } else if looks {
            creature.unseen = creature.unseen.saturating_sub(24);
        }
        let over = creature.raids.is_none() && (far > numbers.lose || creature.unseen > numbers.unseen);
        if over {
            creature.unseen = 0;
            creature.stuck = 0;
        }
        over
    }

    /// Round what it hunts, seen, until it is time to strike.
    fn goes_round(&mut self, creature: &mut Creature, prey: &Prey, far: f32, toward: Vec3, breed: &Breed) {
        let numbers = &self.tuning.grip;
        // Nearer as the strike comes.
        let waits = (creature.bite_wait as f32 / numbers.wait.max(1) as f32).min(1.0);
        let ring = numbers.from * (0.62 + 0.28 * waits);
        let side = if creature.id.is_multiple_of(2) { 1.0 } else { -1.0 };
        let round = vec3(-toward.y, toward.x, 0.0) * side;
        let off = ((far - ring) / (ring * 0.5)).clamp(-1.0, 1.0);
        // A little under what it hunts, looking up at it.
        let under = ((prey.pos.z - 26.0 - creature.pos.z) / 60.0).clamp(-0.5, 0.5);
        let way = unit(toward * off + round * (1.0 - off.abs() * 0.7) + vec3(0.0, 0.0, under));
        let lifts = if creature.stuck > 30 { vec3(0.0, 0.0, 1.4) } else { Vec3::ZERO };
        let hurries = far > ring * 1.7;
        let fast = breed.speed * if hurries { 1.15 } else { 0.62 };
        steer(creature, unit(way + lifts) * fast, 0.05);
        // From afar it comes point first, and turns its arms to them as it slows.
        if hurries {
            look(creature, creature.vel * -1.0, 0.07);
        } else {
            look(creature, toward, 0.07);
        }
    }

    /// About its home, slowly, point first.
    fn prowl(&mut self, creature: &mut Creature, breed: &Breed) {
        if let Some(at) = creature.raids {
            // On its way to what called it.
            let to = at - creature.pos;
            if to.length() < 120.0 {
                creature.raids = None;
            }
            let over = if creature.stuck > 40 { vec3(0.0, 0.0, 1.5) } else { Vec3::ZERO };
            steer(creature, unit(unit(to) + over) * (breed.speed * 1.3), 0.06);
            look(creature, creature.vel * -1.0, 0.07);
            return;
        }
        creature.mood = match creature.mood {
            Mood::Flee { steps } => left(steps, Mood::Roam, |steps| Mood::Flee { steps }),
            _ => Mood::Roam,
        };
        let to = creature.goal - creature.pos;
        if to.length() < 40.0 || creature.stuck > 40 {
            creature.stuck = 0;
            let wide = 420.0;
            let goal = creature.home + vec3(self.rng.range_f32(-wide, wide), self.rng.range_f32(-wide, wide), self.rng.range_f32(-60.0, 90.0));
            creature.goal = held(goal, body(breed) + 20.0, crate::seabed::CEILING);
        }
        // In long pushes, each let run out before the next.
        let push = 0.55 + 0.45 * trig::sin((creature.beat % 256) as f32 / 256.0 * TAU);
        steer(creature, unit(creature.goal - creature.pos) * (breed.speed * 0.42 * (0.6 + push)), 0.04);
        look(creature, creature.vel * -1.0, 0.04);
    }

    /// Take hold of a prey.
    fn seize(&mut self, creature: &mut Creature, grip: &mut Grip, index: usize) {
        let prey = self.prey[index];
        if matches!(prey.who, Quarry::Lure(_) | Quarry::Works(_)) {
            // A bait goes down whole, and a decoy with it.
            for _ in 0..16 {
                self.squeeze(index, creature.pos, creature.kind, creature.id);
            }
            creature.mood = Mood::Recoil { steps: 60 };
            creature.bite_wait = self.tuning.grip.wait;
            return;
        }
        let away = unit(creature.pos - prey.pos);
        let axis = self.long_by(index, away);
        // Off the line it is long by, on the side it came from, where there is room.
        let square = |way: Vec3| unit(way - axis * way.dot(axis));
        let across = cross(axis, square(away));
        // A boat on the waves it takes from the side and not from under her keel: so who
        // is on her deck sees it, and her guns reach it.
        let afloat = matches!(prey.who, Quarry::Craft(_)) && prey.pos.z > crate::seabed::CEILING;
        if afloat {
            let beam = unit(vec3(-axis.y, axis.x, 0.0));
            let side = if away.dot(beam) >= 0.0 { beam } else { beam * -1.0 };
            grip.take(&prey, side, axis);
            creature.mood = Mood::Hunt;
            self.events.push(Event::Leviathan { kind: creature.kind, does: Does::Seizes, who: Some(prey.who), at: prey.pos.into() });
            return;
        }
        let sides = [square(away), square(away + across), square(away - across), across, across * -1.0];
        let radius = body(self.tuning.breed(creature.kind));
        let room = |side: &Vec3| {
            let at = prey.pos + *side * (prey.radius + OFF_HULL);
            side.length() > 0.5 && !in_way(at, radius) && at.z < crate::seabed::CEILING - radius
        };
        let side = sides.into_iter().find(room).unwrap_or(square(away));
        grip.take(&prey, side, axis);
        creature.mood = Mood::Hunt;
        self.events.push(Event::Leviathan { kind: creature.kind, does: Does::Seizes, who: Some(prey.who), at: prey.pos.into() });
    }

    /// The line a prey is long by: of a hull of many balls that to the next of them, and
    /// of any other one across the way to it.
    fn long_by(&self, index: usize, away: Vec3) -> Vec3 {
        let prey = self.prey[index];
        let next = (self.prey.iter().enumerate())
            .filter(|(at, other)| *at != index && other.who == prey.who)
            .min_by(|a, b| (a.1.pos - prey.pos).length().total_cmp(&(b.1.pos - prey.pos).length()));
        match next {
            Some((_, other)) => unit(other.pos - prey.pos),
            None => {
                let level = vec3(-away.y, away.x, 0.0);
                if level.length() > 0.1 { unit(level) } else { vec3(1.0, 0.0, 0.0) }
            }
        }
    }

    /// One step of holding. Whether it goes where that has it.
    fn hold(&mut self, creature: &mut Creature, grip: &mut Grip, breed: &Breed) -> bool {
        let numbers = &self.tuning.grip;
        let who = grip.who;
        let nearest = (self.prey.iter().enumerate())
            .filter(|(_, prey)| Some(prey.who) == who)
            .min_by(|a, b| (a.1.pos - grip.pos).length().total_cmp(&(b.1.pos - grip.pos).length()));
        let Some((index, prey)) = nearest.map(|(index, prey)| (index, *prey)) else {
            // They are gone from the water, or out of it.
            grip.loose();
            creature.mood = Mood::Hunt;
            creature.bite_wait = numbers.wait;
            return false;
        };
        let diver = matches!(prey.who, Quarry::Diver(_));
        let (frees, every) = match prey.who {
            Quarry::Diver(_) => (numbers.frees, numbers.squeeze),
            _ if prey.is_large() => (numbers.frees_large, numbers.squeeze_hull),
            _ => (numbers.frees_craft, numbers.squeeze_hull),
        };
        grip.steps += 1;
        let spent = !diver && grip.steps >= numbers.most;
        if grip.hurt >= frees || spent {
            let shocked = grip.hurt >= 1000;
            grip.loose();
            creature.mood = Mood::Recoil { steps: if shocked { 170 } else { 90 } };
            creature.bite_wait = numbers.wait;
            let away = if diver { facing(creature.heading, creature.tilt) * -1.0 } else { grip.side };
            creature.vel = away * (breed.speed * if shocked { 2.2 } else { 1.3 });
            self.events.push(Event::Leviathan { kind: creature.kind, does: Does::LetsGo, who, at: prey.pos.into() });
            return false;
        }
        grip.ease(0.0, 1.0, 0.6 + 0.4 * trig::sin((self.tick % 40) as f32 / 40.0 * TAU));
        let moved = prey.pos - grip.pos;
        grip.pos = prey.pos;
        grip.wide = prey.radius;
        if diver {
            // It hangs there with them, sinking back into the dark.
            steer(creature, vec3(0.0, 0.0, -9.0), 0.05);
            look(creature, prey.pos - creature.pos, 0.1);
        } else {
            // It keeps to its place on the hull, and goes where that goes.
            let wanted = prey.pos + grip.side * (prey.radius + OFF_HULL);
            let to = wanted - creature.pos;
            let far = to.length();
            let step = moved + to * (0.12_f32).min(5.0 / far.max(5.0));
            creature.vel = step * (1.0 / DT);
            let next = held(creature.pos + step, body(breed), creature.kind.top());
            creature.pos = next;
            look(creature, grip.side * -1.0, 0.12);
        }
        if grip.steps.is_multiple_of(every.max(1)) {
            self.squeeze(index, creature.pos, creature.kind, creature.id);
        }
        !diver
    }

    /// One step of a coiler round a diver. False when it has let go.
    pub(crate) fn coiled(&mut self, creature: &mut Creature) -> bool {
        let numbers = &self.tuning.grip;
        let Some(mut grip) = creature.grip.take() else { return false };
        let found = self.prey.iter().position(|prey| Some(prey.who) == grip.who);
        let over = grip.hurt >= numbers.coil_frees || grip.steps >= numbers.coil_most;
        let Some(index) = found.filter(|_| !over && grip.holds()) else {
            if grip.holds() {
                let who = grip.who;
                self.events.push(Event::Leviathan { kind: creature.kind, does: Does::LetsGo, who, at: creature.pos.into() });
                creature.mood = Mood::Recoil { steps: 90 };
                creature.bite_wait = self.tuning.bite_wait * 3;
            }
            grip.loose();
            grip.ease(0.0, 0.0, 0.0);
            creature.grip = (grip.share > 0.02).then_some(grip);
            return false;
        };
        let prey = self.prey[index];
        grip.steps += 1;
        grip.pos = prey.pos;
        grip.ease(0.0, 0.0, 0.0);
        // Its head goes round them, a little nearer than its coils.
        let angle = wrapped((grip.steps % 150) as f32 / 150.0 * TAU);
        let round = Vec2::from_angle(angle);
        let wanted = prey.pos + (round * COILS).at_height(2.0);
        creature.vel = (wanted - creature.pos) * 9.0;
        let at = held(creature.pos + creature.vel * DT, 1.0, crate::seabed::CEILING);
        if !crate::seabed::solid(at, 1.0) {
            creature.pos = at;
        }
        creature.heading = wrapped(creature.heading + wrapped(angle + PI * 0.5 - creature.heading) * 0.3);
        creature.tilt *= 0.8;
        creature.bend = 0.0;
        if grip.steps.is_multiple_of(numbers.coil_squeeze.max(1)) {
            self.squeeze(index, creature.pos, creature.kind, creature.id);
        }
        creature.grip = Some(grip);
        true
    }

    /// A coiler has bitten a diver, and goes round them.
    pub(crate) fn coil(&mut self, creature: &mut Creature, index: usize) {
        let prey = self.prey[index];
        let grip = creature.grip.get_or_insert_default();
        grip.take(&prey, vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0));
        creature.mood = Mood::Hunt;
        self.events.push(Event::Leviathan { kind: creature.kind, does: Does::Seizes, who: Some(prey.who), at: prey.pos.into() });
    }

    pub(crate) fn tell(&mut self, creature: &Creature, does: Does) {
        self.events.push(Event::Leviathan { kind: creature.kind, does, who: None, at: creature.pos.into() });
    }
}

/// Where a step of the game has a held diver: drawn to where it keeps them.
pub(crate) fn drawn_in(from: Vec3, to: Vec3) -> Vec3 {
    let way = to - from;
    let far = way.length();
    if far <= REELS { to } else { from + way * (REELS / far) }
}

// How it is drawn.

/// How its arms are on a frame, in its own frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arms {
    pub flare: f32,
    pub reach: f32,
    pub share: f32,
    pub flash: f32,
    /// What it holds or reaches for: its middle, the line it is long by and how wide it
    /// is, and the way from it to the squid.
    pub at: Vec3,
    pub axis: Vec3,
    pub wide: f32,
}

impl Arms {
    pub(crate) fn of(creature: &Creature, turn: Turn3) -> Option<Arms> {
        let grip = creature.grip.as_ref()?;
        let back = Turn3 { x: -turn.x, y: -turn.y, z: -turn.z, ..turn };
        Some(Arms {
            flare: grip.flare,
            reach: grip.reach,
            share: smooth(grip.share),
            flash: grip.flash,
            at: back.apply(grip.pos - creature.pos),
            axis: back.apply(grip.axis),
            wide: grip.wide,
        })
    }
}

/// The links of an arm, how long the first is and how much smaller each next one
/// (`scripts/art_life.py`), and how long the tip is at the first's size.
const LINKS: usize = 9;
const LINK: f32 = 15.0;
const THINS: f32 = 0.86;
/// Where the arms join, how far round and ahead of its middle.
const ROOT: f32 = 15.0;
const ROUND: f32 = 7.4;
/// The lengths of each of the two long arms, how long one is, and how much of that
/// shows when they are drawn in.
const CORDS: usize = 13;
const CORD: f32 = 18.0;
const DRAWN: f32 = 0.33;
/// How thick an arm is where it lies on what it holds.
const LIES: f32 = 3.4;

/// The way square to two others.
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

/// The turn that has a solid's +x along `way` and its -z toward `inward`, as far as it
/// can.
fn turned(way: Vec3, inward: Vec3) -> Turn3 {
    let (heading, tilt) = heading_tilt(way);
    let turn = pointing(heading, tilt);
    let out = inward * -1.0;
    let (y, z) = (turn.apply(vec3(0.0, 1.0, 0.0)), turn.apply(vec3(0.0, 0.0, 1.0)));
    let roll = trig::atan2(-out.dot(y), out.dot(z));
    turn * Turn3::about(vec3(1.0, 0.0, 0.0), roll)
}

/// What an arm goes along: where it is so far from its root, and the way in from there.
struct Arm<'a> {
    arms: &'a Arms,
    beat: f32,
    /// Which it is, 0 to 7, and the way out from the middle of the eight there.
    n: f32,
    out: Vec3,
    /// How far this one is flung wide, and how much it holds.
    flare: f32,
    share: f32,
}

/// What is no wider than this three arms hold, and the rest are flung round it, so that
/// a diver is seen in them.
const SMALL: f32 = 12.0;
const HOLDERS: [u8; 3] = [1, 4, 6];

impl Arm<'_> {
    fn root(&self) -> Vec3 {
        vec3(ROOT, 0.0, 0.0) + self.out * ROUND
    }

    /// Where it is with nothing held: together ahead, or flung wide.
    fn free(&self, far: f32) -> Vec3 {
        let Arm { beat, n, out, .. } = self;
        // Together, a wave going down each a little after the one beside it.
        let across = vec3(0.0, -out.z, out.y);
        let wave = trig::sin(beat - far * 0.05 + n * 0.8) * far * 0.1;
        let lean = trig::sin(beat * 0.5 - far * 0.02 + n * 1.7) * far * 0.06;
        let belly = 7.0 * trig::sin((far / 95.0).min(1.0) * PI);
        let trail = vec3(far * 0.97, 0.0, 0.0) + *out * (belly + lean) + across * wave;
        if self.flare < 0.01 {
            return self.root() + trail;
        }
        // Flung wide: out from the root and curling back, the ends last.
        let (first, curl) = (0.55 + 0.1 * trig::sin(*n * 2.0), 0.021 + 0.003 * trig::sin(beat * 0.5 + n));
        let ((s0, c0), (s1, c1)) = (trig::sin_cos(first), trig::sin_cos(first + curl * far));
        let wide = vec3((s1 - s0) / curl, 0.0, 0.0) + *out * ((c0 - c1) / curl) + across * (wave * 0.6);
        self.root() + between(trail, wide, smooth(self.flare))
    }

    /// Where it is round what it holds: to it, and round it.
    fn round(&self, far: f32) -> Vec3 {
        let Arm { arms, beat, n, out, .. } = self;
        let axis = if arms.axis.length() > 0.5 { arms.axis } else { vec3(0.0, 1.0, 0.0) };
        let to = arms.at * -1.0;
        let near = unit(to - axis * to.dot(axis));
        let over = cross(axis, near);
        // Half go round by the one side and half by the other, apart along it.
        let along = out.dot(axis);
        let by = if out.dot(over) >= 0.0 { 1.0 } else { -1.0 };
        let lies = arms.wide.max(6.0) + LIES;
        let creep = trig::sin(beat * 0.5 + n * 1.3) * 0.05;
        let place = |angle: f32| {
            let (sin, cos) = trig::sin_cos(angle);
            let off = along * (arms.wide * 0.7 + 9.0) * (0.7 + 0.3 * angle.min(3.0)) + trig::sin(angle * 1.5 + n) * lies * 0.1;
            arms.at + axis * off + (near * cos + over * (sin * by)) * lies
        };
        let first = 0.35 + creep;
        let start = place(first);
        let root = self.root();
        let gap = (start - root).length();
        if far < gap {
            // Bowed out on its way there.
            let share = far / gap.max(1.0);
            return between(root, start, share) + *out * (trig::sin(share * PI) * (6.0 + arms.wide * 0.15));
        }
        place(first + (far - gap) / lies)
    }

    fn at(&self, far: f32) -> Vec3 {
        if self.share < 0.01 {
            return self.free(far);
        }
        if self.share > 0.99 {
            return self.round(far);
        }
        between(self.free(far), self.round(far), self.share)
    }

    /// The way its suckers face there.
    fn inward(&self, at: Vec3) -> Vec3 {
        let held = unit(self.arms.at - at);
        unit(between(self.out * -1.0, held, self.share))
    }
}

/// Draw it with its middle at the rig's place.
pub(crate) fn draw(rig: &mut Rig, beat: f32, bite: f32, bend: f32, arms: &Arms) {
    // Its mantle fills and is pressed as it breathes, and it leans into a turn.
    let breath = 1.0 + 0.035 * trig::sin(beat);
    let trail = Turn3::about_z(bend * 0.22) * Turn3::about(vec3(0.0, 1.0, 0.0), 0.05 * trig::sin(beat * 0.5));
    let collar = vec3(-7.0, 0.0, 0.0);
    rig.solid("squid_mantle", collar, trail, breath, true);
    rig.lit("squid_spots", collar, trail, breath, 0.25 + 0.75 * arms.flash);
    rig.solid("squid_head", Vec3::ZERO, Turn3::NONE, 1.0, true);
    for other in [false, true] {
        let side = if other { -1.0 } else { 1.0 };
        rig.pair("squid_eye", vec3(3.0, 13.4, 2.4), Turn3::NONE, other);
        // The fins wave from their fore edge back, one after the other half.
        let flap = trig::sin(beat + 0.6) * 0.42 - 0.1;
        let twist = trig::cos(beat + 0.6) * 0.16;
        let turn = Turn3::about(vec3(1.0, 0.0, 0.0), flap) * Turn3::about(vec3(0.0, 1.0, 0.0), twist);
        let place = collar + trail.apply(vec3(-72.0, 9.0 * side, 1.0));
        let turn = if other { crate::beasts::mirror(turn) } else { turn };
        rig.solid(if other { "squid_fin_l" } else { "squid_fin" }, place, trail * turn, 1.0, false);
    }
    let open = (0.1 + bite * 0.45).max(arms.flare * 0.6) + arms.share * 0.2 * (1.0 + trig::sin(beat * 2.0));
    let y = vec3(0.0, 1.0, 0.0);
    rig.solid("squid_beak", vec3(17.0, 0.0, 1.0), Turn3::about(y, -open), 1.0, false);
    rig.solid("squid_beak_low", vec3(17.0, 0.0, -1.0), Turn3::about(y, open), 1.0, false);

    for n in 0..8_u8 {
        let holds = arms.wide > SMALL || HOLDERS.contains(&n);
        let (share, flare) = if holds { (arms.share, arms.flare) } else { (0.0, arms.flare.max(arms.share * 0.62)) };
        let n = f32::from(n);
        let (sin, cos) = trig::sin_cos((n + 0.5) / 8.0 * TAU);
        let arm = Arm { arms, beat, n, out: vec3(0.0, cos, sin), flare, share };
        let (mut place, mut far, mut size) = (arm.root(), 0.0, 1.0);
        for link in 0..=LINKS {
            let long = if link == LINKS { 34.0 } else { LINK } * size;
            // After the line it goes by, as a rope that is drawn along it does.
            let way = unit(arm.at(far + long) - place);
            let turn = turned(way, arm.inward(place));
            rig.solid(if link == LINKS { "squid_tip" } else { "squid_link" }, place, turn, size, link < 3);
            place = place + way * long;
            far += long;
            size *= THINS;
        }
    }

    // The two long arms: drawn in between the others, or out to what it is after.
    for side in [1.0_f32, -1.0] {
        let root = vec3(ROOT, 3.6 * side, -4.0);
        let whole = CORDS as f32 * CORD;
        let target = arms.at + vec3(0.0, side * (arms.wide * 0.6 + 1.0), 0.0);
        let to = target - root;
        // It has let go of a small one with them, for its arms have it.
        let out = smooth(arms.reach * if arms.wide > SMALL { 1.0 } else { 1.0 - arms.share });
        let long = mix(whole * DRAWN, (to.length() - 24.0).clamp(mix(whole * DRAWN, 12.0, arms.share), whole), out);
        let apart = long / CORDS as f32;
        let line = |share: f32| {
            let far = share * long;
            let lies = vec3(far, side * (3.0 + far * 0.07) + trig::sin(beat - far * 0.05) * far * 0.08, -far * 0.06 + trig::sin(beat * 0.5 + side - far * 0.04) * far * 0.08);
            // Out, they are nearly straight, with a whip still running down them.
            let whip = trig::sin(share * 9.0 - beat * 3.0) * (1.0 - share) * share * 26.0 * (1.0 - arms.share);
            let straight = to * (far / to.length().max(1.0)) + vec3(0.0, whip * side * 0.5, whip);
            root + between(lies, straight, out)
        };
        let mut place = root;
        for link in 0..CORDS {
            let way = unit(line((link + 1) as f32 / CORDS as f32) - place);
            let (heading, tilt) = heading_tilt(way);
            rig.solid("squid_cord", place, pointing(heading, tilt), 1.0, false);
            place = place + way * apart;
        }
        let way = unit(line(1.12) - place);
        let inward = between(vec3(0.0, -side, -0.4), unit(arms.at - place), out);
        rig.solid("squid_club", place, turned(way, inward), 1.0, false);
    }
}
