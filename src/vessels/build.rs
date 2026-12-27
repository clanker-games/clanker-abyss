//! Building a base by hand.
//!
//! `build` takes the first kit the crew's stores have in hand, or puts it
//! away; `use` goes to the next kind, `fire` sets it where its ghost stands,
//! and `mine` takes the piece one looks at back to the stores. The kits stay
//! in the stores till they are set: the drones that brought them bring them.

use engine::prelude::*;

use super::VesselEvent;
use crate::base::build::{self, Ghost, Sight, Why};
use crate::base::parts::Part;
use crate::craft::{Aboard, CraftKind, grampus};
use crate::crew::{At, FIGURE};
use crate::seabed;
use crate::supply::goods::Good;
use crate::ways::facing;
use crate::{BUILD, Event, FIRE, MINE, USE, World};

impl World {
    /// The parts of a base the crew's stores have kits of.
    pub fn kits(&self) -> Vec<Part> {
        (Part::ALL.into_iter())
            .filter(|part| Good::of_part(*part).is_some_and(|good| self.stored(good) > 0))
            .collect()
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
        }
    }

    /// Whether a box of the sea, its middle and half its sides, has anyone or
    /// any craft in it.
    fn busy(&self, middle: Vec3, half: Vec3) -> bool {
        let near = |at: Vec3, radius: f32| {
            let off = at - middle;
            let reach = half.x.max(half.y) + radius;
            off.ground().length() < reach && off.z.abs() < half.z + radius
        };
        let diver = (self.crew.divers.iter())
            .filter(|diver| diver.here())
            .any(|diver| near(self.body(diver.member), FIGURE.radius));
        diver
            || self.crafts.list.iter().any(|craft| match craft.kind {
                CraftKind::Pike | CraftKind::Jetski => near(craft.pos, 10.0),
                CraftKind::Tender | CraftKind::Marlin => near(craft.pos, 30.0),
                CraftKind::Grampus => {
                    grampus::out_of(craft.frame().to_local(middle)) < half.x.max(half.y)
                }
            })
    }

    /// What a builder has in hand, stood where it would go.
    pub fn ghost(&self, member: u8) -> Option<Ghost> {
        let part = self.crew.get(member).build?;
        build::aim(
            &self.crafts.bases,
            part,
            &self.sight(member),
            &self.tuning.base,
            &|middle, half| self.busy(middle, half),
            &seabed::hot,
        )
    }

    /// The piece a builder would take away, and whether they may.
    pub fn pointed(&self, member: u8) -> Option<(usize, u32, Result<(), Why>)> {
        let (base, id) = build::pointed(&self.crafts.bases, &self.sight(member), &self.tuning.base)?;
        let may = build::may_take(&self.crafts.bases[base], id, &|middle, half| self.busy(middle, half));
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
            let first = kits.first().copied().or((!self.crafts.bases.is_empty()).then_some(Part::Room));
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
        if diver.presses(USE) {
            let next = (kits.iter()).find(|kit| **kit > part).or(kits.first()).copied();
            self.crew.get_mut(member).build = Some(next.unwrap_or(part));
        } else if diver.presses(FIRE) {
            let ghost = self.ghost(member).filter(|ghost| ghost.ok.is_ok());
            let good = Good::of_part(part);
            let (Some(ghost), Some(good)) = (ghost, good) else {
                events.push(refused);
                return true;
            };
            if !self.unstore(good) {
                events.push(refused);
                return true;
            }
            let World { crafts, ids, tuning, .. } = self;
            build::place(&mut crafts.bases, &ghost, ids, &tuning.base);
            let at = ghost.middle().into();
            events.push(Event::Vessel(VesselEvent::Built { member, part, at }));
            if self.stored(good) == 0 {
                let next = self.kits().first().copied();
                // With the last kit set their hands are their own again.
                self.crew.get_mut(member).build = next;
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
