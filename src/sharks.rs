//! The sharks: a gray one of the slopes, in twos and threes, and the great one, alone.
//!
//! One swims round what it hunts, in a ring that draws in, and is wary of what it does
//! not know: it takes its time. Then it turns in, goes through, and is round it again
//! from the other side. Blood makes it bold. Every bite that a diver takes and every
//! creature that dies leaves some in the water, [`Blood`], and a shark that roams
//! follows it from far off. So it is wise to leave the place of a fight, and one may
//! call them on purpose.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::life::{Breed, Creature, Hunt, Kind, Life, Mood};
use crate::seabed::rock_between;
use crate::ways::unit;

/// Blood in the water: where, and the steps until it is thinned out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blood {
    pub at: Vec3,
    pub left: u32,
}

/// The numbers of the sharks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharkTuning {
    /// The steps one goes round what it has found before it first turns in, and between
    /// two passes; and the same with blood in the water.
    pub wary: u32,
    pub wait: u32,
    pub bold: u32,
    /// How wide its ring is, and how far it draws in.
    pub ring: f32,
    pub near: f32,
    /// The steps blood lasts, how far off a shark smells it, and how near it makes one
    /// bold.
    pub blood: u32,
    pub smells: f32,
    pub stirs: f32,
    /// How deep its prey is when it dares to turn in with no blood about.
    pub dares: f32,
}

pub(crate) fn since_v0_9() -> SharkTuning {
    SharkTuning { wary: 540, wait: 300, bold: 120, ring: 150.0, near: 84.0, blood: 720, smells: 360.0, stirs: 170.0, dares: 170.0 }
}

/// The most places with blood that are kept, and how far apart they are.
const MOST: usize = 12;
const APART: f32 = 60.0;

impl Life {
    /// Put blood in the water at a place.
    pub fn bleed(&mut self, at: Vec3) {
        // As long as the tuning says is the caller's to know: it is set as it is stepped.
        spill(&mut self.blood, at);
    }

    pub(crate) fn step_blood(&mut self, tuning: &SharkTuning) {
        for blood in &mut self.blood {
            blood.left = blood.left.min(tuning.blood).saturating_sub(1);
        }
        self.blood.retain(|blood| blood.left > 0);
    }
}

/// Some more of it at a place: with what is there already, or in place of the oldest.
pub(crate) fn spill(all: &mut Vec<Blood>, at: Vec3) {
    all.retain(|blood| (blood.at - at).length() > APART);
    if all.len() >= MOST {
        all.remove(0);
    }
    all.push(Blood { at, left: u32::MAX });
}

impl Hunt<'_> {
    /// Whether there is blood by a place.
    pub(crate) fn bloody(&self, at: Vec3) -> bool {
        self.blood.iter().any(|blood| (blood.at - at).length() < self.tuning.shark_ways.stirs)
    }

    /// One that roams goes for blood it smells: whether there is some.
    pub(crate) fn follows_blood(&self, creature: &mut Creature, breed: &Breed) -> bool {
        let far = |at: Vec3| (at - creature.pos).length();
        let nearest = (self.blood.iter())
            .filter(|blood| !crate::life::sunlit(blood.at) && far(blood.at) < self.tuning.shark_ways.smells)
            .min_by(|a, b| far(a.at).total_cmp(&far(b.at)));
        let Some(blood) = nearest else { return false };
        let to = blood.at - creature.pos;
        let round = vec3(-to.y, to.x, 0.0);
        let way = if to.length() > 110.0 { unit(to) } else { unit(unit(round) + unit(to) * 0.2) };
        crate::life::steer(creature, way * (breed.speed * 0.75), self.tuning.agility * 0.7);
        true
    }

    /// One round what it hunts. True when it turns in.
    pub(crate) fn rings(&mut self, creature: &mut Creature, at: Vec3, far: f32, toward: Vec3) -> bool {
        let tuning = self.tuning;
        let numbers = &tuning.shark_ways;
        let breed = tuning.breed(creature.kind);
        let bold = self.bloody(at);
        if bold {
            creature.bite_wait = creature.bite_wait.min(numbers.bold);
        }
        let size = if creature.kind == Kind::GreatShark { 1.35 } else { 1.0 };
        // It draws in as its time comes.
        let waits = (creature.bite_wait as f32 / numbers.wary.max(1) as f32).min(1.0);
        let ring = (numbers.near + (numbers.ring - numbers.near) * waits) * size;
        // Over the flats and in the kelp a gray one is only curious, till there is blood.
        let dares = bold || creature.kind == Kind::GreatShark || creature.raids.is_some() || at.z < -numbers.dares;
        if !dares {
            creature.bite_wait = creature.bite_wait.max(numbers.wait);
        }
        if creature.bite_wait == 0 && far <= numbers.ring * size && !rock_between(creature.pos, at) {
            creature.mood = Mood::Wind { steps: 16 };
            return true;
        }
        let side = if creature.id.is_multiple_of(2) { 1.0 } else { -1.0 };
        let round = vec3(-toward.y * side, toward.x * side, 0.0);
        let off = ((far - ring) / 60.0).clamp(-1.0, 1.0);
        let level = ((at.z - creature.pos.z) / 80.0).clamp(-0.35, 0.35);
        let way = unit(toward * off + round * (1.15 - off.abs()) + vec3(0.0, 0.0, level));
        let fast = if off >= 1.0 { 1.0 } else { 0.66 + 0.2 * (1.0 - waits) };
        crate::life::steer(creature, way * (breed.speed * fast), tuning.agility * 0.8);
        false
    }
}
