//! Draws the giants of the sea with a sub by them for scale, as a diver sees them
//!, to `out/giants/NAME.png`: `cargo run -q --release
//! --example giants -- [NAME...]`. `map` lists them all and draws the sea from above
//! with a dot for each; `film NAME` drives ahead from a view.

use std::collections::BTreeMap;

use abyss::craft::CraftKind;
use abyss::crew::At;
use abyss::giants::{Grows, all};
use abyss::seabed::{EAST, SOUTH, Zone, floor_height};
use abyss::ways::heading_tilt;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

/// The step of the pictures: a morning.
const MORNING: u32 = 60;

/// Who looks from where at what, the subs that are there, each with its heading in
/// degrees, and whether the diver looks out of the first of them, as its pilot.
struct View {
    name: &'static str,
    from: Vec3,
    to: Vec3,
    subs: &'static [(CraftKind, Vec3, f32)],
    pilots: bool,
}

const fn view(name: &'static str, from: Vec3, to: Vec3, subs: &'static [(CraftKind, Vec3, f32)], pilots: bool) -> View {
    View { name, from, to, subs, pilots }
}

use CraftKind::{Grampus, Pike};

const VIEWS: [View; 14] = [
    view("kelp-grove", vec3(1330.0, 4215.0, -96.0), vec3(1480.0, 4110.0, -76.0), &[(Pike, vec3(1405.0, 4172.0, -84.0), 215.0)], false),
    view("kelp-pike", vec3(1420.0, 4180.0, -80.0), vec3(1560.0, 4080.0, -80.0), &[(Pike, vec3(1420.0, 4180.0, -80.0), -35.0)], true),
    view("kelp-grampus", vec3(1330.0, 4460.0, -80.0), vec3(1480.0, 4330.0, -70.0), &[(Grampus, vec3(1500.0, 4310.0, -90.0), 40.0)], false),
    view("wall-shelf", vec3(3150.0, 3110.0, -225.0), vec3(3070.0, 3215.0, -170.0), &[(Pike, vec3(3085.0, 3200.0, -205.0), 20.0)], false),
    view("wall-low", vec3(2230.0, 2700.0, -420.0), vec3(2160.0, 2600.0, -380.0), &[(Pike, vec3(2190.0, 2610.0, -405.0), 60.0)], false),
    view("wall-fans", vec3(2560.0, 2600.0, -360.0), vec3(2400.0, 2720.0, -340.0), &[(Pike, vec3(2460.0, 2660.0, -350.0), 100.0)], false),
    view("wall-grampus", vec3(2700.0, 2520.0, -420.0), vec3(2900.0, 2720.0, -370.0), &[(Grampus, vec3(2860.0, 2560.0, -390.0), 170.0)], false),
    view("trees", vec3(3650.0, 1120.0, -930.0), vec3(3800.0, 860.0, -830.0), &[(Grampus, vec3(3900.0, 800.0, -890.0), 200.0)], false),
    view("trees-pike", vec3(3700.0, 1130.0, -940.0), vec3(3796.0, 916.0, -850.0), &[(Pike, vec3(3700.0, 1130.0, -940.0), -65.0)], true),
    view("trees-up", vec3(3850.0, 1010.0, -960.0), vec3(3796.0, 916.0, -800.0), &[(Pike, vec3(3830.0, 960.0, -900.0), 10.0)], false),
    view("bones", vec3(3800.0, 520.0, -920.0), vec3(3500.0, 530.0, -940.0), &[(Grampus, vec3(3470.0, 526.0, -932.0), 0.0)], false),
    view("bones-in", vec3(3660.0, 540.0, -950.0), vec3(3400.0, 530.0, -950.0), &[(Pike, vec3(3560.0, 520.0, -950.0), 180.0)], true),
    view("bones-skull", vec3(3880.0, 700.0, -985.0), vec3(3760.0, 660.0, -960.0), &[(Pike, vec3(3830.0, 640.0, -960.0), 170.0)], false),
    view("wall-bones", vec3(1960.0, 2680.0, -370.0), vec3(1700.0, 2590.0, -370.0), &[(Pike, vec3(1820.0, 2610.0, -380.0), 180.0)], false),
];

