//! Weapons: what is shot, and the blasts.
//!
//! A shot leaves its nose along a line and runs until it touches a creature, the
//! floor or a rock, or its run is over: straight, or level under the waves once it
//! is up at [`RUNS`]. A torpedo turns a little after the hunter it is aimed near,
//! [`tracked`], and bursts by one as well as on one. A rivet of the PIKE's gun only
//! strikes, and a slug of the brimstone gun bursts small.
//!
//! Every blast there is, a torpedo's, TNT's, a slug's, is [`World::blast`]: it takes
//! what a [`Burst`] says from each creature by how near it is, throws a diver aside
//! and hurts none of the crew, their craft or their bases. What a diver has in hand is
//! `supply::hands`, and what they throw is `src/thrown.rs`.

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::CraftKind;
use crate::craft::fit::Fitting;
use crate::marlin;
use crate::crew::At;
use crate::life::{Creature, Kind, Life, LifeTuning};
use crate::seabed;
use crate::thrown::{Throw, Thrown};
use crate::water;
use crate::ways::{facing, heading_tilt, mix, pointing, unit};
use crate::{Event, World};

/// What a blast does.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Burst {
    /// How far from its middle it hurts, in units to a creature's skin.
    pub reach: f32,
    /// The hits it takes from what it bursts on, and from all within a quarter of
    /// the reach; from there it falls to `edge` at the reach.
    pub damage: i32,
    pub edge: i32,
    /// The speed it throws what is in its middle at.
    pub thrown: f32,
    /// How far it is heard: the creatures within it start to hunt.
    pub heard: f32,
}

impl Burst {
    /// The hits it takes from what is this far from its middle.
    pub fn hits(&self, far: f32) -> i32 {
        if far > self.reach {
            return 0;
        }
        let out = ((far / self.reach.max(1.0) - WHOLE) / (1.0 - WHOLE)).clamp(0.0, 1.0);
        mix(self.damage as f32, self.edge as f32, out).round() as i32
    }
}

/// The share of a blast's reach within which it hits as hard as it can.
const WHOLE: f32 = 0.25;

/// The torpedoes' numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TorpedoTuning {
    /// Units per second, and the steps it runs.
    pub speed: f32,
    pub life: u32,
    /// Its blast, a [`Burst`]: the hits it takes from what it bursts on or by, how
    /// far it reaches, and the hits left of it there.
    pub damage: i32,
    pub splash: f32,
    pub splash_damage: i32,
    /// The steps between two shots.
    pub wait: u32,
    /// How far a blast is heard: the creatures within it start to hunt.
    pub heard: f32,
    /// The rest is from v0.9 on: a world made before has today's numbers. How hard
    /// the blast throws.
    #[serde(default = "throws")]
    pub throws: f32,
    /// How near a hunter's skin it bursts.
    #[serde(default = "fuse")]
    pub fuse: f32,
    /// How it tracks: the radians it turns in a second, how far off a hunter may be,
    /// and how near its line, as the least cosine.
    #[serde(default = "seek")]
    pub seek: f32,
    #[serde(default = "seek_reach")]
    pub seek_reach: f32,
    #[serde(default = "seek_aim")]
    pub seek_aim: f32,
    /// What sulfur warheads add to the hits and to the reach.
    #[serde(default = "sulfur_damage")]
    pub sulfur_damage: i32,
    #[serde(default = "sulfur_splash")]
    pub sulfur_splash: f32,
}

fn throws() -> f32 {
    110.0
}

fn fuse() -> f32 {
    7.0
}

fn seek() -> f32 {
    1.7
}

fn seek_reach() -> f32 {
    300.0
}

fn seek_aim() -> f32 {
    0.8
}

fn sulfur_damage() -> i32 {
    4
}

fn sulfur_splash() -> f32 {
    40.0
}

impl TorpedoTuning {
    /// The blast of one, or of one with a sulfur warhead.
    pub fn burst(&self, sulfur: bool) -> Burst {
        let (more, wider) = if sulfur { (self.sulfur_damage, self.sulfur_splash) } else { (0, 0.0) };
        Burst {
            reach: self.splash + wider,
            damage: self.damage + more,
            edge: self.splash_damage,
            thrown: self.throws,
            heard: self.heard,
        }
    }
}

