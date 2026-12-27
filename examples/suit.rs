//! Draws how the walking suit moves as strips of film, a row a move, to
//! `out/suit/NAME.png`: `cargo run -q --example suit` for all of them, or
//! `-- NAME EVERY WAY` for one, its steps apart and the degrees it is seen from: 0 is
//! from its right side, 90 from ahead. The posts on the ground stand still in the
//! world, so a foot that slides shows against them. `-- views` draws what a player
//! sees of it from a few places instead.

use abyss::crew::At;
use abyss::heights::BASE_SITE;
use abyss::seabed::floor_height;
use abyss::walker::{self, Body};
use abyss::ways::{aside, facing};
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Device;
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;

const COLUMNS: usize = 12;
const ACROSS: f32 = 34.0;

/// A move: its name, the script, the first step drawn and the steps between two.
const MOVES: &[(&str, &str, u64, u64)] = &[
    ("walk", "up:400", 90, 4),
    ("back", "down:400", 90, 4),
    ("aside", "right:400", 90, 4),
    ("starts", "wait:10 up:60 wait:60", 10, 6),
    ("turns", "~60,0 ~60,0 ~60,0 ~60,0 ~60,0 ~60,0 ~60,0 ~60,0 wait:120", 1, 6),
    ("leaps", "up+a:70 up:200", 1, 14),
    ("drops", "a:110 b:200", 100, 7),
    ("punches", "wait:10 fire wait:80", 11, 3),
    ("drills", "wait:10 mine:60 wait:60", 10, 5),
    ("braces", "wait:10 b:60 wait:60", 10, 5),
];

const VIEWS: &[(&str, &str, &str)] = &[
    ("stands", "walker", "wait:30"),
    ("walks", "walker", "down:60 up:60"),
    ("leaps", "walker", "down+a:60"),
    ("drills", "walker", "up:18 mine:40"),
    ("punches", "walker", "fire wait:8"),
    ("cradle", "grampus", "wait:5"),
];

fn main() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    std::fs::create_dir_all("out/suit").expect("a folder");
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|name| name == "views") {
        for (name, start, script) in VIEWS {
            view(&assets, name, start, script);
        }
        return;
    }
    for (name, script, from, every) in MOVES.iter().filter(|(name, ..)| args.is_empty() || args[0] == *name) {
        let every = args.get(1).map_or(*every, |every| every.parse().expect("steps"));
        let way: f32 = args.get(2).map_or(0.0, |way| way.parse().expect("degrees"));
        let mut d = DrawList::new();
        d.clear(Color::hex(0x2a_6f_88));
        let rows = if args.is_empty() { 1 } else { 2 };
        let down = 44.0;
        let middle = vec3((COLUMNS - 1) as f32 / 2.0 * ACROSS, 0.0, 14.0 - (rows - 1) as f32 * down / 2.0);
        d.scene(Camera3::look(middle + vec3(0.0, 900.0, 40.0), middle).height(rows as f32 * down))
            .light(vec3(-0.4, 0.7, 0.9))
            .soft();
        for row in 0..rows {
            let from = from + row as u64 * every * COLUMNS as u64;
            film(&mut d, script, from, every, way, -(row as f32) * down);
        }
        d.end_scene();
        let picture = rasterize_at(&d, &assets, (COLUMNS as u32 * 160, rows as u32 * 207), Overlay::Off);
        picture.write_png(format!("out/suit/{name}.png"), 1).expect("a picture");
        println!("out/suit/{name}.png");
    }
}

fn started(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn film(d: &mut DrawList, script: &str, from: u64, every: u64, way: f32, top: f32) {
    let mut world = started("walker");
    // Over the levelest ground there is.
    let id = world.crew.get(1).helm().expect("a driver");
    let craft = world.crafts.get_mut(id).expect("the suit");
    craft.pos = BASE_SITE.ground().at_height(floor_height(BASE_SITE.x, BASE_SITE.y) + walker::STANDS);
    craft.tilt = 0.0;
    let script = Script::parse_for::<World>(script).expect("a script");
    let mut events = Vec::new();
    for step in 0..from + every * COLUMNS as u64 {
        let on = step.checked_sub(from).filter(|on| on.is_multiple_of(every));
        if let Some(on) = on {
            let craft = world.crafts.get(id).expect("the suit");
            let slot = vec3((on / every) as f32 * ACROSS, 0.0, top);
            let floor = floor_height(craft.pos.x, craft.pos.y).max(craft.pos.z - walker::STANDS - 14.0);
            let turn = Turn3::about_z(-craft.heading + way.to_radians());
            let own = craft.pos.ground().at_height(floor);
            let put = |at: Vec3| slot + turn.apply(at - own);
            let mut body = Body::of(craft);
            let by = way.to_radians() - craft.heading;
            body.pos = put(body.pos);
            body.heading += by;
            body.legs.heading += by;
            for foot in &mut body.legs.feet {
                (foot.at, foot.from.0) = (put(foot.at), put(foot.from.0));
                foot.heading += by;
                foot.from.1 += by;
            }
            walker::draw(&body, (&craft.fits, &craft.look), d, world.tick, &|_| 1.0);
            // The ground, and posts that stand on it.
            for part in -1..=1 {
                let at = own.ground() + (facing(craft.heading, 0.0) * (part as f32 * 11.0)).ground();
                let high = floor_height(at.x, at.y);
                d.block(put(at.at_height(high - 1.0)), vec3(11.0, 26.0, 2.0), Color::hex(0xc8_b4_84)).turn(way.to_radians()).no_shadow();
            }
            let ahead = facing(craft.heading, 0.0).ground();
            let along = own.ground().dot(ahead);
            for post in ((along - 16.0) / 8.0).ceil() as i32..=((along + 16.0) / 8.0) as i32 {
                let at = own.ground() + ahead * (post as f32 * 8.0 - along) + aside(craft.heading).ground() * 12.0;
                let high = floor_height(at.x, at.y);
                let color = if post % 4 == 0 { Color::hex(0xe0_50_40) } else { Color::hex(0x40_30_30) };
                d.block(put(at.at_height(high + 0.6)), vec3(0.6, 0.6, 1.6), color).no_shadow();
            }
        }
        let input = script.input_at(step);
        world.step(&input, &mut events);
    }
}

fn view(assets: &Assets, name: &str, start: &str, script: &str) {
    let mut world = started(start);
    if name == "cradle" {
        let ship = world.crew.get(1).helm().expect("a helm");
        let diver = world.crew.get_mut(1);
        diver.at = At::Deck { craft: ship };
        diver.pos = vec3(36.0, -17.0, abyss::craft::grampus::LOWER);
        diver.heading = 1.05;
        diver.tilt = 0.08;
    }
    let script = Script::parse_for::<World>(script).expect("a script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
    }
    let world = runner.into_state();
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    d.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
    let picture = rasterize_at(&d, assets, CANVAS_SIZE, Overlay::Off);
    picture.write_png(format!("out/suit/view-{name}.png"), 1).expect("a picture");
    println!("out/suit/view-{name}.png");
}
