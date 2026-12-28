//! What a diver does aboard the large sub and in a base, at the helm of
//! anything with gear, and at the consoles.
//!
//! What `use` does is a [`Prompt`], offered here for rooms and hatches and
//! done here too; what is held or pressed at a post is [`World::act_aboard`];
//! a console's page is an [`Open`], worked by [`World::work_panel`].

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::{LIVES, VesselEvent};
use crate::arms::{Shot, Torpedo};
use crate::base::parts::Part;
use crate::base::plan;
use crate::craft::deck::{self, Deck, is_shut};
use crate::craft::dock::{self, Berth};
use crate::craft::fit::Fitting;
use crate::craft::gear::{self, NoShock};
use crate::craft::panel::{Order, Panel};
use crate::craft::station::{Post, Station, station_near};
use crate::craft::{Aboard, Craft, CraftKind, grampus};
use crate::crew::{At, Prompt};
use crate::supply::gauges::METRE;
use crate::supply::goods::Good;
use crate::ways::{facing, wrapped};
use crate::{BUILD, DECOY, Event, FIRE, LAMP, MINE, PING, USE, VIEW, World, seabed};

/// Which page of a console is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    /// A craft's fittings, paint and name.
    Refit,
    /// Rooms, doors, pumps and breaches.
    Damage,
    /// The chart of the sea, `chart.rs`.
    Chart,
}

/// A console a diver works at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Open {
    pub page: Page,
    /// The craft or the base the console stands in, and the one it is turned
    /// to: a refit console works on whatever lies by it.
    pub at: u32,
    pub on: u32,
    pub panel: Panel,
}

/// How near a breach a diver welds it, and how near a hatch or a wreck's hull
/// a swimmer takes hold of it.
/// Why nothing is fitted to a craft that lies elsewhere.
pub(super) const NOT_HERE: &str = "Fit it out in the rig's drydock, or by a dock pool";
const WELD_REACH: f32 = 22.0;
const HATCH_REACH: f32 = 26.0;
const PATCH_REACH: f32 = 26.0;
/// The steps of patching a wreck that give back a point of its hull.
const PATCH_EVERY: u32 = 6;
/// The power the medbay takes to mend a diver.
const HEAL_USES: f32 = 15.0;
/// The stride with which one who climbs goes to the ladder, a step.
const STEP_TO: f32 = 1.0;
/// How far down from level, in radians, one looks who takes the ladder down where
/// another goes up.
const LOOKS_DOWN: f32 = 0.35;
/// How far to a side of the way they look, in radians, a breach is before one who
/// stands by a ladder.
const BEFORE: f32 = 1.2;
/// How near what is held in a bay is boarded by one who looks at it.
const BOARDS_FROM: f32 = 30.0;
/// Units a second a diver climbs: a floor of a base or of the GRAMPUS in two thirds of
/// a second.
const CLIMB: f32 = 40.0;

impl Aboard<'_> {
    /// One step of a diver in its rooms: `go` along the floor, `climb` up a
    /// ladder or down it, `drive` the way they push, which climbs too for one
    /// who is on a ladder.
    pub fn go(&self, at: Vec3, go: Vec2, climb: f32, drive: f32) -> Vec3 {
        let slow = 1.0 - 0.5 * (self.wet(at) / deck::DIVER_TALL).min(1.0);
        let walked = self.rooms(|deck, _, hull| {
            let on = deck.on_ladder(at).is_some();
            let up = if climb == 0.0 && on { drive } else { climb };
            if up != 0.0
                && let Some(next) = deck.climb(at, up * CLIMB * DT)
            {
                // To the ladder's foot or its head first, then up or down it.
                let to = (next - at).ground();
                if to.length() > STEP_TO {
                    let near = deck.walk(at, to.normalized() * STEP_TO, deck::DIVER_RADIUS, hull.shut);
                    if near != at {
                        return near;
                    }
                }
                return next;
            }
            deck.walk(at, go * (slow * DT), deck::DIVER_RADIUS, hull.shut)
        });
        walked.unwrap_or(at)
    }

    /// One step of a diver whom a ladder takes `way`, up over 0: to it, along it and
    /// off its other end. Where they are then, and the way it takes them on.
    pub fn taken(&self, at: Vec3, way: i8) -> (Vec3, i8) {
        let next = self.go(at, Vec2::ZERO, f32::from(way), 0.0);
        let off = self.rooms(|deck, _, _| deck.on_ladder(next).is_none()) != Some(false);
        let there = next == at || (off && next.z != at.z);
        (next, if there { 0 } else { way })
    }

    /// The way the ladder in reach of a diver there would take them, up or down, and how
    /// far off it is. Where one goes up and one down, down is for those who look down.
    /// `climbs` is the way one takes them already: it would take them back.
    fn ladder(&self, feet: Vec3, tilt: f32, climbs: i8) -> Option<(bool, f32)> {
        self.rooms(|deck, _, _| {
            if deck.on_ladder(feet).is_some() {
                let up = if climbs == 0 { tilt < LOOKS_DOWN } else { climbs < 0 };
                return Some((up, 0.0));
            }
            let far = |up: bool| Some((up, (deck.ladder_near(feet, up)?.at - feet.ground()).length()));
            let (first, other) = (tilt < LOOKS_DOWN, tilt >= LOOKS_DOWN);
            far(first).or_else(|| far(other))
        })
        .flatten()
    }

    /// Whether ladders lead both up and down from where a diver stands.
    pub fn both_ways(&self, feet: Vec3) -> bool {
        self.rooms(|deck, _, _| [true, false].into_iter().all(|up| deck.ladder_near(feet, up).is_some())) == Some(true)
    }

    /// The station a diver there would use.
    pub fn station(&self, feet: Vec3, look: f32) -> Option<Station> {
        self.rooms(|_, stations, _| station_near(stations, feet, look).copied()).flatten()
    }
}