/// The numbers of the PIKE's rivet gun and of the brimstone gun's slugs, `[arms]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmsTuning {
    /// A rivet: units per second, the steps it runs, its hits, the steps between two,
    /// how far it is heard, and the power it takes. The gun stops at `rivet_low` of
    /// the power a craft keeps, so that it never strands her.
    pub rivet_speed: f32,
    pub rivet_life: u32,
    pub rivet_damage: i32,
    pub rivet_wait: u32,
    pub rivet_heard: f32,
    pub rivet_uses: f32,
    pub rivet_low: f32,
    /// A slug of the brimstone gun: units per second, and its blast. What it reaches
    /// and the wait between two are `[supply.hands.brimstone]`.
    pub slug_speed: f32,
    pub slug: Burst,
    /// What is thrown: how fast it leaves the hand, how fast it sinks, the steps
    /// between two.
    pub throw_speed: f32,
    pub throw_sinks: f32,
    pub throw_wait: u32,
    /// A noise maker: the steps it rattles, the steps between the calls it gives, how
    /// far each is heard, and the bites it takes.
    pub noise_life: u32,
    pub noise_every: u32,
    pub noise_heard: f32,
    pub noise_hp: i32,
    /// TNT: the steps of its fuse, and its blast.
    pub tnt_fuse: u32,
    pub tnt: Burst,
}

/// For a world made before v0.9.
pub fn since_v0_9() -> ArmsTuning {
    ArmsTuning {
        rivet_speed: 520.0,
        rivet_life: 40,
        rivet_damage: 1,
        rivet_wait: 9,
        rivet_heard: 150.0,
        rivet_uses: 0.25,
        rivet_low: 0.1,
        slug_speed: 330.0,
        slug: Burst { reach: 34.0, damage: 4, edge: 1, thrown: 60.0, heard: 170.0 },
        throw_speed: 190.0,
        throw_sinks: 14.0,
        throw_wait: 24,
        noise_life: 900,
        noise_every: 90,
        noise_heard: 480.0,
        noise_hp: 60,
        tnt_fuse: 210,
        tnt: Burst { reach: 95.0, damage: 10, edge: 2, thrown: 130.0, heard: 420.0 },
    }
}

/// What is shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shot {
    Torpedo,
    /// A torpedo with a sulfur warhead.
    Sulfur,
    /// A rivet of the PIKE's gun: it strikes, and does not burst.
    Rivet,
    /// A slug of the brimstone gun.
    Slug,
    /// A small torpedo of the walking suit's launcher.
    Small,
}

impl Shot {
    /// Whether it is a torpedo, plain or not.
    pub fn tracks(self) -> bool {
        matches!(self, Shot::Torpedo | Shot::Sulfur | Shot::Small)
    }
}

/// How high a shot runs: one that would come out of the water runs on level
/// under the waves.
pub const RUNS: f32 = -4.0;

/// The steps a blast shows for: its fire is over by half of them, and its bubbles
/// rise for the rest.
pub const BLAST_STEPS: u32 = 66;

/// The steps its fire burns, and lights the water.
pub const BLAST_BURNS: u32 = 42;

/// What reaches less than this is a small blast, which sounds and lights like one.
pub const SMALL: f32 = 50.0;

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
    /// How far it reaches, which is how large it shows.
    pub reach: f32,
    /// The step it burst on.
    pub born: u32,
}

/// Where a shot's run ended this step: on or by a creature, or on none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landed {
    pub at: Vec3,
    pub way: Vec3,
    pub shot: Shot,
    pub struck: Option<u32>,
}

/// The weapons' part of the state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arms {
    pub torpedoes: Vec<Torpedo>,
    pub blasts: Vec<Blast>,
    /// What divers have thrown.
    pub thrown: Vec<Thrown>,
}

