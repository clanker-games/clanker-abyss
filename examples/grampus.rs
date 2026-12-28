//! Draws what the GRAMPUS's gunner sees over her and under her at one moment, her top
//! hatch from both sides, and her self-repair at work and where it is bought, to
//! `out/grampus/`: `cargo run -q --release --example grampus`, or some by name after a `--`.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::craft::{Craft, CraftKind, grampus};
use abyss::crew::At;
use abyss::ways::heading_tilt;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Device;
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn played(world: World, script: &str) -> World {
    let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{script}: {error}"));
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

fn large(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("a large sub")
}

fn surface(world: &mut World) {
    let craft = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Grampus).expect("a large sub");
    craft.pos.z = -20.0;
}

fn stands(world: &mut World, feet: Vec3, heading: f32, tilt: f32) {
    let craft = large(world).id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Deck { craft }, feet, heading, tilt);
}

/// A diver in the water at a place in her frame, who looks at another.
fn swims(world: &mut World, at: Vec3, look: Vec3) {
    let frame = large(world).frame();
    let (at, look) = (frame.to_world(at), frame.to_world(look));
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, at);
    (diver.heading, diver.tilt) = heading_tilt(look - at);
}

/// The gunner's world after a while, looking there.
fn gunner(script: &str, heading: f32, tilt: f32) -> World {
    let mut world = played(started("gunner"), "wait:20");
    let diver = world.crew.get_mut(1);
    (diver.heading, diver.tilt) = (heading, tilt);
    played(world, script)
}

type Shot = (&'static str, fn() -> World);

const SHOTS: [Shot; 14] = [
    ("top", || gunner("wait:2", 0.75, 0.42)),
    ("belly", || gunner("view:1 wait:1", 0.75, 0.42)),
    ("belly-level", || gunner("view:1 wait:1", 0.0, 0.0)),
    ("belly-aft", || gunner("view:1 wait:1", 2.6, 0.2)),
    ("belly-fired", || gunner("view:1 wait:1 fire:1 wait:14", 0.75, 0.42)),
    ("hatch-inside", || {
        let mut world = started("grampus");
        stands(&mut world, vec3(109.0, 9.0, grampus::UPPER), PI + 0.62, -0.1);
        played(world, "wait:3")
    }),
    ("hatch-foot", || {
        let mut world = started("grampus");
        stands(&mut world, vec3(96.0, 0.5, grampus::UPPER), -FRAC_PI_2, -0.5);
        played(world, "wait:3")
    }),
    ("hatch-climbs", || {
        let mut world = started("grampus");
        stands(&mut world, vec3(96.0, 0.5, grampus::UPPER), -FRAC_PI_2, -0.3);
        played(world, "wait:3 use:1 wait:14")
    }),
    ("hatch-outside", || {
        let mut world = started("mender");
        swims(&mut world, vec3(128.0, 26.0, 62.0), vec3(94.0, 0.0, 38.0));
        played(world, "wait:3")
    }),
    ("hatch-out", || {
        let mut world = started("mender");
        stands(&mut world, vec3(96.0, 0.5, grampus::UPPER), -FRAC_PI_2, 0.3);
        played(world, "wait:3 use:1 wait:62")
    }),
    ("hatch-surface", || {
        let mut world = started("grampus");
        surface(&mut world);
        stands(&mut world, vec3(96.0, 0.5, grampus::UPPER), -FRAC_PI_2, 0.2);
        played(world, "wait:3 use:1 wait:50")
    }),
    ("mender", || played(started("mender"), "wait:240")),
    ("mender-near", || {
        let mut world = played(started("mender"), "wait:200");
        let at = large(&world).hull.breaches[0].at;
        stands(&mut world, vec3(at.x + 9.0, 14.0, grampus::UPPER), FRAC_PI_2 + 0.6, 0.05);
        played(world, "wait:40")
    }),
    ("mender-console", || {
        let mut world = played(started("mender"), "wait:60");
        stands(&mut world, vec3(-29.0, 16.0, grampus::UPPER), FRAC_PI_2, 0.0);
        played(world, "wait:2 use:1 wait:120")
    }),
];

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/grampus").expect("the folder can be made");
    for (name, world) in SHOTS {
        if !wanted.is_empty() && !wanted.iter().any(|want| want == name) {
            continue;
        }
        let mut d = DrawList::new();
        world().draw_seat(0, &mut d);
        d.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
        let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
        picture.write_png(format!("out/grampus/{name}.png"), 1).expect("a picture");
        println!("out/grampus/{name}.png");
    }
}
