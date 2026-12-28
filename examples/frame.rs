//! Where a frame's time goes, as the window makes one: the draw list built,
//! its buttons named, the canvas rasterized. The best and the middle of
//! 60 frames at each place, the best being what a busy machine changes least,
//! and how many things and triangles its list has, which it does not change at
//! all: `cargo run -q --release --example frame -- [PLACE...]`.

// A clock is read here and nowhere in the game: this only times it.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use abyss::crew::At;
use abyss::seabed::floor_height;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

/// Where a frame is made: a start and what is pressed from it, or a diver in the
/// sea at x and y, so far over the floor, who looks by a heading and a tilt in
/// degrees, a tilt over 0 down.
enum Place {
    After(&'static str, &'static str),
    Sea([f32; 5]),
}
use Place::{After, Sea};

const PLACES: [(&str, Place); 19] = [
    ("rig", After("platform", "up:1 wait:30")),
    ("rig_top", After("platform", "up:1 ~-320,60:10 wait:30")),
    ("rig_reef", Sea([3560.0, 4330.0, 20.0, 0.0, -6.0])),
    ("deck", After("boat", "wait:30")),
    ("stern", After("boat", "wait:20 down:160")),
    ("over", After("boat", "wait:20 ~105,0:10 up:100 up:200 a:100")),
    ("dive", After("dive", "wait:30")),
    ("sub", After("ore", "wait:30")),
    ("trench", After("trench", "wait:30")),
    ("reef", Sea([3130.0, 4290.0, 24.0, -120.0, 8.0])),
    ("reef_mid", Sea([3072.0, 4500.0, 40.0, 180.0, 14.0])),
    ("flats", Sea([3900.0, 4300.0, 30.0, 200.0, 6.0])),
    ("kelp", Sea([1400.0, 4100.0, 40.0, 0.0, 0.0])),
    ("grave", Sea([4500.0, 4260.0, 60.0, -30.0, 10.0])),
    ("wall", Sea([3000.0, 3060.0, 60.0, -90.0, 14.0])),
    ("dusk", Sea([2300.0, 2900.0, 40.0, 40.0, 8.0])),
    ("hollows", Sea([4500.0, 2500.0, 40.0, 0.0, 8.0])),
    ("vents", Sea([1500.0, 2350.0, 40.0, -120.0, 6.0])),
    ("floor", Sea([3072.0, 1000.0, 40.0, -90.0, 6.0])),
];

/// The world of a place, a few steps on.
fn world_at(place: &Place) -> World {
    let staged = |start: &str| World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    match *place {
        After(start, script) => {
            let script = Script::parse_for::<World>(script).expect("a valid script");
            let run = Run::from_state(staged(start), 0, script);
            let mut runner = run.runner();
            runner.run_to(run.end());
            runner.into_state()
        }
        Sea([x, y, up, heading, tilt]) => {
            let mut world = staged("deep");
            let diver = &mut world.crew.divers[0];
            (diver.at, diver.pos) = (At::Water, vec3(x, y, (floor_height(x, y) + up).min(-20.0)));
            (diver.heading, diver.tilt) = (heading.to_radians(), tilt.to_radians());
            world
        }
    }
}

/// The triangles of a list's solids.
fn triangles(list: &DrawList, assets: &Assets) -> usize {
    let names = list.commands().iter().filter_map(|command| match command.op {
        Op::Solid { name, .. } => Some(name),
        _ => None,
    });
    names.filter_map(|name| assets.mesh(name)).map(|mesh| mesh.triangles().len()).sum()
}

#[allow(clippy::disallowed_types)]
fn main() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let only: Vec<String> = std::env::args().skip(1).collect();
    for (name, place) in PLACES.iter().filter(|(name, _)| only.is_empty() || only.iter().any(|only| only == name)) {
        let mut world = world_at(place);
        let (mut build, mut raster) = (Vec::new(), Vec::new());
        let mut counts = (0, 0);
        for _ in 0..60 {
            // One who is put somewhere stays there, whatever comes by.
            if let After(..) = place {
                world.step(&Input::NONE, &mut Vec::new());
            } else {
                world.tick += 1;
            }
            let began = Instant::now();
            let mut list = DrawList::new();
            world.draw(&mut list);
            abyss::hud::name_buttons(&mut list, Device::Keyboard);
            build.push(began.elapsed().as_secs_f64() * 1000.0);
            // A window that the processor draws has no light of waves and no halos.
            list.leave_out_effects();
            let began = Instant::now();
            let _ = rasterize_at(&list, &assets, CANVAS_SIZE, Overlay::Off);
            raster.push(began.elapsed().as_secs_f64() * 1000.0);
            counts = (list.commands().len(), triangles(&list, &assets));
        }
        let told = |times: &mut Vec<f64>| {
            times.sort_by(f64::total_cmp);
            format!("{:5.2} ms ({:5.2})", times[0], times[times.len() / 2])
        };
        println!("{name:<9} list {}  canvas {}  {:>5} things {:>7} triangles", told(&mut build), told(&mut raster), counts.0, counts.1);
    }
}