impl World {
    /// Whether a diver has air to breathe: over the water, or in a room with
    /// good air and its water below their chin.
    pub(crate) fn breathes(&self, member: u8) -> bool {
        let diver = self.crew.get(member);
        if diver.at == At::Ashore {
            return true;
        }
        let Some(aboard) = diver.aboard().and_then(|id| self.crafts.aboard(id)) else {
            return diver.pos.z >= crate::crew::SWIM_TOP - 2.0;
        };
        let stale = matches!(aboard, Aboard::Base(base) if base.air <= 0.0);
        !stale && (!aboard.roomy() || aboard.wet(diver.pos) < deck::DIVER_EYE - 1.5)
    }

    /// Whether one could live at a place in the rooms of a craft or a base: it
    /// is no wreck, its air is good and the water over the floor under `most`.
    pub(crate) fn livable(&self, id: u32, feet: Vec3, most: f32) -> bool {
        self.crafts.aboard(id).is_some_and(|aboard| {
            let stands = match aboard {
                Aboard::Craft(craft) => craft.whole(),
                Aboard::Base(base) => base.air > 0.0,
            };
            stands && aboard.wet(feet) < most
        })
    }

    /// The small craft in the bay of a large sub that a diver there looks at, near by.
    fn berthed_before(&self, feet: Vec3, look: f32, id: u32) -> Option<&Craft> {
        let ship = self.crafts.get(id)?;
        let deck = ship.deck()?;
        if deck.room_at(feet) != Some(grampus::BAY) {
            return None;
        }
        let held = [self.crafts.cradled_in(id), self.crafts.docked_in(id)].into_iter().flatten();
        let off = |craft: &Craft| (ship.frame().to_local(craft.pos) - feet).ground();
        let faced = held.filter(|craft| {
            let off = off(craft);
            off.length() < BOARDS_FROM && wrapped(trig::atan2(off.y, off.x) - look).abs() < 0.6
        });
        faced.min_by(|a, b| off(a).length().total_cmp(&off(b).length()))
    }

    /// What `use` would do for a diver in the rooms of something.
    pub(crate) fn room_prompt(&self, member: u8, id: u32, aboard: &Aboard) -> Option<Prompt> {
        let diver = self.crew.get(member);
        let ladder = aboard.ladder(diver.pos, diver.tilt, diver.climbs);
        let climb = |up: bool| Some(Prompt::Ladder { hull: id, up });
        let breach = aboard.rooms(|_, _, hull| {
            let breach = hull.breach_near(diver.pos, WELD_REACH)?;
            // One by a ladder welds what they look at, and may climb out of the water.
            let at = hull.breaches.iter().find(|held| held.id == breach)?.at - diver.pos;
            let faced = wrapped(trig::atan2(at.y, at.x) - diver.heading).abs() < BEFORE;
            (faced && diver.climbs == 0 || ladder.is_none()).then_some(breach)
        });
        if let Some(breach) = breach.flatten() {
            return Some(Prompt::Weld { hull: id, breach });
        }
        let station = aboard.station(diver.pos, diver.heading);
        if let Some((up, far)) = ladder
            && station.is_none_or(|station| far <= (station.feet - diver.pos).length())
        {
            return climb(up);
        }
        let dead = matches!(aboard, Aboard::Craft(craft) if craft.dead);
        let free = |at: At| !self.crew.divers.iter().any(|mate| mate.here() && mate.at == at);
        let boards = |sub: &Craft| {
            let berth = self.crafts.berth_of(sub, self.tick)?;
            let wet = !seabed::blocked(berth.drop, self.tuning.sub.radius);
            wet.then_some(Prompt::Board { craft: sub.id })
        };
        let Some(station) = station else {
            // What stands in the bay is boarded by looking at it, from a few steps off.
            let looked = self.berthed_before(diver.pos, diver.heading, id).filter(|_| !dead)?;
            return boards(looked);
        };
        let post = station.post;
        match post {
            Post::Hatch => Some(Prompt::Out { hull: id }),
            _ if dead => None,
            Post::Helm => free(At::Helm { craft: id }).then_some(Prompt::Helm { craft: id }),
            Post::Guns => free(At::Guns { craft: id }).then_some(Prompt::Guns { craft: id }),
            Post::Refit => (!self.yard(id).is_empty()).then_some(Prompt::Refit { hull: id }),
            Post::Damage | Post::Control => Some(Prompt::Damage { hull: id }),
            Post::Chart => Some(Prompt::Chart { hull: id }),
            Post::Stores => Some(Prompt::Store),
            Post::Bench => Some(Prompt::Bench),
            Post::Uplink => Some(Prompt::Orders),
            // The page of the stores is where gear is put on.
            Post::Suits => Some(Prompt::Store),
            Post::Rig => {
                let feet = aboard.station(diver.pos, diver.heading)?.feet;
                (!self.rig_taken(member, id, feet)).then_some(Prompt::Suit)
            }
            Post::Medbay => {
                let whole = diver.gear(&self.tuning).health;
                (diver.health < whole).then_some(Prompt::Heal { hull: id })
            }
            Post::Bay | Post::Cradle => {
                // A base's pool may hold either.
                let suit = || self.crafts.cradled_in(id);
                let sub = match (post, aboard) {
                    (Post::Cradle, _) => suit(),
                    (_, Aboard::Base(_)) => self.crafts.docked_in(id).or_else(suit),
                    _ => self.crafts.docked_in(id),
                }?;
                boards(sub)
            }
            Post::Bunk => {
                let piece = self.bunk_near(id, diver.pos)?;
                (diver.bunk != Some(piece)).then_some(Prompt::Bunk { piece })
            }
        }
    }

