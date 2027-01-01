//! Draws the sea from any place, with nothing of a player in it, to
//! `out/view/NAME.png`:
//! `cargo run -q --release --example view -- NAME X Y Z HEADING TILT [TICK]`,
//! the heading and the tilt in degrees, a tilt over 0 looking down. More than
//! one view may follow, each its own NAME; with `list` in place of a view it
//! draws the kept ones of the places worth a look. What grows and lives there
//! lights what is near it, and no diver's lamp does.

// A clock is read here and nowhere in the game: this only times a frame.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use abyss::seabed::floor_height;
use abyss::sub::facing;
use abyss::lamps;
use abyss::life::{Around, Life};
use abyss::mining::Mining;
use abyss::water::{Hidden, Round, Side, draw_scene, finish};
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

const KEPT: [(&str, [f32; 6]); 26] = [
    ("boat_north", [3072.0, 4380.0, 46.0, -90.0, 18.0, 60.0]),
    ("boat_down", [3072.0, 4380.0, 60.0, -140.0, 38.0, 60.0]),
    ("boat_far", [3072.0, 4380.0, 30.0, 20.0, 2.0, 60.0]),
    ("cay", [3300.0, 4200.0, 40.0, -45.0, 12.0, 60.0]),
    ("reef", [3130.0, 4290.0, -30.0, -120.0, 8.0, 60.0]),
    ("reef_up", [3072.0, 4300.0, -48.0, -60.0, -25.0, 60.0]),
    ("reef_edge", [3000.0, 3600.0, -60.0, 90.0, 4.0, 60.0]),
    ("blue_hole", [2760.0, 4470.0, -24.0, 180.0, 40.0, 60.0]),
    ("kelp", [1400.0, 4100.0, -110.0, 0.0, 0.0, 60.0]),
    ("ship", [4620.0, 4260.0, -130.0, -42.0, 18.0, 60.0]),
    ("ship_near", [4700.0, 4030.0, -200.0, -10.0, 10.0, 60.0]),
    ("hold", [4850.0, 3990.0, -215.0, -62.0, 4.0, 60.0]),
    ("wall", [3000.0, 3060.0, -240.0, -90.0, 20.0, 60.0]),
    ("hall", [4330.0, 2620.0, -330.0, -45.0, 0.0, 60.0]),
    ("vents", [1500.0, 2350.0, -500.0, -120.0, 4.0, 60.0]),
    ("trench", [3072.0, 1000.0, -980.0, -90.0, 8.0, 60.0]),
    ("boat_east", [3072.0, 4380.0, 46.0, 3.0, 2.0, 60.0]),
    ("gate", [5250.0, 4640.0, 46.0, -6.0, 2.0, 60.0]),
    ("lantern", [6900.0, 4400.0, 40.0, -30.0, 4.0, 60.0]),
    ("lagoon", [7480.0, 4440.0, -22.0, -30.0, 6.0, 60.0]),
    ("lantern_reef", [7300.0, 4640.0, -14.0, 60.0, 14.0, 60.0]),
    ("keyhole", [7640.0, 5160.0, -80.0, -90.0, -2.0, 60.0]),
    ("amber", [8480.0, 4860.0, -110.0, -60.0, 0.0, 60.0]),
    ("barges", [6900.0, 3600.0, -150.0, -60.0, 14.0, 60.0]),
    ("drop", [7300.0, 2960.0, -240.0, -90.0, 20.0, 60.0]),
    ("galleries", [7850.0, 2330.0, -320.0, -40.0, 0.0, 60.0]),
];

