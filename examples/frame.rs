//! Where a frame's time goes, as the window makes one: the draw list built,
//! its buttons named, the canvas rasterized. The best and the middle of
//! 80 frames at each place, the best being what a busy machine changes least: `cargo run -q --release --example frame`.

// A clock is read here and nowhere in the game: this only times it.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

#[allow(clippy::disallowed_types)]
fn main() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let places = [
        ("deck", "boat", "wait:30"),
        ("stern", "boat", "wait:20 down:160"),
        ("reef", "boat", "wait:20 ~105,0:10 up:100 up~0,5:30 up:160"),
        ("over", "boat", "wait:20 ~105,0:10 up:100 up:200 a:100"),
        ("dive", "dive", "wait:30"),
        ("trench", "trench", "wait:30"),
    ];
    let only = std::env::args().nth(1);
    for (name, start, script) in places.into_iter().filter(|(name, ..)| only.as_ref().is_none_or(|only| only == name)) {
        let tuning = Tuning { start: start.into(), ..Tuning::default() };
        let script = Script::parse_for::<World>(script).expect("a valid script");
        let run = Run::from_state(World::new(1, tuning), 0, script);
        let mut runner = run.runner();
        runner.run_to(run.end());
        let mut world = runner.into_state();
        let (mut build, mut raster) = (Vec::new(), Vec::new());
        for _ in 0..if only.is_some() { 6 } else { 80 } {
            world.step(&Input::NONE, &mut Vec::new());
            let began = Instant::now();
            let mut list = DrawList::new();
            world.draw(&mut list);
            abyss::hud::name_buttons(&mut list, Device::Keyboard);
            build.push(began.elapsed().as_secs_f64() * 1000.0);
            let began = Instant::now();
            let _ = rasterize_at(&list, &assets, CANVAS_SIZE, Overlay::Off);
            raster.push(began.elapsed().as_secs_f64() * 1000.0);
        }
        let told = |times: &mut Vec<f64>| {
            times.sort_by(f64::total_cmp);
            format!("{:5.1} ms at best, {:5.1} in the middle", times[0], times[times.len() / 2])
        };
        println!("{name:<7} list {}   canvas {}", told(&mut build), told(&mut raster));
    }
}
