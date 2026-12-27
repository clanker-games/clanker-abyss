//! Draws a fight as a strip of film to `out/fight/NAME/NN.png`, a frame every so many
//! steps of a script: `cargo run -q --example fight -- NAME START EVERY SCRIPT`, as
//! many fours as wanted. The steps of the script before
//! its first `/` are not drawn. START is a scenario of `World::stage`: `fight` and
//! `ring` have hunters coming.

use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Device;
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    std::fs::create_dir_all("out/fight").expect("the folder can be made");
    std::thread::scope(|all| {
        for four in words.chunks(4) {
            let [name, start, every, script] = four else {
                panic!("a film is a NAME, a START, the steps between its frames and a SCRIPT");
            };
            all.spawn(move || film(name, start, every.parse().expect("a number of steps"), script));
        }
    });
}

fn film(name: &str, start: &str, every: u64, script: &str) {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    let tuning = Tuning { start: start.into(), ..Tuning::default() };
    let (lead, shown) = script.split_once('/').unwrap_or(("", script));
    let lead = if lead.trim().is_empty() { None } else { Some(parsed(name, lead)) };
    let mut world = World::new(1, tuning);
    if let Some(lead) = lead {
        let run = Run::from_state(world, 0, lead);
        let mut runner = run.runner();
        while runner.frame() < run.end() {
            runner.step();
        }
        world = runner.into_state();
    }
    let run = Run::from_state(world, 0, parsed(name, shown));
    let mut runner = run.runner();
    let mut frames = Vec::new();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            println!("{name}: frame {}: {problem}", runner.frame());
            break;
        }
        if runner.frame().is_multiple_of(every) {
            let mut d = DrawList::new();
            runner.state().draw_seat(0, &mut d);
            d.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
            frames.push(rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off));
        }
    }
    let folder = format!("out/fight/{name}");
    std::fs::create_dir_all(&folder).expect("the folder can be made");
    for (n, frame) in frames.iter().enumerate() {
        frame.write_png(format!("{folder}/{n:02}.png"), 1).expect("a picture");
    }
    let state = runner.state();
    println!("{folder}: {} frames, {} killed, {} losses", frames.len(), state.kills, state.losses);
}

fn parsed(name: &str, script: &str) -> Script {
    Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{name}: {error}"))
}
