//! The large sub, docks and bases in play: what they do in a step, how they
//! are hurt, and what they tell.
//!
//! What a craft or a base is, with no crew and no sea of creatures round it,
//! is `src/craft/` and `src/base/`; here they are joined to the [`World`].
//! [`hands`] is what a diver does aboard, [`build`] how a base is built,
//! [`ride`] the jetski and the boat's hook for her, [`davit`] the boat's crane for a
//! small sub, [`guns`] the large sub's gunner, [`show`] what is drawn, and [`kept`] what a save keeps.

pub mod build;
mod davit;
pub mod doors;
pub mod guns;
pub mod hands;
pub mod kept;
mod ride;
pub mod show;
mod stage;

use std::f32::consts::TAU;

use engine::prelude::*;
use serde::Serialize;

use crate::base::parts::{Goes, Part};
use crate::base::{CELL, plan, sentry};
use crate::craft::deck::{self, Frame};
use crate::craft::dock::{self, Berth, Host};
use crate::craft::drive::{self, Motion, ORDERS, STOP, Wheel};
use crate::craft::fit::Fitting;
use crate::craft::hull::{Load, Of, Woe};
use crate::craft::{Craft, CraftKind, Crafts, gear, grampus, mender};
use crate::crew::{At, Diver};
use crate::life::{Prey, Quarry};
use crate::ways::{between, unit};
use crate::{Event, Place3, Tuning, World, jetski, marlin, rig, seabed, sub, walker};

/// What happens to a craft or a base. `hull` is the id of either.
///
/// As JSON: `{"type":"vessel","does":"breached","hull":9,"room":3,"at":[..]}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "does", rename_all = "snake_case")]
pub enum VesselEvent {
    /// The helm rang for another speed.
    Rang { member: u8, craft: u32, order: u8, at: Place3 },
    /// The hull touched something, hard enough to hurt.
    Bumped { craft: u32, damage: i32, at: Place3 },
    Breached { hull: u32, room: u8, at: Place3 },
    Crushed { hull: u32, damage: i32, at: Place3 },
    /// The power is gone.
    Dark { hull: u32, at: Place3 },
    Welded { member: u8, hull: u32, at: Place3 },
    /// A wreck was patched enough to live.
    Raised { craft: u32, at: Place3 },
    /// A door was shut or opened.
    Doors { member: u8, hull: u32, at: Place3 },
    Pinged { craft: u32, heard: u32, at: Place3 },
    /// The arc ring struck this many, and killed so many of them.
    Shocked { craft: u32, struck: u32, killed: u32, at: Place3 },
    /// It found nothing within its reach.
    Fizzled { craft: u32, at: Place3 },
    Decoyed { craft: u32, at: Place3 },
    Docked { member: u8, craft: u32, at: Place3 },
    Undocked { member: u8, craft: u32, at: Place3 },
    Fitted { member: u8, craft: u32, fitting: Fitting, at: Place3 },
    Unfitted { member: u8, craft: u32, at: Place3 },
    Built { member: u8, part: Part, at: Place3 },
    Taken { member: u8, part: Part, at: Place3 },
    Healed { member: u8, at: Place3 },
    /// A member asked for what cannot be done.
    Refused { member: u8, at: Place3 },
    /// A small sub's canopy came out of the water, or went under it.
    Surfaced { craft: u32, at: Place3 },
    Submerged { craft: u32, at: Place3 },
    /// A walking suit put a foot down, came down on both, or struck.
    Strode { craft: u32, at: Place3 },
    Landed { craft: u32, hard: bool, at: Place3 },
    Punched { craft: u32, at: Place3 },
    /// The large sub's self-repair closed a breach.
    Mended { hull: u32, at: Place3 },
}

impl VesselEvent {
    pub fn at(&self) -> Place3 {
        use VesselEvent as E;
        match *self {
            E::Rang { at, .. }
            | E::Bumped { at, .. }
            | E::Breached { at, .. }
            | E::Crushed { at, .. }
            | E::Dark { at, .. }
            | E::Welded { at, .. }
            | E::Raised { at, .. }
            | E::Doors { at, .. }
            | E::Pinged { at, .. }
            | E::Shocked { at, .. }
            | E::Fizzled { at, .. }
            | E::Decoyed { at, .. }
            | E::Docked { at, .. }
            | E::Undocked { at, .. }
            | E::Fitted { at, .. }
            | E::Unfitted { at, .. }
            | E::Built { at, .. }
            | E::Taken { at, .. }
            | E::Healed { at, .. }
            | E::Refused { at, .. }
            | E::Surfaced { at, .. }
            | E::Submerged { at, .. }
            | E::Strode { at, .. }
            | E::Landed { at, .. }
            | E::Punched { at, .. }
            | E::Mended { at, .. } => at,
        }
    }

