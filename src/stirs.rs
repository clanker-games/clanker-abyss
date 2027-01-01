//! What a step leaves behind it that only shows: the flinch and the blood of what is
//! hit, the body of what is killed, which rolls over and sinks, silt off the floor, and
//! the bubbles round one who dives in.
//!
//! [`Stirs`] is a `Decor` of the `World`, in no save and no hash, and nothing in the game
//! may read it. It is told nothing: it looks at the state after each step and finds what
//! changed since the last, a creature with fewer hits, or one that is gone with its blood
//! in the water. So a step that a match makes again late, with a friend's shot in it,
//! shows as well as any.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::World;
use crate::arms::SMALL;
use crate::craft::CraftKind;
use crate::beasts::{self, Motion};
use crate::crew::At;
use crate::life::{Creature, Kind, Mood};
use crate::motion;
use crate::puffs::{self, Puff, Stuff};
use crate::seabed::{self, Zone, floor_height, mixed};
use crate::shore;
use crate::walker;
use crate::water::Hides;
use crate::ways::{facing, smooth, unit};

/// The most puffs, and the most bodies, that are kept: the oldest go first.
const PUFFS: usize = 220;
const BODIES: usize = 12;

/// The steps one that was hit shows it.
const FLINCH: u32 = 12;

/// The steps a body lies for, and those it then goes in. How far from the crew one is out
/// of sight, and the steps one may lie on a hull.
const LIES: u32 = 420;
const GOES: u32 = 110;
const OUT_OF_SIGHT: f32 = 950.0;
const HELD: u32 = 240;

/// How fast one slides along what it came down on, units a second.
const SLIDES: f32 = 24.0;

/// The steps a match may tell of a kill late by, and how near its last place the blood of
/// one is then: what dies by it in the same step leaves one pool, `sharks::APART`.
const LATE: u32 = 30;
const BLED: f32 = 75.0;

/// How near one of the crew what a creature stirs is kept.
const NEAR: f32 = 420.0;

/// A creature that was hit: when, and how hard, of 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hurt {
    pub id: u32,
    pub born: u32,
    pub hard: f32,
    /// How wide it is.
    pub wide: f32,
}

impl Hurt {
    /// How much of it is left at a step, of 1.
    pub fn left(&self, tick: u32) -> f32 {
        let age = tick.wrapping_sub(self.born);
        if age < FLINCH { (1.0 - age as f32 / FLINCH as f32) * self.hard } else { 0.0 }
    }
}

/// One that was killed, as it was, and how it lies.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Body {
    pub creature: Creature,
    pub born: u32,
    /// How far it has rolled over, and the way it rolls.
    roll: f32,
    side: f32,
    /// The step it came to rest in, or the one from which it goes where a hull holds it.
    rests: Option<u32>,
    fades: Option<u32>,
    /// The way it slides off a hull, and the steps one has held it.
    off: Vec3,
    held: u32,
    wide: f32,
}

impl Body {
    /// Whether it is there at a step.
    fn lies(&self, tick: u32) -> bool {
        match (self.fades, self.rests) {
            _ if tick < self.born => false,
            (Some(from), _) => tick.saturating_sub(from) < GOES,
            (None, Some(rested)) => tick.saturating_sub(rested) < LIES + GOES,
            (None, None) => true,
        }
    }

    /// The share of it that is gone, for the most part into the floor it lies on.
    pub fn going(&self, tick: u32) -> f32 {
        let past = |from: u32| smooth(tick.saturating_sub(from) as f32 / GOES as f32);
        self.fades.map(past).or_else(|| self.rests.map(|rested| past(rested + LIES))).unwrap_or(0.0)
    }

    pub fn rested(&self) -> bool {
        self.rests.is_some()
    }

