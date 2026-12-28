//! What a climb in a base costs and shows, step by step, from the foot of the shaft of
//! the start `shaft` to its next floor, or down from there: `cargo run -q --release
//! --example climb -- [up|down] [EVERY]`. For each step it prints the height of the eye
//! over the floor, how long the step, the draw list and the canvas took, the best of
//! five, and how many things and triangles are drawn; and each EVERY steps it puts a
//! picture in `out/climb/`, for `scripts/sheet.py`.

// A clock is read here and nowhere in the game: this only times it.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use abyss::{CANVAS_SIZE, Tuning, USE, World};
use engine::assets::Assets;
use engine::prelude::*;

#[allow(clippy::disallowed_types)]
fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let down = words.first().is_some_and(|word| word == "down");
    let every: usize = words.get(1).map_or(0, |every| every.parse().expect("steps"));
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    std::fs::create_dir_all("out/climb").expect("the folder can be made");
    let mut world = World::new(1, Tuning { start: words.get(2).cloned().unwrap_or("shaft".into()), ..Tuning::default() });
    let climb = |world: &mut World| {
        world.step(&Input::NONE.holding(USE), &mut Vec::new());
    };
    if down {
        climb(&mut world);
        for _ in 0..100 {
            world.step(&Input::NONE, &mut Vec::new());
        }
        world.crew.get_mut(1).tilt = 0.9;
    }
    let from = world.crew.get(1).pos.z;
    let ms = |began: Instant| began.elapsed().as_secs_f64() * 1000.0;
    let mut worst = [0.0f64; 3];
    for step in 0..90 {
        let began = Instant::now();
        if step == 5 { climb(&mut world) } else { world.step(&Input::NONE, &mut Vec::new()) };
        let stepped = ms(began);
        let (mut listed, mut drawn, mut counts) = (f64::MAX, f64::MAX, (0, 0));
        for _ in 0..5 {
            let began = Instant::now();
            let mut list = DrawList::new();
            world.draw(&mut list);
            listed = listed.min(ms(began));
            let mut plain = list.clone();
            plain.leave_out_effects();
            let began = Instant::now();
            let _ = rasterize_at(&plain, &assets, CANVAS_SIZE, Overlay::Off);
            drawn = drawn.min(ms(began));
            let faces = list.commands().iter().filter_map(|command| match command.op {
                Op::Solid { name, .. } => assets.mesh(name).map(|mesh| mesh.triangles().len()),
                _ => None,
            });
            counts = (list.commands().len(), faces.sum::<usize>());
        }
        let up = world.crew.get(1).pos.z - from;
        println!("{step:>3} up {up:>6.2}  step {stepped:5.2}  list {listed:5.2}  canvas {drawn:5.2} ms  {:>5} things {:>7} triangles", counts.0, counts.1);
        for (most, now) in worst.iter_mut().zip([stepped, listed, drawn]) {
            *most = most.max(now);
        }
        if every > 0 && step % every == 0 {
            let mut list = DrawList::new();
            world.draw(&mut list);
            abyss::hud::name_buttons(&mut list, Device::Keyboard);
            rasterize_at(&list, &assets, CANVAS_SIZE, Overlay::Off).write_png(format!("out/climb/{step:02}.png"), 1).expect("a picture");
        }
    }
    println!("worst: step {:.2}, list {:.2}, canvas {:.2} ms", worst[0], worst[1], worst[2]);
}