    pub fn sound(&self) -> &'static str {
        use VesselEvent as E;
        match self {
            E::Bumped { .. } => "bitten",
            E::Crushed { .. } => "creak",
            E::Breached { .. } => "breach",
            E::Dark { .. } => "power_down",
            E::Raised { .. } => "power_up",
            E::Pinged { .. } => "ping",
            E::Shocked { .. } => "arc",
            E::Fizzled { .. } => "arc_fizz",
            E::Decoyed { .. } => "decoy",
            E::Welded { .. } | E::Mended { .. } => "weld",
            E::Docked { .. } => "clamp",
            E::Undocked { .. } => "unclamp",
            E::Built { .. } | E::Fitted { .. } => "place",
            E::Taken { .. } | E::Unfitted { .. } => "remove",
            E::Healed { .. } => "wake",
            E::Rang { .. } | E::Doors { .. } => "page_tick",
            E::Refused { .. } => "page_deny",
            E::Surfaced { .. } | E::Submerged { .. } => "splash_in",
            E::Strode { .. } => "walker_step",
            E::Landed { .. } => "walker_land",
            E::Punched { .. } => "walker_fist",
        }
    }
}

/// How far a craft at full speed is heard, for a noise of 1, and the steps
/// between two listens.
const HEARD: f32 = 95.0;
const LISTEN_EVERY: u32 = 30;
/// The share of her speed the large sub makes with no power left.
const CRAWL: f32 = 0.3;
/// The hull a wreck is patched to before it lives.
pub const LIVES: i32 = 60;
/// The power a second a base gives each sub it feeds.
const FEEDS: f32 = 1.2;

/// The first of the crew's own that a hull would be in: its place in the
/// frame. `was` is where it came from, and what it is leaving does not count.
fn fouls(was: &Frame, now: &Frame, others: &[(Vec3, f32)]) -> bool {
    others.iter().any(|&(at, radius)| {
        let far = |frame: &Frame| grampus::out_of(frame.to_local(at)) - radius;
        let next = far(now);
        next < 0.0 && next < far(was)
    })
}

/// The balls the large sub `own` keeps clear of: the boat, the bases, and
/// others of her kind.
fn in_the_way(crafts: &Crafts, own: u32) -> Vec<(Vec3, f32)> {
    let mut balls = Vec::new();
    for craft in crafts.list.iter().filter(|craft| craft.id != own) {
        let frame = craft.frame();
        match craft.kind {
            // One on the hook is out of the water, and would be driven under.
            CraftKind::Jetski if craft.docked.is_some() => balls.push((frame.pos, 10.0)),
            CraftKind::Pike if crafts.on_crane(craft).is_some() => balls.push((frame.pos, 14.0)),
            // The rig is ground to her, as the rocks are.
            CraftKind::Pike | CraftKind::Jetski | CraftKind::Walker | CraftKind::Rig => {}
            CraftKind::Tender => balls.extend(
                [-84.0, -55.0, -26.0, 3.0, 32.0, 60.0].map(|x| (frame.to_world(vec3(x, 0.0, 4.0)), 22.0)),
            ),
            CraftKind::Grampus => {
                balls.extend(grampus::BALLS.map(|(x, r)| (frame.to_world(vec3(x, 0.0, 0.0)), r)));
            }
            CraftKind::Marlin => {
                balls.extend(marlin::BALLS.map(|(x, r)| (frame.to_world(vec3(x, 0.0, 2.0)), r)));
            }
        }
    }
    for base in &crafts.bases {
        for piece in base.pieces.iter().filter(|piece| matches!(piece.part.goes(), Goes::Cell | Goes::Yard)) {
            let middle = piece.foot() + vec3(0.0, 0.0, 11.0);
            let radius = match piece.alone {
                Some(_) => piece.part.stands().0 + 4.0,
                None => f32::from(piece.part.across()) * CELL * 0.45,
            };
            balls.push((base.frame.to_world(middle), radius));
        }
    }
    balls
}

impl Crafts {
    /// Every place a small sub docks, and the cranes of the boat, at a step.
    pub fn berths(&self, tick: u32) -> Vec<Berth> {
        let bays = (self.list.iter())
            .filter(|craft| craft.kind == CraftKind::Grampus && craft.whole())
            .flat_map(|craft| dock::bay(craft.id, &craft.frame(), &craft.fits).into_iter().chain([dock::cradle(craft.id, &craft.frame())]));
        let hooks = (self.list.iter())
            .filter(|craft| craft.kind == CraftKind::Tender)
            .flat_map(|craft| dock::CRANES.map(|crane| dock::crane_berth(craft, crane, tick)));
        bays.chain(self.bases.iter().flat_map(dock::pools)).chain(hooks).collect()
    }

    /// The berths with a craft in them: whose each is, and the kind it takes.
    pub fn taken(&self) -> Vec<(Host, CraftKind)> {
        self.list.iter().filter_map(|craft| Some((craft.docked?, craft.kind))).collect()
    }

    /// The berth a craft is docked in, at a step.
    pub fn berth_of(&self, craft: &Craft, tick: u32) -> Option<Berth> {
        let host = craft.docked?;
        self.berths(tick).into_iter().find(|berth| berth.host == host && berth.takes == craft.kind)
    }

