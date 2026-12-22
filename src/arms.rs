//! Weapons: what is shot, and the blasts torpedoes end in.
//!
//! A shot leaves its nose along a line and runs straight, until it touches a
//! creature, the floor or a rock, or its run is over. A torpedo, a sub's,
//! bursts there: the blast hurts the creature struck, and every other within
//! its splash a little. A dart, a diver's, hurts the one it strikes.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Event;
use crate::life::{Creature, Life, LifeTuning, Mood};
use crate::seabed;
use crate::ways::{heading_tilt, pointing, unit};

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

/// The dart gun's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DartTuning {
    pub speed: f32,
    pub life: u32,
    pub damage: i32,
    /// The steps between two shots.
    pub wait: u32,
}

/// What is shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shot {
    Torpedo,
    Dart,
}

/// A dart's color.
const DART: Color = Color::hex(0xf2_f0_e6);

/// The steps a blast shows for.
pub const BLAST_STEPS: u32 = 22;

/// A shot on its run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Torpedo {
    pub id: u32,
    pub shot: Shot,
    /// The member who fired it.
    pub by: u8,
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

/// Say what a hit did to a creature. 1 when it killed it, else 0.
fn hurt(creature: &Creature, events: &mut Vec<Event>) -> u32 {
    if creature.hp <= 0 {
        events.push(Event::Killed {
            creature: creature.id,
            kind: creature.kind,
            at: creature.pos.into(),
        });
        return 1;
    }
    events.push(Event::Hit {
        creature: creature.id,
        hp: creature.hp,
        at: creature.pos.into(),
    });
    0
}

impl Arms {
    pub fn new() -> Arms {
        Arms {
            torpedoes: Vec::new(),
            blasts: Vec::new(),
        }
    }

    /// Send a shot off from `from` along `way`. Whether it may be fired is the
    /// caller's to say.
    pub fn fire(&mut self, ids: &mut Ids, shot: Shot, by: u8, from: Vec3, way: Vec3, life: u32, events: &mut Vec<Event>) {
        let id = ids.next_id();
        self.torpedoes.push(Torpedo {
            id,
            shot,
            by,
            pos: from,
            way: unit(way),
            left: life,
        });
        events.push(Event::Fired {
            shot,
            member: by,
            at: from.into(),
        });
    }

    /// One step of every shot and blast. The creatures killed this step.
    pub fn step(
        &mut self,
        life: &mut Life,
        tick: u32,
        tuning: &TorpedoTuning,
        darts: &DartTuning,
        breeds: &LifeTuning,
        events: &mut Vec<Event>,
    ) -> u32 {
        self.blasts
            .retain(|blast| tick.wrapping_sub(blast.born) < BLAST_STEPS);
        let mut burst: Vec<(Shot, Vec3, Option<u32>)> = Vec::new();
        self.torpedoes.retain_mut(|torpedo| {
            let speed = match torpedo.shot {
                Shot::Torpedo => tuning.speed,
                Shot::Dart => darts.speed,
            };
            torpedo.pos = torpedo.pos + torpedo.way * (speed * DT);
            torpedo.left = torpedo.left.saturating_sub(1);
            let struck = (life.creatures.iter())
                .find(|c| (c.pos - torpedo.pos).length() <= breeds.breed(c.kind).radius + 2.5)
                .map(|c| c.id);
            if struck.is_some() || torpedo.left == 0 || seabed::blocked(torpedo.pos, 1.0) {
                burst.push((torpedo.shot, torpedo.pos, struck));
                return false;
            }
            true
        });
        let mut killed = 0;
        for (shot, at, struck) in burst {
            if shot == Shot::Dart {
                let Some(creature) = life.creatures.iter_mut().find(|c| Some(c.id) == struck) else {
                    continue;
                };
                creature.hp -= darts.damage;
                creature.vel = creature.vel + unit(creature.pos - at) * 25.0;
                if creature.mood == Mood::Roam {
                    creature.mood = Mood::Hunt;
                }
                killed += hurt(creature, events);
                life.creatures.retain(|creature| creature.hp > 0);
                continue;
            }
            self.blasts.push(Blast {
                pos: at,
                born: tick,
            });
            events.push(Event::Exploded { at: at.into() });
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
                killed += hurt(creature, events);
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
            if torpedo.shot == Shot::Dart {
                d.block(torpedo.pos, vec3(6.0, 0.7, 0.7), DART)
                    .orient(pointing(heading, tilt))
                    .no_shadow()
                    .tag("dart", torpedo.id);
                continue;
            }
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