    pub fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides) {
        let (one, long) = (&self.creature, self.creature.kind.long());
        if (one.pos - eye).length() > reach + long || hides(one.pos, long * 1.6) {
            return;
        }
        let (mut pos, turn, motion) = one.drawn(eye, reach, tick);
        let (motion, going) = (Motion { bite: 0.45, dead: true, ..motion }, self.going(tick));
        // What stands up out of a large one, an arm or a fin, is drawn down after it: nothing
        // is made thin as glass, which would show its inside.
        let shrinks = if self.fades.is_none() {
            pos.z -= going * (self.wide * 1.5 + 4.0);
            smooth((going - 0.45) / 0.55)
        } else {
            going
        };
        let (beast, size) = one.kind.beast();
        let size = size * (1.0 - shrinks).max(0.02);
        beasts::draw(d, beast, pos, turn * Turn3::about(vec3(1.0, 0.0, 0.0), self.roll), size, &motion, ("body", one.id));
    }

    /// One step: it loses its way, rolls over and sinks till it lies on the floor, and
    /// says whether it came to lie in this step.
    fn step(&mut self, world: &World) -> bool {
        let (tick, wide) = (world.tick, self.wide);
        let one = &mut self.creature;
        let age = tick.saturating_sub(self.born) as f32;
        // The long are the slower.
        let (sinks, rolls) = if wide > 12.0 { (17.0, 260.0) } else { (13.0, 130.0) };
        // The flat ones lie flat on their backs, and nearer the floor than they are wide.
        let flat = matches!(one.kind, Kind::Emberwing | Kind::Skate | Kind::Drifter);
        let lies = wide * if flat { 0.12 } else { 0.45 };
        self.roll = self.side * if flat { TAU * 0.5 } else { 2.75 } * smooth(age / rolls);
        if let Some(grip) = &mut one.grip {
            (grip.share, grip.reach, grip.flash) = (grip.share * 0.93, grip.reach * 0.95, grip.flash * 0.95);
            let flare = if self.rests.is_some() { 0.0 } else { 0.35 };
            grip.flare += (flare - grip.flare) * 0.03;
        }
        let floor = |at: Vec3| floor_height(at.x, at.y);
        if self.rests.is_some() {
            // It settles along the floor, unless it lies on a rock.
            if one.pos.z - floor(one.pos) < wide {
                let ahead = facing(one.heading, 0.0) * (wide * 1.5);
                let slope = trig::atan2(floor(one.pos - ahead) - floor(one.pos + ahead), wide * 3.0);
                one.tilt += (slope.clamp(-0.6, 0.6) - one.tilt) * 0.06;
            }
            return false;
        }
        one.vel = one.vel * 0.965;
        one.tilt += (0.16 - one.tilt) * 0.012;
        one.bend += (self.side * 0.35 - one.bend) * 0.02;
        // Its last strokes.
        one.beat = one.beat.wrapping_add((6.0 * (1.0 - age / 110.0).max(0.0)) as u32);
        let fall = vec3(0.0, 0.0, sinks * smooth(age / 90.0) * DT);
        // It lies half in the sand, and goes through no hull.
        // Nor do its ends, as far as they can be kept out of one.
        let end = facing(one.heading, one.tilt) * (one.kind.long() * 0.6).min(30.0);
        let hull = |at: Vec3| {
            world.crafts.walls(at, wide * 0.6, tick) || [at + end, at - end].into_iter().any(|at| world.crafts.walls(at, wide * 0.25, tick))
        };
        let free = |at: Vec3| at.z >= floor(at) + lies && !seabed::solid(at, lies * 0.66) && !hull(at);
        let mut to = one.pos + one.vel * DT - fall;
        // One thrown up by a blast stays in the water.
        let top = one.kind.top().max(one.pos.z);
        if to.z > top {
            (to.z, one.vel.z) = (top, 0.0);
        }
        if free(to) {
            one.pos = to;
            return false;
        }
        one.vel = Vec3::ZERO;
        let straight = one.pos - fall;
        if free(straight) {
            one.pos = straight;
            return false;
        }
        if hull(to) || hull(straight) {
            // Off a hull it goes one way, down if it can. A hull moves on, so nothing lies on one.
            if self.held == 0 {
                self.off = world.crafts.off_hull(one.pos) * (SLIDES * DT);
            }
            self.held += 1;
            match [self.off - fall, self.off].map(|way| one.pos + way).into_iter().find(|&at| free(at)) {
                Some(at) if self.held < HELD => one.pos = at,
                _ => self.fades = self.fades.or(Some(tick)),
            }
            return false;
        }
        // It slides down the side of what it met, to where the floor is lowest.
        let slides = (0..8)
            .map(|n| one.pos + Vec2::from_angle(crate::ways::wrapped(n as f32 * TAU / 8.0)).at_height(0.0) * (SLIDES * DT) - fall)
            .filter(|&at| free(at))
            .min_by(|&a, &b| floor(a).total_cmp(&floor(b)));
        if let Some(at) = slides {
            one.pos = at;
            return false;
        }
        if self.fades.is_none() {
            self.rests = Some(tick);
        }
        self.rests.is_some()
    }
}