    /// Every craft docked in a craft, or in a base's pools.
    fn all_docked_in(&self, id: u32) -> impl Iterator<Item = &Craft> {
        let pools: Vec<Host> = (self.base(id).into_iter())
            .flat_map(|base| dock::pools(base).map(|berth| berth.host).collect::<Vec<_>>())
            .collect();
        (self.list.iter()).filter(move |craft| {
            craft.docked.is_some_and(|host| host == Host::Craft(id) || pools.contains(&host))
        })
    }

    /// The small sub docked in a craft's bay, on the boat's crane, or in a base's pool.
    pub fn docked_in(&self, id: u32) -> Option<&Craft> {
        self.all_docked_in(id).find(|craft| craft.kind == CraftKind::Pike)
    }

    /// The walking suit in a large sub's cradle or in a base's pool.
    pub fn cradled_in(&self, id: u32) -> Option<&Craft> {
        self.all_docked_in(id).find(|craft| craft.kind == CraftKind::Walker)
    }

    /// The jetski that hangs from a boat's crane.
    pub fn hooked(&self, id: u32) -> Option<&Craft> {
        self.all_docked_in(id).find(|craft| craft.kind == CraftKind::Jetski)
    }

    /// The boat a craft hangs from the crane of, if it does.
    pub fn on_crane(&self, craft: &Craft) -> Option<&Craft> {
        let Some(Host::Craft(id)) = craft.docked else {
            return None;
        };
        self.get(id).filter(|host| host.kind == CraftKind::Tender)
    }

    /// Whether a large sub lies moored by a base's pool, and which base.
    pub fn moored(&self, craft: &Craft, tuning: &Tuning) -> Option<u32> {
        if craft.kind != CraftKind::Grampus || craft.vel.length() > 6.0 {
            return None;
        }
        let near = |berth: &Berth| (berth.drop - craft.pos).length() <= tuning.base.moor;
        (self.bases.iter()).find(|base| dock::pools(base).any(|berth| near(&berth))).map(|base| base.id)
    }
}

/// One step of the large sub under the hand at her helm, or with none: her
/// order stands. The damage of what she ran into.
fn sail(
    craft: &mut Craft,
    pilot: Option<&Diver>,
    others: &[(Vec3, f32)],
    tuning: &Tuning,
    events: &mut Vec<Event>,
) -> Option<drive::Bump> {
    let stats = craft.stats(tuning);
    let mut wheel = Wheel::default();
    let mut motion = Motion {
        vel: craft.vel,
        turn: craft.turn,
        order: craft.order,
        prop: craft.prop,
    };
    if let Some(pilot) = pilot.filter(|pilot| pilot.free() && !craft.dead) {
        let input = pilot.moves();
        let by = -(input.newly_pressed(&pilot.prev).axis_y() as i32);
        motion.ring(by);
        if motion.order != craft.order {
            let (member, at) = (pilot.member, craft.pos.into());
            let rang = VesselEvent::Rang { member, craft: craft.id, order: motion.order, at };
            events.push(Event::Vessel(rang));
        }
        wheel.rudder = input.axis_x();
        wheel.rise = f32::from(u8::from(input.a)) - f32::from(u8::from(input.b));
    }
    if craft.dead {
        motion.order = STOP;
    }
    let deck = craft.deck().unwrap_or(deck::NONE);
    let power = match (craft.dead, craft.hull.dark()) {
        (true, _) => 0.0,
        (false, true) => CRAWL,
        (false, false) => 1.0,
    };
    let load = (power, craft.hull.flooded(&deck), tuning.vessels.hull.swamped);
    let was = craft.frame();
    let mut frame = was;
    let hull = (&grampus::BALLS[..], &tuning.vessels.drive);
    let mut bump = drive::step(&mut frame, &mut motion, wheel, load, &stats, hull);
    if fouls(&was, &frame, others) {
        frame = was;
        let speed = motion.vel.length() - tuning.vessels.drive.bump_free;
        if speed > 0.0 {
            let damage = (speed * tuning.vessels.drive.bump_hurt).ceil() as i32;
            bump = Some(drive::Bump { damage, at: vec3(150.0, 20.0, -10.0) });
        }
        motion.vel = motion.vel * -0.2;
        motion.turn = 0.0;
    }
    craft.pos = frame.pos;
    craft.heading = frame.heading;
    craft.vel = motion.vel;
    craft.turn = motion.turn;
    craft.order = motion.order;
    craft.prop = motion.prop;
    bump
}

/// How far a small sub is moved in a step at the most by a hull that is in its way
/// at the surface: faster than the boat and it can meet, and no jump.
const SHOVED: f32 = 5.0;
/// How far out of the boat's hull a small sub is looked for a place, and how far when
/// there is none right by her.
const OUT_OF_HER: f32 = 48.0;
const FAR_OUT: f32 = 96.0;

