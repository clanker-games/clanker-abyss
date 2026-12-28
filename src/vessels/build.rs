//! Building a base by hand.
//!
//! `build` takes the first part there is in hand, or puts it away; `use` opens the page
//! of all of them to pick from, `Page::Parts` of the tablet's pages; `fire` sets it where
//! its ghost stands, and `mine` takes the piece one looks at back to the stores. `ping`
//! lifts a base's first piece over the ground and `decoy` lowers it. The kits stay in the
//! stores till they are set:
//! the drones that brought them bring them. A simple part needs no kit: it is made
//! of what the stores have, there and then, [`World::makes_part`].

use engine::prelude::*;

use super::VesselEvent;
use crate::base::build::{self, Ghost, Sight, Why};
use crate::base::parts::{Goes, Part};
use crate::craft::{Aboard, CraftKind, grampus};
use crate::crew::{At, FIGURE};
use crate::seabed;
use crate::supply::craft::{self, Plan, recipe_of};
use crate::supply::goods::Good;
use crate::ways::facing;
use crate::works::{TALL, TURRET_TALL, TURRET_WIDE, WIDE};
use crate::{BUILD, DECOY, Event, FIRE, MINE, PING, USE, World, rig};

/// The most metres a base's first piece is lifted: what its legs span, less a slope.
pub const LIFT_MOST: u8 = 14;

impl World {
    /// The parts a builder may take in hand: those the crew's stores have kits of, and
    /// the simple ones they know how to make, though the stores may be short for one.
    pub fn kits(&self) -> Vec<Part> {
        (Part::ALL.into_iter())
            .filter(|part| {
                Good::of_part(*part).is_some_and(|good| {
                    self.stored(good) > 0 || (recipe_of(good).is_some() && self.supply.contracts.opened(good))
                })
            })
            .collect()
    }

    /// What a part with no kit in the stores is made of there, or None where it is not
    /// one the crew makes or the stores are short.
    pub fn makes_part(&self, part: Part) -> Option<Plan> {
        let good = Good::of_part(part).filter(|good| self.supply.contracts.opened(*good))?;
        craft::plan(good, &self.supply.stores, &|part| self.supply.contracts.opened(part))
    }

    /// Whether a part can be set now: there is a kit of it, or enough to make one.
    pub fn has_part(&self, part: Part) -> bool {
        Good::of_part(part).is_some_and(|good| self.stored(good) > 0) || self.makes_part(part).is_some()
    }

    /// Take a part out of the stores: its kit, or what one is made of. Whether there was.
    fn spend_part(&mut self, part: Part) -> bool {
        let Some(good) = Good::of_part(part) else {
            return false;
        };
        if self.unstore(good) {
            return true;
        }
        let Some(plan) = self.makes_part(part) else {
            return false;
        };
        let takes: Vec<_> = plan.takes.lines().collect();
        self.supply.stores.take_all(&takes);
        for (over, count) in plan.over.lines() {
            self.supply.stores.add(over, count);
        }
        true
    }

    /// A builder's line of sight.
    fn sight(&self, member: u8) -> Sight {
        let diver = self.crew.get(member);
        let (heading, tilt) = self.view_of(member);
        let base = diver.aboard().and_then(|id| self.crafts.base(id));
        let room = base.and_then(|base| {
            let inside = crate::base::plan::inside(base);
            let room = inside.deck().room_of(diver.pos)?;
            base.airy().nth(room).map(|piece| (base.id, piece.cell))
        });
        Sight {
            eye: self.head(member),
            way: facing(heading, tilt),
            room,
            lift: diver.lift,
        }
    }

    /// Whether a box of the sea, its middle and half its sides, has anyone, any craft
    /// or an extractor or a turret in it.
    fn busy(&self, middle: Vec3, half: Vec3) -> bool {
        let near = |at: Vec3, radius: f32| {
            let off = at - middle;
            let reach = half.x.max(half.y) + radius;
            off.ground().length() < reach && off.z.abs() < half.z + radius
        };
        let diver = (self.crew.divers.iter())
            .filter(|diver| diver.here())
            .any(|diver| near(self.body(diver.member), FIGURE.radius));
        let works = &self.crafts.works;
        let stands = |at: Vec3, tall: f32, wide: f32| near(at.ground().at_height(middle.z.clamp(at.z, at.z + tall)), wide);
        let by_itself = works.drills.iter().any(|drill| !drill.is_rig() && stands(drill.at, TALL, WIDE))
            || works.turrets.iter().any(|turret| stands(turret.at, TURRET_TALL, TURRET_WIDE));
        diver
            || by_itself
            || self.crafts.list.iter().any(|craft| match craft.kind {
                CraftKind::Pike | CraftKind::Jetski | CraftKind::Walker => near(craft.pos, 10.0),
                CraftKind::Tender | CraftKind::Marlin => near(craft.pos, 30.0),
                // Its legs have the ground under it.
                CraftKind::Rig => rig::off(middle.ground()) < half.x.max(half.y) + 6.0,
                CraftKind::Grampus => {
                    grampus::out_of(craft.frame().to_local(middle)) < half.x.max(half.y)
                }
            })
    }