/// All of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Stirs {
    puffs: Vec<Puff>,
    bodies: Vec<Body>,
    hurts: Vec<Hurt>,
    /// The creatures as the last step left them; who of the crew was in the water, and
    /// how well they were.
    were: Vec<Creature>,
    /// The step they are as of.
    tick: u32,
    divers: Vec<(u8, At, i32)>,
    /// The number the next puff has, by which it keeps its shape.
    next: u32,
}

/// A number from -1 to 1 that is as good as thrown, for show.
fn thrown(tick: u32, nth: u32, salt: u32) -> f32 {
    (mixed(tick as i32, nth as i32, 740 + salt) % 2001) as f32 / 1000.0 - 1.0
}

fn way(tick: u32, nth: u32) -> Vec3 {
    vec3(thrown(tick, nth, 0), thrown(tick, nth, 1), thrown(tick, nth, 2))
}

/// What one bleeds. A jelly has no blood in it.
const fn bleeds(kind: Kind) -> Stuff {
    if matches!(kind, Kind::Jelly | Kind::Glow) { Stuff::Foam } else { Stuff::Blood }
}

/// A place on one's skin by a way out from its middle: of the `nth` ball of a long one.
fn skin(one: &Creature, radius: f32, out: Vec3, nth: u32) -> Vec3 {
    let balls: Vec<(Vec3, f32)> = one.balls(radius).collect();
    let (at, wide) = balls[nth as usize % balls.len()];
    at + out * (wide * 0.65)
}

/// What the floor is stirred into at a place, or none where rock is over it.
fn silt(at: Vec3) -> Option<(Stuff, Vec3)> {
    let floor = at.ground().at_height(floor_height(at.x, at.y));
    if seabed::in_rock(floor + vec3(0.0, 0.0, 1.0), 1.0) {
        return None;
    }
    let dark = matches!(Zone::at(at.ground()), Zone::Vents | Zone::Trench | Zone::Hollows);
    Some((if dark { Stuff::Mud } else { Stuff::Sand }, floor))
}

impl Stirs {
    /// How one that was hit shows it at a step, by its id: nothing for most.
    pub(crate) fn hurts(&self, tick: u32) -> Vec<Hurt> {
        self.hurts.iter().copied().filter(|hurt| hurt.left(tick) > 0.0).collect()
    }

    pub(crate) fn bodies(&self, tick: u32) -> impl Iterator<Item = &Body> {
        self.bodies.iter().filter(move |body| body.lies(tick))
    }

    fn puff(&mut self, mut puff: Puff) {
        if puff.at.z > -2.0 {
            return;
        }
        if self.puffs.len() >= PUFFS {
            self.puffs.remove(0);
        }
        puff.id = self.next;
        self.next = self.next.wrapping_add(1);
        self.puffs.push(puff);
    }

    /// One step on, by what the state is after it.
    pub(crate) fn follow(&mut self, world: &World) {
        let tick = world.tick;
        self.tick = tick;
        self.puffs.retain(|puff| puff.lies(tick));
        self.hurts.retain(|hurt| hurt.left(tick) > 0.0);
        self.follow_creatures(world);
        self.follow_bodies(world);
        self.follow_divers(world);
        self.follow_crafts(world);
        self.follow_blasts(world);
    }

