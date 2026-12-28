//! Draws the rig from places round it, to `out/rig/NAME.png`:
//! `cargo run -q --release --example rig`, all of them, or the ones named. With `+` a
//! boat lies in its drydock. The places are in the rig's own frame. And what a player
//! sees at its desks, HUD and all: PLAYED.

use abyss::craft::CraftKind;
use abyss::rig;
use abyss::crew::At;
use abyss::supply::contracts::ContractId;
use abyss::{CANVAS_SIZE, Tuning, USE, World};
use engine::assets::Assets;
use engine::prelude::*;

/// A name, the step of the day, the eye and what it looks at.
const VIEWS: [(&str, u32, [f32; 3], [f32; 3]); 14] = [
    ("reef", 0, [-420.0, 260.0, 26.0], [-10.0, 0.0, 74.0]),
    ("sea+", 0, [430.0, -330.0, 40.0], [20.0, 0.0, 66.0]),
    ("mouth+", 0, [63.0, -330.0, 22.0], [63.0, 0.0, 44.0]),
    ("above+", 0, [260.0, 330.0, 300.0], [0.0, 0.0, 20.0]),
    ("deck", 0, [-14.0, 70.0, 27.0], [-60.0, -60.0, 26.0]),
    ("stations", 0, [-40.0, -34.0, 27.0], [-60.0, -90.0, 16.0]),
    ("table", 0, [-58.0, 14.0, 27.0], [-92.0, -18.0, 12.0]),
    ("console+", 0, [-26.0, -48.0, 27.0], [30.0, -20.0, 10.0]),
    ("top", 0, [-52.0, -30.0, 82.0], [-110.0, 50.0, 80.0]),
    ("mast", 0, [-60.0, 60.0, 82.0], [-84.0, -34.0, 120.0]),
    ("below", 0, [230.0, 190.0, -60.0], [40.0, 0.0, -50.0]),
    ("below_reef", 0, [-230.0, 40.0, -22.0], [-60.0, 0.0, -20.0]),
    ("below_up+", 0, [63.0, 60.0, -80.0], [63.0, -40.0, 0.0]),
    ("night+", 69_120, [300.0, -300.0, 30.0], [0.0, 0.0, 60.0]),
];

/// A name, where one stands on the rig, the way they look, whether they press `use`, and
/// what lies in the drydock.
type Stands = (&'static str, [f32; 2], f32, bool, Option<CraftKind>);
const PLAYED: [Stands; 5] = [
    ("orders", [-20.0, -77.0], -1.57, true, None),
    ("chart", [-84.0, 1.0], -1.57, true, None),
    ("quay", [3.0, -52.0], 0.35, false, Some(CraftKind::Tender)),
    ("refit", [-6.0, -32.0], 0.0, true, Some(CraftKind::Pike)),
    ("gate", [-118.0, -6.0], 3.1, false, None),
];

/// What a player sees who stands on the rig.
fn played(at: [f32; 2], heading: f32, uses: bool, docked: Option<CraftKind>) -> DrawList {
    let mut world = World::new(1, Tuning::default());
    if let Some(kind) = docked {
        let at = if kind == CraftKind::Pike { vec3(40.0, -30.0, -2.0) } else { vec3(63.0, -56.0, 0.0) };
        world.add_craft(kind, rig::AT + at, -std::f32::consts::FRAC_PI_2);
        world.supply.has_boat = kind == CraftKind::Tender;
    }
    world.supply.contracts.met = [ContractId::FirstClaim, ContractId::WorkingKit].into();
    world.supply.credits = 370;
    let step = |world: &mut World, input: Input| world.step_players(&[input], &mut Vec::new());
    step(&mut world, Input { up: true, ..Input::NONE });
    let craft = world.crafts.rig().id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Deck { craft }, vec3(at[0], at[1], rig::DECK), heading);
    step(&mut world, Input::NONE);
    if uses {
        step(&mut world, Input::NONE.holding(USE));
    }
    for _ in 0..60 {
        step(&mut world, Input::NONE);
    }
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    abyss::hud::name_buttons(&mut d, engine::Device::Keyboard);
    d
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/rig").expect("the folder can be made");
    let named = |name: &str| words.is_empty() || words.iter().any(|word| word == name.trim_end_matches('+'));
    for (name, tick, eye, at) in VIEWS.into_iter().filter(|(name, ..)| named(name)) {
        let mut world = World::new(1, Tuning::default());
        world.tick += 240 + tick;
        if name.ends_with('+') {
            world.add_craft(CraftKind::Tender, rig::AT + vec3(63.0, -56.0, 0.0), -std::f32::consts::FRAC_PI_2);
        }
        let place = |[x, y, z]: [f32; 3]| rig::AT + vec3(x, y, z);
        let mut d = DrawList::new();
        world.draw_from(&mut d, (place(eye), place(at)));
        let path = format!("out/rig/{}.png", name.trim_end_matches('+'));
        rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off).write_png(&path, 1).expect("the picture is written");
        println!("{path}");
    }
    if named("title") {
        let mut d = DrawList::new();
        World::new(1, Tuning::default()).draw_seat(0, &mut d);
        rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off).write_png("out/rig/title.png", 1).expect("the picture is written");
    }
    for (name, at, heading, uses, docked) in PLAYED.into_iter().filter(|(name, ..)| named(name)) {
        let path = format!("out/rig/{name}.png");
        rasterize_at(&played(at, heading, uses, docked), &assets, CANVAS_SIZE, Overlay::Off).write_png(&path, 1).expect("the picture is written");
        println!("{path}");
    }
}
