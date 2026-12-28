//! The scenarios that start in the large sub, in a base, in a small sub afloat and at the second reef.

use engine::prelude::*;

use crate::World;
use crate::base::build::{self, Sight};
use crate::base::parts::Part;
use crate::craft::deck::Frame;
use crate::craft::dock::{self, Host};
use crate::craft::fit::Fitting;
use crate::craft::hull::Of;
use crate::craft::station::Post;
use crate::craft::{CraftKind, drive, grampus};
use crate::mining::Node;
use crate::seabed::Ore;
use crate::crew::At;
use crate::heights::{ATOLL, LIGHT_ISLE, RING};
use crate::life::Kind;
use crate::supply::contracts::CONTRACTS;
use crate::{boat, seabed, sub, walker};
use crate::supply::goods::Good;
use crate::ways::{facing, wrapped};

/// Places round `from`, nearest first: rings a hundred units apart, out to a
/// thousand and more.
fn rings(from: Vec2) -> impl Iterator<Item = Vec2> {
    rings_to(from, 16)
}

/// The same as far out as that many rings.
fn rings_to(from: Vec2, last: u32) -> impl Iterator<Item = Vec2> {
    (2..last).flat_map(move |ring| {
        (0..16).map(move |way| {
            from + Vec2::from_angle(way as f32 * std::f32::consts::TAU / 16.0) * (ring as f32 * 90.0)
        })
    })
}

impl World {
    /// Water near the boat the large sub fits in, clear of the floor by as
    /// much again as she is deep, and lies level in.
    pub fn open_water(&self) -> Option<Vec3> {
        self.open_water_past(0.0)
    }

    /// The same no nearer the boat than this.
    fn open_water_past(&self, least: f32) -> Option<Vec3> {
        self.open_water_at(least, 16, self.tuning.vessels.drive.draught + 50.0)
    }

