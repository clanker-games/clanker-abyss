//! The boat's davit, the crane a small sub hangs from, in play.
//!
//! How it is drawn up and let down is `src/craft/dock.rs`. A pilot who brings their
//! sub under it docks it with `use`, as in a bay, and stands on the deck by it. From
//! there `use` boards it as it hangs, and the crane lets it down with them; or lifts
//! one that lies under it with nobody in it.

use engine::prelude::*;

use super::VesselEvent;
use crate::craft::dock::{self, Berth};
use crate::craft::{Craft, CraftKind, Crafts, Does};
use crate::crew::{At, Prompt};
use crate::{Event, World, boat, sub};

/// How far under its place a small sub is that is still being drawn up, and not boarded:
/// of two who press to lift it, the second would find themself in it, on its way down.
const DRAWN_UP: f32 = -4.0;

impl World {
    /// Whether a small sub hangs from the boat's crane, drawn up, whole and with nobody
    /// in it, and there is water under it to be let down on.
    fn may_let_down(&self, craft: &Craft) -> bool {
        craft.whole() && craft.swing.0.z > DRAWN_UP && self.crew.pilot(craft.id).is_none() && self.lets_down(craft)
    }

    /// Whether a member stands by the davit and may not board the small sub that hangs
    /// there, for there is no water under it.
    pub(crate) fn kept_up_for(&self, member: u8) -> bool {
        let Some(home) = self.crafts.tender() else {
            return false;
        };
        let diver = self.crew.get(member);
        let by_it = diver.at == (At::Deck { craft: home.id })
            && home.station_near(diver.pos).is_some_and(|station| station.does == Does::Davit);
        by_it
            && self.crafts.docked_in(home.id).is_some_and(|craft| {
                craft.whole() && self.crew.pilot(craft.id).is_none() && !self.lets_down(craft)
            })
    }

    /// Whether there is water under the crane for the small sub that hangs from it.
    pub(crate) fn lets_down(&self, craft: &Craft) -> bool {
        self.crafts.berth_of(craft, self.tick).is_some_and(|berth| self.has_room(&berth))
    }

    /// Whether a small sub has room in a berth: in a bay or a pool that is for the
    /// ground under it to say as it is let go, and under the crane for the land and
    /// the hulls there.
    pub(super) fn has_room(&self, berth: &Berth) -> bool {
        let walls = |at: Vec3, radius: f32| self.crafts.walls(at, radius, self.tick);
        !berth.crane || dock::is_clear(berth, self.tuning.sub.radius, walls)
    }

    /// What `use` does on the boat's deck by the davit: board the sub that hangs there,
    /// or lift one out of the water that lies by it with nobody in it.
    pub(crate) fn davit_prompt(&self) -> Option<Prompt> {
        if let Some(craft) = self.crafts.docked_in(self.crafts.tender()?.id) {
            return self.may_let_down(craft).then_some(Prompt::Board { craft: craft.id });
        }
        let lies = self.crafts.list.iter().find(|craft| {
            craft.kind == CraftKind::Pike
                && self.crew.pilot(craft.id).is_none()
                && self.dock_near(craft.id).is_some_and(|berth| berth.crane)
        })?;
        Some(Prompt::Lift { craft: lies.id })
    }

    /// Take a small sub on the boat's crane. Who was in it stands by it on deck.
    pub(super) fn lift(&mut self, member: u8, id: u32, berth: &Berth, events: &mut Vec<Event>) {
        let tick = self.tick;
        let Some(craft) = self.crafts.get_mut(id) else {
            return;
        };
        let at = craft.pos.into();
        dock::take(craft, berth, tick);
        events.push(Event::Vessel(VesselEvent::Docked { member, craft: id, at }));
        if self.crew.get(member).at == (At::Helm { craft: id }) {
            self.stand_by_the_davit(member);
        }
    }

    /// Stand a diver on the boat's deck by the davit, looking over the side at what
    /// hangs there.
    pub(crate) fn stand_by_the_davit(&mut self, member: u8) {
        let boat = self.crafts.home().id;
        let stands = boat::STATIONS.iter().find(|station| station.does == Does::Davit);
        let diver = self.crew.get_mut(member);
        diver.at = At::Deck { craft: boat };
        diver.pos = stands.map_or(diver.pos, |station| station.to);
        diver.vel = Vec3::ZERO;
        diver.heading = std::f32::consts::FRAC_PI_2;
        diver.tilt = 0.0;
    }
}

impl Crafts {
    /// Whether a craft is a small sub on the boat's crane.
    pub(crate) fn hangs(&self, craft: &Craft) -> bool {
        craft.kind == CraftKind::Pike && self.on_crane(craft).is_some()
    }

    /// Whether an eye at `at` is in the small sub that hangs from the boat's crane: it
    /// is by the deck, and one who stands there is seen from no farther than it.
    pub(crate) fn in_a_hung_sub(&self, at: Vec3, round: f32, tick: u32) -> bool {
        self.list.iter().filter(|craft| self.hangs(craft)).any(|craft| {
            let off = craft.pose(tick).to_local(at);
            let half = sub::SHAPE + vec3(round, round, round);
            off.x.abs() < half.x && off.y.abs() < half.y && off.z.abs() < half.z
        })
    }
}
