//! The large sub, docks and bases in play: what they do in a step, how they
//! are hurt, and what they tell.
//!
//! What a craft or a base is, with no crew and no sea of creatures round it,
//! is `src/craft/` and `src/base/`; here they are joined to the [`World`].
//! [`hands`] is what a diver does aboard, [`build`] how a base is built,
//! [`ride`] the jetski and the boat's hook for her, [`show`] what is drawn, and
//! [`kept`] what a save keeps.

pub mod build;
pub mod doors;
pub mod hands;
pub mod kept;
mod ride;
pub mod show;
mod stage;

use engine::prelude::*;
use serde::Serialize;

use crate::base::parts::Part;
use crate::base::{CELL, plan, sentry};
use crate::craft::deck::{self, Frame};
use crate::craft::dock::{self, Berth, Host};
use crate::craft::drive::{self, Motion, ORDERS, STOP, Wheel};
use crate::craft::fit::Fitting;
use crate::craft::hull::{Load, Of, Woe};
use crate::craft::{Craft, CraftKind, Crafts, gear, grampus};
use crate::crew::{At, Diver};
use crate::life::{Prey, Quarry};
use crate::ways::unit;
use crate::{Event, Place3, Tuning, World, jetski, seabed};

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
    Shocked { craft: u32, killed: u32, at: Place3 },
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
            | E::Decoyed { at, .. }
            | E::Docked { at, .. }
            | E::Undocked { at, .. }
            | E::Fitted { at, .. }
            | E::Unfitted { at, .. }
            | E::Built { at, .. }
            | E::Taken { at, .. }
            | E::Healed { at, .. }
            | E::Refused { at, .. } => at,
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
            E::Decoyed { .. } => "decoy",
            E::Welded { .. } => "weld",
            E::Docked { .. } => "clamp",
            E::Undocked { .. } => "unclamp",
            E::Built { .. } | E::Fitted { .. } => "place",
            E::Taken { .. } | E::Unfitted { .. } => "remove",
            E::Healed { .. } => "wake",
            E::Rang { .. } | E::Doors { .. } => "page_tick",
            E::Refused { .. } => "page_deny",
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
            CraftKind::Pike | CraftKind::Jetski => {}
            CraftKind::Tender => balls.extend(
                [-60.0, -30.0, 0.0, 30.0, 60.0].map(|x| (frame.to_world(vec3(x, 0.0, 4.0)), 22.0)),
            ),
            CraftKind::Grampus => {
                balls.extend(grampus::BALLS.map(|(x, r)| (frame.to_world(vec3(x, 0.0, 0.0)), r)));
            }
        }
    }
    for base in &crafts.bases {
        for piece in base.pieces.iter().filter(|piece| piece.cells().next().is_some()) {
            let middle = plan::middle(piece.part, piece.cell) + vec3(0.0, 0.0, 11.0);
            let radius = f32::from(piece.part.across()) * CELL * 0.45;
            balls.push((base.frame.to_world(middle), radius));
        }
    }
    balls
}

impl Crafts {
    /// Every place a small sub docks, and the hook a jetski hangs from, at a
    /// step.
    pub fn berths(&self, tick: u32) -> Vec<Berth> {
        let bays = (self.list.iter())
            .filter(|craft| craft.kind == CraftKind::Grampus && craft.whole())
            .filter_map(|craft| dock::bay(craft.id, &craft.frame(), &craft.fits));
        let hooks = (self.list.iter())
            .filter(|craft| craft.kind == CraftKind::Tender)
            .map(|craft| jetski::hook(craft, tick));
        bays.chain(self.bases.iter().flat_map(dock::pools)).chain(hooks).collect()
    }

    /// The berths with a craft in them.
    pub fn taken(&self) -> Vec<Host> {
        self.list.iter().filter_map(|craft| craft.docked).collect()
    }

