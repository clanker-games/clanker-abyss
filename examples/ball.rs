//! Draws the MARLIN's ball turret from outside and from in it, and the walking suit's
//! launcher, to `out/ball/`: `cargo run -q --release --example ball`. The hunt itself, as
//! a strip of film from the ball, is `examples/fishing.rs` with a seat 2 of a crew of 2.

use abyss::craft::CraftKind;
use abyss::{CANVAS_SIZE, Tuning, World, marlin};
use engine::assets::Assets;
use engine::prelude::*;

/// The night's middle.
const NIGHT: u32 = 60_000;

fn world(start: &str, tick: u32, steps: u32, input: &Input) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.tick += tick;
    for _ in 0..steps {
        world.step(input, &mut Vec::new());
    }
    world
}

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/ball").expect("the folder can be made");
    let save = |name: &str, d: &DrawList| {
        rasterize_at(d, &assets, CANVAS_SIZE, Overlay::Off).write_png(format!("out/ball/{name}.png"), 1).expect("a picture");
        println!("out/ball/{name}.png");
    };
    for (time, tick) in [("day", 0), ("night", NIGHT)] {
        let world = world("ball", tick, 60, &Input { look: (5, 0), ..Input::NONE });
        let boat = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Marlin).expect("her");
        let frame = boat.frame();
        // From under the water to a side, from near by, and from the deck's height.
        for (name, from, to) in [
            ("under", vec3(50.0, 78.0, -34.0), vec3(-14.0, 0.0, -10.0)),
            ("near", vec3(10.0, -30.0, -26.0), marlin::ball_at(marlin::BALL_DOWN)),
            ("over", vec3(-90.0, 60.0, 50.0), vec3(-24.0, 0.0, 4.0)),
        ] {
            let mut d = DrawList::new();
            world.draw_from(&mut d, (frame.to_world(from), frame.to_world(to)));
            save(&format!("{name}-{time}"), &d);
        }
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        abyss::hud::name_buttons(&mut d, engine::Device::Keyboard);
        save(&format!("in-{time}"), &d);
    }
    let world = world("launcher", 0, 20, &Input::NONE.holding(abyss::BUILD));
    let suit = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Walker).expect("a suit");
    let frame = suit.frame();
    for (name, from) in [("suit-before", vec3(38.0, -30.0, 10.0)), ("suit-behind", vec3(-40.0, -22.0, 18.0))] {
        let mut d = DrawList::new();
        world.draw_from(&mut d, (frame.to_world(from), frame.to_world(vec3(0.0, 0.0, 3.0))));
        save(name, &d);
    }
}
