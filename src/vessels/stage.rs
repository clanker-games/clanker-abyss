//! The scenarios that start in the large sub, in a base, in a small sub afloat and at the second reef.

use engine::prelude::*;

use crate::World;
use crate::base::build::{self, Sight};
use crate::base::parts::Part;
use crate::craft::deck::Frame;
use crate::craft::dock::{self, Host};
use crate::craft::fit::Fitting;
use crate::craft::{CraftKind, drive, grampus};
use crate::crew::At;
use crate::heights::{ATOLL, LIGHT_ISLE, RING};
use crate::{boat, seabed, sub};
use crate::supply::goods::Good;
use crate::ways::wrapped;

/// Places round `from`, nearest first: rings a hundred units apart, out to a
/// thousand and more.
fn rings(from: Vec2) -> impl Iterator<Item = Vec2> {
    (2..16).flat_map(move |ring| {
        (0..16).map(move |way| {
            from + Vec2::from_angle(way as f32 * std::f32::consts::TAU / 16.0) * (ring as f32 * 90.0)
        })
    })
}

impl World {
    /// Water near the boat the large sub fits in, clear of the floor by as
    /// much again as she is deep, and lies level in.
    pub fn open_water(&self) -> Option<Vec3> {
        let boat = self.crafts.home().pos.ground();
        rings(boat).find_map(|at| {
            let pos = at.at_height(-(self.tuning.vessels.drive.draught + 50.0));
            let clear = [0.0, 1.0, 2.0, 3.0].into_iter().all(|heading| {
                [0.0, -60.0].into_iter().all(|down| {
                    let frame = Frame::new(pos + vec3(0.0, 0.0, down), heading);
                    drive::touching(&frame, &grampus::BALLS, &self.tuning.vessels.drive).is_none()
                })
            });
            clear.then_some(pos)
        })
    }

    /// Member 1 on the boat's deck under the shore at the edge of the map: she lies at the
    /// nearest place to where she starts that is close in, her bow to the land.
    pub(crate) fn stage_shore(&mut self) {
        let from = self.crafts.home().pos.ground();
        let close_in = |at: &Vec2| (380.0..460.0).contains(&crate::heights::from_shore(f64::from(at.x), f64::from(at.y)));
        let heading = |at: Vec2| {
            let inland = |way: &Vec2| crate::heights::from_shore(f64::from(at.x + way.x * 200.0), f64::from(at.y + way.y * 200.0));
            let ways = (0..16).map(|way| Vec2::from_angle(way as f32 * std::f32::consts::TAU / 16.0));
            ways.min_by(|a, b| inland(a).total_cmp(&inland(b))).map_or(0.0, |way| crate::ways::wrapped(way.angle()))
        };
        let found = (1..60)
            .flat_map(|ring| (0..32).map(move |way| Vec2::from_angle(way as f32 * std::f32::consts::TAU / 32.0) * (ring as f32 * 50.0)))
            .map(|off| from + off)
            .find(|at| close_in(at) && !boat::aground(at.at_height(0.0), heading(*at)));
        let at = found.expect("the boat floats by the shore");
        let id = self.crafts.home().id;
        if let Some(boat) = self.crafts.get_mut(id) {
            (boat.pos, boat.heading) = (at.at_height(boat.pos.z), heading(at));
        }
        self.crew.get_mut(1).heading = 0.0;
    }

    /// Member 1 in a small sub that floats: at the nearest deep water that is out of
    /// the boat's way, with nothing ahead of it.
    pub(crate) fn stage_afloat(&mut self) {
        let boat = self.crafts.home().pos.ground();
        let radius = self.tuning.sub.radius;
        let found = rings(boat).map(|at| (at, (at - boat).normalized())).find(|&(at, away)| {
            (at - boat).length() >= 200.0
                && seabed::floor_height(at.x, at.y) < -60.0
                && (0..=6).all(|part| !sub::stopped((at + away * (part as f32 * 10.0)).at_height(sub::AFLOAT), radius))
        });
        let (at, away) = found.expect("the sea has deep water near the boat");
        let id = self.add_craft(CraftKind::Pike, at.at_height(sub::AFLOAT), trig::atan2(away.y, away.x));
        let diver = self.crew.get_mut(1);
        diver.at = At::Helm { craft: id };
        diver.pos = Vec3::ZERO;
    }

    /// Member 1 on the boat in the lagoon of the second reef, the lighthouse off her bow.
    pub(crate) fn stage_lantern(&mut self) {
        let light = LIGHT_ISLE;
        let there = |at: Vec2| trig::atan2(light.y - at.y, light.x - at.x) + 0.4;
        let found = rings(light).filter(|at| (*at - ATOLL).length() < RING * 0.8).find(|&at| {
            let round = |n: u32| there(at) + n as f32 * std::f32::consts::FRAC_PI_4;
            !(0..8).any(|n| boat::aground(at.at_height(0.0), round(n)))
        });
        let at = found.expect("the lagoon has water the boat turns in");
        let id = self.crafts.home().id;
        if let Some(boat) = self.crafts.get_mut(id) {
            boat.pos = at.at_height(boat.pos.z);
            boat.heading = wrapped(there(at));
        }
        self.explore();
    }

