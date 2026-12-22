//! The sea's creatures: what kinds there are, how each roams, hunts and
//! bites, and how the sea is kept stocked.
//!
//! Each zone has its kind: snappers in the shallows, lancers on the slope and
//! maws in the trench, each harder than the last. A creature roams about its
//! home until it sees prey or hears it mine, then hunts it: it swims at the
//! nearest, bites when it touches, falls back, and comes again. It gives up
//! when all of them are far off, lost, or by the boat. What may be hunted is
//! a list of [`Prey`], the divers in the water and the subs, worked by
//! `World::step_players` each step.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::seabed::{CEILING, CELL, LAND, Zone, floor_height};
use crate::ways::{heading_tilt, pointing, unit};

/// A kind of creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Snapper,
    Lancer,
    Maw,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Snapper, Kind::Lancer, Kind::Maw];

    /// The kind that lives in a zone.
    pub const fn of(zone: Zone) -> Kind {
        match zone {
            Zone::Shallows => Kind::Snapper,
            Zone::Slope => Kind::Lancer,
            Zone::Trench => Kind::Maw,
        }
    }

    pub const fn zone(self) -> Zone {
        match self {
            Kind::Snapper => Zone::Shallows,
            Kind::Lancer => Zone::Slope,
            Kind::Maw => Zone::Trench,
        }
    }

    /// Its body's solid, which is its tag, its tail's, and how far behind its
    /// middle the tail is joined.
    pub const fn solids(self) -> (&'static str, &'static str, f32) {
        match self {
            Kind::Snapper => ("snapper", "snapper_tail", 8.3),
            Kind::Lancer => ("lancer", "lancer_tail", 17.6),
            Kind::Maw => ("maw", "maw_tail", 30.4),
        }
    }
}

/// A kind's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breed {
    /// The hits it takes.
    pub hp: i32,
    /// Units per second it hunts at.
    pub speed: f32,
    /// The hull a bite takes.
    pub damage: i32,
    /// How near the sub comes before it is seen, with no sound made.
    pub sight: f32,
    /// The ball it is to a torpedo and to the sub.
    pub radius: f32,
    /// How many the sea keeps.
    pub count: u32,
}

/// Every kind's numbers, and those they share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifeTuning {
    pub snapper: Breed,
    pub lancer: Breed,
    pub maw: Breed,
    /// The share of the speed asked for that a creature gains a step.
    pub agility: f32,
    /// How far off the sub is when a hunter gives up.
    pub lose: f32,
    /// The steps between bites of one creature, and those it falls back for.
    pub bite_wait: u32,
    pub recoil: u32,
    /// The steps between looks at whether the sea wants restocking, and the
    /// most creatures it holds, those a mine calls among them.
    pub upkeep_every: u32,
    pub most: usize,
}

impl LifeTuning {
    pub fn breed(&self, kind: Kind) -> &Breed {
        match kind {
            Kind::Snapper => &self.snapper,
            Kind::Lancer => &self.lancer,
            Kind::Maw => &self.maw,
        }
    }
}

/// What a creature may bite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quarry {
    /// A diver, by member.
    Diver(u8),
    /// A craft, by its id.
    Craft(u32),
}

/// Something in the water that is hunted: what it is, where, and the ball it
/// is to a bite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prey {
    pub who: Quarry,
    pub pos: Vec3,
    pub radius: f32,
}

/// What a creature is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Mood {
    /// About its home, slowly.
    Roam,
    /// At the nearest prey.
    Hunt,
    /// Back from its prey after a bite or a hit, for this many steps more.
    Recoil { steps: u32 },
}

/// One creature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Creature {
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec3,
    pub vel: Vec3,
    /// Where it roams about, and where it is roaming to now.
    pub home: Vec3,
    pub goal: Vec3,
    pub hp: i32,
    pub mood: Mood,
    /// Steps until it may bite again.
    pub bite_wait: u32,
    /// The way it faces, as it is drawn.
    pub heading: f32,
    pub tilt: f32,
}

impl Creature {
    pub fn hunting(&self) -> bool {
        self.mood != Mood::Roam
    }
}

/// The creatures' part of the state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Life {
    /// In the order they came, each with its id.
    pub creatures: Vec<Creature>,
}

/// How near the basin's edge a creature swims, and how near the floor and
/// the surface past its own radius.
const EDGE: f32 = (CELL * 4) as f32;
const CLEAR: f32 = 2.0;

/// `at` held to where a creature of `radius` may be.
fn held(at: Vec3, radius: f32) -> Vec3 {
    let (x, y) = (at.x.clamp(EDGE, LAND - EDGE), at.y.clamp(EDGE, LAND - EDGE));
    let floor = floor_height(x, y) + radius + CLEAR;
    let top = CEILING - radius - CLEAR;
    vec3(x, y, at.z.min(top).max(floor))
}