/// Push a small sub at `pos` out of the bases and the large subs it is in, if it is
/// in any.
fn pushed_out(crafts: &Crafts, craft: &Craft, tuning: &Tuning) -> Option<Vec3> {
    let radius = tuning.sub.radius;
    let holds = |at: Vec3| {
        crafts.bases.iter().any(|base| base.holds(at, radius))
            || (crafts.list.iter()).any(|other| {
                other.kind == CraftKind::Grampus && other.holds(at, radius, 0)
            })
    };
    if !holds(craft.pos) {
        return None;
    }
    // At the surface there is no way up and out: there it goes off her side.
    let skin = craft.pos.z > sub::SKIN;
    let mut ways = vec![vec3(0.0, 0.0, 1.0), vec3(0.0, 0.0, -1.0), unit(craft.vel) * -1.0];
    for other in crafts.list.iter().filter(|other| other.kind == CraftKind::Grampus) {
        let at = other.frame().to_local(craft.pos);
        let axis = vec3(at.x.clamp(-150.0, 152.0), 0.0, 0.0);
        ways.insert(0, other.frame().way_out(unit(at - axis)));
        if skin {
            ways.extend([1.0, -1.0].map(|side| other.frame().way_out(vec3(0.0, side, 0.0))));
        }
    }
    for base in &crafts.bases {
        let away = (craft.pos - base.frame.pos).ground();
        ways.push(unit(away.at_height(0.0)));
    }
    let tries = (1..=if skin { 64 } else { 24 }).flat_map(|far| ways.iter().map(move |way| *way * far as f32));
    let out = (tries.map(|off| craft.pos + off)).find(|at| !holds(*at) && !sub::stopped(*at, radius))?;
    Some(if skin { toward(craft.pos, out, radius) } else { out })
}

/// Where a small sub is after a step on the way to a free place: there, or as far as
/// it is shoved in one, unless that is where it may not be.
fn toward(from: Vec3, to: Vec3, radius: f32) -> Vec3 {
    let part = between(from, to, SHOVED / (to - from).length().max(SHOVED));
    if sub::stopped(part, radius) { to } else { part }
}

/// Where a small sub is a step on the way out of a boat's hull, `home`'s, if it is in it,
/// and the way out: to the side of her it is on, under her keel or past the nearer
/// end of her, whichever is shortest. Where that is more than a step's way, as over a
/// floor with no room under her, it is rather where it `was` before the step, if that
/// is out of her and of a large sub or a base, or the two would keep it for good; and with no such way it is any other round about. It never goes more
/// than [`SHOVED`], nor through a rock. By her blocks, what of them is in the
/// water, so a boat of another shape stops it by that. Both lie level here, as in
/// all the rules, and the waves move neither to a side.
fn out_of_the_boat(crafts: &Crafts, home: &Craft, craft: &Craft, was: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    if (craft.pos - home.pos).length() > home.kind.bound() + craft.kind.bound() + 5.0 {
        return None;
    }
    let frame = home.frame();
    let balls = sub::balls(craft).map(|(at, round)| (frame.to_local(at), round));
    let held = |off: Vec3| {
        let mut wet = home.kind.blocks().iter().filter(|block| block.min.z < 0.0);
        wet.any(|block| {
            balls.iter().any(|&(at, round)| {
                let at = at + off;
                let near = vec3(
                    at.x.clamp(block.min.x, block.max.x),
                    at.y.clamp(block.min.y, block.max.y),
                    at.z.clamp(block.min.z, block.max.z),
                );
                (at - near).length() < round
            })
        })
    };
    if !held(Vec3::ZERO) {
        return None;
    }
    let at = frame.to_local(craft.pos);
    let ways = [
        vec3(0.0, if at.y < 0.0 { -1.0 } else { 1.0 }, 0.0),
        vec3(0.0, 0.0, -1.0),
        vec3(if at.x < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0),
    ];
    let free = |way: Vec3, far: f32| {
        let to = frame.to_world(at + way * far);
        !held(way * far) && !sub::stopped(to, radius) && !crafts.walls(to, radius, 0)
    };
    let step = |way: Vec3, far: f32| frame.to_world(at + way * far.min(SHOVED));
    let nearest = |ways: &[Vec3], far: f32, by: f32| {
        let ways: Vec<Vec3> = ways.iter().copied().filter(|way| !sub::stopped(step(*way, 0.5), radius)).collect();
        let mut tries = (1..=(far / by) as u32).flat_map(|far| ways.iter().map(move |way| (*way, far as f32 * by)));
        tries.find(|&(way, far)| free(way, far) && !sub::stopped(step(way, far), radius)).map(|(way, far)| (way, far, by))
    };
    let by_her = nearest(&ways, OUT_OF_HER, 0.5);
    let back = frame.to_local(was) - at;
    if by_her.is_none_or(|(_, far, _)| far > SHOVED) && !held(back) && !sub::stopped(was, radius) && !crafts.walls(was, radius, 0) {
        return Some((was, frame.way_out(unit(back))));
    }
    let (way, far, by) = by_her.or_else(|| {
        let round = (0..16).map(|n| Vec2::from_angle(n as f32 * TAU / 16.0));
        let round: Vec<Vec3> = round.flat_map(|way| [0.0, -0.7].map(|down| unit(way.at_height(down)))).collect();
        nearest(&round, FAR_OUT, 2.0)
    })?;
    // To a hair, or it would shake as it slides along her side.
    let (mut in_her, mut out) = (far - by, far);
    while out - in_her > 0.01 {
        let middle = (in_her + out) * 0.5;
        if free(way, middle) { out = middle } else { in_her = middle }
    }
    Some((step(way, out), frame.way_out(way)))
}