/// The hunter a torpedo at a place, on its way, turns after: of those near enough
/// ahead with no rock between, the one nearest its line. Never one that harms nobody.
pub fn tracked<'a>(at: Vec3, way: Vec3, life: &'a Life, tuning: &TorpedoTuning) -> Option<&'a Creature> {
    let off = |creature: &Creature| unit(creature.pos - at).dot(way);
    let mut near: Vec<(f32, &Creature)> = (life.creatures.iter())
        .filter(|creature| creature.kind.hunts() && (creature.pos - at).length() <= tuning.seek_reach)
        .map(|creature| (off(creature), creature))
        .filter(|(off, _)| *off >= tuning.seek_aim)
        .collect();
    near.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    near.into_iter().map(|(_, creature)| creature).find(|creature| !seabed::rock_between(at, creature.pos))
}

/// `way` turned toward `to`, both of length 1, by `most` radians at the most.
fn turned(way: Vec3, to: Vec3, most: f32) -> Vec3 {
    let off = trig::atan2((to - way * to.dot(way)).length(), to.dot(way));
    if off <= most.max(1e-4) {
        return to;
    }
    let (sin, cos) = trig::sin_cos(most);
    unit(way * cos + unit(to - way * to.dot(way)) * sin)
}

/// Say what a hit did to a creature. 1 when it killed it, else 0.
pub(crate) fn hurt(creature: &Creature, events: &mut Vec<Event>) -> u32 {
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
            thrown: Vec::new(),
        }
    }

    /// Send a shot off. Whether it may be fired is the caller's to say, and
    /// its id is given here.
    pub fn fire(&mut self, ids: &mut Ids, shot: Torpedo, events: &mut Vec<Event>) {
        events.push(Event::Fired {
            shot: shot.shot,
            member: shot.by,
            at: shot.pos.into(),
        });
        self.torpedoes.push(Torpedo {
            id: ids.next_id(),
            ..shot
        });
    }

    /// One step of every shot, and the blasts that are over forgotten. Where shots
    /// ended is what comes back, for [`World::step_arms`] to see to.
    pub fn step(&mut self, life: &Life, tick: u32, (tuning, guns): (&TorpedoTuning, &ArmsTuning), breeds: &LifeTuning) -> Vec<Landed> {
        self.blasts
            .retain(|blast| tick.wrapping_sub(blast.born) < BLAST_STEPS);
        let mut landed = Vec::new();
        self.torpedoes.retain_mut(|torpedo| {
            let speed = match torpedo.shot {
                Shot::Torpedo | Shot::Sulfur | Shot::Small => tuning.speed,
                Shot::Rivet => guns.rivet_speed,
                Shot::Slug => guns.slug_speed,
            };
            if torpedo.shot.tracks()
                && let Some(creature) = tracked(torpedo.pos, torpedo.way, life, tuning)
            {
                torpedo.way = turned(torpedo.way, unit(creature.pos - torpedo.pos), tuning.seek * DT);
            }
            torpedo.pos = torpedo.pos + torpedo.way * (speed * DT);
            if torpedo.pos.z > RUNS {
                torpedo.pos.z = RUNS;
                if torpedo.way.z > 0.0 {
                    torpedo.way = unit(torpedo.way.ground().at_height(0.0));
                }
            }
            torpedo.left = torpedo.left.saturating_sub(1);
            // How near it need be to each: a torpedo's fuse is for hunters alone.
            let near = |kind: Kind| if torpedo.shot.tracks() && kind.hunts() { tuning.fuse } else { 2.5 };
            let struck = (life.creatures.iter())
                .find(|c| c.balls(breeds.breed(c.kind).radius).any(|(at, wide)| (at - torpedo.pos).length() <= wide + near(c.kind)))
                .map(|c| c.id);
            if struck.is_some() || torpedo.left == 0 || seabed::solid(torpedo.pos, 1.0) {
                landed.push(Landed { at: torpedo.pos, way: torpedo.way, shot: torpedo.shot, struck });
                return false;
            }
            true
        });
        landed
    }

    /// The weapons' part of the scene: each shot along its run, and each blast
    /// growing and then gone.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32) {
        for torpedo in &self.torpedoes {
            let (heading, tilt) = heading_tilt(torpedo.way);
            let turn = pointing(heading, tilt);
            let shine = water::shine(torpedo.pos, eye, reach);
            let mut streak = |long: f32, wide: f32, color: Color, back: f32| {
                d.block(torpedo.pos - torpedo.way * back, vec3(long, wide, wide), color)
                    .orient(turn)
                    .shine(shine)
                    .no_shadow()
                    .tag("shot", torpedo.id);
            };
            match torpedo.shot {
                Shot::Torpedo | Shot::Sulfur => {
                    // Its motor's flame, which beats.
                    let beat = 1.0 + (tick % 3) as f32 * 0.3;
                    let color = if torpedo.shot == Shot::Sulfur { BRIMSTONE } else { FLAME };
                    streak(5.0 * beat, 1.3, color, 8.0 + 2.0 * beat);
                    d.solid("torpedo", torpedo.pos).orient(turn).tag("torpedo", torpedo.id);
                }
                Shot::Small => {
                    let beat = 1.0 + (tick % 3) as f32 * 0.3;
                    streak(3.0 * beat, 0.8, FLAME, 4.6 + 1.2 * beat);
                    d.solid("torpedo", torpedo.pos).scale(0.55).orient(turn).tag("torpedo", torpedo.id);
                }
                Shot::Rivet => streak(15.0, 1.3, RIVET, 6.0),
                Shot::Slug => {
                    streak(3.0, 2.2, HOT, 0.0);
                    streak(9.0, 1.2, BRIMSTONE, 5.0);
                }
            }
        }
        for (id, blast) in self.blasts.iter().enumerate() {
            blast.draw(d, water::shine(blast.pos, eye, reach), tick, id as u32);
        }
    }
}

