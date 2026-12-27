//! The scenarios that start in the large sub, in a base and in a small sub afloat.

use engine::prelude::*;

use crate::World;
use crate::base::build::{self, Sight};
use crate::base::parts::Part;
use crate::craft::deck::Frame;
use crate::craft::dock::{self, Host};
use crate::craft::fit::Fitting;
use crate::craft::{CraftKind, drive, grampus};
use crate::mining::Node;
use crate::seabed::Ore;
use crate::crew::At;
use crate::{seabed, sub, walker};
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
        let suit = self.add_craft(CraftKind::Walker, at, 0.0);
        let racks = self.crafts.get(id).map_or(0, |craft| craft.stats(&self.tuning).torpedoes);
        for craft in &mut self.crafts.list {
            if craft.id == id {
                craft.torpedoes = racks;
            } else if craft.id == sub {
                craft.docked = Some(Host::Craft(id));
                craft.pos = at + grampus::BAY_HANG;
            } else if craft.id == suit {
                craft.docked = Some(Host::Craft(id));
                craft.pos = at + grampus::CRADLE_HANG;
                craft.heading = -std::f32::consts::FRAC_PI_2;
                walker::berthed(craft);
            }
        }
        let diver = self.crew.get_mut(1);
        diver.at = At::Helm { craft: id };
        diver.pos = grampus::STATIONS[0].feet;
        diver.heading = 0.0;
        diver.tilt = 0.05;
    }

    /// Member 1 in a walking suit on the sea floor, a few strides from a node of cobalt
    /// and well away from the boat.
    pub(crate) fn stage_walker(&mut self) {
        let boat = self.crafts.home().pos.ground();
        let away = self.tuning.boat.safe + 120.0;
        let floor = |at: Vec2| seabed::floor_height(at.x, at.y);
        let far = |at: Vec2| (at - boat).length();
        let mut nodes: Vec<Vec3> = (0..seabed::all_spots().len() as u32)
            .map(Node::whole)
            .filter(|node| node.is_cut() && node.ore() == Ore::Cobalt && far(node.pos().ground()) > away)
            .map(|node| node.heart())
            .collect();
        nodes.sort_by(|a, b| far(a.ground()).total_cmp(&far(b.ground())));
        // Where it has level ground to stand on and nothing between them.
        let found = nodes.into_iter().find_map(|heart| {
            (0..16).find_map(|way| {
                let out = Vec2::from_angle(way as f32 * std::f32::consts::TAU / 16.0);
                let level = (0..=13).all(|part| {
                    let at = heart.ground() + out * (20.0 + part as f32 * 10.0);
                    let on = at.at_height(floor(at) + walker::STANDS);
                    seabed::roof(at.x, at.y).is_none() && (floor(at) - floor(heart.ground())).abs() < 7.0 + part as f32 && [0.0, 26.0, 52.0].into_iter().all(|up| !seabed::solid(on + vec3(0.0, 0.0, up), walker::ROUND + up * 0.2)) && on.z < walker::TOP
                });
                let at = heart.ground() + out * 62.0;
                level.then(|| (at.at_height(floor(at) + walker::STANDS), heart))
            })
        });
        let (at, heart) = found.expect("a node of cobalt has level ground by it");
        let (heading, tilt) = crate::ways::heading_tilt(heart - at);
        let id = self.add_craft(CraftKind::Walker, at, heading);
        if let Some(craft) = self.crafts.get_mut(id) {
            craft.tilt = tilt;
        }
        let diver = self.crew.get_mut(1);
        diver.at = At::Helm { craft: id };
        diver.pos = Vec3::ZERO;
        // Nothing starts on top of it.
        self.tend(true);
        let keep = self.tuning.life.lose * 0.5;
        self.life.creatures.retain(|creature| (creature.pos - at).length() > keep);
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