impl World {
    /// One step of every craft past its own moving: the large sub's way, each
    /// one's power, water and waits, the docked subs, the bases and the
    /// decoys. It comes after `Crafts::step`, before which the crafts `were` where that
    /// says, and before the divers move.
    pub(crate) fn step_vessels(&mut self, were: &[(u32, Vec3)], events: &mut Vec<Event>) {
        let rigs: Vec<f32> = self.crafts.bases.iter().map(|base| self.rigs_take(base.id)).collect();
        let World { tuning, crafts, crew, life, ids, tick, kills, supply, .. } = self;
        let tick = *tick;
        let homes: Vec<Craft> = crafts.homes().cloned().collect();
        let by_home = |at: Vec3, reach: f32| homes.iter().any(|home| home.off(at) <= reach);
        let mut lost = Vec::new();
        for index in 0..crafts.list.len() {
            let (id, kind) = (crafts.list[index].id, crafts.list[index].kind);
            crafts.list[index].gear.step(tick, &tuning.vessels.gear);
            if matches!(kind, CraftKind::Tender | CraftKind::Rig) || crafts.list[index].sinking > 0 {
                continue;
            }
            // A docked sub goes where its berth does.
            let berth = (crafts.list[index].docked).map(|_| crafts.berth_of(&crafts.list[index], tick));
            let pilot = crew.pilot(id);
            if let Some(berth) = berth {
                let radius = tuning.sub.radius;
                let free = |at: Vec3| !seabed::solid(at, radius) && !crafts.walls(at, radius, tick);
                // With a pilot in it a small sub is let down from the boat's crane, if
                // there is water for it.
                let lets = pilot.filter(|_| {
                    kind == CraftKind::Pike
                        && berth.is_some_and(|berth| berth.crane && dock::is_clear(&berth, radius, |at, round| crafts.walls(at, round, tick)))
                });
                let mut craft = crafts.list[index].clone();
                craft.vel = Vec3::ZERO;
                match berth {
                    Some(berth) if berth.crane => match lets {
                        Some(pilot) => {
                            if dock::lower(&mut craft, &berth, crafts.home().vel, free) {
                                let undocked = VesselEvent::Undocked { member: pilot.member, craft: id, at: craft.pos.into() };
                                events.push(Event::Vessel(undocked));
                            }
                        }
                        None => dock::hang(&mut craft, &berth),
                    },
                    Some(berth) => {
                        craft.pos = berth.hang;
                        craft.heading = berth.heading;
                        craft.tilt = 0.0;
                        if kind == CraftKind::Walker {
                            walker::berthed(&mut craft);
                        }
                    }
                    None => (craft.docked, craft.swing) = (None, (Vec3::ZERO, 0.0)),
                }
                crafts.list[index] = craft;
            }
            let others = if kind == CraftKind::Grampus { in_the_way(crafts, id) } else { Vec::new() };
            let mut woes = Vec::new();
            let mut bump = None;
            if kind == CraftKind::Grampus {
                // With the last of the crew off her she stops, and waits.
                if !crew.divers.iter().any(|diver| diver.here() && diver.aboard() == Some(id)) {
                    crafts.list[index].order = STOP;
                }
                bump = sail(&mut crafts.list[index], pilot, &others, tuning, events);
            } else if kind.small()
                && berth.is_none()
                && let Some(out) = pushed_out(crafts, &crafts.list[index], tuning)
            {
                let craft = &mut crafts.list[index];
                craft.pos = out;
                craft.vel = craft.vel * 0.2;
            }
            let fed = berth.is_some()
                || by_home(crafts.list[index].pos, tuning.boat.reach)
                || crafts.moored(&crafts.list[index], tuning).is_some();
            let craft = &mut crafts.list[index];
            if craft.dead {
                continue;
            }
            let stats = craft.stats(tuning);
            let deck = craft.deck().unwrap_or(deck::NONE);
            let of = Of { deck: &deck, stats: &stats, tuning: &tuning.vessels.hull };
            if let Some(bump) = bump {
                let at = craft.frame().to_world(bump.at).into();
                let bumped = VesselEvent::Bumped { craft: id, damage: bump.damage, at };
                events.push(Event::Vessel(bumped));
                craft.hull.hit(bump.damage, bump.at, of, ids, &mut woes);
            }
            let share = match kind {
                CraftKind::Grampus => ORDERS[usize::from(craft.order)].1.abs(),
                // It sinks for nothing, and its jets take twice what its legs do.
                CraftKind::Walker if craft.legs.jets => 2.0,
                CraftKind::Walker => (craft.vel.ground().length() / stats.speed.max(1.0)).min(1.0).max(craft.legs.drill * 0.5),
                _ => (craft.vel.length() / stats.speed.max(1.0)).min(1.0),
            };
            let load = Load {
                drive: share,
                lamps: craft.lamps && pilot.is_some(),
                docked: fed,
                depth: -craft.pos.z,
                other: 0.0,
            };
            craft.hull.step(load, of, ids, tick, &mut woes);
            if craft.fits.has(Fitting::SelfRepair)
                && let Some(at) = mender::step(&mut craft.hull, load.depth, (&stats, &tuning.vessels), tick)
            {
                events.push(Event::Vessel(VesselEvent::Mended { hull: id, at: craft.frame().to_world(at).into() }));
            }
            if !tell(id, &craft.frame(), &deck, &woes, events) {
                lost.push(id);
            }
            // What hears it go by.
            let near_home = by_home(craft.pos, tuning.boat.safe);
            if share > 0.3 && !near_home && tick.wrapping_add(id * 7).is_multiple_of(LISTEN_EVERY) {
                life.alert(craft.pos, HEARD * share * stats.noise);
            }
        }
        // The MARLINs, who give way to the larger hulls.
        for index in 0..crafts.list.len() {
            let craft = &crafts.list[index];
            if craft.kind != CraftKind::Marlin || craft.sinking > 0 {
                continue;
            }
            let others = marlin::others(crafts, craft.id);
            // With nobody at her helm whoever is in the ball creeps her along.
            let (pilot, gunner) = (crew.pilot(craft.id), marlin::in_the_ball(crew, craft.id));
            let input = pilot.or(gunner).map_or(Input::NONE, |hand| hand.moves());
            let mut stats = craft.stats(tuning);
            if pilot.is_none() {
                stats.speed *= tuning.marlin.ball.creeps;
            }
            marlin::step(&mut crafts.list[index], &input, &stats, &tuning.marlin, &others);
        }
        // The boats are solid to a small sub, wherever each has gone.
        let count = crafts.list.len();
        let boats: Vec<usize> = (0..crafts.list.len())
            .filter(|&index| matches!(crafts.list[index].kind, CraftKind::Tender | CraftKind::Marlin) && crafts.list[index].whole())
            .collect();
        for (boat, index) in boats.into_iter().flat_map(|boat| (0..count).map(move |index| (boat, index))) {
            let craft = &crafts.list[index];
            if craft.kind != CraftKind::Pike || craft.docked.is_some() || craft.pos.z > sub::AFLOAT {
                continue;
            }
            let was = were.iter().find(|(id, _)| *id == craft.id).map_or(craft.pos, |(_, was)| *was);
            let boat = &crafts.list[boat];
            if let Some((to, way)) = out_of_the_boat(crafts, boat, craft, was, tuning.sub.radius) {
                let boat = boat.vel;
                let craft = &mut crafts.list[index];
                craft.pos = to;
                // It keeps the way it makes along her.
                craft.vel = craft.vel - way * (craft.vel - boat).dot(way).min(0.0);
            }
        }
        // The walking suits, on what is where it will be.
        for index in 0..crafts.list.len() {
            let craft = &crafts.list[index];
            if craft.kind != CraftKind::Walker || craft.docked.is_some() || craft.sinking > 0 {
                continue;
            }
            let (id, input) = (craft.id, crew.pilot(craft.id).map_or(Input::NONE, |driver| driver.moves()));
            for did in walker::step(crafts, index, &input, tuning, tick) {
                let at = crafts.list[index].pos - vec3(0.0, 0.0, walker::STANDS);
                events.push(Event::Vessel(match did {
                    walker::Did::Strode(at) => VesselEvent::Strode { craft: id, at: at.into() },
                    walker::Did::Landed(fell) => VesselEvent::Landed { craft: id, hard: fell >= walker::STOMPS, at: at.into() },
                }));
            }
        }
        // The jetskis, who give way to all that has moved.
        for index in 0..crafts.list.len() {
            let craft = &crafts.list[index];
            if craft.kind != CraftKind::Jetski || craft.docked.is_some() || craft.sinking > 0 {
                continue;
            }
            let (id, input) = (craft.id, crew.pilot(craft.id).map_or(Input::NONE, |rider| rider.moves()));
            if jetski::step(crafts, index, &input, tuning, tick).is_some() {
                let at = crafts.list[index].pos.into();
                events.push(Event::Vessel(VesselEvent::Bumped { craft: id, damage: 0, at }));
            }
        }
        for (index, rig) in rigs.into_iter().enumerate() {
            let id = crafts.bases[index].id;
            let pools: Vec<Host> =
                dock::pools(&crafts.bases[index]).map(|berth| berth.host).collect();
            let docked = (crafts.list.iter())
                .filter(|craft| craft.docked.is_some_and(|host| pools.contains(&host)));
            let moored = (crafts.list.iter())
                .filter(|craft| crafts.moored(craft, tuning) == Some(id));
            let feeds = (docked.chain(moored))
                .filter(|craft| craft.hull.power < craft.stats(tuning).power)
                .count() as f32
                * FEEDS
                + rig;
            let divers = (crew.divers.iter())
                .filter(|diver| diver.here() && diver.aboard() == Some(id))
                .count() as u32;
            let base = &mut crafts.bases[index];
            let mut woes = Vec::new();
            base.step((divers, feeds), (&tuning.base, &tuning.vessels.hull), ids, tick, &mut woes);
            let inside = plan::inside(base);
            tell(id, &base.frame, &inside.deck(), &woes, events);
            let before = events.len();
            *kills += sentry::step(base, life, &mut crafts.bolts, tick, &tuning.base.sentry, events);
            for event in &events[before..] {
                if let Event::Killed { kind, at, .. } = event {
                    let left = tuning.life.leaves_alone(*kind);
                    supply.hands.leave(ids, vec3(at[0], at[1], at[2]), left, tick, false);
                    supply.requests.slain(*kind);
                }
            }
        }
        gear::step_decoys(&mut crafts.decoys);
        sentry::step_bolts(&mut crafts.bolts, tick);
        for id in lost {
            self.lose(id, events);
        }
    }

