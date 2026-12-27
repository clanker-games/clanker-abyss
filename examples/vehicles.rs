//! Draws what a diver sees at the boat's chart and by a ladder of the GRAMPUS, to
//! `out/vehicles/`: `cargo run -q --example vehicles`.

use std::f32::consts::FRAC_PI_2;

use abyss::craft::grampus;
use abyss::crew::At;
use abyss::{CANVAS_SIZE, Tuning, World, boat};
use engine::Device;
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/vehicles").expect("the folder can be made");
    let views = [
        ("chart", "deck", vec3(19.0, -3.0, boat::DECK), -2.4),
        ("ladder-foot", "grampus", vec3(37.0, -17.0, grampus::LOWER), -FRAC_PI_2 + 0.6),
        ("ladder-head", "grampus", vec3(37.0, -16.0, grampus::UPPER), -FRAC_PI_2 + 0.4),
    ];
    for (name, start, feet, heading) in views {
        let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
        let diver = world.crew.get_mut(1);
        diver.at = At::Deck { craft: diver.aboard().expect("aboard") };
        (diver.pos, diver.heading, diver.tilt) = (feet, heading, 0.25);
        for _ in 0..40 {
            world.step_players(&[Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY], &mut Vec::new());
        }
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        d.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
        rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off).write_png(format!("out/vehicles/{name}.png"), 1).expect("a picture");
    }
}
