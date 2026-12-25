//! Draws the chart as crews of several kinds see it, and those who stand at its
//! tables, to `out/chart/NAME.png`: `cargo run -q --example chart -- [NAME...]`,
//! all of them with no name.

use abyss::chart::{MAP, on_map};
use abyss::craft::{CraftKind, Does, grampus};
use abyss::crew::At;
use abyss::hud::name_buttons;
use abyss::pins::{MOST, PinKind};
use abyss::seabed::START_BOAT;
use abyss::{CANVAS_SIZE, Tuning, USE, World, boat};
use engine::Device;
use engine::assets::Assets;
use engine::prelude::*;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn step(world: &mut World, inputs: [Input; 4]) {
    world.step_players(&inputs, &mut Vec::new());
}

/// Member `member` at a place of the boat's own frame, looking a way in it.
fn aboard(world: &mut World, member: u8, at: Vec3, heading: f32) {
    let craft = world.crafts.home().id;
    let diver = world.crew.get_mut(member);
    (diver.at, diver.pos, diver.heading, diver.vel) = (At::Deck { craft }, at, heading, Vec3::ZERO);
}

fn stand(does: Does) -> Vec3 {
    boat::STATIONS.iter().find(|station| station.does == does).expect("a station").to
}

/// The four of them here, each with a step of their own.
fn four(world: &mut World) {
    step(world, [1, 2, 3, 4].map(|member| Input { member, ..Input::NONE }));
}

fn all_with(world: &mut World, inputs: [Input; 4]) {
    let mut seat = 0;
    step(world, inputs.map(|input| {
        seat += 1;
        Input { member: seat, ..input }
    }));
}

/// A crew that has been about: the reef and the flats, a sail east to the
/// wreck, a way down the wall to the trench, a base, two PIKEs and the GRAMPUS.
fn about() -> World {
    let mut world = started("base");
    four(&mut world);
    let ways: [&[(f32, f32)]; 4] = [
        &[(3072.0, 4352.0), (3700.0, 5000.0), (4700.0, 5000.0), (4850.0, 4000.0)],
        &[(3072.0, 4352.0), (2640.0, 4470.0), (1700.0, 4100.0), (1200.0, 4500.0)],
        &[(3400.0, 4100.0), (4000.0, 3620.0), (3480.0, 2620.0), (3100.0, 1420.0), (3072.0, 900.0)],
        &[(3100.0, 1420.0), (2300.0, 1500.0), (1430.0, 1950.0)],
    ];
    for way in ways {
        for pair in way.windows(2) {
            let (a, b) = (vec2(pair[0].0, pair[0].1), vec2(pair[1].0, pair[1].1));
            for part in 0..=20 {
                world.explored.reveal(a + (b - a) * (part as f32 / 20.0), 280.0);
            }
        }
    }
    world.add_craft(CraftKind::Pike, vec3(2300.0, 1500.0, -200.0), 1.0);
    let hurt = world.add_craft(CraftKind::Pike, vec3(4600.0, 4100.0, -100.0), 1.0);
    world.crafts.get_mut(hurt).expect("it").hull.points = 1;
    world.add_craft(CraftKind::Grampus, vec3(3300.0, 2060.0, -200.0), -1.8);
    for (n, (x, y)) in [(3300.0, 4500.0), (4850.0, 4060.0), (2640.0, 4600.0), (3090.0, 1300.0), (3712.0, 5100.0), (4300.0, 1600.0)].into_iter().enumerate() {
        world.set_pin(n as u8 % 4 + 1, vec2(x, y), PinKind::ALL[(n + 1) % 5], &mut Vec::new());
    }
    for (member, at) in [(3, vec3(4700.0, 4100.0, -60.0)), (4, vec3(1500.0, 4200.0, -60.0))] {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos, diver.heading) = (At::Water, at, member as f32);
    }
    world
}

/// Members 1 and 2 at the boat's chart, its page open.
fn reading(mut world: World) -> World {
    four(&mut world);
    aboard(&mut world, 1, stand(Does::Chart), -1.5);
    aboard(&mut world, 2, stand(Does::Chart) + vec3(3.5, 0.5, 0.0), -1.8);
    let uses = Input::NONE.holding(USE);
    all_with(&mut world, [uses, uses, Input::NONE, Input::NONE]);
    four(&mut world);
    world.crew.get_mut(2).chart.cursor = on_map(vec2(4400.0, 4600.0));
    world
}

fn points(mut world: World, at: Vec2) -> World {
    world.crew.get_mut(1).chart.cursor = at;
    world
}