const FLAME: Color = Color::hex(0xf0_92_3a);
const HOT: Color = Color::hex(0xf0_e8_cc);
const RIVET: Color = Color::hex(0xf0_c8_70);
const BRIMSTONE: Color = Color::hex(0xf0_d4_3a);
const EMBER: Color = Color::hex(0xf0_66_2c);
const SHOCK: Color = Color::hex(0xc8_f0_e8);

/// The way out from its middle of a blast's `nth` piece, of length 1: the same on
/// every machine, and another for another blast.
fn thrown_way(born: u32, nth: u32) -> Vec3 {
    let at = |salt: u32| (seabed::mixed(born as i32, nth as i32, salt) % 2000) as f32 / 1000.0 - 1.0;
    let way = unit(vec3(at(1), at(2), at(3)));
    if way.length() > 0.5 { way } else { vec3(0.0, 0.0, 1.0) }
}

impl Blast {
    /// It as the scene has it, all of it by its age: a flash, a ball of fire in
    /// lumps that burns down from white to red, a ring that runs out as far as the
    /// blast hurts, sparks, and the bubbles it leaves.
    fn draw(&self, d: &mut DrawList, shine: f32, tick: u32, id: u32) {
        let age = tick.wrapping_sub(self.born) as f32;
        let size = self.reach;
        // From 0 to 1 over the steps `from` to `to`, fast at first.
        let over = |from: f32, to: f32| {
            let share = ((age - from) / (to - from)).clamp(0.0, 1.0);
            1.0 - (1.0 - share) * (1.0 - share)
        };
        let few = size < SMALL;
        if age < 6.0 {
            d.solid("blast_core", self.pos)
                .scale(size * (0.2 + 0.05 * age))
                .orient(Turn3::about_z(age))
                .shine(shine)
                .no_shadow()
                .tag("blast", id);
        }
        // Each lump swells, then burns out. The hot ones are the largest first and
        // the soonest gone, so the red under them shows.
        let lumps = if few { 4 } else { 11 };
        for lump in 0..lumps {
            let way = if lump == 0 { Vec3::ZERO } else { thrown_way(self.born, lump) };
            let turn = Turn3::about(vec3(0.3, 0.5, 1.0), age * 0.05 + lump as f32);
            for (solid, wide, ends) in [("blast", 0.42, 19.0), ("blast_warm", 0.38, 30.0), ("blast_low", 0.32, 40.0)] {
                let swells = over(0.0, 12.0);
                let burns = 1.0 - ((age - 8.0) / (ends - 8.0)).clamp(0.0, 1.0);
                let part = if lump == 0 { 1.0 } else { 0.34 + 0.09 * (lump % 4) as f32 };
                let scale = size * wide * part * swells * burns;
                if scale < 0.3 {
                    continue;
                }
                let rise = vec3(0.0, 0.0, age * 0.12);
                d.solid(solid, self.pos + way * (size * (0.2 + 0.03 * (lump % 5) as f32) * over(0.0, 18.0)) + rise)
                    .scale(scale)
                    .orient(turn)
                    .shine(shine * (0.45 + 0.4 * burns))
                    .no_shadow()
                    .tag("blast", id);
            }
        }
        // The shock: two rings that run out to where the blast ends.
        if age < 22.0 {
            let far = size * over(0.0, 20.0);
            let left = 1.0 - age / 22.0;
            let bits: u32 = if few { 12 } else { 36 };
            for (ring, tilt) in [(0, 0.5), (1, 1.25)].into_iter().take(if few { 1 } else { 2 }) {
                let turn = Turn3::about_z(self.born as f32 * 0.7 + ring as f32 * 1.4) * Turn3::about(vec3(1.0, 0.0, 0.0), tilt);
                for bit in 0..bits {
                    let angle = bit as f32 / bits as f32 * TAU;
                    let (sin, cos) = trig::sin_cos(angle);
                    let long = (far * TAU / bits as f32 * 1.02).max(0.2);
                    let wide = (size * 0.02 * left).max(0.12);
                    d.block(self.pos + turn.apply(vec3(cos * far, sin * far, 0.0)), vec3(wide, long, wide), SHOCK)
                        .orient(turn * Turn3::about_z(angle))
                        .shine(shine * left)
                        .no_shadow()
                        .tag("blast", id);
                }
            }
        }
        // Sparks, each a streak that slows and sinks.
        if age < 34.0 {
            let left = 1.0 - age / 34.0;
            for spark in 0..if few { 8 } else { 20 } {
                let way = thrown_way(self.born, 40 + spark);
                let far = size * (0.55 + 0.4 * (spark % 5) as f32 / 4.0) * over(0.0, 30.0);
                let at = self.pos + way * far - vec3(0.0, 0.0, age * age * 0.006);
                let (heading, tilt) = heading_tilt(way);
                let wide = size * 0.02 * left + 0.15;
                d.block(at, vec3(size * 0.16 * left + 0.4, wide, wide), if spark % 3 == 0 { HOT } else { EMBER })
                    .orient(pointing(heading, tilt))
                    .shine(shine * left)
                    .no_shadow()
                    .tag("blast", id);
            }
        }
        // What is left of it goes up in bubbles.
        for bubble in 0..if few { 8 } else { 30 } {
            let from = 6.0 + (bubble % 6) as f32 * 2.0;
            let share = (age - from) / (BLAST_STEPS as f32 - from);
            if share <= 0.0 {
                continue;
            }
            let way = thrown_way(self.born, 80 + bubble);
            let wobble = trig::sin_cos(age * 0.2 + bubble as f32).0;
            let out = size * 0.42 * over(from, from + 26.0);
            let up = share * share * size * 0.5 + share * 10.0;
            let at = self.pos + way * out + vec3(wobble * 1.5, 0.0, up);
            if at.z > seabed::CEILING + 8.0 {
                continue;
            }
            let wide = size * (0.011 + 0.007 * (bubble % 4) as f32);
            d.solid("bubble", at).scale(wide * (share * 6.0).min(1.0) * (1.0 - share * share)).glass(water::BUBBLE).no_shadow().tag("blast", id);
        }
    }
}