    fn follow_creatures(&mut self, world: &World) {
        let tick = world.tick;
        let breeds = &world.tuning.life;
        let all = &world.life.creatures;
        let fresh = breeds.shark_ways.blood.saturating_sub(LATE);
        let were = std::mem::take(&mut self.were);
        let killed = self.killed(&were, world, fresh);
        for was in &were {
            let wide = breeds.breed(was.kind).radius;
            let Some(now) = all.iter().find(|one| one.id == was.id) else {
                // Gone: killed, or asleep out of sight.
                if killed.contains(&was.id) && !self.bodies.iter().any(|body| body.creature.id == was.id) {
                    self.fell(was, wide, world);
                }
                continue;
            };
            if now.hp < was.hp {
                let hard = (0.55 + (was.hp - now.hp) as f32 * 0.12).min(1.0);
                self.hurts.retain(|hurt| hurt.id != now.id);
                self.hurts.push(Hurt { id: now.id, born: tick, hard, wide });
                for n in 0..2 + (was.hp - now.hp).min(3) as u32 {
                    let out = way(tick + now.id, n);
                    self.puff(Puff {
                        id: 0,
                        stuff: bleeds(now.kind),
                        at: skin(now, wide, out, now.id + n),
                        vel: now.vel * 0.25 + out * 14.0,
                        rises: 1.5,
                        born: tick,
                        lasts: 90 + n * 12,
                        wide: (wide * 0.25, wide * 1.1),
                        cover: 0.8,
                    });
                }
            }
            // One that ran into rock, or that rakes over the sand.
            let dazed = |one: &Creature| matches!(one.mood, Mood::Dazed { .. });
            if dazed(now) && !dazed(was) {
                self.ring(now.pos, wide * 1.2, 6, tick, 40.0);
            } else if (tick + now.id).is_multiple_of(9)
                && now.vel.length() > 30.0
                && now.pos.z - floor_height(now.pos.x, now.pos.y) < wide + 8.0
                && world.near_the_crew(now.pos)
            {
                self.raise(now.pos, now.vel, (wide * 0.35, wide * 1.5), 0.7, 120, tick + now.id);
            }
        }
        // A step made again may have it that one lives after all.
        self.bodies.retain(|body| !all.iter().any(|one| one.id == body.creature.id));
        self.were.clone_from(all);
    }

    /// Those of the step before that are gone and whose blood is in the water. What dies
    /// beside another takes the other's pool away as it makes its own, so the blood of one
    /// may be found by way of those who died with it.
    fn killed(&self, were: &[Creature], world: &World, fresh: u32) -> Vec<u32> {
        let mut gone: Vec<&Creature> =
            were.iter().filter(|was| !world.life.creatures.iter().any(|one| one.id == was.id)).collect();
        let mut pools: Vec<Vec3> = world.life.blood.iter().filter(|blood| blood.left >= fresh).map(|blood| blood.at).collect();
        let mut killed = Vec::new();
        while let Some(n) = gone.iter().position(|one| pools.iter().any(|&pool| (pool - one.pos).length() < BLED)) {
            let one = gone.swap_remove(n);
            pools.push(one.pos);
            killed.push(one.id);
        }
        killed
    }

    /// One was killed.
    fn fell(&mut self, was: &Creature, wide: f32, world: &World) {
        let tick = world.tick;
        let mut creature = was.clone();
        creature.mood = Mood::Dazed { steps: 1 };
        creature.hp = 0;
        // Thrown by the blast that did it.
        for blast in world.arms.blasts.iter().filter(|blast| tick.wrapping_sub(blast.born) < 2) {
            let off = creature.pos - blast.pos;
            let near = (1.0 - off.length() / (blast.reach * 1.3)).max(0.0);
            creature.vel = creature.vel + unit(off) * (blast.reach * 1.1 * near);
        }
        if creature.vel.length() > 90.0 {
            creature.vel = unit(creature.vel) * 90.0;
        }
        if self.bodies.len() >= BODIES {
            self.bodies.remove(0);
        }
        let side = if was.id.is_multiple_of(2) { 1.0 } else { -1.0 };
        for n in 0..7 {
            let out = way(tick + was.id, 20 + n);
            self.puff(Puff {
                id: 0,
                stuff: bleeds(was.kind),
                at: skin(was, wide, out, n),
                vel: creature.vel * 0.3 + out * 20.0,
                rises: 2.0,
                born: tick,
                lasts: 190 + n * 20,
                wide: (wide * 0.5, wide * 2.4),
                cover: 0.8,
            });
        }
        self.bodies.push(Body { creature, born: tick, roll: 0.0, side, rests: None, fades: None, off: Vec3::ZERO, held: 0, wide });
    }