    /// The sub docked in a craft's bay, or in a base's pool.
    pub fn docked_in(&self, id: u32) -> Option<&Craft> {
        let pools: Vec<Host> = (self.base(id).into_iter())
            .flat_map(|base| dock::pools(base).map(|berth| berth.host).collect::<Vec<_>>())
            .collect();
        (self.list.iter()).find(|craft| {
            craft.docked.is_some_and(|host| host == Host::Craft(id) || pools.contains(&host))
        })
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

/// Push a small sub at `pos` out of the hulls it is in, if it is in any.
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
    let mut ways = vec![vec3(0.0, 0.0, 1.0), vec3(0.0, 0.0, -1.0), unit(craft.vel) * -1.0];
    for other in crafts.list.iter().filter(|other| other.kind == CraftKind::Grampus) {
        let at = other.frame().to_local(craft.pos);
        let axis = vec3(at.x.clamp(-150.0, 152.0), 0.0, 0.0);
        ways.insert(0, other.frame().way_out(unit(at - axis)));
    }
    for base in &crafts.bases {
        let away = (craft.pos - base.frame.pos).ground();
        ways.push(unit(away.at_height(0.0)));
    }
    let tries = (1..=24).flat_map(|far| ways.iter().map(move |way| *way * far as f32));
    (tries.map(|off| craft.pos + off)).find(|at| !holds(*at) && !seabed::blocked(*at, radius))
}

impl World {
    /// One step of every craft past its own moving: the large sub's way, each
    /// one's power, water and waits, the docked subs, the bases and the
    /// decoys. It comes after `Crafts::step` and before the divers move.
    pub(crate) fn step_vessels(&mut self, events: &mut Vec<Event>) {
        let World { tuning, crafts, crew, life, ids, tick, kills, supply, .. } = self;
        let tick = *tick;
        let home = crafts.home().pos;
        let mut lost = Vec::new();
        for index in 0..crafts.list.len() {
            let (id, kind) = (crafts.list[index].id, crafts.list[index].kind);
            crafts.list[index].gear.step(tick, &tuning.vessels.gear);
            if kind == CraftKind::Tender || crafts.list[index].sinking > 0 {
                continue;
            }
            // A docked sub goes where its berth does.
            let berth = crafts.list[index].docked.map(|host| {
                crafts.berths(tick).into_iter().find(|berth| berth.host == host)
            });
            if let Some(berth) = berth {
                let craft = &mut crafts.list[index];
                craft.vel = Vec3::ZERO;
                match berth {
                    Some(berth) if kind == CraftKind::Jetski => jetski::hang(craft, &berth),
                    Some(berth) => {
                        craft.pos = berth.hang;
                        craft.heading = berth.heading;
                        craft.tilt = 0.0;
                    }
                    None => craft.docked = None,
                }
            }
            let others = if kind == CraftKind::Grampus { in_the_way(crafts, id) } else { Vec::new() };
            let pilot = crew.pilot(id);
            let mut woes = Vec::new();
            let mut bump = None;
            if kind == CraftKind::Grampus {
                // With the last of the crew off her she stops, and waits.
                if !crew.divers.iter().any(|diver| diver.here() && diver.aboard() == Some(id)) {
                    crafts.list[index].order = STOP;
                }
                bump = sail(&mut crafts.list[index], pilot, &others, tuning, events);
            } else if kind == CraftKind::Pike
                && berth.is_none()
                && let Some(out) = pushed_out(crafts, &crafts.list[index], tuning)
            {
                let craft = &mut crafts.list[index];
                craft.pos = out;
                craft.vel = craft.vel * 0.2;
            }
            let fed = berth.is_some()
                || (crafts.list[index].pos - home).length() <= tuning.boat.reach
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
            if !tell(id, &craft.frame(), &deck, &woes, events) {
                lost.push(id);
            }
            // What hears it go by.
            let near_home = (craft.pos - home).length() <= tuning.boat.safe;
            if share > 0.3 && !near_home && tick.wrapping_add(id * 7).is_multiple_of(LISTEN_EVERY) {
                life.alert(craft.pos, HEARD * share * stats.noise);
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
        for index in 0..crafts.bases.len() {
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
                * FEEDS;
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
                if let Event::Killed { kind, .. } = event {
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
            CraftKind::Tender | CraftKind::Grampus => {}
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

    /// The crafts a refit console works on: the one it stands in, and every
    /// other docked in it or by it.
    pub fn yard(&self, at: u32) -> Vec<u32> {
        let own = self.crafts.get(at).map(|craft| craft.id);
        let docked = self.crafts.docked_in(at).map(|craft| craft.id);
        let by = (self.crafts.list.iter())
            .filter(|craft| craft.id != at && Some(craft.id) != docked && craft.docked.is_none())
            .filter(|craft| {
                let home = self.crafts.home();
                let by_home = home.id == at
                    && craft.whole()
                    && (craft.pos - home.pos).length() <= self.tuning.boat.reach + grampus::LONG / 2.0;
                by_home || self.crafts.moored(craft, &self.tuning) == Some(at)
            })
            .map(|craft| craft.id);
        own.into_iter().chain(docked).chain(by).collect()
    }

    /// A craft's kind and name, for a list.
    pub fn name_of(&self, id: u32) -> String {
        let craft = self.crafts.get(id);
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