    /// What `use` would do for a swimmer by a large sub or a base.
    pub(crate) fn hull_prompt(&self, at: Vec3) -> Option<Prompt> {
        let large = self.crafts.list.iter().filter(|craft| craft.kind == CraftKind::Grampus);
        for craft in large {
            let local = craft.frame().to_local(at);
            if craft.dead && grampus::out_of(local) < PATCH_REACH {
                return Some(Prompt::Patch { craft: craft.id });
            }
            if grampus::WAYS_OUT.iter().any(|way| (*way - local).length() < HATCH_REACH) {
                return Some(Prompt::Climb { craft: craft.id });
            }
        }
        let base = self.crafts.bases.iter().find(|base| self.hatch_in(base.id, at).is_some())?;
        Some(Prompt::Climb { craft: base.id })
    }

    /// Where one stands, and the way they face, who comes in by a hatch from
    /// `at` in the sea.
    pub(crate) fn hatch_in(&self, id: u32, at: Vec3) -> Option<(Vec3, f32)> {
        match self.crafts.aboard(id)? {
            Aboard::Craft(_) => {
                let hatch = grampus::STATIONS.iter().find(|s| s.post == Post::Hatch)?;
                Some((hatch.feet, hatch.facing + std::f32::consts::PI))
            }
            Aboard::Base(base) => {
                let local = base.frame.to_local(at);
                let far = |piece: &&crate::base::Piece| (plan::hatch_out(piece) - local).length();
                let hatch = (base.pieces.iter())
                    .filter(|piece| piece.part == Part::Hatch && far(piece) < HATCH_REACH)
                    .min_by(|a, b| far(a).total_cmp(&far(b)))?;
                let out = plan::hatch_out(hatch) - plan::middle(Part::Room, hatch.cell);
                let way = out.ground().normalized();
                let feet = plan::middle(Part::Room, hatch.cell) + (way * 15.0).at_height(0.0);
                Some((feet, trig::atan2(-way.y, -way.x)))
            }
        }
    }

    /// Where one comes out who leaves by the hatch nearest `feet`.
    fn way_out(&self, id: u32, feet: Vec3) -> Option<Vec3> {
        let open = |at: &Vec3| at.z <= crate::crew::SWIM_TOP && !self.stops_diver(*at);
        match self.crafts.aboard(id)? {
            Aboard::Craft(craft) => {
                let frame = craft.frame();
                grampus::WAYS_OUT.iter().map(|way| frame.to_world(*way)).find(open)
            }
            Aboard::Base(base) => {
                let far = |piece: &&crate::base::Piece| (plan::hatch_out(piece) - feet).length();
                (base.pieces.iter())
                    .filter(|piece| piece.part == Part::Hatch)
                    .min_by(|a, b| far(a).total_cmp(&far(b)))
                    .map(|piece| base.frame.to_world(plan::hatch_out(piece)))
                    .filter(open)
            }
        }
    }

