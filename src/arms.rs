//! The sub's weapons: torpedoes, and the blasts they end in.
//!
//! A torpedo leaves the sub's nose along the sub's line and runs straight. It
//! bursts on the first creature it touches, on the floor or a rock, or when
//! its run is over. A blast hurts the creature struck, and every other within
//! its splash a little.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::life::{Life, LifeTuning, Mood};
use crate::seabed;
use crate::sub::{Sub, heading_tilt, pointing, unit};

/// The torpedoes' numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TorpedoTuning {
    /// Units per second, and the steps it runs.
    pub speed: f32,
    pub life: u32,
    /// The hits it takes from the creature struck, and from each other
    /// within `splash` units.
    pub damage: i32,
    pub splash: f32,
    pub splash_damage: i32,
    /// The steps between two shots.
    pub wait: u32,
    /// How far a blast is heard: the creatures within it start to hunt.
    pub heard: f32,
}

/// The steps a blast shows for.
pub const BLAST_STEPS: u32 = 22;

/// A torpedo on its run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Torpedo {
    pub id: u32,
    pub pos: Vec3,
    /// The way it runs, of length 1.
    pub way: Vec3,
    /// The steps of its run left.
    pub left: u32,
}

/// A blast, which only shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blast {
    pub pos: Vec3,
    /// The step it burst on.
    pub born: u32,
}

/// The weapons' part of the state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arms {
    pub torpedoes: Vec<Torpedo>,
    pub blasts: Vec<Blast>,
}

impl Arms {
    pub fn new() -> Arms {
        Arms {
            torpedoes: Vec::new(),
            blasts: Vec::new(),
        }
    }

    /// The sub fires, if it has a torpedo and its wait is over.
    pub fn fire(
        &mut self,
        sub: &mut Sub,
        ids: &mut Ids,
        tuning: &TorpedoTuning,
        events: &mut Vec<Event>,
    ) {
        if sub.fire_wait > 0 {
            return;
        }
        sub.fire_wait = tuning.wait;
        if sub.torpedoes == 0 {
            events.push(Event::Dry);
            return;
        }
        sub.torpedoes -= 1;
        let id = ids.next_id();
        self.torpedoes.push(Torpedo {
            id,
            pos: sub.nose(),
            way: unit(sub.facing()),
            left: tuning.life,
        });
        events.push(Event::Fired { torpedo: id });
    }

    /// One step of every torpedo and blast. The creatures killed this step.
    pub fn step(
        &mut self,
        life: &mut Life,
        tick: u32,
        tuning: &TorpedoTuning,
        breeds: &LifeTuning,
        events: &mut Vec<Event>,
    ) -> u32 {
        self.blasts
            .retain(|blast| tick.wrapping_sub(blast.born) < BLAST_STEPS);
        let mut burst: Vec<(Vec3, Option<u32>)> = Vec::new();
        self.torpedoes.retain_mut(|torpedo| {
            torpedo.pos = torpedo.pos + torpedo.way * (tuning.speed * DT);
            torpedo.left = torpedo.left.saturating_sub(1);
            let struck = (life.creatures.iter())
                .find(|c| (c.pos - torpedo.pos).length() <= breeds.breed(c.kind).radius + 2.5)
                .map(|c| c.id);
            if struck.is_some() || torpedo.left == 0 || seabed::blocked(torpedo.pos, 1.0) {
                burst.push((torpedo.pos, struck));
                return false;
            }
            true
        });
        let mut killed = 0;
        for (at, struck) in burst {
            self.blasts.push(Blast {
                pos: at,
                born: tick,
            });
            events.push(Event::Exploded {
                x: at.x,
                y: at.y,
                z: at.z,
            });
            for creature in &mut life.creatures {
                let damage = if Some(creature.id) == struck {
                    tuning.damage
                } else if (creature.pos - at).length() <= tuning.splash {
                    tuning.splash_damage
                } else {
                    continue;
                };
                creature.hp -= damage;
                // Knocked back from the blast, and it comes for whoever fired.
                let away = unit(creature.pos - at);
                creature.vel = creature.vel + away * 60.0;
                creature.mood = Mood::Recoil { steps: 20 };
                if creature.hp <= 0 {
                    killed += 1;
                    events.push(Event::Killed {
                        creature: creature.id,
                        kind: creature.kind,
                    });
                } else {
                    events.push(Event::Hit {
                        creature: creature.id,
                        hp: creature.hp,
                    });
                }
            }
            life.creatures.retain(|creature| creature.hp > 0);
            life.alert(at, tuning.heard);
        }
        killed
    }

    /// The weapons' part of the scene: each torpedo along its run, and each
    /// blast growing and then gone.
    pub fn draw(&self, d: &mut DrawList, tick: u32) {
        for torpedo in &self.torpedoes {
            let (heading, tilt) = heading_tilt(torpedo.way);
            d.solid("torpedo", torpedo.pos)
                .orient(pointing(heading, tilt))
                .tag("torpedo", torpedo.id);
        }
        for (id, blast) in self.blasts.iter().enumerate() {
            let age = tick.wrapping_sub(blast.born) as f32 / BLAST_STEPS as f32;
            let turn = Turn3::about_z(age * 2.0 + id as f32);
            // A ball that swells and shrinks, a white flash over it as it
            // starts, and six pieces thrown out along the axes.
            d.solid("blast", blast.pos)
                .scale(2.0 + 64.0 * age * (1.0 - age))
                .orient(turn)
                .no_shadow()
                .tag("blast", id as u32);
            if age < 0.25 {
                d.solid("blast_core", blast.pos)
                    .scale(7.0 + 8.0 * age)
                    .no_shadow()
                    .tag("blast", id as u32);
            }
            for way in [
                vec3(1.0, 0.0, 0.0),
                vec3(-1.0, 0.0, 0.0),
                vec3(0.0, 1.0, 0.0),
                vec3(0.0, -1.0, 0.0),
                vec3(0.0, 0.0, 1.0),
                vec3(0.0, 0.0, -1.0),
            ] {
                d.solid("blast", blast.pos + turn.apply(way) * (6.0 + 30.0 * age))
                    .scale(3.5 * (1.0 - age) + 0.3)
                    .no_shadow()
                    .tag("blast", id as u32);
            }
        }
    }
}

impl Default for Arms {
    fn default() -> Self {
        Arms::new()
    }
}