    /// The small subs, and whether each has its canopy out of the water.
    pub(crate) fn subs_up(&self) -> Vec<(u32, bool)> {
        let free = |craft: &&Craft| craft.kind == CraftKind::Pike && craft.whole() && craft.docked.is_none();
        self.crafts.list.iter().filter(free).map(|craft| (craft.id, sub::up(craft))).collect()
    }

    /// Say which small subs have come up out of the water since they `were` as they
    /// were, and which have gone under: by themselves or shoved.
    pub(crate) fn tell_surfaced(&self, were: &[(u32, bool)], events: &mut Vec<Event>) {
        for (craft, up) in self.subs_up() {
            if were.contains(&(craft, !up)) {
                let at = self.crafts.get(craft).map_or([0.0; 3], |craft| craft.pos.into());
                let told = if up { VesselEvent::Surfaced { craft, at } } else { VesselEvent::Submerged { craft, at } };
                events.push(Event::Vessel(told));
            }
        }
    }

    /// Lose a craft: its hull is gone. A small one sinks and is gone, and who
    /// was in it swims. The large sub goes down flooded and dark and lies
    /// where she settles, till divers patch her.
    pub(crate) fn lose(&mut self, id: u32, events: &mut Vec<Event>) {
        let sinks = self.tuning.sub.sinks.max(1);
        let Some(craft) = self.crafts.get_mut(id).filter(|craft| craft.whole()) else {
            return;
        };
        craft.hull.points = 0;
        let kind = craft.kind;
        let large = kind == CraftKind::Grampus;
        if large {
            craft.dead = true;
            craft.order = STOP;
            craft.hull.power = 0.0;
            craft.hull.pumps = false;
            for share in &mut craft.hull.water {
                *share = share.max(0.6);
            }
        } else {
            craft.sinking = sinks;
        }
        // The boat's crane lets go of it, and it falls.
        let hung = self.crafts.get(id).is_some_and(|craft| self.crafts.on_crane(craft).is_some());
        let Some(craft) = self.crafts.get_mut(id) else {
            return;
        };
        if hung {
            (craft.docked, craft.swing) = (None, (Vec3::ZERO, 0.0));
        }
        let craft = craft.clone();
        self.losses += 1;
        match kind {
            CraftKind::Pike => {
                self.supply.lost_pikes += 1;
                self.tell("The PIKE is lost: orbit sends another for a quarter");
            }
            CraftKind::Jetski => {
                self.supply.lost_jetskis += 1;
                self.tell("The JETSKI is lost: orbit sends another for a quarter");
            }
            CraftKind::Marlin => {
                self.supply.lost_marlins += 1;
                self.tell("The MARLIN is lost: orbit sends another for a quarter");
            }
            CraftKind::Walker => {
                self.supply.lost_walkers += 1;
                self.tell(&format!("The {} is lost: orbit sends another for a quarter", walker::NAME));
            }
            CraftKind::Tender | CraftKind::Grampus | CraftKind::Rig => {}
        }
        events.push(Event::CraftLost { craft: id, kind, at: craft.pos.into() });
        for member in 1..=self.crew.divers.len() as u8 {
            let diver = self.crew.get_mut(member);
            if diver.aboard() != Some(id) {
                continue;
            }
            if large {
                diver.at = At::Deck { craft: id };
                diver.panel = None;
            } else {
                self.put_off(member, &craft);
            }
        }
    }