    fn bunk_near(&self, id: u32, feet: Vec3) -> Option<u32> {
        let base = self.crafts.base(id)?;
        let far = |piece: &&crate::base::Piece| {
            (plan::corner(plan::middle(Part::Room, piece.cell), piece.side) - feet).length()
        };
        (base.pieces.iter())
            .filter(|piece| piece.part == Part::Bunk)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|piece| piece.id)
    }

    /// Where a diver wakes who has a bunk: the base, and the place by it.
    pub(crate) fn berth_for(&self, bunk: u32) -> Option<(u32, Vec3)> {
        let base = (self.crafts.bases.iter())
            .find(|base| base.pieces.iter().any(|piece| piece.id == bunk))?;
        if base.air <= 0.0 {
            return None;
        }
        let piece = base.pieces.iter().find(|piece| piece.id == bunk)?;
        // The middle of the room's floor is always clear.
        let feet = plan::middle(Part::Room, piece.cell);
        let aboard = Aboard::Base(base);
        (aboard.wet(feet) < 8.0).then_some((base.id, feet))
    }

    /// The berth a sub at its pilot's hand can take now.
    pub(crate) fn dock_near(&self, sub: u32) -> Option<Berth> {
        let craft = self.crafts.get(sub).filter(|c| c.kind.small() && c.whole() && c.docked.is_none())?;
        let berths = self.crafts.berths(self.tick).into_iter().filter(|berth| self.has_room(berth));
        dock::berth_near(berths, craft.kind, craft.pos, &self.crafts.taken())
    }

    /// Do what a prompt of this file does. Whether it was one.
    pub(crate) fn use_aboard(&mut self, member: u8, prompt: Prompt, events: &mut Vec<Event>) -> bool {
        let at = self.body(member).into();
        let tell = |event: VesselEvent, events: &mut Vec<Event>| events.push(Event::Vessel(event));
        match prompt {
            Prompt::Ride { craft } => self.ride(member, craft, events),
            Prompt::Hook { craft } => self.hook(member, craft, events),
            Prompt::Guns { craft } => self.take_post(member, craft, Post::Guns),
            Prompt::LeaveGuns { craft } => {
                let diver = self.crew.get_mut(member);
                diver.at = At::Deck { craft };
                diver.heading = std::f32::consts::FRAC_PI_2;
                diver.tilt = 0.0;
            }
            Prompt::Helm { craft }
                if self.crafts.aboard(craft).is_some_and(|aboard| aboard.roomy()) =>
            {
                self.take_post(member, craft, Post::Helm);
            }
            Prompt::Refit { hull } | Prompt::Damage { hull } => {
                let page = if matches!(prompt, Prompt::Refit { .. }) { Page::Refit } else { Page::Damage };
                if page == Page::Refit && self.yard(hull).is_empty() {
                    self.crew.get_mut(member).kit.note("The drydock is empty: bring a craft in, and let it lie still");
                    return true;
                }
                let on = match page {
                    Page::Refit => self.yard(hull).first().copied().unwrap_or(hull),
                    Page::Damage | Page::Chart => hull,
                };
                let open = Open { page, at: hull, on, panel: Panel::default() };
                self.crew.get_mut(member).panel = Some(open);
            }
            Prompt::Ladder { up, .. } => self.crew.get_mut(member).climbs = if up { 1 } else { -1 },
            Prompt::Chart { hull } => {
                let at = self.crafts.aboard(hull).map(|aboard| aboard.pose(self.tick).pos.ground());
                let diver = self.crew.get_mut(member);
                diver.panel = Some(Open { page: Page::Chart, at: hull, on: hull, panel: Panel::default() });
                diver.chart.point_at(at.unwrap_or(Vec2::ZERO));
            }
            Prompt::Climb { craft: id }
                if self.crafts.aboard(id).is_some_and(|aboard| aboard.roomy()) =>
            {
                if let Some((feet, look)) = self.hatch_in(id, self.body(member)) {
                    let diver = self.crew.get_mut(member);
                    diver.at = At::Deck { craft: id };
                    diver.pos = feet;
                    diver.vel = Vec3::ZERO;
                    diver.heading = wrapped(look);
                    diver.tilt = 0.0;
                }
            }
            Prompt::Out { hull } => {
                let feet = self.crew.get(member).pos;
                let Some((out, aboard)) = self.way_out(hull, feet).zip(self.crafts.aboard(hull)) else {
                    tell(VesselEvent::Refused { member, at }, events);
                    return true;
                };
                let (vel, heading) = (aboard.vel(), aboard.heading());
                let diver = self.crew.get_mut(member);
                diver.at = At::Water;
                diver.pos = out;
                diver.vel = vel;
                diver.heading = wrapped(diver.heading + heading);
                events.push(Event::Dived { member, at: out.into() });
            }
            Prompt::Heal { hull } => {
                let whole = self.crew.get(member).gear(&self.tuning).health;
                let Some(power) = self.crafts.hull_mut(hull).map(|hull| &mut hull.power) else {
                    return true;
                };
                if *power < HEAL_USES {
                    tell(VesselEvent::Refused { member, at }, events);
                    return true;
                }
                *power -= HEAL_USES;
                self.crew.get_mut(member).health = whole;
                tell(VesselEvent::Healed { member, at }, events);
            }
            Prompt::Bunk { piece } => {
                self.crew.get_mut(member).bunk = Some(piece);
                tell(VesselEvent::Healed { member, at }, events);
            }
            Prompt::Dock { craft } => {
                let Some(berth) = self.dock_near(craft) else {
                    return true;
                };
                if berth.crane {
                    self.lift(member, craft, &berth, events);
                    return true;
                }
                let host = match berth.host {
                    dock::Host::Craft(id) => Some(id),
                    dock::Host::Pool(piece) => (self.crafts.bases.iter())
                        .find(|base| base.pieces.iter().any(|own| own.id == piece))
                        .map(|base| base.id),
                };
                if let (Some(sub), Some(host)) = (self.crafts.get_mut(craft), host) {
                    sub.docked = Some(berth.host);
                    sub.pos = berth.hang;
                    sub.heading = berth.heading;
                    (sub.tilt, sub.vel) = (0.0, Vec3::ZERO);
                    let cradle = berth.takes == CraftKind::Walker && matches!(berth.host, dock::Host::Craft(_));
                    self.take_post(member, host, if cradle { Post::Cradle } else { Post::Bay });
                    self.crew.get_mut(member).at = At::Deck { craft: host };
                    tell(VesselEvent::Docked { member, craft, at }, events);
                }
            }
            Prompt::Lift { craft } => {
                if let Some(berth) = self.dock_near(craft) {
                    self.lift(member, craft, &berth, events);
                }
            }
            // One that hangs in a berth is let go under it, but the boat's crane lets
            // it down with its pilot, `World::step_vessels`.
            Prompt::Board { craft } if self.crafts.get(craft).is_some_and(|sub| sub.docked.is_some() && !self.crafts.hangs(sub)) => {
                let drop = self.crafts.get(craft).and_then(|sub| self.crafts.berth_of(sub, self.tick)).map(|berth| berth.drop);
                if let (Some(sub), Some(drop)) = (self.crafts.get_mut(craft), drop) {
                    sub.docked = None;
                    sub.pos = drop;
                    sub.vel = vec3(0.0, 0.0, -14.0);
                    let diver = self.crew.get_mut(member);
                    diver.at = At::Helm { craft };
                    diver.pos = Vec3::ZERO;
                    diver.vel = Vec3::ZERO;
                    tell(VesselEvent::Undocked { member, craft, at }, events);
                }
            }
            Prompt::Mount { craft, mount } => self.take_mount(member, craft, mount),
            Prompt::LeaveMount { .. } => self.leave_mount(member),
            Prompt::Weld { .. } | Prompt::Patch { .. } | Prompt::Mend { .. } => {}
            _ => return false,
        }
        true
    }

    /// Stand a diver at the post of a kind in something with rooms, and leave
    /// them at it when it is one that is held.
    fn take_post(&mut self, member: u8, id: u32, post: Post) {
        let feet = self.crew.get(member).pos;
        let found = self.crafts.aboard(id).and_then(|aboard| {
            aboard.rooms(|_, stations, _| {
                let far = |s: &&Station| (s.feet - feet).length();
                let own = stations.iter().filter(|s| s.post == post);
                own.min_by(|a, b| far(a).total_cmp(&far(b))).copied()
            })
        });
        let Some(station) = found.flatten() else {
            return;
        };
        let diver = self.crew.get_mut(member);
        diver.pos = station.feet;
        diver.vel = Vec3::ZERO;
        diver.heading = station.facing;
        diver.tilt = 0.05;
        diver.outside = false;
        match post {
            Post::Helm => diver.at = At::Helm { craft: id },
            Post::Guns => {
                diver.at = At::Guns { craft: id };
                diver.heading = 0.0;
            }
            _ => {}
        }
    }

    /// What a diver's hands do at a post, by a breach or a wreck, and with a
    /// base's part in them. Whether that is all they do this step.
    pub(crate) fn act_aboard(&mut self, member: u8, events: &mut Vec<Event>) -> bool {
        if self.build(member, events) {
            return true;
        }
        let diver = self.crew.get(member);
        let post = match diver.at {
            At::Helm { craft } => Some((craft, true)),
            At::Guns { craft } => Some((craft, false)),
            _ => None,
        };
        if let Some((id, helm)) = post {
            self.work_gear(member, id, helm, events);
        }
        let diver = self.crew.get(member);
        if !diver.holds(USE) {
            return false;
        }
        let at = self.body(member).into();
        match self.prompt(member) {
            Some(Prompt::Weld { hull: id, breach }) => {
                let World { tuning, crafts, .. } = self;
                if crafts.hull_mut(id).is_some_and(|hull| hull.weld(breach, &tuning.vessels.hull)) {
                    events.push(Event::Vessel(VesselEvent::Welded { member, hull: id, at }));
                }
                true
            }
            Some(Prompt::Mend { craft: id }) => {
                self.mend_deck(member, id, events);
                true
            }
            Some(Prompt::Patch { craft: id }) => {
                let tick = self.tick;
                let World { tuning, crafts, .. } = self;
                let Some(craft) = crafts.get_mut(id) else {
                    return true;
                };
                if tick.is_multiple_of(PATCH_EVERY) {
                    craft.hull.points += 1;
                }
                if craft.hull.points >= LIVES {
                    craft.dead = false;
                    craft.hull.pumps = true;
                    craft.hull.breaches.clear();
                    craft.hull.power = craft.stats(tuning).power * 0.4;
                    for share in &mut craft.hull.water {
                        *share = share.min(0.3);
                    }
                    events.push(Event::Vessel(VesselEvent::Raised { craft: id, at }));
                }
                true
            }
            Some(Prompt::Work { .. }) => self.mend_works(member, events),
            _ => false,
        }
    }

    /// The gear of a craft under a hand at its helm or its guns: lamps, the
    /// ping, decoys, and the large sub's own torpedoes and shock.
    fn work_gear(&mut self, member: u8, id: u32, helm: bool, events: &mut Vec<Event>) {
        let diver = self.crew.get(member).clone();
        let gunner = self.gunned(id);
        let (heading, tilt) = self.view_of(member);
        let World { tuning, crafts, life, ids, tick, .. } = self;
        let tick = *tick;
        let Some(at) = crafts.list.iter().position(|craft| craft.id == id && craft.whole()) else {
            return;
        };
        let craft = &mut crafts.list[at];
        let stats = craft.stats(tuning);
        let numbers = &tuning.vessels.gear;
        let place = craft.pos.into();
        let large = craft.kind == CraftKind::Grampus;
        let tell = |event: VesselEvent, events: &mut Vec<Event>| events.push(Event::Vessel(event));
        if diver.presses(LAMP) {
            craft.lamps = !craft.lamps;
        }
        // On the boat's crane there is no water to ping in or to drop a decoy in.
        if craft.docked.is_some() {
            return;
        }
        if diver.presses(VIEW) && large && helm {
            self.crew.get_mut(member).outside = !diver.outside;
        }
        if diver.presses(PING) {
            // From the boat it goes down from the keel.
            let from = (craft.pos + vec3(0.0, 0.0, -4.0), stats.sonar);
            match craft.gear.send_ping(from, &mut craft.hull.power, life, tick, numbers) {
                Some(heard) => tell(VesselEvent::Pinged { craft: id, heard, at: place }, events),
                None => tell(VesselEvent::Refused { member, at: place }, events),
            }
        }
        if diver.presses(DECOY) {
            let out = match craft.kind {
                CraftKind::Grampus => vec3(-196.0, 0.0, 0.0),
                _ => vec3(-26.0, 0.0, 0.0),
            };
            let mut from = craft.frame().to_world(out);
            if !large {
                // From one on the water it is let go under it.
                from.z = from.z.min(seabed::CEILING - gear::DECOY_RADIUS);
            }
            let let_go = craft.fits.has(Fitting::Decoys)
                && !seabed::blocked(from, gear::DECOY_RADIUS)
                && gear::drop_decoy(&mut crafts.decoys, &mut craft.gear, from, ids, numbers).is_some();
            if let_go {
                life.alert(from, numbers.decoy_heard);
                tell(VesselEvent::Decoyed { craft: id, at: from.into() }, events);
            } else {
                tell(VesselEvent::Refused { member, at: place }, events);
            }
        }
        if !large || (helm && gunner) {
            return;
        }
        if diver.presses(MINE) {
            self.shock(member, id, events);
        }
        let World { tuning, crafts, ids, arms, .. } = self;
        let craft = &mut crafts.list[at];
        if diver.holds(FIRE) && craft.fire_wait == 0 {
            craft.fire_wait = tuning.torpedo.wait;
            let way = facing(heading, tilt);
            // Out of the hull the way it is aimed, from the bow or the stern.
            let along = if craft.frame().way_in(way).x < 0.0 { -150.0 } else { 152.0 };
            let from = craft.frame().to_world(vec3(along, 0.0, 0.0)) + way * 40.0;
            if craft.torpedoes == 0 {
                events.push(Event::Dry { member, at: from.into() });
                return;
            }
            craft.torpedoes -= 1;
            let torpedo = Torpedo {
                id: 0,
                shot: if craft.fits.has(Fitting::Warheads) { Shot::Sulfur } else { Shot::Torpedo },
                by: member,
                pos: from,
                way,
                left: tuning.torpedo.life,
            };
            arms.fire(ids, torpedo, events);
        }
    }

    /// The large sub's arc ring, by the one at her helm or her guns, who is told what
    /// it did or why it did not.
    fn shock(&mut self, member: u8, id: u32, events: &mut Vec<Event>) {
        let World { tuning, crafts, life, tick, .. } = self;
        let Some(craft) = crafts.get_mut(id) else {
            return;
        };
        let (frame, at) = (craft.frame(), craft.pos.into());
        let numbers = &tuning.vessels.gear;
        let metres = numbers.arc_reach / METRE;
        if !craft.fits.has(Fitting::ArcRing) {
            self.crew.get_mut(member).kit.note("No arc ring: fit one in a drydock or by a dock pool");
            events.push(Event::Vessel(VesselEvent::Refused { member, at }));
            return;
        }
        let near: Vec<_> = life.creatures.iter().map(|creature| (creature.id, creature.kind, creature.pos)).collect();
        let power = &mut craft.hull.power;
        let (said, event) = match craft.gear.shock((&frame, &grampus::BALLS), power, life, *tick, numbers) {
            Ok(shocked) => {
                let killed = shocked.killed.len() as u32;
                for (_, kind, pos) in near.into_iter().filter(|(id, ..)| shocked.killed.contains(id)) {
                    self.slain(kind, pos);
                }
                let said = match killed {
                    0 => format!("Arc ring: {} shocked", shocked.struck),
                    _ => format!("Arc ring: {} shocked, {killed} killed", shocked.struck),
                };
                (said, VesselEvent::Shocked { craft: id, struck: shocked.struck, killed, at })
            }
            Err(NoShock::Charging(steps)) => (format!("Arc ring charging: {} s", steps.div_ceil(60)), VesselEvent::Refused { member, at }),
            Err(NoShock::NoPower) => ("Too little power for the arc ring".to_string(), VesselEvent::Refused { member, at }),
            Err(NoShock::NothingNear) => (format!("Arc ring: nothing within {metres:.0} m of the hull"), VesselEvent::Fizzled { craft: id, at }),
        };
        let kit = &mut self.crew.get_mut(member).kit;
        kit.notes.retain(|note| !note.text.starts_with("Arc ring"));
        kit.note(&said);
        events.push(Event::Vessel(event));
    }

    /// How many of a good the crew's stores have, and one taken or put back.
    pub fn stored(&self, good: Good) -> u32 {
        self.supply.stores.count(good)
    }

    pub(crate) fn unstore(&mut self, good: Good) -> bool {
        self.supply.stores.take(good, 1)
    }

    pub(crate) fn store_good(&mut self, good: Good) {
        self.supply.stores.add(good, 1);
    }

    /// How many of a fitting the stores have.
    pub fn spare(&self, fitting: Fitting) -> u32 {
        Good::of_fitting(fitting).map_or(0, |good| self.stored(good))
    }

    /// One step of the console a diver has open.
    pub(crate) fn work_panel(&mut self, member: u8, events: &mut Vec<Event>) {
        let diver = self.crew.get(member);
        let Some(mut open) = diver.panel else {
            return;
        };
        let pressed = diver.input.newly_pressed(&diver.prev);
        let there = diver.aboard() == Some(open.at) && self.crafts.aboard(open.at).is_some();
        if pressed.held(USE) || !there {
            self.crew.get_mut(member).panel = None;
            return;
        }
        let order = match open.page {
            Page::Chart => return self.work_chart(member, events),
            Page::Refit => {
                let yard = self.yard(open.at);
                let place = yard.iter().position(|id| *id == open.on);
                let Some(place) = place else {
                    // What it was turned to has gone off.
                    self.crew.get_mut(member).panel = None;
                    return;
                };
                if pressed.held(BUILD) {
                    open.on = yard[(place + 1) % yard.len()];
                    open.panel = Panel::default();
                }
                let have = |fitting: Fitting| self.spare(fitting);
                self.crafts.get(open.on).and_then(|craft| open.panel.refit(&pressed, &craft.fits, &have))
            }
            Page::Damage => {
                self.patch(open.at);
                self.crafts.aboard(open.at).and_then(|aboard| {
                    aboard.rooms(|deck, _, hull| open.panel.damage(&pressed, hull, deck)).flatten()
                })
            }
        };
        self.crew.get_mut(member).panel = Some(open);
        if let Some(order) = order {
            self.order(member, &open, order, events);
        }
    }

    /// One at the damage console patches the hull while they stand there, by
    /// its power, once every breach is welded.
    fn patch(&mut self, id: u32) {
        let tick = self.tick;
        let whole = match self.crafts.aboard(id) {
            Some(Aboard::Craft(craft)) => craft.stats(&self.tuning).hull,
            _ => return,
        };
        let World { tuning, crafts, .. } = self;
        let numbers = &tuning.vessels.hull;
        if let Some(hull) = crafts.hull_mut(id)
            && tick.is_multiple_of(numbers.patch_every.max(1))
            && hull.breaches.is_empty()
            && hull.points < whole
            && hull.power >= numbers.patch_uses
        {
            hull.points += 1;
            hull.power -= numbers.patch_uses;
        }
    }

    fn order(&mut self, member: u8, open: &Open, order: Order, events: &mut Vec<Event>) {
        let at = self.body(member).into();
        let refused = Event::Vessel(VesselEvent::Refused { member, at });
        match order {
            Order::Leave => self.crew.get_mut(member).panel = None,
            Order::Look { part, by } => {
                if let Some(craft) = self.crafts.get_mut(open.on) {
                    craft.look.change(part, by);
                }
            }
            Order::Fit { .. } | Order::Unfit { .. } if !self.crafts.get(open.on).is_some_and(|craft| self.may_refit(craft)) => {
                self.crew.get_mut(member).kit.note(NOT_HERE);
                events.push(refused);
            }
            Order::Fit { slot, fitting } => {
                let Some(craft) = self.crafts.get(open.on) else {
                    return;
                };
                let (takes, gives) = craft.fits.change(slot, fitting);
                let was = craft.fits.slots.get(slot).copied().flatten();
                let there = craft.fits.may(slot, fitting).is_ok() && takes.iter().all(|part| self.spare(*part) > 0);
                if was == Some(Fitting::DockingBay) || !there {
                    events.push(refused);
                    return;
                }
                if self.refit(open.on, |fits| fits.put(slot, fitting)).is_some_and(|done| done.is_ok()) {
                    for good in takes.into_iter().filter_map(Good::of_fitting) {
                        self.unstore(good);
                    }
                    gives.into_iter().filter_map(Good::of_fitting).for_each(|good| self.store_good(good));
                    events.push(Event::Vessel(VesselEvent::Fitted { member, craft: open.on, fitting, at }));
                }
            }
            Order::Unfit { slot } => {
                let held = self.crafts.get(open.on).and_then(|craft| craft.fits.slots.get(slot).copied().flatten());
                let berthed = held == Some(Fitting::DockingBay) && self.crafts.docked_in(open.on).is_some();
                if berthed {
                    events.push(refused);
                    return;
                }
                if let Some(out) = self.refit(open.on, |fits| fits.take(slot)).flatten() {
                    out.layers().filter_map(Good::of_fitting).for_each(|good| self.store_good(good));
                    events.push(Event::Vessel(VesselEvent::Unfitted { member, craft: open.on, at }));
                }
            }
            Order::Door { .. } | Order::ShutAll | Order::OpenAll | Order::Pumps => {
                self.work_doors(open.at, order);
                events.push(Event::Vessel(VesselEvent::Doors { member, hull: open.at, at }));
            }
        }
    }

    /// Change what a craft is fitted with, and make its hull, its power and
    /// its racks what they now are: better plates are whole when they come.
    pub(crate) fn refit<T>(
        &mut self,
        id: u32,
        change: impl FnOnce(&mut crate::craft::fit::Fits) -> T,
    ) -> Option<T> {
        let World { tuning, crafts, .. } = self;
        let craft = crafts.get_mut(id)?;
        let was = craft.stats(tuning);
        let done = change(&mut craft.fits);
        let now = craft.stats(tuning);
        craft.hull.points = (craft.hull.points + (now.hull - was.hull).max(0)).min(now.hull);
        craft.hull.power = craft.hull.power.min(now.power);
        craft.torpedoes = craft.torpedoes.min(now.torpedoes);
        if let Some(rig) = &mut craft.rig {
            rig.tubes = rig.tubes.min(now.tubes);
        }
        Some(done)
    }

    /// Doors and pumps, by the damage console's word. A door does not shut on
    /// one who stands in it.
    fn work_doors(&mut self, id: u32, order: Order) {
        let feet: Vec<Vec3> = (self.crew.divers.iter())
            .filter(|diver| diver.here() && diver.aboard() == Some(id))
            .map(|diver| diver.pos)
            .collect();
        let clear = |deck: &Deck| -> Vec<bool> {
            let in_way = |at: Vec2| feet.iter().any(|feet| (feet.ground() - at).length() < 9.0);
            deck.doors.iter().map(|door| !in_way(door.at)).collect()
        };
        let clear = self.crafts.aboard(id).and_then(|aboard| aboard.rooms(|deck, _, _| clear(deck)));
        let (Some(clear), Some(hull)) = (clear, self.crafts.hull_mut(id)) else {
            return;
        };
        match order {
            Order::Pumps => hull.pumps = !hull.pumps,
            Order::OpenAll => hull.shut = 0,
            Order::ShutAll => {
                for (index, clear) in clear.iter().enumerate().take(64) {
                    hull.shut |= u64::from(*clear) << index;
                }
            }
            Order::Door { index }
                if index < 64 && (is_shut(hull.shut, index) || clear.get(index) == Some(&true)) =>
            {
                hull.shut ^= 1 << index;
            }
            _ => {}
        }
    }
}