#[allow(clippy::disallowed_types)]
fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let mut views: Vec<(String, [f32; 6])> = Vec::new();
    if words.first().is_none_or(|word| word == "list") {
        let tick = words.get(1).and_then(|word| word.parse::<f32>().ok());
        for (name, mut view) in KEPT {
            view[5] = tick.unwrap_or(view[5]);
            views.push((name.to_string(), view));
        }
    } else {
        let mut name = String::new();
        let mut numbers: Vec<f32> = Vec::new();
        for word in words.iter().chain([&"end".to_string()]) {
            if let Ok(number) = word.parse::<f32>() {
                numbers.push(number);
                continue;
            }
            if let [x, y, z, heading, tilt, rest @ ..] = numbers.as_slice() {
                let tick = rest.first().copied().unwrap_or(60.0);
                views.push((name.clone(), [*x, *y, *z, *heading, *tilt, tick]));
            }
            numbers.clear();
            name.clone_from(word);
        }
    }
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let mut tuning = Tuning::default();
    if let Some(reach) = std::env::var("SHADOW_REACH").ok().and_then(|v| v.parse().ok()) {
        tuning.water.shadow_reach = reach;
    }
    std::fs::create_dir_all("out/view").expect("the folder is made");
    for (name, [x, y, z, heading, tilt, tick]) in views {
        // Never in the floor, whatever the numbers say.
        let eye = vec3(x, y, z.max(floor_height(x, y) + 14.0));
        let way = facing(heading.to_radians(), tilt.to_radians());
        let camera = Camera3::look(eye, eye + way * 100.0).angle(tuning.camera.view_angle);
        // What lives there, two seconds after it woke.
        let (mut life, mut ids, mut rng) = (Life::default(), Ids::new(), Rng::new(1));
        let from = tick as u32;
        life.tend_now(&[eye], &tuning.life, from, &mut ids);
        for step in from + 1..=from + 120 {
            life.step(Around { prey: &[], walls: &|_, _| false, bulks: &[], held: None }, &tuning.life, step, &mut rng, &mut ids, &mut Vec::new());
        }
        let mut list = DrawList::new();
        let mining = Mining::default();
        draw_scene(&mut list, camera, eye, tick as u32, &tuning.water, Hidden::NOTHING, 0.0, &|d, side, reach| {
            if side == Side::Under {
                mining.draw(d, eye, reach, tick as u32, Hidden::NOTHING);
                life.draw(d, eye, reach, tick as u32, &|_, _| false, &[]);
                lamps::of_the_sea(d, &camera, reach, tick as u32, &tuning.lamps, &mining, &life);
            }
        });
        finish(&mut list, eye, tick as u32, Round::Open);
        // The least of eight, so a busy machine says less.
        let mut time = f64::MAX;
        let mut frame = None;
        for _ in 0..8 {
            let began = Instant::now();
            abyss::hud::name_buttons(&mut list, Device::Keyboard);
            frame = Some(rasterize_at(&list, &assets, CANVAS_SIZE, Overlay::Off));
            time = time.min(began.elapsed().as_secs_f64() * 1000.0);
        }
        let Some(frame) = frame else {
            continue;
        };
        (frame.to_image())
            .write_png(format!("out/view/{name}.png"), 1)
            .expect("the picture is written");
        println!("{name:<12} {time:6.1} ms  {} commands", list.commands().len());
        // PICK=X,Y: the faces under a pixel, the nearest first.
        if let Some((x, y)) = std::env::var("PICK").ok().and_then(|at| at.split_once(',').map(|(x, y)| (x.parse(), y.parse()))) {
            let mut faces = engine::pixel_faces_at(&list, &assets, CANVAS_SIZE, x.expect("a number"), y.expect("a number"));
            faces.sort_by_key(|face| face.depth);
            for face in faces.iter().take(8) {
                println!("    {face:?} {:?}", list.commands()[face.command].op);
            }
        }
        if std::env::var_os("PARTS").is_some() {
            parts(&list, &assets);
        }
    }
}

/// What each kind of thing in a frame costs: how many, their triangles in all.
fn parts(list: &DrawList, assets: &Assets) {
    let mut kinds: Vec<&'static str> = Vec::new();
    for command in list.commands() {
        if let Some(tag) = &command.tag
            && !kinds.contains(&tag.kind)
        {
            kinds.push(tag.kind);
        }
    }
    for kind in kinds {
        let faces: usize = (list.tagged(kind))
            .filter_map(|command| match command.op {
                Op::Solid { name, .. } => Some(name),
                _ => None,
            })
            .filter_map(|name| assets.mesh(name))
            .map(|mesh| mesh.triangles().len())
            .sum();
        println!("    {kind:<14} {:>4} things {faces:>6} faces", list.tagged(kind).count());
    }
}