    fn follow_bodies(&mut self, world: &World) {
        let tick = world.tick;
        let eyes: Vec<Vec3> = world.crew.here().iter().map(|&member| world.body(member)).collect();
        let in_sight = |at: Vec3| eyes.iter().any(|&eye| (eye - at).length() < OUT_OF_SIGHT);
        self.bodies.retain(|body| body.lies(tick) && in_sight(body.creature.pos));
        let (mut landed, mut trails) = (Vec::new(), Vec::new());
        for body in &mut self.bodies {
            if body.step(world) {
                landed.push((body.creature.pos, body.wide));
            } else if !body.rested() && tick.wrapping_sub(body.born) < 420 && (tick + body.creature.id).is_multiple_of(14) {
                trails.push((bleeds(body.creature.kind), body.creature.pos, body.wide));
            }
        }
        for (at, wide) in landed {
            self.ring(at, wide * 0.9, 6, tick, 16.0);
        }
        for (stuff, at, wide) in trails {
            let out = way(tick, 3);
            self.puff(Puff {
                id: 0,
                stuff,
                at: at + out * (wide * 0.3),
                vel: out * 4.0,
                rises: 3.0,
                born: tick,
                lasts: 130,
                wide: (wide * 0.25, wide * 0.9),
                cover: 0.42,
            });
        }
    }

    fn follow_divers(&mut self, world: &World) {
        let tick = world.tick;
        let were = std::mem::take(&mut self.divers);
        for diver in world.crew.divers.iter().filter(|diver| diver.here()) {
            let wet = diver.at == At::Water;
            let was = were.iter().find(|(member, ..)| *member == diver.member).copied();
            self.divers.push((diver.member, diver.at, diver.health));
            if !wet {
                continue;
            }
            let salt = u32::from(diver.member) * 41;
            if let Some((_, was_at, health)) = was {
                // Who wades in or gets off a small craft makes no splash, only who falls.
                let fell = match was_at {
                    At::Water | At::Helm { .. } => false,
                    At::Ashore => diver.vel.z < -shore::SPLASH,
                    _ => true,
                };
                if fell && diver.pos.z > -14.0 {
                    self.splash(diver.pos, diver.vel);
                }
                // A blow: not the slow crush of the deep, nor the want of air.
                if health - diver.health >= motion::FELT && diver.air > 0 {
                    for n in 0..3 {
                        let out = way(tick + salt, n);
                        self.puff(Puff {
                            id: 0,
                            stuff: Stuff::Blood,
                            at: diver.pos + out * 3.0,
                            vel: diver.vel * 0.3 + out * 9.0,
                            rises: 1.5,
                            born: tick,
                            lasts: 110,
                            wide: (1.5, 7.0),
                            cover: 0.5,
                        });
                    }
                }
            }
            // Fins over the sand.
            let low = diver.pos.z - floor_height(diver.pos.x, diver.pos.y);
            if (tick + salt).is_multiple_of(8) && low < 11.0 && diver.vel.length() > 10.0 {
                let back = diver.pos - facing(diver.heading, diver.tilt) * 7.0;
                let much = (1.3 - low / 14.0) * (diver.vel.length() / 30.0).min(1.0);
                self.raise(back, diver.vel, (2.4, 11.0), 0.85 * much.clamp(0.3, 1.0), 130, tick + salt);
            }
        }
    }