    /// Damage to a craft at a place in its own frame.
    pub(crate) fn hurt(&mut self, id: u32, damage: i32, at: Vec3, events: &mut Vec<Event>) {
        let World { tuning, crafts, ids, .. } = self;
        let Some(craft) = crafts.get_mut(id).filter(|craft| craft.whole()) else {
            return;
        };
        let stats = craft.stats(tuning);
        let deck = craft.deck().unwrap_or(deck::NONE);
        let of = Of { deck: &deck, stats: &stats, tuning: &tuning.vessels.hull };
        let damage = match craft.kind {
            CraftKind::Grampus => (damage - tuning.vessels.hull.thick).max(1),
            CraftKind::Walker => {
                let left = 1.0 - craft.legs.brace * (1.0 - tuning.walker.braced);
                (((damage - tuning.walker.thick) as f32 * left).round() as i32).max(1)
            }
            _ => damage,
        };
        let mut woes = Vec::new();
        craft.hull.hit(damage, at, of, ids, &mut woes);
        if !tell(id, &craft.frame(), &deck, &woes, events) {
            self.lose(id, events);
        }
    }

    /// The large subs and the decoys as prey: her every ball, so that what
    /// bites her bites the room it is at.
    pub(crate) fn large_prey(&self) -> Vec<Prey> {
        let mut prey = Vec::new();
        for craft in self.crafts.list.iter().filter(|craft| craft.kind == CraftKind::Grampus) {
            let manned = self.crew.divers.iter().any(|d| d.here() && d.aboard() == Some(craft.id));
            if !manned || !craft.whole() {
                continue;
            }
            let frame = craft.frame();
            prey.extend(grampus::BALLS.iter().map(|(along, radius)| Prey {
                who: Quarry::Craft(craft.id),
                pos: frame.to_world(vec3(*along, 0.0, 0.0)),
                radius: *radius,
            }));
        }
        prey.extend(self.crafts.decoys.iter().map(|decoy| Prey {
            who: Quarry::Lure(decoy.id),
            pos: decoy.pos,
            radius: gear::DECOY_RADIUS,
        }));
        prey
    }