/// A place for a creature of `kind` to live: in its zone, and no nearer
/// `keep_from` than `keep`. None when 40 draws find none.
fn home_for(rng: &mut Rng, kind: Kind, radius: f32, keep_from: Vec3, keep: f32) -> Option<Vec3> {
    for _ in 0..40 {
        let (x, y) = (
            rng.range_f32(EDGE, LAND - EDGE),
            rng.range_f32(EDGE, LAND - EDGE),
        );
        let floor = floor_height(x, y);
        if Zone::of(-floor) != kind.zone() {
            continue;
        }
        let at = held(vec3(x, y, floor + radius + rng.range_f32(8.0, 50.0)), radius);
        if (at - keep_from).length() >= keep {
            return Some(at);
        }
    }
    None
}

fn newborn(id: u32, kind: Kind, breed: &Breed, at: Vec3, heading: f32) -> Creature {
    Creature {
        id,
        kind,
        pos: at,
        vel: vec3(0.0, 0.0, 0.0),
        home: at,
        goal: at,
        hp: breed.hp,
        mood: Mood::Roam,
        bite_wait: 0,
        heading,
        tilt: 0.0,
    }
}

impl Life {
    /// The sea stocked: each kind's count, each in its zone, none by `keep_from`.
    pub fn stocked(rng: &mut Rng, ids: &mut Ids, tuning: &LifeTuning, keep_from: Vec3) -> Life {
        let mut life = Life {
            creatures: Vec::new(),
        };
        for kind in Kind::ALL {
            for _ in 0..tuning.breed(kind).count {
                life.add(rng, ids, tuning, kind, keep_from, 200.0);
            }
        }
        life
    }

    /// One more of a kind, at a home of its zone. The id of the new one, or
    /// None when the sea is full or no home was found.
    pub fn add(
        &mut self,
        rng: &mut Rng,
        ids: &mut Ids,
        tuning: &LifeTuning,
        kind: Kind,
        keep_from: Vec3,
        keep: f32,
    ) -> Option<u32> {
        if self.creatures.len() >= tuning.most {
            return None;
        }
        let breed = tuning.breed(kind);
        let at = home_for(rng, kind, breed.radius, keep_from, keep)?;
        let heading = rng.range_f32(-3.0, 3.0);
        let id = ids.next_id();
        self.creatures.push(newborn(id, kind, breed, at, heading));
        Some(id)
    }

    /// One of a kind put at a place, already hunting: a scenario's, and what
    /// a mine in deep water calls.
    pub fn loose(&mut self, ids: &mut Ids, tuning: &LifeTuning, kind: Kind, at: Vec3) -> u32 {
        let breed = tuning.breed(kind);
        let id = ids.next_id();
        let mut creature = newborn(id, kind, breed, held(at, breed.radius), 0.0);
        creature.mood = Mood::Hunt;
        self.creatures.push(creature);
        id
    }

    pub fn hunters(&self) -> usize {
        (self.creatures.iter())
            .filter(|creature| creature.hunting())
            .count()
    }

    /// Every roaming creature within `reach` of `at` starts to hunt. How many
    /// did.
    pub fn alert(&mut self, at: Vec3, reach: f32) -> u32 {
        let mut count = 0;
        for creature in &mut self.creatures {
            if creature.mood == Mood::Roam && (creature.pos - at).length() <= reach {
                creature.mood = Mood::Hunt;
                count += 1;
            }
        }
        count
    }

    /// Every hunter goes back to roaming: the sub is lost, or home.
    pub fn calm(&mut self) {
        for creature in &mut self.creatures {
            creature.mood = Mood::Roam;
        }
    }

