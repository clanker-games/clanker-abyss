//! Hands made of code who hunt from the deck of the MARLIN as players would: they walk
//! to her posts, load the winch and let it down, and shoot at what comes, each with a
//! player's inputs alone.

#![allow(dead_code, reason = "each test uses a part of it")]

use abyss::craft::{Craft, CraftKind, Does};
use abyss::crew::At;
use abyss::hunt::Load;
use abyss::life::Quarry;
use abyss::marlin::{self, HARPOON, MOUNTS, BALL, WINCH};
use abyss::ways::{heading_tilt, wrapped};
use abyss::{FIRE, MINE, USE, World};
use engine::prelude::*;

pub fn marlin(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Marlin).expect("a MARLIN")
}

pub fn marlin_mut(world: &mut World) -> &mut Craft {
    world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Marlin).expect("a MARLIN")
}

/// A world of a scenario, with nothing wild in it.
pub fn quiet(start: &str) -> World {
    let mut world = World::new(1, abyss::Tuning { start: start.into(), ..abyss::Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

/// What one of them is there for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The winch, then whichever gun what comes is nearest to.
    Alone,
    /// The winch to begin with, then a gun.
    Gun(u8),
    /// The pump, once she is hurt, else a gun.
    Mender(u8),
    /// The pump, once she is hurt, else the helm, or the deck where a mate steers.
    Hand,
    Helm,
    /// No post at all: they wind, and look on.
    Watch,
}

/// One hand of a crew that lets a pot down so deep.
#[derive(Clone, Copy, Debug)]
pub struct Hunter {
    pub member: u8,
    pub role: Role,
    pub deep: f32,
    /// Whether this one sees to the winch.
    pub winds: bool,
    /// What goes on the hook.
    pub load: Load,
}

fn turned(world: &World, member: u8, heading: f32, tilt: f32) -> Input {
    let diver = world.crew.get(member);
    let counts = |by: f32| (by * 0.35 / world.tuning.diver.sensitivity).clamp(-60.0, 60.0) as i16;
    Input { look: (counts(wrapped(heading - diver.heading)), counts(tilt - diver.tilt)), ..Input::NONE }
}

/// Press a button on every other step.
fn tap(world: &World, input: Input, act: engine::prelude::Act) -> Input {
    if world.tick % 6 < 3 { input.holding(act) } else { input }
}

/// Whether the console or the seat stand between two places of her deck.
fn blocked(from: Vec3, to: Vec3) -> bool {
    (1..12).any(|part| {
        let at = from + (to - from) * (part as f32 / 12.0);
        at.x > -11.5 && at.x < 21.5 && at.y.abs() < 8.8
    })
}

/// Where one at a gun sees from: over the harpoon, or in the middle of the ball as it is
/// when it is down.
fn eye_at(world: &World, boat: &Craft, gun: u8) -> Vec3 {
    let at = if gun == BALL { marlin::ball_eye(marlin::BALL_DOWN) } else { MOUNTS[usize::from(gun)].pivot + vec3(0.0, 0.0, 9.0) };
    boat.pose(world.tick).to_world(at)
}

impl Hunter {
    /// What they do in a step.
    pub fn hand(&self, world: &World) -> Input {
        let boat = marlin(world);
        let rig = boat.rig.as_ref().expect("she has a deck");
        let diver = world.crew.get(self.member);
        let whole = boat.stats(&world.tuning).hull;
        let hunted = !rig.called.is_empty();
        // What they want to be at.
        let wants = if self.winds && !hunted && (rig.load != self.load || rig.out < self.deep - 2.0) {
            Does::Mount(WINCH)
        } else {
            match self.role {
                Role::Helm => Does::Helm,
                Role::Watch if matches!(diver.at, At::Deck { .. }) => return Input::NONE,
                Role::Watch => Does::Mend,
                Role::Gun(gun) => Does::Mount(self.side_of(world, boat, gun)),
                Role::Hand => {
                    let mending = matches!(diver.at, At::Deck { .. }) && boat.hull.points < whole;
                    let steered = world.crew.pilot(boat.id).is_some_and(|mate| mate.member != self.member);
                    if boat.hull.points * 10 < whole * 7 || mending {
                        Does::Mend
                    } else if steered {
                        return Input::NONE;
                    } else {
                        Does::Helm
                    }
                }
                Role::Mender(gun) => {
                    let mending = matches!(diver.at, At::Deck { .. }) && boat.hull.points < whole;
                    if boat.hull.points * 10 < whole * 7 || mending { Does::Mend } else { Does::Mount(self.side_of(world, boat, gun)) }
                }
                Role::Alone => self.nearest_gun(world, boat, (diver.at, diver.pos)),
            }
        };
        let at = match diver.at {
            At::Mount { mount, .. } => Some(Does::Mount(mount)),
            At::Helm { .. } => Some(Does::Helm),
            _ => None,
        };
        if let Some(at) = at {
            if at != wants {
                return tap(world, Input::NONE, USE);
            }
            return match at {
                Does::Mount(WINCH) => self.wind(world, boat),
                Does::Mount(gun) => self.shoot(world, boat, gun),
                _ => self.drive(world, boat),
            };
        }
        // On foot to it: round the console, and `use`.
        let station = marlin::STATIONS.iter().find(|station| station.does == wants).expect("she has it");
        let mut to = station.to;
        if wants == Does::Mount(HARPOON) {
            to.x -= 3.0;
        }
        let mut next = to;
        let abreast = (diver.pos.x - to.x).abs() < 1.2;
        if wants == Does::Helm && !abreast && (diver.pos.x > -11.5 && diver.pos.x < 21.5) {
            next = vec3(to.x, diver.pos.y, diver.pos.z);
        } else if !(wants == Does::Helm && abreast) && blocked(diver.pos, to) {
            // In between the hatch and the seat to a lane by the bulwark, and along it.
            let side = if diver.pos.y < 0.0 { -9.8 } else { 9.8 };
            let (from, end) = if to.x > diver.pos.x { (-15.0, 25.0) } else { (25.0, -15.0) };
            let in_lane = (diver.pos.y - side).abs() < 1.2;
            let between = diver.pos.x > -15.5 && diver.pos.x < 25.5;
            let along = if in_lane && between { end } else if between { diver.pos.x } else { from };
            next = vec3(along, side, diver.pos.z);
        }
        let go = (next - diver.pos).ground();
        if (to - diver.pos).ground().length() < 3.0 {
            let input = turned(world, self.member, diver.heading, 0.2);
            return if wants == Does::Mend { input.holding(USE) } else { tap(world, input, USE) };
        }
        let heading = trig::atan2(go.y, go.x);
        let mut input = turned(world, self.member, heading, 0.2);
        input.up = wrapped(heading - diver.heading).abs() < 0.4;
        input
    }

    /// Their own gun, or the ball while something holds her where theirs does not bear
    /// and nobody else is in it.
    fn side_of(&self, world: &World, boat: &Craft, gun: u8) -> u8 {
        let holds = world.life.creatures.iter().find(|creature| creature.grips() == Some(Quarry::Craft(boat.id)));
        let mates = world.crew.divers.iter().any(|mate| mate.here() && mate.member != self.member && mate.at == At::Mount { craft: boat.id, mount: BALL });
        let off = holds.is_some_and(|holds| {
            let mount = &MOUNTS[usize::from(gun)];
            let pivot = boat.pose(world.tick).to_world(mount.pivot);
            wrapped(heading_tilt(holds.pos - pivot).0 - boat.heading - mount.faces).abs() > mount.arc
        });
        if off && !mates { BALL } else { gun }
    }

    /// The gun that bears on what is nearest, and the one they are at if none does.
    fn nearest_gun(&self, world: &World, boat: &Craft, (at, feet): (At, Vec3)) -> Does {
        let own = match at {
            At::Mount { mount, .. } if mount != WINCH => mount,
            // On the way to one they stay on it.
            _ => {
                let far = |gun: &u8| (marlin::STATIONS[usize::from(*gun) + 2].to - feet).length();
                [HARPOON, BALL].into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(HARPOON)
            }
        };
        let near = |gun: u8| self.target(world, boat, gun).map(|at| (at - boat.pos).length());
        let kept = near(own).map(|far| far - 60.0);
        let guns = [HARPOON, BALL].into_iter().filter(|gun| *gun != own);
        let best = guns.filter_map(|gun| Some((near(gun)?, gun))).min_by(|a, b| a.0.total_cmp(&b.0));
        Does::Mount(match (kept, best) {
            (None, Some((_, gun))) => gun,
            (Some(kept), Some((far, gun))) if far < kept => gun,
            _ => own,
        })
    }

    /// The nearest of those that hunt that a gun turns to.
    fn target(&self, world: &World, boat: &Craft, gun: u8) -> Option<Vec3> {
        let mount = &MOUNTS[usize::from(gun)];
        let pivot = eye_at(world, boat, gun);
        let held = boat.rig.as_ref().and_then(|rig| rig.line).map(|line| line.creature);
        let foes = world.life.creatures.iter().filter(|creature| creature.hunting() && !creature.kind.calm());
        let foes = foes.filter(|creature| gun != HARPOON || Some(creature.id) != held);
        let bears = foes.filter(|creature| {
            let (heading, tilt) = heading_tilt(creature.pos - pivot);
            let heading = wrapped(heading - boat.heading);
            let (up, down) = marlin::tilts(gun, heading);
            wrapped(heading - mount.faces).abs() < mount.arc && tilt < down && (gun == HARPOON || tilt > up - 0.04)
        });
        let far = |at: Vec3| (at - pivot).length();
        bears.map(|creature| creature.pos).filter(|at| far(*at) < 330.0).min_by(|a, b| far(*a).total_cmp(&far(*b)))
    }

    fn shoot(&self, world: &World, boat: &Craft, gun: u8) -> Input {
        let mount = &MOUNTS[usize::from(gun)];
        let diver = world.crew.get(self.member);
        let Some(at) = self.target(world, boat, gun) else {
            return turned(world, self.member, mount.faces, 0.2);
        };
        let eye = eye_at(world, boat, gun);
        let (heading, tilt) = heading_tilt(at - eye);
        let heading = wrapped(heading - boat.heading);
        let input = turned(world, self.member, heading, tilt);
        let on = wrapped(heading - diver.heading).abs() < 0.05 && (tilt - diver.tilt).abs() < 0.05;
        // In bursts, or it is soon too hot.
        let hot = boat.rig.as_ref().is_some_and(|rig| rig.guns[usize::from(gun)].heat > 850);
        if on && !hot { input.holding(FIRE) } else { input }
    }

    fn wind(&self, world: &World, boat: &Craft) -> Input {
        let rig = boat.rig.as_ref().expect("she has a deck");
        let input = turned(world, self.member, MOUNTS[usize::from(WINCH)].faces, 0.3);
        if rig.load != self.load {
            if rig.out > 2.0 {
                return Input { up: true, ..input };
            }
            return tap(world, input, if self.load == Load::Bait { MINE } else { FIRE });
        }
        Input { down: rig.out < self.deep, ..input }
    }

    /// Whoever steers lies still for the call, and rolls a charge on what is under her.
    fn drive(&self, world: &World, boat: &Craft) -> Input {
        let rack = boat.pose(world.tick).to_world(marlin::RACK).ground();
        let foes = world.life.creatures.iter().filter(|creature| creature.hunting());
        let under = foes.filter(|creature| (creature.pos.ground() - rack).length() < 34.0).count();
        if under > 0 { tap(world, Input::NONE, MINE) } else { Input::NONE }
    }
}
