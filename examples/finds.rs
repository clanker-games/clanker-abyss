//! Draws each box of the earlier crew as a diver comes to it, to
//! `out/finds/N.png`, and the first as it is opened, `open.png`:
//! `cargo run -q --release --example finds`.

use abyss::crew::At;
use abyss::finds::places;
use abyss::seabed::{floor_between, solid};
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/finds").expect("the folder can be made");
    let draw = |world: &World, name: &str| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        d.name_marks(&Names::begin(World::ACTIONS, engine::Device::Keyboard));
        let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
        picture.write_png(format!("out/finds/{name}.png"), 1).expect("a picture");
    };
    let steps = |world: World, script: &str| {
        let script = Script::parse_for::<World>(script).expect("a script");
        let run = Run::from_state(world, 0, script);
        let mut runner = run.runner();
        while runner.frame() < run.end() {
            runner.step();
        }
        runner.into_state()
    };
    let start = steps(World::new(1, Tuning::default()), "wait:30");
    for (n, &at) in places().iter().enumerate() {
        let from = |far: f32| {
            (0..16)
                .map(|k| at + (Vec2::from_angle(k as f32 * 0.39 + 0.6) * far).at_height(far * 0.35 + 6.0))
                .find(|by| !solid(*by, 5.0) && !floor_between(*by, at + vec3(0.0, 0.0, 8.0)))
                .unwrap_or(at + vec3(0.0, 0.0, 30.0))
        };
        let mut world = start.clone();
        let look = |world: &mut World, by: Vec3| {
            let to = at + vec3(0.0, 0.0, 7.0) - by;
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos, diver.vel) = (At::Water, by, Vec3::ZERO);
            diver.heading = trig::atan2(to.y, to.x);
            diver.tilt = trig::atan2(-to.z, to.ground().length());
        };
        look(&mut world, from(60.0));
        draw(&steps(world.clone(), "wait:1"), &n.to_string());
        if n == 0 {
            look(&mut world, from(16.0));
            draw(&steps(world, "use:1 wait:20"), "open");
        }
    }
}
