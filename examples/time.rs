//! Times the game's step and its frame, in milliseconds, at the dock and at
//! each scenario: `cargo run -q --release --example time`.

// A clock is read here and nowhere in the game: this only times it.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

#[allow(clippy::disallowed_types)]
fn main() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    for start in ["deck", "dive", "ore", "trench", "grampus", "base"] {
        let tuning = Tuning {
            start: start.into(),
            ..Tuning::default()
        };
        let mut tuning = tuning;
        if std::env::args().any(|a| a == "--no-shadows") {
            tuning.water.shadow_steps = 0;
        }
        if let Some(reach) = std::env::var("SHADOW_REACH").ok().and_then(|v| v.parse().ok()) {
            tuning.water.shadow_reach = reach;
        }
        let mut world = World::new(1, tuning);
        let mut events = Vec::new();
        let began = Instant::now();
        for _ in 0..600 {
            world.step(&Input::NONE, &mut events);
        }
        let step = began.elapsed().as_secs_f64() * 1000.0 / 600.0;
        let mut list = DrawList::new();
        world.draw(&mut list);
        // The least of many, so a busy machine says less.
        let mut frame = f64::MAX;
        for _ in 0..30 {
            let began = Instant::now();
            let _ = rasterize_at(&list, &assets, CANVAS_SIZE, Overlay::Off);
            frame = frame.min(began.elapsed().as_secs_f64() * 1000.0);
        }
        println!(
            "{start:<7} step {step:.3} ms  frame {frame:.2} ms  {} commands",
            list.commands().len()
        );
    }
}
