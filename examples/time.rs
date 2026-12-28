//! Times the game's step and its frame, in milliseconds, at the dock and at
//! each scenario: `cargo run -q --release --example time`.

// A clock is read here and nowhere in the game: this only times it.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use abyss::crew::At;
use abyss::life::Kind;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

/// Four aboard in one room, all in each other's sight, with hunters outside.
fn crowd(world: &mut World) {
    let id = world.crew.get(1).aboard().expect("the first is aboard");
    let (at, feet) = match world.crafts.get(id) {
        Some(craft) => (craft.pos, [(58.0, 0.0), (70.0, 12.0), (70.0, -12.0), (98.0, 0.0)].map(|(x, y)| vec3(x, y, 2.0))),
        None => {
            let floor = world.crew.get(1).pos.z;
            let feet = [(-14.0, 0.0), (0.0, 12.0), (0.0, -12.0), (14.0, 0.0)].map(|(x, y)| vec3(x, y, floor));
            (world.crafts.bases[0].frame.pos + vec3(0.0, 0.0, 30.0), feet)
        }
    };
    for (member, feet) in (1..).zip(feet) {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos, diver.known) = (At::Deck { craft: id }, feet, true);
    }
    for off in [vec3(120.0, 120.0, 0.0), vec3(-120.0, 120.0, 5.0), vec3(0.0, -140.0, 0.0)] {
        let World { life, ids, tuning, .. } = &mut *world;
        life.loose(ids, &tuning.life, Kind::Lancer, at + off);
    }
}

/// Everyone who has been here holds nothing.
fn seats(world: &World) -> [Input; 4] {
    std::array::from_fn(|seat| {
        let member = seat as u8 + 1;
        let known = seat == 0 || world.crew.get(member).known;
        if known { Input { member, ..Input::NONE } } else { Input::AWAY }
    })
}

#[allow(clippy::disallowed_types)]
fn main() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    for start in ["deck", "dive", "ore", "trench", "afloat", "walker", "fishing", "ball", "grampus", "base", "fight", "squid", "sharks", "grampus x4", "base x4"] {
        let tuning = Tuning {
            start: start.trim_end_matches(" x4").into(),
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
        if start.ends_with("x4") {
            crowd(&mut world);
        }
        let mut events = Vec::new();
        let began = Instant::now();
        for _ in 0..600 {
            world.step_players(&seats(&world), &mut events);
        }
        let step = began.elapsed().as_secs_f64() * 1000.0 / 600.0;
        if start == "fight" {
            // Two blasts at their widest, near by.
            for (off, age) in [(90.0, 9), (150.0, 14)] {
                let pos = world.body(1) + vec3(off, off * 0.3, 0.0);
                world.arms.blasts.push(abyss::arms::Blast { pos, reach: 80.0, born: world.tick - age });
            }
        }
        // Each seat's frame, the least of many so a busy machine says less, and
        // the slowest seat of them.
        let frames = (0..4).filter(|seat| world.crew.seated(*seat).is_some()).map(|seat| {
            let mut list = DrawList::new();
            world.draw_seat(seat, &mut list);
            let mut frame = f64::MAX;
            for _ in 0..30 {
                let began = Instant::now();
                let _ = rasterize_at(&list, &assets, CANVAS_SIZE, Overlay::Off);
                frame = frame.min(began.elapsed().as_secs_f64() * 1000.0);
            }
            (frame, list.commands().len())
        });
        let frames: Vec<(f64, usize)> = frames.collect();
        let (frame, commands) = frames.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0)).expect("a seat");
        println!("{start:<10} step {step:.3} ms  frame {frame:.2} ms  {commands} commands");
    }
}
