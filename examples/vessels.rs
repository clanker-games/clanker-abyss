//! Draws the large sub, the docks and the bases as seats see them in play, to
//! `out/vessels/`: `cargo run -q --example vessels`, or some by name after a
//! `--`.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::base::parts::Part;
use abyss::craft::fit::Fitting;
use abyss::craft::{Craft, CraftKind, grampus};
use abyss::crew::At;
use abyss::life::Kind;
use abyss::supply::goods::Good;
use abyss::ways::heading_tilt;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

fn started(start: &str) -> World {
    let tuning = Tuning { start: start.into(), ..Tuning::default() };
    World::new(1, tuning)
}

fn played(world: World, script: &str) -> World {
    let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{script}: {error}"));
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

fn large(world: &mut World) -> &mut Craft {
    (world.crafts.list.iter_mut()).find(|c| c.kind == CraftKind::Grampus).expect("a large sub")
}

fn stand(world: &mut World, member: u8, feet: Vec3, heading: f32, tilt: f32) {
    let id = large(world).id;
    let diver = world.crew.get_mut(member);
    (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Deck { craft: id }, feet, heading, tilt);
}

/// Put a diver in the water, looking at a place.
fn swim(world: &mut World, member: u8, at: Vec3, look: Vec3) {
    let (heading, tilt) = heading_tilt(look - at);
    let diver = world.crew.get_mut(member);
    (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, at, heading, tilt);
    diver.vel = Vec3::ZERO;
}

/// A picture's name and the world it is of.
type Shot = (&'static str, fn() -> World);

const SHOTS: [Shot; 13] = [
    ("crew", || {
        let mut world = started("grampus");
        let floor = grampus::UPPER;
        for (member, x, y, heading) in [(1, 56.0, -4.0, 0.1), (2, 66.0, 14.0, FRAC_PI_2), (3, 105.0, -5.0, PI), (4, 92.0, 14.0, -2.4)] {
            stand(&mut world, member, vec3(x, y, floor), heading, 0.12);
            world.crew.get_mut(member).known = true;
        }
        played(world, "wait:3 | a:1 wait:2 | up:1 wait:2 | a:1 wait:2")
    }),
    ("crewmate", || {
        let mut world = played(started("grampus"), "wait:2 | a:1");
        let id = large(&mut world).id;
        world.crew.get_mut(2).at = At::Helm { craft: id };
        world.crew.get_mut(2).pos = grampus::STATIONS[0].feet;
        stand(&mut world, 1, vec3(120.0, -10.0, grampus::UPPER), 0.35, 0.1);
        played(world, "wait:2 | up:1 wait:1")
    }),
    ("flooding", || {
        let mut world = started("grampus");
        let craft = large(&mut world);
        craft.hull.water[grampus::ENGINE] = 0.3;
        craft.hull.breaches.push(abyss::craft::hull::Breach {
            id: 900,
            room: grampus::ENGINE as u8,
            at: vec3(-112.0, 26.0, grampus::UPPER + 13.0),
            welded: 0,
        });
        stand(&mut world, 1, vec3(-86.0, -4.0, grampus::UPPER), PI - 0.6, 0.05);
        played(world, "wait:20")
    }),
    ("dark", || {
        let mut world = started("grampus");
        large(&mut world).hull.power = 0.0;
        world.tuning.vessels.grampus.makes = 0.0;
        stand(&mut world, 1, vec3(40.0, 2.0, grampus::UPPER), PI, 0.08);
        played(world, "wait:2")
    }),
    ("guns", || {
        let mut world = started("grampus");
        let at = large(&mut world).pos;
        world.life.creatures.clear();
        for off in [vec3(190.0, 40.0, 30.0), vec3(240.0, -50.0, 10.0)] {
            let World { life, ids, tuning, .. } = &mut world;
            life.loose(ids, &tuning.life, Kind::Lancer, at + off);
        }
        stand(&mut world, 1, vec3(66.0, 16.0, grampus::UPPER), FRAC_PI_2, 0.0);
        played(world, "use:1 wait:2 ping:1 wait:2 ~0,60:1 fire:1 wait:24")
    }),
    ("dock", || {
        let mut world = started("grampus");
        stand(&mut world, 1, vec3(14.0, -20.0, grampus::LOWER), FRAC_PI_2, 0.0);
        played(world, "use:1 up:100 ~1047,0:1 wait:40")
    }),
    ("bay", || {
        let mut world = started("grampus");
        stand(&mut world, 1, vec3(-20.0, -18.0, grampus::LOWER), 0.5, 0.3);
        played(world, "wait:2")
    }),
    ("wreck", || {
        let mut world = started("grampus");
        world.life.creatures.clear();
        let craft = large(&mut world);
        craft.hull.points = 0;
        craft.dead = true;
        craft.hull.water.fill(0.6);
        world.tuning.vessels.drive.sinks = 200.0;
        let mut world = played(world, "wait:600");
        let at = large(&mut world).frame().to_world(vec3(-40.0, 100.0, 30.0));
        let hull = large(&mut world).pos;
        swim(&mut world, 1, at, hull);
        played(world, "wait:2")
    }),
    ("refit", || {
        let mut world = started("grampus");
        for fitting in Fitting::ALL {
            world.supply.stores.add(Good::of_fitting(fitting).expect("a good"), 1);
        }
        stand(&mut world, 1, vec3(66.0, -16.0, grampus::UPPER), -FRAC_PI_2, 0.0);
        played(world, "use:1 wait:1 right:1 wait:1")
    }),
    ("damage", || {
        let mut world = started("grampus");
        let craft = large(&mut world);
        craft.hull.water[grampus::HOLD] = 0.5;
        craft.hull.points = 300;
        stand(&mut world, 1, vec3(-29.0, 16.0, grampus::UPPER), FRAC_PI_2, 0.0);
        played(world, "use:1 wait:1 down:1 wait:1 down:1 wait:1")
    }),
    ("build", || {
        let mut world = started("base");
        world.life.creatures.clear();
        let base = world.crafts.bases[0].frame;
        let (at, look) = (vec3(70.0, -120.0, 60.0), vec3(100.0, 0.0, 36.0));
        swim(&mut world, 1, base.to_world(at), base.to_world(look));
        world.crew.get_mut(1).build = Some(Part::Dome);
        played(world, "wait:2")
    }),
    ("sentry", || {
        let mut world = started("base");
        world.life.creatures.clear();
        let base = world.crafts.bases[0].frame;
        for off in [vec3(120.0, -190.0, 60.0), vec3(60.0, -230.0, 40.0)] {
            let World { life, ids, tuning, .. } = &mut world;
            life.loose(ids, &tuning.life, Kind::Snapper, base.to_world(off));
        }
        world.tuning.life.snapper.hp = 40;
        let (at, look) = (vec3(-20.0, -120.0, 62.0), vec3(90.0, -60.0, 46.0));
        swim(&mut world, 1, base.to_world(at), base.to_world(look));
        while world.crafts.bolts.is_empty() {
            world = played(world, "wait:1");
        }
        played(world, "wait:1")
    }),
    ("base", || {
        let mut world = started("base");
        world.life.creatures.clear();
        let base = world.crafts.bases[0].frame;
        let (at, look) = (vec3(-60.0, -170.0, 60.0), vec3(50.0, 0.0, 30.0));
        swim(&mut world, 1, base.to_world(at), base.to_world(look));
        played(world, "wait:2")
    }),
];

fn main() {
    let names: Vec<String> = std::env::args().skip(1).collect();
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/vessels").expect("the folder can be made");
    for (name, make) in SHOTS {
        if !names.is_empty() && !names.iter().any(|own| own == name) {
            continue;
        }
        let mut d = DrawList::new();
        make().draw_seat(0, &mut d);
        abyss::hud::name_buttons(&mut d, Device::Keyboard);
        let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
        println!("out/vessels/{name}.png");
        picture.write_png(format!("out/vessels/{name}.png"), 1).expect("a picture");
    }
}