    /// Member 1 on the boat's deck by the davit, a small sub hanging from it and a
    /// jetski from the crane on the other side.
    pub(crate) fn stage_davit(&mut self) {
        for (kind, crane) in [(CraftKind::Pike, &dock::PIKE), (CraftKind::Jetski, &dock::JETSKI)] {
            let berth = dock::crane_berth(self.crafts.home(), crane, self.tick);
            let id = self.add_craft(kind, berth.hang, berth.heading);
            if let Some(craft) = self.crafts.get_mut(id) {
                craft.docked = Some(berth.host);
            }
        }
        self.stand_by_the_davit(1);
    }

    /// Member 1 at the helm of a large sub fitted for work, a small sub in her
    /// bay.
    pub(crate) fn stage_grampus(&mut self) {
        let at = self.open_water().expect("the sea has open water near the boat");
        let id = self.add_craft(CraftKind::Grampus, at, 0.0);
        self.refit(id, |fits| {
            for (slot, fitting) in [
                (0, Fitting::PlatingI),
                (4, Fitting::Sonar),
                (5, Fitting::Tubes),
                (6, Fitting::ArcRing),
                (9, Fitting::Workshop),
                (10, Fitting::Medbay),
                (11, Fitting::DockingBay),
            ] {
                fits.put(slot, fitting).expect("each goes in its slot");
            }
        });
        let sub = self.add_craft(CraftKind::Pike, at, 0.0);
        let racks = self.crafts.get(id).map_or(0, |craft| craft.stats(&self.tuning).torpedoes);
        for craft in &mut self.crafts.list {
            if craft.id == id {
                craft.torpedoes = racks;
            } else if craft.id == sub {
                craft.docked = Some(Host::Craft(id));
                craft.pos = at + grampus::BAY_HANG;
            }
        }
        let diver = self.crew.get_mut(1);
        diver.at = At::Helm { craft: id };
        diver.pos = grampus::STATIONS[0].feet;
        diver.heading = 0.0;
        diver.tilt = 0.05;
    }

    /// Member 1 in a base of a few rooms, and a kit or two of every part in
    /// the stores.
    pub(crate) fn stage_base(&mut self) {
        let boat = self.crafts.home().pos.ground();
        let nobody = |_: Vec3, _: Vec3| false;
        let tuning = self.tuning.base.clone();
        let deep = |at: &Vec2| (-300.0..-80.0).contains(&seabed::floor_height(at.x, at.y));
        let parts = [
            (Part::Foundation, [0, 0, -1], 0),
            (Part::Room, [0, 0, 0], 0),
            (Part::Hatch, [0, 0, 0], 2),
            (Part::Tube, [1, 0, 0], 0),
            (Part::Room, [2, 0, 0], 0),
            (Part::Window, [2, 0, 0], 0),
            (Part::Bunk, [2, 0, 0], 1),
            (Part::Fabricator, [0, 0, 0], 0),
            (Part::Locker, [0, 0, 0], 3),
            (Part::Turbine, [1, 1, 0], 0),
            (Part::Brace, [0, 0, 0], 1),
            (Part::Sentry, [1, -1, 0], 0),
        ];
        // The first level ground that takes all of it.
        let built = rings(boat).filter(deep).find_map(|at| {
            let mut ids = self.ids.clone();
            let mut bases = Vec::new();
            let eye = at.at_height(seabed::floor_height(at.x, at.y) + 60.0);
            let sight = Sight { eye, way: crate::ways::unit(vec3(0.02, 0.0, -1.0)), room: None };
            let first = build::aim(&bases, Part::Foundation, &sight, &tuning, &nobody, &seabed::hot)?;
            for (part, cell, side) in parts {
                // The first platform is the lattice's own level.
                let cell = [cell[0], cell[1], cell[2] + 1];
                let ghost = build::Ghost {
                    base: bases.first().map(|base: &crate::base::Base| base.id),
                    part,
                    cell,
                    side,
                    ..first.clone()
                };
                build::may_place(bases.first(), &ghost, &tuning, &nobody, &seabed::hot).ok()?;
                build::place(&mut bases, &ghost, &mut ids, &tuning);
            }
            Some((bases, ids))
        });
        let (bases, ids) = built.expect("the sea has level ground near the boat");
        let id = bases[0].id;
        self.ids = ids;
        self.crafts.bases = bases;
        for part in Part::ALL {
            if let Some(good) = Good::of_part(part) {
                self.store_good(good);
                self.store_good(good);
            }
        }
        let diver = self.crew.get_mut(1);
        diver.at = At::Deck { craft: id };
        diver.pos = crate::base::cell_at([0, 0, 1]);
        diver.heading = 0.0;
        diver.tilt = 0.0;
    }
}