    /// What a builder has in hand, stood where it would go.
    pub fn ghost(&self, member: u8) -> Option<Ghost> {
        let part = self.crew.get(member).build?;
        let (sight, busy) = (self.sight(member), |middle: Vec3, half: Vec3| self.busy(middle, half));
        if part.goes() == Goes::Ground {
            return self.aim_works(part, &sight, &busy);
        }
        let mut ghost = build::aim(&self.crafts.bases, part, &sight, &self.tuning.base, &busy, &seabed::hot)?;
        if part == Part::Rig && ghost.ok.is_ok() && self.crafts.works.rig_spots(ghost.middle(), &self.tuning.works).is_empty() {
            ghost.ok = Err(Why::NeedsOre);
        }
        Some(ghost)
    }

    /// The piece a builder would take away, and whether they may.
    pub fn pointed(&self, member: u8) -> Option<(usize, u32, Result<(), Why>)> {
        let (base, id) = build::pointed(&self.crafts.bases, &self.sight(member), &self.tuning.base)?;
        let may = build::may_take(&self.crafts.bases[base], id, self.tuning.base.near, &|middle, half| self.busy(middle, half));
        Some((base, id, may))
    }

    /// Whether a diver may build where they are: in the water or in a base.
    fn may_build(&self, member: u8) -> bool {
        let diver = self.crew.get(member);
        match diver.at {
            At::Water => true,
            At::Deck { craft } => matches!(self.crafts.aboard(craft), Some(Aboard::Base(_))),
            _ => false,
        }
    }

    /// One step of a builder's hands. Whether they build, and so do nothing
    /// else.
    pub(super) fn build(&mut self, member: u8, events: &mut Vec<Event>) -> bool {
        let diver = self.crew.get(member);
        let at = self.body(member).into();
        let refused = Event::Vessel(VesselEvent::Refused { member, at });
        let kits = self.kits();
        if diver.presses(BUILD) && diver.helm().is_none() {
            let begins = diver.build.is_none() && self.may_build(member);
            // With no kit one may still take pieces away.
            let ready = kits.iter().find(|part| self.has_part(**part)).or(kits.first());
            let first = ready.copied().or((!self.crafts.bases.is_empty()).then_some(Part::Room));
            if begins && first.is_none() {
                events.push(refused);
            }
            self.crew.get_mut(member).build = first.filter(|_| begins);
            return true;
        }
        let Some(part) = diver.build else {
            return false;
        };
        if !diver.awake() || !self.may_build(member) {
            self.crew.get_mut(member).build = None;
            return false;
        }
        if diver.kit.screen.is_open() {
            // They are at the page of parts, which has the input: `World::supply_turn`.
            return false;
        }
        if diver.presses(USE) {
            let World { crew, supply, .. } = self;
            crew.get_mut(member).kit.screen.open_parts(Good::of_part(part), supply);
        } else if diver.presses(PING) || diver.presses(DECOY) {
            let lift = if diver.presses(PING) { diver.lift.saturating_add(1) } else { diver.lift.saturating_sub(1) };
            self.crew.get_mut(member).lift = lift.min(LIFT_MOST);
        } else if diver.presses(FIRE) {
            let ghost = self.ghost(member).filter(|ghost| ghost.ok.is_ok());
            let Some(ghost) = ghost.filter(|_| self.spend_part(part)) else {
                events.push(refused);
                return true;
            };
            if part.goes() == Goes::Ground {
                self.place_works(&ghost);
            } else {
                let World { crafts, ids, tuning, .. } = self;
                build::place(&mut crafts.bases, &ghost, ids, &tuning.base);
            }
            let at = ghost.middle().into();
            events.push(Event::Vessel(VesselEvent::Built { member, part, at }));
            if !self.has_part(part) {
                let next = self.kits().into_iter().find(|part| self.has_part(*part));
                // With the last one set their hands are their own again.
                self.crew.get_mut(member).build = next;
            }
        } else if diver.presses(MINE)
            && let Some((_, id, may)) = self.pointed_works(&self.sight(member))
        {
            if may.is_err() {
                events.push(refused);
            } else if let Some(part) = self.take_works(id) {
                if let Some(good) = Good::of_part(part) {
                    self.store_good(good);
                }
                events.push(Event::Vessel(VesselEvent::Taken { member, part, at }));
            }
        } else if diver.presses(MINE) {
            let Some((base, id, Ok(()))) = self.pointed(member) else {
                events.push(refused);
                return true;
            };
            if let Some(part) = build::take(&mut self.crafts.bases, base, id) {
                if let Some(good) = Good::of_part(part) {
                    self.store_good(good);
                }
                events.push(Event::Vessel(VesselEvent::Taken { member, part, at }));
            }
        }
        true
    }
}