    /// And within so many rings, with her middle so deep.
    fn open_water_at(&self, least: f32, rings: u32, deep: f32) -> Option<Vec3> {
        let boat = self.crafts.home().pos.ground();
        rings_to(boat, rings).filter(|at| (*at - boat).length() >= least).find_map(|at| {
            let pos = at.at_height(-deep);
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

    /// A MARLIN for member 1, chum in the stores: `marlin`, beside the boat they stand
    /// on; `fishing`, with them on her deck, out where nothing keeps the hunters off;
    /// `giant`, there over deep water, maws' hearts in the stores.
    pub(crate) fn stage_marlin(&mut self, name: &str) {
        let boat = self.crafts.home().pos.ground();
        for (good, count) in [(Good::Biogel, 30), (Good::Torpedo, 24), (Good::Bait, u32::from(name == "giant") * 2)] {
            self.supply.stores.add(good, count);
        }
        let (from, deep) = match name {
            "marlin" => (0.0, 40.0),
            "fishing" => (self.tuning.boat.safe + 260.0, 180.0),
            _ => (self.tuning.boat.safe + 260.0, 420.0),
        };
        // Room for her to turn, and water that is so deep all round.
        let found = (2..80).flat_map(|ring| (0..16).map(move |way| (ring, way))).find_map(|(ring, way)| {
            let at = boat + Vec2::from_angle(way as f32 * std::f32::consts::TAU / 16.0) * (ring as f32 * 60.0);
            let round = |far: f32| (0..8).map(move |n| at + Vec2::from_angle(n as f32 * std::f32::consts::TAU / 8.0) * far);
            let clear = round(90.0).chain(round(40.0)).chain([at]).all(|at| {
                seabed::floor_height(at.x, at.y) < -deep && !seabed::solid(at.at_height(-8.0), 12.0)
            });
            ((at - boat).length() >= from.max(150.0) && clear).then_some(at)
        });
        let at = found.expect("the sea has such water");
        let id = self.add_craft(CraftKind::Marlin, at.at_height(0.0), -std::f32::consts::FRAC_PI_2);
        if name != "marlin" {
            let diver = self.crew.get_mut(1);
            diver.at = At::Deck { craft: id };
            diver.pos = vec3(-34.0, 0.0, crate::marlin::DECK);
            diver.heading = std::f32::consts::PI;
            diver.tilt = 0.1;
        }
    }

    /// Member 1 in the ball under a MARLIN, torpedo tubes on it, the call out and
    /// the first wave of a hunt about to come.
    pub(crate) fn stage_ball(&mut self) {
        self.stage_marlin("fishing");
        let Some(id) = self.crew.get(1).aboard() else { return };
        self.refit(id, |fits| fits.put(3, Fitting::Tubes).expect("they go in her first weapon slot"));
        let numbers = self.tuning.marlin.hunt.clone();
        let racks = self.crafts.get(id).map_or(0, |craft| craft.stats(&self.tuning).tubes);
        if let Some(rig) = self.crafts.get_mut(id).and_then(|craft| craft.rig.as_mut()) {
            rig.put_on(crate::hunt::Load::Chum, &numbers);
            (rig.out, rig.tubes, rig.drop) = (60.0, racks, crate::marlin::BALL_DOWN);
        }
        self.take_mount(1, id, crate::marlin::BALL);
    }

    /// Member 1 in a walking suit with a launcher on its shoulder, and what hunts there
    /// on its way.
    pub(crate) fn stage_launcher(&mut self) {
        self.stage_walker();
        let Some(id) = self.crew.get(1).helm() else { return };
        self.refit(id, |fits| fits.put(4, Fitting::Launcher).expect("it goes in its weapon slot"));
        let Some(craft) = self.crafts.get_mut(id) else { return };
        craft.torpedoes = self.tuning.vessels.stats(&craft.fits).torpedoes;
        // From the way that is open, which it looks at.
        craft.heading = crate::ways::wrapped(craft.heading + std::f32::consts::PI);
        craft.tilt = -0.1;
        let (at, heading) = (craft.pos, craft.heading);
        let way = facing(heading, 0.0);
        for (kind, along, side, up) in [(Kind::Lancer, 230.0, 40.0, 40.0), (Kind::Lancer, 260.0, -50.0, 60.0), (Kind::Shark, 290.0, 0.0, 50.0)] {
            self.loose_near(kind, at + way * along + crate::ways::aside(heading) * side + vec3(0.0, 0.0, up));
        }
        self.life.alert(at, 400.0);
    }

    /// Member 1 at the helm of a large sub fitted for work, a small sub in her
    /// bay.
    pub(crate) fn stage_grampus(&mut self) {
        let at = self.open_water().expect("the sea has open water near the boat");
        self.stage_grampus_at(at);
    }

    /// The same away from the boat, where things hunt, with a pack of lancers that
    /// comes at her from both sides: what her arc ring is for.
    pub(crate) fn stage_ring(&mut self) {
        let least = self.tuning.boat.safe + 350.0;
        let at = self.open_water_past(least).expect("the sea has open water off the boat");
        self.stage_grampus_at(at);
        self.tend(true);
        self.life.creatures.retain(|creature| (creature.pos - at).length() > 700.0);
        for (along, side) in [(-110.0, 210.0), (0.0, -230.0), (90.0, 250.0), (130.0, -200.0), (-60.0, -260.0)] {
            self.loose_near(Kind::Lancer, at + vec3(along, side, -20.0));
        }
        self.life.alert(at, 500.0);
    }

    /// Member 1 at the guns of a large sub with water over her and under her, and hunters
    /// in both: what the gunner's two views are for.
    pub(crate) fn stage_gunner(&mut self) {
        let at = self.stage_deep_grampus();
        self.tend(true);
        self.life.creatures.retain(|creature| (creature.pos - at).length() > 700.0);
        for (along, side, up) in [(150.0, 170.0, 120.0), (60.0, -210.0, 100.0), (180.0, 60.0, -130.0), (110.0, -140.0, -150.0), (20.0, 190.0, -120.0)] {
            self.loose_near(Kind::Lancer, at + vec3(along, side, up));
        }
        self.life.alert(at, 500.0);
        let diver = self.crew.get_mut(1);
        if let At::Helm { craft } = diver.at {
            (diver.at, diver.heading, diver.tilt) = (At::Guns { craft }, 0.0, 0.05);
        }
        let guns = grampus::STATIONS.iter().find(|station| station.post == Post::Guns);
        diver.pos = guns.map_or(diver.pos, |station| station.feet);
    }

    /// Member 1 in the command room by the ladder to her top hatch, two holes in her and
    /// her hull at a third, with the self-repair fitted where the medbay was.
    pub(crate) fn stage_mender(&mut self) {
        self.stage_deep_grampus();
        let Some(id) = self.crew.get(1).aboard() else { return };
        self.refit(id, |fits| fits.put(10, Fitting::SelfRepair).expect("it goes in its slot"));
        let World { tuning, crafts, ids, .. } = self;
        let Some(craft) = crafts.get_mut(id) else { return };
        let stats = craft.stats(tuning);
        let deck = grampus::deck(true);
        let of = Of { deck: &deck, stats: &stats, tuning: &tuning.vessels.hull };
        for at in [vec3(70.0, 40.0, 8.0), vec3(-60.0, -40.0, -10.0)] {
            craft.hull.hit(tuning.vessels.hull.breach_every, at, of, ids, &mut Vec::new());
        }
        craft.hull.points = stats.hull / 3;
        // The one in this room where its wall is bare, to be seen.
        if let Some(breach) = craft.hull.breaches.first_mut() {
            breach.at = vec3(76.0, 26.0, grampus::UPPER + 9.0);
        }
        let diver = self.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Deck { craft: id }, vec3(109.0, -4.0, grampus::UPPER));
        (diver.heading, diver.tilt) = (2.65, 0.0);
    }

    /// Member 1 at the helm of a large sub half way down in deep water, away from the
    /// boat. Where she is.
    fn stage_deep_grampus(&mut self) -> Vec3 {
        let least = self.tuning.boat.safe + 350.0;
        let at = self.open_water_at(least, 60, 190.0).expect("the sea has deep water off the boat");
        self.stage_grampus_at(at);
        at
    }

    /// Member 1 in a PIKE in open water off the boat, armed with all there is, a pack
    /// of hunters coming, and what a diver throws and shoots on them.
    pub(crate) fn stage_fight(&mut self) {
        let least = self.tuning.boat.safe + 350.0;
        let at = self.open_water_past(least).expect("the sea has open water off the boat");
        let id = self.add_craft(CraftKind::Pike, at, 0.0);
        self.crew.get_mut(1).at = At::Helm { craft: id };
        self.crew.get_mut(1).pos = Vec3::ZERO;
        self.tend(true);
        self.life.creatures.retain(|creature| (creature.pos - at).length() > 700.0);
        self.refit(id, |fits| {
            for (slot, fitting) in [(0, Fitting::PikePlating), (5, Fitting::RivetGun), (7, Fitting::Warheads)] {
                fits.put(slot, fitting).expect("each goes in its slot");
            }
        });
        self.outfit(1, "dusk");
        let kit = &mut self.crew.get_mut(1).kit;
        kit.worn.wear(Good::BrimstoneGun);
        kit.worn.wear(Good::CargoHarness);
        for (good, count) in [(Good::NoiseMaker, 5), (Good::Tnt, 5)] {
            kit.pack.add(good, count);
        }
        for (kind, turn, off, up) in [
            (Kind::Lancer, 0.35, 300.0, 20.0),
            (Kind::Lancer, -0.4, 320.0, 30.0),
            (Kind::Snapper, 0.05, 250.0, 5.0),
            (Kind::Snapper, 0.12, 265.0, 15.0),
            (Kind::Snapper, -0.05, 270.0, -5.0),
            (Kind::Lancer, 2.8, 360.0, 20.0),
        ] {
            let out = Vec2::from_angle(turn) * off;
            self.loose_near(kind, at + out.at_height(up));
        }
        self.life.alert(at, 400.0);
    }

    /// A creature at a place, or as near over it as there is water for one.
    fn loose_near(&mut self, kind: Kind, at: Vec3) {
        let floor = seabed::floor_height(at.x, at.y) + 30.0;
        let at = at.ground().at_height(at.z.max(floor).min(-30.0));
        self.life.loose(&mut self.ids, &self.tuning.life, kind, at);
    }

    fn stage_grampus_at(&mut self, at: Vec3) {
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

    /// Member 1 by the rig of a suit bay, in a suit that holds three, with the stores
    /// full and all that a bay fits open to them.
    pub(crate) fn stage_suits(&mut self) {
        let bay = [
            (Part::SuitBay, [2, 0, 0], 0),
            (Part::Hatch, [2, 0, 0], 0),
            (Part::Window, [2, 0, 0], 3),
        ];
        self.stage_rooms(&bay);
        self.stock_up();
        for contract in CONTRACTS.iter().filter(|contract| contract.tier <= 4) {
            self.supply.contracts.met.insert(contract.id);
        }
        self.outfit(1, "suits");
        let diver = self.crew.get_mut(1);
        diver.pos = crate::base::cell_at([2, 0, 1]) + vec3(7.0, 7.0, 0.0);
        diver.heading = std::f32::consts::FRAC_PI_4;
    }

    /// Member 1 by the uplink of a base, with full stores and credits, and all open that
    /// a crew has who has the GRAMPUS.
    pub(crate) fn stage_uplink(&mut self) {
        let room = [
            (Part::Room, [2, 0, 0], 0),
            (Part::Window, [2, 0, 0], 0),
            (Part::Uplink, [2, 0, 0], 1),
        ];
        self.stage_rooms(&room);
        self.rich();
        let diver = self.crew.get_mut(1);
        diver.pos = crate::base::cell_at([2, 0, 1]) + vec3(-14.0, 6.0, 0.0);
        diver.heading = std::f32::consts::FRAC_PI_2;
    }

    /// Member 1 by the lockers of the GRAMPUS out where things hunt, with goods to
    /// send up on her float.
    pub(crate) fn stage_float(&mut self) {
        let least = self.tuning.boat.safe + 350.0;
        let at = self.open_water_past(least).expect("the sea has open water off the boat");
        self.stage_grampus_at(at);
        self.rich();
        let locker = grampus::STATIONS.iter().find(|station| station.post == crate::craft::station::Post::Stores);
        let locker = locker.expect("she has lockers");
        let craft = self.crew.get(1).aboard().expect("she is boarded");
        let diver = self.crew.get_mut(1);
        diver.at = At::Deck { craft };
        (diver.pos, diver.heading) = (locker.feet, locker.facing);
    }

    /// Full stores, credits for a hull, and the contracts of four tiers met.
    fn rich(&mut self) {
        self.stock_up();
        self.supply.credits = 12_000;
        for contract in CONTRACTS.iter().filter(|contract| contract.tier <= 4) {
            self.supply.contracts.met.insert(contract.id);
        }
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
        self.stage_rooms(&BUNK_ROOM);
    }

    /// The base of both, with these in the cell at the end of its tube.
    fn stage_rooms(&mut self, end: &[(Part, [i8; 3], u8)]) {
        let boat = self.crafts.home().pos.ground();
        let deep = |at: &Vec2| (-300.0..-80.0).contains(&seabed::floor_height(at.x, at.y));
        // The first level ground that takes all of it.
        let id = self.build_whole(rings(boat).filter(deep), 0, &[&SMALL_BASE[..], end].concat());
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

    /// Member 1 at the foot of the shaft of a base of three floors, with rooms beside it
    /// on each.
    pub(crate) fn stage_shaft(&mut self) {
        let boat = self.crafts.home().pos.ground();
        let deep = |at: &Vec2| (-230.0..-150.0).contains(&seabed::floor_height(at.x, at.y));
        let id = self.build_whole(rings(boat).filter(deep), 0, &SHAFTS);
        self.stock_up();
        let diver = self.crew.get_mut(1);
        diver.at = At::Deck { craft: id };
        diver.pos = crate::base::cell_at([1, 0, 1]) + vec3(-5.0, 0.0, 0.0);
        (diver.heading, diver.tilt) = (0.0, -0.5);
    }

    /// Member 1 in the water by a small base, with a turbine, a sentry and a drill rig
    /// that stand by themselves some way from it, another turbine in hand.
    pub(crate) fn stage_outpost(&mut self) {
        let boat = self.crafts.home().pos.ground();
        let deep = |at: &Vec2| (-230.0..-120.0).contains(&seabed::floor_height(at.x, at.y));
        let id = self.build_whole(rings(boat).filter(deep), 0, &SMALL_BASE);
        self.stock_up();
        let heart = self.crafts.base(id).expect("just built").frame.pos;
        let look = |world: &mut World, to: Vec2, off: Vec3| {
            let to = to.at_height(seabed::floor_height(to.x, to.y));
            let (heading, tilt) = crate::ways::heading_tilt(off * -1.0);
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, to + off, heading, tilt);
        };
        let mut middle = heart.ground();
        for (part, far) in [(Part::Rig, 150.0), (Part::Turbine, 130.0), (Part::Sentry, 180.0)] {
            self.crew.get_mut(1).build = Some(part);
            for way in 0..64 {
                // All on one side of it, so that they are seen together.
                let round = 0.5 + (way / 2) as f32 * if way % 2 == 0 { 0.1 } else { -0.1 };
                let to = heart.ground() + Vec2::from_angle(round) * far;
                look(self, to, vec3(-40.0, 0.0, 50.0));
                if let Some(ghost) = self.ghost(1).filter(|ghost| ghost.alone.is_some() && ghost.ok.is_ok()) {
                    let World { crafts, ids, tuning, .. } = self;
                    build::place(&mut crafts.bases, &ghost, ids, &tuning.base);
                    middle = middle + (to - middle) * 0.3;
                    break;
                }
            }
        }
        self.crew.get_mut(1).build = Some(Part::Turbine);
        look(self, middle, vec3(130.0, -110.0, 80.0));
    }

    /// Member 1 in the water by the rig of a base on the copper field, which is at
    /// work, with sentries by it.
    pub(crate) fn stage_rig(&mut self) {
        let parts = [&SMALL_BASE[..], &BUNK_ROOM, &RIG].concat();
        self.stage_rig_at(&crate::sites::SITES[0], &parts);
    }

    /// The same on the sulfur pan, where waves are larger: four sentries round a small
    /// room braced against the depth.
    pub(crate) fn stage_siege(&mut self) {
        self.stage_rig_at(&crate::sites::SITES[2], &SIEGE);
    }

    fn stage_rig_at(&mut self, site: &crate::sites::Site, parts: &[(Part, [i8; 3], u8)]) {
        let toward = (site.field - site.ground).normalized();
        let near = (0..12).map(move |n| site.ground + toward * (110.0 - n as f32 * 12.0));
        let id = self.build_whole(near, 0, parts);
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

/// What goes in the cell at the end of its tube: a room to sleep in.
const BUNK_ROOM: [(Part, [i8; 3], u8); 3] = [
    (Part::Room, [2, 0, 0], 0),
    (Part::Window, [2, 0, 0], 0),
    (Part::Bunk, [2, 0, 0], 1),
];

/// What stands about the first base for a rig to work by it.
const RIG: [(Part, [i8; 3], u8); 6] = [
    (Part::Turbine, [2, 1, 0], 0),
    (Part::Turbine, [1, 2, 0], 0),
    (Part::Cells, [2, 0, 0], 2),
    (Part::Rig, [0, -1, 0], 0),
    (Part::Sentry, [0, 1, 0], 0),
    (Part::Sentry, [-1, -1, 0], 0),
];

/// A rig in the deep and its four sentries.
const SIEGE: [(Part, [i8; 3], u8); 13] = [
    (Part::Foundation, [0, 0, -1], 0),
    (Part::Foundation, [1, 0, -1], 0),
    (Part::Room, [0, 0, 0], 0),
    (Part::Brace, [0, 0, 0], 0),
    (Part::Brace, [0, 0, 0], 1),
    (Part::Cells, [0, 0, 0], 2),
    (Part::Turbine, [1, 0, 0], 0),
    (Part::Turbine, [1, 1, 0], 0),
    (Part::Rig, [0, -1, 0], 0),
    (Part::Sentry, [0, 1, 0], 0),
    (Part::Sentry, [-1, 0, 0], 0),
    (Part::Sentry, [-1, -1, 0], 0),
    (Part::Sentry, [1, -1, 0], 0),
];

/// A first base, with what makes it live, and a tube that leads on.
const SMALL_BASE: [(Part, [i8; 3], u8); 9] = [
    (Part::Foundation, [0, 0, -1], 0),
    (Part::Room, [0, 0, 0], 0),
    (Part::Hatch, [0, 0, 0], 2),
    (Part::Tube, [1, 0, 0], 0),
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

/// A base of three floors with a shaft up through them.
const SHAFTS: [(Part, [i8; 3], u8); 14] = [
    (Part::Foundation, [0, 0, -1], 0),
    (Part::Foundation, [1, 0, -1], 0),
    (Part::Room, [0, 0, 0], 0),
    (Part::Hatch, [0, 0, 0], 2),
    (Part::Shaft, [1, 0, 0], 0),
    (Part::Shaft, [1, 0, 1], 0),
    (Part::Shaft, [1, 0, 2], 0),
    (Part::Room, [0, 0, 1], 0),
    (Part::Window, [0, 0, 1], 2),
    (Part::Dome, [0, 0, 2], 0),
    (Part::Turbine, [0, 1, 0], 0),
    (Part::Fabricator, [0, 0, 0], 3),
    (Part::Locker, [0, 0, 1], 0),
    (Part::Bunk, [0, 0, 1], 1),
];