impl Default for Arms {
    fn default() -> Self {
        Arms::new()
    }
}

/// How far the picture shakes, in radians, for an eye in the middle of a blast, the
/// steps it does for, and how many times the blast's reach off it is still felt.
const SHAKES: f32 = 0.02;
const SHAKES_FOR: f32 = 24.0;
const FELT: f32 = 4.0;

impl World {
    /// Something bursts here. `struck` is the creature it burst on or by, which has
    /// the whole of it. How many creatures it killed: each is paid for, and leaves
    /// what one does. None of the crew, their craft or their bases is hurt.
    pub fn blast(&mut self, at: Vec3, burst: &Burst, struck: Option<u32>, events: &mut Vec<Event>) -> u32 {
        self.arms.blasts.push(Blast { pos: at, reach: burst.reach, born: self.tick });
        events.push(Event::Exploded { reach: burst.reach, at: at.into() });
        let mut killed = Vec::new();
        let breeds = &self.tuning.life;
        for creature in &mut self.life.creatures {
            let radius = breeds.breed(creature.kind).radius;
            let far = creature.balls(radius).map(|(ball, wide)| (ball - at).length() - wide).fold(f32::MAX, f32::min).max(0.0);
            let hits = if Some(creature.id) == struck { burst.damage * creature.worth_at(at) } else { burst.hits(far) };
            if hits <= 0 {
                continue;
            }
            // Knocked back from the blast, and it comes for whoever fired.
            let share = (1.0 - far / burst.reach.max(1.0)).max(0.0);
            let away = unit(creature.pos - at) * (burst.thrown * share);
            creature.struck(hits, creature.vel + away, 20);
            if !creature.kind.calm() && hurt(creature, events) > 0 {
                killed.push((creature.kind, creature.pos));
            }
        }
        self.life.bury();
        for &(kind, pos) in &killed {
            self.slain(kind, pos);
        }
        for diver in self.crew.divers.iter_mut().filter(|diver| diver.here() && diver.at == At::Water) {
            let far = (diver.pos - at).length();
            if far < burst.reach {
                diver.vel = diver.vel + unit(diver.pos - at) * (burst.thrown * 0.6 * (1.0 - far / burst.reach));
            }
        }
        // One stick of TNT sets off the next.
        for thrown in self.arms.thrown.iter_mut().filter(|thrown| thrown.what == Throw::Tnt) {
            if (thrown.pos - at).length() < burst.reach * 0.6 {
                thrown.left = thrown.left.min(6);
            }
        }
        self.life.alert(at, burst.heard);
        killed.len() as u32
    }