    fn follow_crafts(&mut self, world: &World) {
        let tick = world.tick;
        for craft in &world.crafts.list {
            let fast = craft.vel.length();
            let low = craft.pos.z - floor_height(craft.pos.x, craft.pos.y);
            let back = facing(craft.heading, craft.tilt);
            let turn = tick + craft.id;
            match craft.kind {
                CraftKind::Walker if craft.docked.is_none() => {
                    let feet = craft.pos - vec3(0.0, 0.0, walker::STANDS);
                    if craft.legs.landed > 12.0 {
                        self.ring(feet, (craft.legs.landed * 0.16).clamp(4.0, 13.0), 9, tick, craft.legs.landed * 0.7);
                    } else if craft.legs.stands && fast > 5.0 && turn.is_multiple_of(20) {
                        let side = if (turn / 20).is_multiple_of(2) { 1.0 } else { -1.0 };
                        let out = vec3(-back.y, back.x, 0.0) * (5.0 * side);
                        for n in 0..3 {
                            self.raise(feet + out, craft.vel, (3.0, 13.0), 0.85, 130, tick + n);
                        }
                    } else if craft.legs.jets && low < 60.0 && turn.is_multiple_of(5) {
                        self.raise(feet, vec3(0.0, 0.0, 0.0), (4.0, 18.0), 0.8 * (1.0 - low / 70.0), 120, tick);
                    }
                }
                CraftKind::Pike if craft.docked.is_none() && fast > 12.0 => {
                    let share = (fast / 70.0).min(1.0);
                    if low < 30.0 && turn.is_multiple_of(5) {
                        let under = craft.pos - back * 16.0;
                        self.raise(under, craft.vel, (5.0, 24.0), 0.85 * share * (1.0 - low / 40.0), 150, tick);
                    }
                    // What her screw leaves.
                    if fast > 25.0 && craft.pos.z < -8.0 && turn.is_multiple_of(6) {
                        self.puff(Puff {
                            id: 0,
                            stuff: Stuff::Foam,
                            at: craft.pos - back * 21.0,
                            vel: craft.vel * 0.15 + way(tick, 1) * 4.0,
                            rises: 2.0,
                            born: tick,
                            lasts: 55,
                            wide: (2.5, 9.0),
                            cover: 0.2 * share,
                        });
                    }
                }
                CraftKind::Grampus if fast > 6.0 && low < 110.0 && turn.is_multiple_of(7) => {
                    let along = thrown(tick, 1, 3) * 120.0 - 30.0;
                    let much = (fast / 40.0).min(1.0) * (1.0 - low / 130.0);
                    self.raise(craft.pos + back * along, craft.vel, (14.0, 52.0), 0.8 * much, 210, tick);
                }
                _ => {}
            }
        }
        // What a cutter cuts crumbles.
        if tick.is_multiple_of(11) {
            for beam in &world.mining.beams {
                let heart = crate::mining::Node::whole(beam.node).heart();
                let to = unit(beam.from - heart);
                self.puff(Puff {
                    id: 0,
                    stuff: Stuff::Mud,
                    at: heart + to * 4.0,
                    vel: to * 7.0 + way(tick, 2) * 6.0,
                    rises: -2.0,
                    born: tick,
                    lasts: 75,
                    wide: (1.5, 7.0),
                    cover: 0.34,
                });
            }
        }
    }

    fn follow_blasts(&mut self, world: &World) {
        let tick = world.tick;
        for blast in world.arms.blasts.iter().filter(|blast| blast.born == tick) {
            let size = blast.reach;
            let low = blast.pos.z - floor_height(blast.pos.x, blast.pos.y);
            if low < size * 0.9 {
                let bits = if size < SMALL { 6 } else { 12 };
                self.ring(blast.pos, size * 0.2 * (1.2 - low / size), bits, tick, size * 0.9);
            }
            // The murk that is left where the fire was.
            for n in 0..if size < SMALL { 3 } else { 6 } {
                let out = way(tick, 50 + n);
                self.puff(Puff {
                    id: 0,
                    stuff: Stuff::Smoke,
                    at: blast.pos + out * (size * 0.16),
                    vel: out * (size * 0.5),
                    rises: 5.0,
                    born: tick + 12,
                    lasts: 150 + n * 18,
                    wide: (size * 0.2, size * 0.62),
                    cover: 0.65,
                });
            }
        }
    }

