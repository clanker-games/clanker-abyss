//! Draws the crew's pins and the compass from places that show each of their
//! parts, to `out/pins/NAME.png`: `cargo run -q --example pins -- [NAME...]`,
//! all of them with no name.

use std::f32::consts::PI;

use abyss::base::Base;
use abyss::crew::At;
use abyss::hud::name_buttons;
use abyss::pins::PinKind::{self, Camp, Danger, Ore, Place, Salvage};
use abyss::seabed::{CAY, START_BOAT, floor_height};
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Device;
use engine::assets::Assets;
use engine::prelude::*;

fn started(start: &str, script: &str) -> World {
    let tuning = Tuning { start: start.into(), ..Tuning::default() };
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(World::new(1, tuning), 0, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

/// Pins round a member's body: how far ahead, how far to the right, and what.
fn pinned(mut world: World, by: u8, pins: &[(f32, f32, PinKind)]) -> World {
    let body = world.body(by).ground();
    let ahead = Vec2::from_angle(world.view_of(by).0);
    for (index, &(far, side, kind)) in pins.iter().enumerate() {
        let at = body + ahead * far + vec2(-ahead.y, ahead.x) * side;
        world.set_pin(index as u8 % 4 + 1, at, kind, &mut Vec::new());
    }
    world
}

/// Member 1 in the water at a place, who looks a way.
fn swims(mut world: World, at: Vec3, heading: f32, tilt: f32) -> World {
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading, diver.tilt, diver.vel) = (At::Water, at, heading, tilt, Vec3::ZERO);
    world
}

const ROUND_ABOUT: [(f32, f32, PinKind); 6] =
    [(200.0, -60.0, Ore), (420.0, 90.0, Danger), (150.0, 90.0, Camp), (900.0, -300.0, Salvage), (1600.0, 60.0, Place), (-300.0, 0.0, Ore)];

fn views(name: &str) -> World {
    let reef = vec3(3072.0, 4500.0, -40.0);
    match name {
        "deck" => pinned(started("deck", "wait:20"), 1, &ROUND_ABOUT),
        "dive" => pinned(started("dive", "wait:20"), 1, &ROUND_ABOUT),
        "deep" => pinned(started("deep", "wait:20"), 1, &ROUND_ABOUT),
        "jetski" => pinned(started("jetski", "wait:20"), 1, &ROUND_ABOUT),
        "sub" => pinned(started("slope", "wait:20"), 1, &ROUND_ABOUT),
        "grampus" => pinned(started("grampus", "wait:20"), 1, &[(0.0, 0.0, Camp), (400.0, 60.0, Danger)]),
        "base" => pinned(started("base", "wait:20"), 1, &[(20.0, 10.0, Camp), (700.0, 100.0, Ore)]),
        // Under a float, and just over the water by one.
        "under" => pinned(swims(started("dive", "wait:2"), reef, 0.0, -0.5), 1, &[(110.0, 0.0, Place), (190.0, -70.0, Ore)]),
        "float" => pinned(swims(started("dive", "wait:2"), vec3(3072.0, 4500.0, -3.0), 0.0, -0.1), 1, &[(90.0, 10.0, Place), (240.0, -60.0, Danger)]),
        "floor" => pinned(swims(started("dive", "wait:2"), vec3(3072.0, 4500.0, floor_height(3072.0, 4500.0) + 25.0), 0.0, 0.1), 1, &[(100.0, 12.0, Salvage)]),
        // One off the cay who looks at pins on it and in its shallows.
        "cay" => {
            let from = vec3(CAY.x - 330.0, CAY.y, -3.0);
            let mut world = swims(started("dive", "wait:2"), from, 0.0, -0.05);
            world.set_pin(1, CAY, Camp, &mut Vec::new());
            for step in 0..300 {
                let at = CAY + vec2(-(step as f32), 40.0);
                if floor_height(at.x, at.y) < -4.0 {
                    world.set_pin(3, at, Salvage, &mut Vec::new());
                    break;
                }
            }
            world
        }
        // The whole crew, two of them behind one another and one out cold, with bases.
        "crew" => {
            let mut world = started("dive", "#1 wait:20 | #2 wait:20 | #3 wait:20 | #4 wait:20");
            world.tick = 6000;
            let (at, heading) = (world.body(1), world.view_of(1).0);
            for (member, off, far) in [(2, 0.3, 700.0), (3, 0.31, 500.0), (4, 2.6, 400.0)] {
                let diver = world.crew.get_mut(member);
                (diver.at, diver.pos) = (At::Water, at + (Vec2::from_angle(heading + off) * far).at_height(0.0));
            }
            world.crew.get_mut(3).out = 200;
            for (off, far) in [(-0.6, 900.0), (0.75, 1100.0)] {
                let at = at.ground() + Vec2::from_angle(heading + off) * far;
                let id = world.ids.next_id();
                let hull = started("base", "wait:1").crafts.bases[0].clone();
                let frame = plan_frame(&hull, at);
                world.crafts.bases.push(Base { id, frame, ..hull });
            }
            pinned(world, 1, &ROUND_ABOUT)
        }
        "home" => {
            let at = vec3(START_BOAT.x, START_BOAT.y + 260.0, -30.0);
            swims(started("dive", "wait:2"), at, PI / 2.0, 0.0)
        }
        _ => panic!("no view {name}"),
    }
}

fn plan_frame(base: &Base, at: Vec2) -> abyss::craft::deck::Frame {
    abyss::craft::deck::Frame { pos: at.at_height(floor_height(at.x, at.y) + 4.0), ..base.frame }
}

const ALL: [&str; 13] =
    ["deck", "dive", "deep", "jetski", "sub", "grampus", "base", "under", "float", "floor", "cay", "crew", "home"];

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let names: Vec<&str> = if words.is_empty() { ALL.to_vec() } else { words.iter().map(String::as_str).collect() };
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/pins").expect("the folder can be made");
    for name in names {
        let mut d = DrawList::new();
        views(name).draw_seat(0, &mut d);
        name_buttons(&mut d, Device::Keyboard);
        let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
        picture.write_png(format!("out/pins/{name}.png"), 2).expect("a picture");
        println!("out/pins/{name}.png");
    }
}