    /// A creature was killed by what the crew fired, set off or shocked: it counts,
    /// for orbit too, and leaves what it is good for.
    pub(crate) fn slain(&mut self, kind: Kind, at: Vec3) {
        self.kills += 1;
        self.supply.requests.slain(kind);
        let left = self.tuning.life.leaves(kind);
        self.supply.hands.leave(&mut self.ids, at, left, self.tick, false);
    }

    /// One step of the shots, and what came of those that ended.
    pub(crate) fn step_arms(&mut self, events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        for landed in self.arms.step(&self.life, self.tick, (&tuning.torpedo, &tuning.arms), &tuning.life) {
            let burst = match landed.shot {
                Shot::Torpedo => self.tuning.torpedo.burst(false),
                Shot::Sulfur => self.tuning.torpedo.burst(true),
                Shot::Small => self.tuning.walker.small.burst,
                // The great ones feel little of what a hand does: a slug is a diver's.
                Shot::Slug => {
                    let slug = self.tuning.arms.slug;
                    let great = self.life.creatures.iter().any(|c| Some(c.id) == landed.struck && c.kind.leviathan());
                    let share = if great { self.tuning.life.leviathan.by_hand } else { 1.0 };
                    Burst { damage: (slug.damage as f32 * share).ceil() as i32, ..slug }
                }
                Shot::Rivet => {
                    self.riveted(&landed, events);
                    continue;
                }
            };
            self.blast(landed.at, &burst, landed.struck, events);
        }
    }

    /// A rivet struck a creature, or the rock.
    fn riveted(&mut self, landed: &Landed, events: &mut Vec<Event>) {
        water::bubble(&mut self.bubbles, landed.at, self.tick);
        let Some(creature) = self.life.creatures.iter_mut().find(|creature| Some(creature.id) == landed.struck) else {
            return;
        };
        // It stings and hardly throws, or a stream of them would hold anything off.
        let mood = creature.mood;
        creature.struck(self.tuning.arms.rivet_damage * creature.worth_at(landed.at), creature.vel * 0.9 + landed.way * 8.0, 4);
        if creature.kind.calm() {
            return;
        }
        if hurt(creature, events) > 0 {
            let (kind, pos) = (creature.kind, creature.pos);
            self.life.bury();
            self.slain(kind, pos);
        } else if mood != crate::life::Mood::Roam {
            creature.mood = mood;
        }
    }