    /// One step of every creature. `prey` is all that may be hunted now. Each
    /// bite of this step: what it took from, and how much.
    pub fn step(
        &mut self,
        prey: &[Prey],
        tuning: &LifeTuning,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) -> Vec<(Quarry, i32)> {
        let mut bites = Vec::new();
        // Where they all were, so that the order of the list does not matter
        // to how they keep apart.
        let were: Vec<(u32, Vec3, f32)> = (self.creatures.iter())
            .map(|c| (c.id, c.pos, tuning.breed(c.kind).radius))
            .collect();
        for creature in &mut self.creatures {
            let breed = tuning.breed(creature.kind);
            creature.bite_wait = creature.bite_wait.saturating_sub(1);
            let far = |prey: &Prey| (prey.pos - creature.pos).length() - prey.radius;
            let nearest = prey.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
            let Some(&Prey { who, pos: sub, radius: sub_radius }) = nearest else {
                creature.mood = Mood::Roam;
                roam(creature, breed, rng);
                advance(creature, breed, &were, tuning.agility);
                continue;
            };
            let to_sub = sub - creature.pos;
            let far = to_sub.length();
            let toward = unit(to_sub);
            match creature.mood {
                Mood::Roam => {
                    if far <= breed.sight {
                        creature.mood = Mood::Hunt;
                        events.push(Event::Spotted {
                            creature: creature.id,
                            kind: creature.kind,
                            at: creature.pos.into(),
                        });
                    }
                    roam(creature, breed, rng);
                }
                Mood::Hunt => {
                    if far > tuning.lose {
                        creature.mood = Mood::Roam;
                        creature.goal = creature.home;
                    } else if far <= breed.radius + sub_radius + 2.0 && creature.bite_wait == 0 {
                        bites.push((who, breed.damage));
                        creature.bite_wait = tuning.bite_wait;
                        creature.mood = Mood::Recoil {
                            steps: tuning.recoil,
                        };
                        creature.vel = toward * (-breed.speed);
                        events.push(Event::Bitten {
                            creature: creature.id,
                            kind: creature.kind,
                            damage: breed.damage,
                            who,
                            at: creature.pos.into(),
                        });
                    } else {
                        steer(creature, toward * breed.speed, tuning.agility);
                    }
                }
                Mood::Recoil { steps } => {
                    // Back and round, to one side by its id, then at it again.
                    let side = if creature.id % 2 == 0 { 1.0 } else { -1.0 };
                    let round = vec3(-toward.y * side, toward.x * side, 0.25);
                    let away = unit(toward * -0.7 + round);
                    steer(creature, away * (breed.speed * 0.8), tuning.agility);
                    creature.mood = if steps <= 1 {
                        Mood::Hunt
                    } else {
                        Mood::Recoil { steps: steps - 1 }
                    };
                }
            }
            advance(creature, breed, &were, tuning.agility);
        }
        bites
    }

    /// The creatures' part of the scene: each body the way it swims, and its
    /// tail wagging, faster for a hunter. None farther than `reach` from
    /// `eye`.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32) {
        for creature in &self.creatures {
            if (creature.pos - eye).length() > reach + 40.0 {
                continue;
            }
            let (body, tail, joint) = creature.kind.solids();
            let turn = pointing(creature.heading, creature.tilt);
            d.solid(body, creature.pos)
                .orient(turn)
                .tag(body, creature.id);
            let rate = if creature.hunting() { 24 } else { 9 };
            let beat = (tick.wrapping_mul(rate).wrapping_add(creature.id * 53) % 256) as f32;
            let (wag, _) = trig::sin_cos(beat / 256.0 * std::f32::consts::TAU);
            d.solid(tail, creature.pos + turn.apply(vec3(-joint, 0.0, 0.0)))
                .orient(turn * Turn3::about_z(wag * 0.5))
                .no_shadow()
                .tag(body, creature.id);
        }
    }
}

/// A roaming creature swims to its goal near home, then draws another.
fn roam(creature: &mut Creature, breed: &Breed, rng: &mut Rng) {
    let to_goal = creature.goal - creature.pos;
    if to_goal.length() < 14.0 {
        let wide = 70.0 + breed.radius * 4.0;
        let goal = creature.home
            + vec3(
                rng.range_f32(-wide, wide),
                rng.range_f32(-wide, wide),
                rng.range_f32(-18.0, 18.0),
            );
        creature.goal = held(goal, breed.radius);
    }
    let wanted = unit(creature.goal - creature.pos) * (breed.speed * 0.3);
    steer(creature, wanted, 0.04);
}

/// Turn a part of the way toward a speed.
fn steer(creature: &mut Creature, wanted: Vec3, share: f32) {
    creature.vel = creature.vel + (wanted - creature.vel) * share;
}

/// Move a creature by its speed, pushed off the others it overlaps, and face
/// it the way it swims.
fn advance(creature: &mut Creature, breed: &Breed, were: &[(u32, Vec3, f32)], agility: f32) {
    let mut push = vec3(0.0, 0.0, 0.0);
    for &(id, pos, radius) in were {
        if id == creature.id {
            continue;
        }
        let apart = creature.pos - pos;
        let (far, least) = (apart.length(), (breed.radius + radius) * 0.9);
        if far < least {
            // Two on one place part by their ids.
            let way = if far > 0.01 {
                apart * (1.0 / far)
            } else if creature.id < id {
                vec3(1.0, 0.0, 0.0)
            } else {
                vec3(-1.0, 0.0, 0.0)
            };
            push = push + way * ((least - far) * agility);
        }
    }
    creature.pos = held(creature.pos + creature.vel * DT + push, breed.radius);
    if creature.vel.length() > 4.0 {
        let (heading, tilt) = heading_tilt(creature.vel);
        creature.heading = heading;
        creature.tilt = tilt.clamp(-0.9, 0.9);
    }
}