fn look(view: &View) -> World {
    let mut world = World::new(1, Tuning { start: "deep".into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tick = MORNING;
    let above = |at: Vec3, room: f32| at.ground().at_height(at.z.max(floor_height(at.x, at.y) + room));
    let mut first = None;
    for &(kind, at, heading) in view.subs {
        let id = world.add_craft(kind, above(at, if kind == Grampus { 60.0 } else { 16.0 }), heading.to_radians());
        first = first.or(Some(id));
    }
    let from = above(view.from, 14.0);
    let (heading, tilt) = heading_tilt(view.to - from);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = match first {
        Some(craft) if view.pilots => (At::Helm { craft }, Vec3::ZERO),
        _ => (At::Water, from),
    };
    (diver.heading, diver.tilt) = (heading, tilt);
    for _ in 0..4 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    world
}

fn main() {
    std::fs::create_dir_all("out/giants").expect("the folder is made");
    let named: Vec<String> = std::env::args().skip(1).collect();
    if named.iter().any(|name| name == "map") {
        return map();
    }
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    // What the pilot of a view sees as they drive ahead, twelve pictures a third of a
    // second apart: `film NAME`.
    if let [film, name] = named.as_slice()
        && film == "film"
    {
        let mut world = look(VIEWS.iter().find(|view| view.name == name).expect("a view"));
        for shot in 0..12 {
            for _ in 0..20 {
                world.step(&Input { up: true, ..Input::NONE }, &mut Vec::new());
            }
            let mut d = DrawList::new();
            world.draw_seat(0, &mut d);
            abyss::hud::name_buttons(&mut d, Device::Keyboard);
            rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off).write_png(format!("out/giants/film-{name}-{shot:02}.png"), 1).expect("the picture is written");
        }
        return;
    }
    for view in VIEWS.iter().filter(|view| named.is_empty() || named.iter().any(|name| *name == view.name)) {
        let mut d = DrawList::new();
        look(view).draw_seat(0, &mut d);
        abyss::hud::name_buttons(&mut d, Device::Keyboard);
        let frame = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
        frame.write_png(format!("out/giants/{}.png", view.name), 2).expect("the picture is written");
    }
}

/// The giants counted, and the sea from above with them.
fn map() {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for giant in all() {
        *counts.entry(format!("{:?} {:?}", Zone::at(giant.at.ground()), giant.grows)).or_default() += 1;
    }
    println!("{counts:#?}");
    for giant in all().iter().filter(|giant| matches!(giant.grows, Grows::Fan(_) | Grows::Shelf(_) | Grows::Tree | Grows::Skull)) {
        println!("{:?} at {:.0}, {:.0}, {:.0}, turned {:.2}, {:.0} high", giant.grows, giant.at.x, giant.at.y, giant.at.z, giant.turn, giant.high);
    }
    // From above: the depth, and each giant as a dot of its size.
    let side = 1152usize;
    let down = (side as f32 * SOUTH / EAST) as usize;
    let mut pixels = vec![Color::rgb(0, 0, 0); side * down];
    let step = EAST / side as f32;
    for (n, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = ((n % side) as f32 * step, (n / side) as f32 * step);
        let deep = (-floor_height(x, y) / 1100.0).clamp(0.0, 1.0);
        *pixel = Color::rgb((200.0 * (1.0 - deep)) as u8, (220.0 * (1.0 - deep * 0.8)) as u8, 230 - (90.0 * deep) as u8);
    }
    for giant in all() {
        let color = match giant.grows {
            Grows::Kelp { .. } => Color::rgb(20, 90, 30),
            Grows::Fan(_) => Color::rgb(200, 40, 70),
            Grows::Shelf(_) => Color::rgb(240, 150, 40),
            Grows::Tree => Color::rgb(90, 255, 230),
            _ => Color::rgb(255, 250, 220),
        };
        let (cx, cy) = ((giant.at.x / step) as i32, (giant.at.y / step) as i32);
        let round = if matches!(giant.grows, Grows::Kelp { .. }) { 1 } else { (giant.wide / step * 0.5) as i32 };
        for (dy, dx) in (-round..=round).flat_map(|dy| (-round..=round).map(move |dx| (dy, dx))) {
            let at = ((cy + dy) * side as i32 + cx + dx) as usize;
            if dx * dx + dy * dy <= round * round && at < pixels.len() {
                pixels[at] = color;
            }
        }
    }
    std::fs::write("out/giants/map.png", engine::rgba_png_bytes(side as u32, down as u32, &pixels)).expect("the picture is written");
}