/// The world of a view and the seat that sees it.
fn view(name: &str) -> (World, u32) {
    let far = |x: f32, y: f32| on_map(vec2(x, y));
    match name {
        // A new crew at the table, who have been nowhere.
        "new" => {
            let mut world = started("deck");
            aboard(&mut world, 1, stand(Does::Chart), -1.5);
            step(&mut world, [Input::NONE; 4]);
            step(&mut world, [Input::NONE.holding(USE), Input::NONE, Input::NONE, Input::NONE]);
            step(&mut world, [Input::NONE; 4]);
            (world, 0)
        }
        "about" => (points(reading(about()), far(3480.0, 2700.0)), 0),
        "pin" => (points(reading(about()), far(4850.0, 4070.0)), 0),
        // Everything charted, a pointer on the rim's land, and no pin left.
        "whole" => {
            let mut world = about();
            world.explored.reveal(vec2(3072.0, 3072.0), 9000.0);
            (points(reading(world), far(150.0, 3000.0)), 0)
        }
        "full" => {
            let mut world = about();
            for n in 0..MOST {
                let at = START_BOAT.ground() + vec2((n % 6) as f32 * 260.0 - 600.0, (n / 6) as f32 * 260.0);
                world.set_pin(n as u8 % 4 + 1, at, PinKind::ALL[n % 5], &mut Vec::new());
            }
            (points(reading(world), MAP.center()), 0)
        }
        // Friends at the table and at the refit console, from by the wheel.
        "table" | "console" => {
            let mut world = started("deck");
            four(&mut world);
            let does = if name == "table" { Does::Chart } else { Does::Refit };
            aboard(&mut world, 2, stand(does), if name == "table" { -1.5 } else { 1.5 });
            let uses = Input::NONE.holding(USE);
            let from = if name == "table" { (vec3(21.0, 3.0, boat::DECK), -2.5) } else { (vec3(9.0, -3.0, boat::DECK), 0.7) };
            aboard(&mut world, 1, from.0, from.1);
            all_with(&mut world, [Input::NONE, uses, Input::NONE, Input::NONE]);
            for _ in 0..40 {
                four(&mut world);
            }
            (world, 0)
        }
        // At the chart table of the GRAMPUS: a friend, seen from the helm's door.
        "grampus" | "aisle" => {
            let mut world = started("grampus");
            four(&mut world);
            let craft = world.crew.get(1).aboard().expect("aboard");
            let post = grampus::STATIONS[grampus::STATIONS.len() - 1];
            for (member, at, heading) in [(1, vec3(103.0, 14.0, grampus::UPPER), 2.95), (2, post.feet, post.facing)] {
                let diver = world.crew.get_mut(member);
                (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Deck { craft }, at, heading, 0.2);
            }
            if name == "grampus" {
                all_with(&mut world, [Input::NONE, Input::NONE.holding(USE), Input::NONE, Input::NONE]);
            }
            for _ in 0..40 {
                four(&mut world);
            }
            (world, if name == "aisle" { 1 } else { 0 })
        }
        // What one sees as they come in by the wheelhouse's door.
        "door" => {
            let mut world = started("deck");
            aboard(&mut world, 1, vec3(9.0, 0.0, boat::DECK), -0.5);
            for _ in 0..30 {
                step(&mut world, [Input::NONE; 4]);
            }
            (world, 0)
        }
        // What one sees who stands at the table, at the console, and by the wheel with
        // the way out ahead.
        "at_table" | "at_console" | "way_out" => {
            let mut world = started("deck");
            let (at, heading) = match name {
                "at_table" => (stand(Does::Chart), -1.5),
                "at_console" => (stand(Does::Refit), 1.5),
                _ => (vec3(29.0, 0.0, boat::DECK), std::f32::consts::PI),
            };
            aboard(&mut world, 1, at, heading);
            world.crew.get_mut(1).tilt = if name == "way_out" { 0.1 } else { 0.55 };
            for _ in 0..30 {
                step(&mut world, [Input::NONE; 4]);
            }
            (world, 0)
        }
        _ => panic!("no view {name}"),
    }
}

const ALL: [&str; 13] = ["new", "about", "pin", "whole", "full", "table", "console", "grampus", "aisle", "door", "at_table", "at_console", "way_out"];

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let names: Vec<&str> = if words.is_empty() { ALL.to_vec() } else { words.iter().map(String::as_str).collect() };
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/chart").expect("the folder can be made");
    for name in names {
        let (world, seat) = view(name);
        let mut d = DrawList::new();
        world.draw_seat(seat, &mut d);
        name_buttons(&mut d, Device::Keyboard);
        let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
        picture.write_png(format!("out/chart/{name}.png"), 2).expect("a picture");
        println!("out/chart/{name}.png");
    }
}