    /// Silt off the floor under a place, all round, each `size` wide at first.
    fn ring(&mut self, at: Vec3, size: f32, bits: u32, tick: u32, fast: f32) {
        let low = at.z - floor_height(at.x, at.y);
        if low > size * 5.0 + 12.0 {
            return;
        }
        for bit in 0..bits {
            let angle = (bit as f32 + thrown(tick, bit, 4) * 0.4) / bits as f32 * TAU;
            let out = Vec2::from_angle(crate::ways::wrapped(angle));
            let Some((stuff, floor)) = silt(at + (out * size).at_height(0.0)) else {
                continue;
            };
            self.puff(Puff {
                id: 0,
                stuff,
                at: floor + vec3(0.0, 0.0, size * 0.45),
                vel: (out * fast).at_height(fast * 0.18),
                rises: 0.8,
                born: tick,
                lasts: 170 + bit % 4 * 16,
                wide: (size * 0.7, size * 2.6),
                cover: 0.85,
            });
        }
    }

    /// One puff off the floor under a place, by what goes over it at `vel`.
    fn raise(&mut self, over: Vec3, vel: Vec3, wide: (f32, f32), cover: f32, lasts: u32, salt: u32) {
        let Some((stuff, floor)) = silt(over) else { return };
        let out = way(salt, 7);
        self.puff(Puff {
            id: 0,
            stuff,
            at: floor + vec3(out.x * wide.0 * 1.5, out.y * wide.0 * 1.5, wide.0 * 0.6),
            vel: vel.ground().at_height(0.0) * 0.12 + vec3(out.x * 5.0, out.y * 5.0, 3.0 + wide.0 * 0.5),
            rises: 0.6,
            born: self.tick,
            lasts,
            wide,
            cover,
        });
    }

    /// The bubbles that one who drops into the water takes down with them.
    fn splash(&mut self, at: Vec3, vel: Vec3) {
        let tick = self.tick;
        let fall = vec3(0.0, 0.0, -34.0) + vel * 0.5;
        for n in 0..34 {
            let out = way(tick, 80 + n);
            self.puff(Puff {
                id: 0,
                stuff: Stuff::Bubble,
                at: vec3(at.x + out.x * 4.0, at.y + out.y * 4.0, at.z.min(-3.0)),
                vel: fall * (0.5 + 0.5 * out.z.abs()) + out * 16.0,
                rises: 9.0 + 6.0 * thrown(tick, n, 5),
                born: tick + n / 6,
                lasts: 70 + n * 3,
                wide: (0.35 + 0.4 * out.z.abs(), 0.6),
                cover: 1.0,
            });
        }
        for n in 0..7 {
            let out = way(tick, 120 + n);
            self.puff(Puff {
                id: 0,
                stuff: Stuff::Foam,
                at: vec3(at.x + out.x * 3.0, at.y + out.y * 3.0, at.z.min(-3.0)),
                vel: fall * (0.4 + 0.1 * n as f32) + out * 8.0,
                rises: 5.0,
                born: tick,
                lasts: 60 + n * 8,
                wide: (5.0, 14.0),
                cover: 0.7,
            });
        }
    }

    /// The puffs, before an eye that sees `reach`.
    pub(crate) fn draw(&self, d: &mut DrawList, eye: Vec3, reach: f32, tick: u32, hides: Hides) {
        // Copies of a world share this, so one drawn at an earlier step than the last may
        // find some it has not let go yet.
        for puff in &self.puffs {
            if puff.lies(tick) && puffs::seen(puff.at, puff.wide.1, eye, reach, hides) {
                puff.draw(d, eye, reach, tick);
            }
        }
    }
}

impl World {
    /// Whether one of the crew who are here is near enough to see what is stirred there.
    fn near_the_crew(&self, at: Vec3) -> bool {
        self.crew.here().iter().any(|&member| (self.body(member) - at).length() < NEAR)
    }

    /// The creatures that were hit of late.
    pub(crate) fn hurts(&self) -> Vec<Hurt> {
        let mut hurts = Vec::new();
        self.stirs.show(&mut hurts, |stirs, hurts| *hurts = stirs.hurts(self.tick));
        hurts
    }
}
