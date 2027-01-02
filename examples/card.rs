//! Draws the game's picture for the games page and the launcher's library, the scenes
//! below at 1280x720 with no HUD, to `out/card/NAME.png`:
//! `cargo run -q --release --example card`, or `-- NAME` for one of them. The one that is
//! used is `shots/clanker-abyss.png` of the catalog. Look at it after a change to how the
//! game looks.

use abyss::craft::CraftKind;
use abyss::crew::At;
use abyss::life::Kind;
use abyss::seabed::floor_height;
use abyss::supply::goods::Good;
use abyss::ways::heading_tilt;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

/// How many times the canvas's size a picture is, in quarters.
const TWICE: u32 = 8;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

/// A member in the water at a place, who looks at another, in this gear.
fn swims(world: &mut World, member: u8, at: Vec3, to: Vec3, gear: &[Good]) {
    let (heading, tilt) = heading_tilt(to - at);
    let diver = world.crew.get_mut(member);
    diver.known = true;
    diver.seat = Some(member - 1);
    (diver.at, diver.pos, diver.heading, diver.tilt, diver.lamp) = (At::Water, at, heading, tilt, true);
    for good in gear {
        diver.kit.worn.wear(*good);
    }
    diver.air = diver.gear(&world.tuning).air;
}

const DEEP: [Good; 6] = [Good::AbyssalSuit, Good::Rebreather, Good::JetFins, Good::ArcLamp, Good::CargoHarness, Good::RailSpear];
const SHALLOW: [Good; 5] = [Good::RibbedSuit, Good::SteelTank, Good::Fins, Good::Satchel, Good::Cutter];

/// The giant squid round the GRAMPUS, and two of her crew in the water by her.
fn squid() -> (World, (Vec3, Vec3)) {
    let mut world = started("squid");
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    let sub = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("her").frame();
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Squid, sub.to_world(vec3(330.0, 60.0, 90.0)));
    let held = (0..60 * 40).any(|_| {
        world.step(&Input::NONE, &mut Vec::new());
        world.life.creatures.iter().any(|one| one.grip.as_ref().is_some_and(|grip| grip.holds() && grip.share > 0.95))
    });
    assert!(held, "it took no hold of her");
    let sub = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("her").frame();
    let squid = world.life.creatures.iter().find(|one| one.kind == Kind::Squid).expect("the squid").pos;
    println!("the squid is at {:?} of her", sub.to_local(squid));
    for (member, at) in [(2, vec3(190.0, 120.0, 0.0)), (3, vec3(60.0, 140.0, -20.0))] {
        swims(&mut world, member, sub.to_world(at), squid, &DEEP);
    }
    for _ in 0..40 {
        world.step_players(&[Input::NONE; 4], &mut Vec::new());
    }
    (world, (sub.to_world(vec3(300.0, 190.0, 20.0)), sub.to_world(vec3(95.0, 0.0, 45.0))))
}

/// The reef by day, from among its corals: two who swim over it, a PIKE and a turtle.
fn reef() -> (World, (Vec3, Vec3)) {
    let mut world = started("boat");
    world.tuning.life.upkeep_every = u32::MAX;
    world.life.creatures.clear();
    let eye = vec3(3130.0, 4290.0, floor_height(3130.0, 4290.0) + 36.0);
    let way = Vec2::from_angle(-2.094);
    // So far ahead of the eye, to its right and over it.
    let seen = |ahead: f32, right: f32, up: f32| eye + (way * ahead + vec2(-way.y, way.x) * right).at_height(up);
    world.add_craft(CraftKind::Pike, seen(96.0, 16.0, 11.0), 2.1);
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Turtle, seen(62.0, -34.0, 12.0));
    swims(&mut world, 1, seen(20.0, -5.0, -8.0), seen(90.0, -38.0, -2.0), &SHALLOW);
    swims(&mut world, 2, seen(56.0, 24.0, 2.0), seen(120.0, -10.0, 2.0), &SHALLOW);
    let on = Input { up: true, ..Input::NONE };
    for _ in 0..50 {
        world.step_players(&[on, on, Input::NONE, Input::NONE], &mut Vec::new());
    }
    (world, (eye, seen(100.0, 0.0, 1.0)))
}

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/card").expect("the folder can be made");
    let asked = std::env::args().nth(1);
    for (name, scene) in [("squid", squid as fn() -> (World, (Vec3, Vec3))), ("reef", reef)] {
        if asked.as_ref().is_some_and(|asked| asked != name) {
            continue;
        }
        let (world, eye) = scene();
        let mut list = DrawList::new();
        world.draw_from(&mut list, eye);
        let list = list.scaled(TWICE).expect("a scene can be drawn larger");
        let size = (CANVAS_SIZE.0 * TWICE / 4, CANVAS_SIZE.1 * TWICE / 4);
        rasterize_at(&list, &assets, size, Overlay::Off).write_png(format!("out/card/{name}.png"), 1).expect("a picture");
        println!("out/card/{name}.png");
    }
}
