//! The jetski in play, and the hook on the boat's crane that she hangs from.
//!
//! How she goes is `src/jetski.rs`. A diver in the water beside her gets
//! astride by `use`, and off her by the same; by the boat's port side it hooks
//! her to the crane, and the rider stands on the deck. From there, or from the
//! water under her, `use` rides her again, and she is let down.

use engine::prelude::*;

use super::VesselEvent;
use crate::craft::dock::{Berth, Host};
use crate::craft::{Craft, CraftKind, Does};
use crate::crew::{At, Prompt};
use crate::{Event, World, boat, jetski};

/// How near a jetski along the water, and how far under it, one gets astride.
const MOUNTS: f32 = 21.0;
const MOUNTS_UNDER: f32 = -16.0;
/// The same for one that hangs over the boat's side, where a ladder is near.
const MOUNTS_HUNG: f32 = 11.0;
/// How near the hook is told of, to who rides her.
const TELLS: f32 = 420.0;

impl World {
    /// The jetski a member rides.
    pub fn rides(&self, member: u8) -> Option<&Craft> {
        let craft = self.crew.get(member).helm().and_then(|id| self.crafts.get(id));
        craft.filter(|craft| craft.kind == CraftKind::Jetski)
    }

    /// Whether nobody is astride a jetski, and she is whole.
    pub(super) fn may_ride(&self, craft: &Craft) -> bool {
        craft.kind == CraftKind::Jetski && craft.whole() && self.crew.pilot(craft.id).is_none()
    }

    /// The nearest jetski a swimmer at `at` can get astride.
    pub(crate) fn ride_near(&self, at: Vec3) -> Option<u32> {
        let far = |craft: &Craft| (craft.pos - at).ground().length();
        (self.crafts.list.iter())
            .filter(|craft| self.may_ride(craft) && at.z > MOUNTS_UNDER)
            .filter(|craft| match craft.docked {
                Some(_) => far(craft) < MOUNTS_HUNG && jetski::may_drop(&self.crafts, craft, self.tick),
                None => far(craft) < MOUNTS,
            })
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|craft| craft.id)
    }

    /// The boat's hook, if nothing hangs from it.
    fn hook_free(&self) -> Option<Berth> {
        let boat = self.crafts.home();
        let free = !self.crafts.taken().contains(&Host::Craft(boat.id));
        free.then(|| jetski::hook(boat, self.tick))
    }

    /// The boat's hook, for a jetski near enough to be hooked now.
    pub(crate) fn hook_near(&self, id: u32) -> Option<Berth> {
        let craft = self.crafts.get(id)?;
        let may = craft.kind == CraftKind::Jetski && craft.whole() && craft.docked.is_none();
        self.hook_free().filter(|hook| may && (hook.drop - craft.pos).ground().length() <= jetski::HOOK_REACH)
    }

    /// Where the hook is, to mark it for who rides a jetski with it free.
    pub(crate) fn free_hook(&self, member: u8) -> Option<Vec3> {
        let craft = self.rides(member)?;
        let hook = self.hook_free()?;
        ((hook.drop - craft.pos).length() < TELLS).then(|| hook.drop + vec3(0.0, 0.0, 10.0))
    }

    /// What `use` does on the boat's deck by the crane: ride the jetski that
    /// hangs there, or hook one that lies by it with nobody on her.
    pub(crate) fn crane_prompt(&self) -> Option<Prompt> {
        let boat = self.crafts.home().id;
        if let Some(craft) = self.crafts.docked_in(boat) {
            let may = self.may_ride(craft) && jetski::may_drop(&self.crafts, craft, self.tick);
            return may.then_some(Prompt::Ride { craft: craft.id });
        }
        let lies = self.crafts.list.iter().find(|craft| self.may_ride(craft) && self.hook_near(craft.id).is_some())?;
        Some(Prompt::Hook { craft: lies.id })
    }

    /// Put a member astride a jetski. One that hangs from the crane is let go.
    pub(super) fn ride(&mut self, member: u8, id: u32, events: &mut Vec<Event>) {
        let from = self.crafts.get(id).and_then(|craft| craft.docked);
        let vel = match from {
            Some(Host::Craft(host)) => self.crafts.get(host).map_or(Vec3::ZERO, |boat| boat.vel),
            _ => Vec3::ZERO,
        };
        let Some(craft) = self.crafts.get_mut(id) else {
            return;
        };
        if craft.docked.take().is_some() {
            craft.vel = vel;
            craft.swing = (Vec3::ZERO, 0.0);
            let undocked = VesselEvent::Undocked { member, craft: id, at: craft.pos.into() };
            events.push(Event::Vessel(undocked));
        }
        let diver = self.crew.get_mut(member);
        diver.at = At::Helm { craft: id };
        diver.pos = jetski::SEAT;
        diver.vel = Vec3::ZERO;
        diver.heading = 0.0;
        diver.tilt = 0.12;
    }

    /// Hook a jetski to the boat's crane. Who rode her stands by it on deck.
    pub(super) fn hook(&mut self, member: u8, id: u32, events: &mut Vec<Event>) {
        let tick = self.tick;
        let (hook, boat) = (self.hook_near(id), self.crafts.home().id);
        let Some((hook, craft)) = hook.zip(self.crafts.get_mut(id)) else {
            return;
        };
        jetski::take(craft, &hook, tick);
        events.push(Event::Vessel(VesselEvent::Docked { member, craft: id, at: hook.hang.into() }));
        let stands = boat::STATIONS.iter().find(|station| station.does == Does::Crane);
        let diver = self.crew.get_mut(member);
        if let Some(stands) = stands.filter(|_| diver.at == At::Helm { craft: id }) {
            diver.at = At::Deck { craft: boat };
            diver.pos = stands.to;
            diver.vel = Vec3::ZERO;
            // To the side she hangs over.
            diver.heading = -std::f32::consts::FRAC_PI_2;
            diver.tilt = 0.0;
        }
    }

    /// Member 1 astride a jetski on the water beside the boat, with nothing
    /// ahead of her.
    pub(crate) fn stage_jetski(&mut self) {
        let boat = self.crafts.home();
        let at = boat.frame().to_world(vec3(20.0, -62.0, 0.0)).ground().at_height(0.0);
        let id = self.add_craft(CraftKind::Jetski, at, boat.heading);
        self.ride(1, id, &mut Vec::new());
    }
}