    /// The crafts a refit console works on. That of the rig: all that lie in its drydock.
    /// A base's: what is docked in its pools or moored by one. The large sub's own: her
    /// alone. What hangs from a craft there or is in its bay goes with it.
    pub fn yard(&self, at: u32) -> Vec<u32> {
        let rig = self.crafts.rig().id == at;
        let lies = |craft: &&Craft| match craft.docked {
            None if rig => self.crafts.dry_docked(craft),
            None => craft.id == at || self.crafts.moored(craft, &self.tuning) == Some(at),
            Some(_) => false,
        };
        let mut yard: Vec<u32> = self.crafts.list.iter().filter(lies).map(|craft| craft.id).filter(|id| !rig || *id != at).collect();
        let hosts: Vec<u32> = yard.iter().copied().chain([at]).collect();
        yard.extend(hosts.into_iter().flat_map(|host| self.crafts.all_docked_in(host).map(|craft| craft.id)));
        yard
    }

    /// Whether a craft may be fitted out where it is: in the rig's drydock, in a base's
    /// pool or moored by one, or aboard one that is. Paint and a name it takes anywhere.
    pub fn may_refit(&self, craft: &Craft) -> bool {
        match craft.docked {
            Some(Host::Pool(_)) => true,
            Some(Host::Craft(host)) => self.crafts.get(host).is_some_and(|host| self.may_refit(host)),
            None => self.crafts.dry_docked(craft) || self.crafts.moored(craft, &self.tuning).is_some(),
        }
    }

    /// Whether a place is so near the boat or the rig that nothing hunts there, or no
    /// more than `past` farther off.
    pub(crate) fn by_home(&self, at: Vec3, past: f32) -> bool {
        self.crafts.homes().any(|home| home.off(at) <= self.tuning.boat.safe + past)
    }

    /// A craft's kind and name, for a list.
    pub fn name_of(&self, id: u32) -> String {
        let craft = self.crafts.get(id);
        if craft.is_some_and(|craft| craft.kind == CraftKind::Rig) {
            return rig::NAME.into();
        }
        craft.map_or_else(|| "BASE".into(), |craft| format!("{} {}", craft.kind.title(), craft.look.name()))
    }
}

/// Say what came of a hit or a step. Whether the hull is still there.
fn tell(id: u32, frame: &Frame, deck: &deck::Deck, woes: &[Woe], events: &mut Vec<Event>) -> bool {
    let mut stands = true;
    for woe in woes {
        let middle: Place3 = frame.pos.into();
        events.push(Event::Vessel(match *woe {
            Woe::Breached { room } => {
                let at = frame.to_world(deck.rooms[usize::from(room)].middle()).into();
                VesselEvent::Breached { hull: id, room, at }
            }
            Woe::Crushed { damage } => VesselEvent::Crushed { hull: id, damage, at: middle },
            Woe::Dark => VesselEvent::Dark { hull: id, at: middle },
            Woe::Wrecked => {
                stands = false;
                continue;
            }
        }));
    }
    stands
}