    /// The hunter that a torpedo fired now by the one at a sub's helm or guns would
    /// turn after: none while there is no torpedo to fire.
    pub fn torpedo_would_track(&self, member: u8) -> Option<&Creature> {
        let diver = self.crew.get(member);
        if let At::Mount { craft, mount: marlin::BALL } = diver.at {
            let craft = self.crafts.get(craft)?;
            let (eye, ahead) = self.deck_sight(member)?;
            let armed = self.ball_open(craft) && craft.rig.as_ref().is_some_and(|rig| rig.tubes > 0);
            return if armed && diver.free() { tracked(eye, ahead, &self.life, &self.tuning.torpedo) } else { None };
        }
        let craft = self.crafts.get(diver.helm().or(diver.guns())?)?;
        // A MARLIN's are depth charges.
        let armed = craft.whole() && craft.docked.is_none() && craft.torpedoes > 0 && craft.kind != CraftKind::Marlin;
        if !armed || !diver.free() || (diver.guns().is_none() && self.gunned(craft.id)) {
            return None;
        }
        let (heading, tilt) = self.view_of(member);
        // The large sub's gunner sees and shoots from elsewhere than her middle.
        let (from, way) = self.torpedo_line(member).unwrap_or((craft.pos, facing(heading, tilt)));
        tracked(from, way, &self.life, &self.tuning.torpedo)
    }

    /// Whether what a diver has in hand would strike a creature if they struck now:
    /// a blade's or a lance's reach, or the line of a shot. At the PIKE's helm, her
    /// rivet gun's.
    pub fn would_strike(&self, member: u8) -> bool {
        let diver = self.crew.get(member);
        let (heading, tilt) = self.view_of(member);
        let way = facing(heading, tilt);
        let (from, reach, aim) = match diver.at {
            At::Water if diver.build.is_none() => {
                let weapon = diver.kit.stats(&self.tuning.supply).weapon;
                let numbers = self.tuning.supply.hands.of(weapon);
                (self.body(member), numbers.reach + 6.0, numbers.aim)
            }
            At::Helm { craft } if self.crafts.get(craft).is_some_and(|craft| craft.fits.has(Fitting::RivetGun)) => {
                let guns = &self.tuning.arms;
                (self.body(member), guns.rivet_speed * DT * guns.rivet_life as f32, 1.0)
            }
            _ => return false,
        };
        self.life.creatures.iter().filter(|creature| creature.kind.hunts()).any(|creature| {
            let to = creature.pos - from;
            let radius = self.tuning.life.breed(creature.kind).radius;
            let along = to.dot(way);
            let near = to.length() - radius <= reach;
            // A shot goes straight: its line has to meet the body.
            let faced = if aim < 1.0 { unit(to).dot(way) >= aim } else { along > 0.0 && (to - way * along).length() <= radius + 1.0 };
            near && faced && !seabed::rock_between(from, creature.pos)
        })
    }

    /// A camera shaken by the blasts near its eye: what it looks at moves a little,
    /// and the eye never does.
    pub(crate) fn shaken(&self, camera: Camera3) -> Camera3 {
        let mut off = Vec3::ZERO;
        let long = (camera.at - camera.from).length();
        for blast in &self.arms.blasts {
            let age = self.tick.wrapping_sub(blast.born) as f32;
            let near = 1.0 - (blast.pos - camera.from).length() / (blast.reach * FELT);
            let left = 1.0 - age / SHAKES_FOR;
            if near <= 0.0 || left <= 0.0 || blast.reach < SMALL {
                continue;
            }
            let (one, _) = trig::sin_cos(age * 1.9);
            let (two, _) = trig::sin_cos(age * 2.7 + 1.0);
            off = off + vec3(one, -one, two) * (SHAKES * near * left * left * long);
        }
        Camera3 { at: camera.at + off, ..camera }
    }
}
