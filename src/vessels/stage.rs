//! The scenarios that start in the large sub, in a base and in a small sub afloat.

use engine::prelude::*;

use crate::World;
use crate::base::build::{self, Sight};
use crate::base::parts::Part;
use crate::craft::deck::Frame;
use crate::craft::dock::{self, Host};
use crate::craft::fit::Fitting;
use crate::craft::{CraftKind, drive, grampus};
use crate::crew::At;
use crate::{seabed, sub};
use crate::supply::goods::Good;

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
        let deep = |at: &Vec2| (-300.0..-80.0).contains(&seabed::floor_height(at.x, at.y));
        // The first level ground that takes all of it.
        let id = self.build_whole(rings(boat).filter(deep), 0, &SMALL_BASE);
        let diver = self.crew.get_mut(1);
        diver.at = At::Deck { craft: id };
        diver.pos = crate::base::cell_at([0, 0, 1]);
        diver.heading = 0.0;
        diver.tilt = 0.0;
    }

    /// Member 1 in the water by a base of rooms on rooms, set high over the ground, with
    /// all to build on.
    pub(crate) fn stage_tower(&mut self) {
        let boat = self.crafts.home().pos.ground();
        let deep = |at: &Vec2| (-230.0..-150.0).contains(&seabed::floor_height(at.x, at.y));
        let id = self.build_whole(rings(boat).filter(deep), 6, &TOWER);
        let at = self.crafts.bases.iter().find(|base| base.id == id).expect("it was built").frame.to_world(crate::base::cell_at([1, 0, 1]));
        self.member_by(at, 170.0);
    }

    /// Member 1 in the water by the rig of a base on the copper field, which is at
    /// work, with sentries by it.
    pub(crate) fn stage_rig(&mut self) {
        let site = &crate::sites::SITES[0];
        let toward = (site.field - site.ground).normalized();
        let near = (0..12).map(move |n| site.ground + toward * (110.0 - n as f32 * 12.0));
        let mut parts = SMALL_BASE.to_vec();
        parts.extend([
            (Part::Turbine, [2, 1, 0], 0),
            (Part::Turbine, [1, 2, 0], 0),
            (Part::Cells, [2, 0, 0], 2),
            (Part::Rig, [0, -1, 0], 0),
            (Part::Sentry, [0, 1, 0], 0),
            (Part::Sentry, [-1, -1, 0], 0),
        ]);
        let id = self.build_whole(near, 0, &parts);
        let mut events = Vec::new();
        self.step_works(&mut events);
        if let Some(base) = self.crafts.base_mut(id) {
            base.hull.power = 200.0;
        }
        let drill = self.crafts.works.drills.first_mut().expect("the base has a rig");
        drill.on = true;
        let at = drill.at;
        self.member_by(at + vec3(0.0, 0.0, 14.0), 70.0);
    }

    /// Member 1 in the water by an extractor that is at work on the reef's edge, with a
    /// turret by it, the first wave a few seconds off.
    pub(crate) fn stage_extract(&mut self) {
        let boat = self.crafts.home().pos;
        let away = self.tuning.boat.safe + 160.0;
        let mut nodes: Vec<Vec3> = (self.mining.near(boat.ground(), 1600.0))
            .filter(|node| node.is_cut() && node.ore() == crate::seabed::Ore::Copper)
            .map(|node| node.pos())
            .filter(|at| (*at - boat).length() > away && at.z < -70.0)
            .collect();
        nodes.sort_by(|a, b| (*a - boat).length().total_cmp(&(*b - boat).length()));
        let nobody = |_: Vec3, _: Vec3| false;
        for at in nodes {
            let look = |to: Vec3| {
                let eye = to + vec3(-40.0, 4.0, 40.0);
                Sight { eye, way: crate::ways::unit(to - eye), room: None, lift: 0 }
            };
            let Some(first) = self.aim_works(Part::Extractor, &look(at + vec3(0.0, 0.0, 9.0)), &nobody).filter(|ghost| ghost.ok.is_ok()) else {
                continue;
            };
            let gun = (0..8).find_map(|way| {
                let off = Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_4) * 34.0;
                let to = (at.ground() + off).at_height(seabed::floor_height(at.x + off.x, at.y + off.y));
                self.aim_works(Part::Turret, &look(to), &nobody).filter(|ghost| ghost.ok.is_ok())
            });
            let Some(gun) = gun else {
                continue;
            };
            self.place_works(&first);
            self.place_works(&gun);
            let first = self.tuning.works.first;
            let drill = &mut self.crafts.works.drills[0];
            (drill.on, drill.hum) = (true, first.saturating_sub(480));
            for _ in 0..9 {
                drill.held.add(Good::Copper, 1);
            }
            self.member_by(at + vec3(0.0, 0.0, 16.0), 62.0);
            return;
        }
        panic!("the reef has no copper that takes an extractor and a turret");
    }

    /// Put member 1 in open water so far from a place, looking at it, with the gear of
    /// the first two tiers and what they need to build.
    fn member_by(&mut self, at: Vec3, far: f32) {
        self.stock_up();
        for part in [Part::Extractor, Part::Turret, Part::Rig] {
            if let Some(good) = Good::of_part(part) {
                self.supply.stores.add(good, 4);
            }
        }
        let place = (0..16).map(|way| at + Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_8).at_height(0.25) * far);
        let place = place.into_iter().find(|to| !self.stops_diver(*to) && !seabed::floor_between(*to, at));
        let pos = place.unwrap_or(at + vec3(0.0, 0.0, far));
        let (heading, tilt) = crate::ways::heading_tilt(at - pos);
        let diver = self.crew.get_mut(1);
        diver.at = At::Water;
        (diver.pos, diver.vel, diver.heading, diver.tilt) = (pos, Vec3::ZERO, heading, tilt);
        diver.air = diver.gear(&self.tuning).air;
    }

    /// Build all of a base at the first of some places that takes it, its first piece
    /// so many metres over the ground, and put a kit or
    /// two of every part in the stores. Its id.
    fn build_whole(&mut self, mut places: impl Iterator<Item = Vec2>, lift: u8, parts: &[(Part, [i8; 3], u8)]) -> u32 {
        let nobody = |_: Vec3, _: Vec3| false;
        let tuning = self.tuning.base.clone();
        let built = places.find_map(|at| {
            let mut ids = self.ids.clone();
            let mut bases = Vec::new();
            let eye = at.at_height(seabed::floor_height(at.x, at.y) + 60.0);
            let sight = Sight { eye, way: crate::ways::unit(vec3(0.02, 0.0, -1.0)), room: None, lift };
            let first = build::aim(&bases, Part::Foundation, &sight, &tuning, &nobody, &seabed::hot)?;
            for &(part, cell, side) in parts {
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
        let (bases, ids) = built.expect("the sea has level ground for the base");
        let id = bases[0].id;
        self.ids = ids;
        self.crafts.bases = bases;
        for part in Part::ALL {
            if let Some(good) = Good::of_part(part) {
                self.store_good(good);
                self.store_good(good);
            }
        }
        id
    }
}

/// A first base of three rooms, with what makes it live.
const SMALL_BASE: [(Part, [i8; 3], u8); 12] = [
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

/// A base of rooms on rooms.
const TOWER: [(Part, [i8; 3], u8); 12] = [
    (Part::Foundation, [0, 0, -1], 0),
    (Part::Foundation, [1, 0, -1], 0),
    (Part::Room, [0, 0, 0], 0),
    (Part::Hatch, [0, 0, 0], 2),
    (Part::Room, [1, 0, 0], 0),
    (Part::Window, [1, 0, 0], 0),
    (Part::Room, [0, 0, 1], 0),
    (Part::Window, [0, 0, 1], 2),
    (Part::Dome, [0, 0, 2], 0),
    (Part::Lamp, [1, 0, 1], 0),
    (Part::Turbine, [0, 1, 0], 0),
    (Part::Fabricator, [0, 0, 0], 3),
];
