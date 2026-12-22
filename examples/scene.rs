//! Draws what a seat sees after a script, HUD and all, to
//! `out/scene/NAME.png`: `cargo run -q --example scene -- NAME START SCRIPT`,
//! as many threes as wanted. START is a scenario of `World::stage`; a NAME
//! that ends in `#2` draws the second seat.

use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/scene").expect("the folder can be made");
    for three in words.chunks(3) {
        let [name, start, script] = three else {
            panic!("a view is a NAME, a START and a SCRIPT");
        };
        let tuning = Tuning { start: start.clone(), ..Tuning::default() };
        let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{name}: {error}"));
        let run = Run::from_state(World::new(1, tuning), 0, script);
        let mut runner = run.runner();
        while runner.frame() < run.end() {
            runner.step();
            if let Err(problem) = check_runner(&runner) {
                println!("{name}: frame {}: {problem}", runner.frame());
                break;
            }
        }
        let world = runner.into_state();
        let (name, seat) = match name.split_once('#') {
            Some((name, seat)) => (name, seat.parse::<u32>().expect("a seat's number") - 1),
            None => (name.as_str(), 0),
        };
        let mut d = DrawList::new();
        world.draw_seat(seat, &mut d);
        // An action's mark shows its key, as the window shows it.
        d.name_marks(&buttons::Names::begin(World::ACTIONS, Device::Keyboard));
        let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
        println!("out/scene/{name}.png");
        picture.write_png(format!("out/scene/{name}.png"), 1).expect("a picture");
    }
}
