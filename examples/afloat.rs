//! Draws a PIKE at the surface as others see it, to `out/afloat/NAME.png`, twice
//! the canvas: from the boat's deck, from the water, from under it, pressed to the
//! boat's side, sinking away, and by night; and on the boat's davit, drawn up to it,
//! hanging there from the water and by night, and let down with its pilot. `cargo run -q --example afloat --
//! NAME...` draws those named, and none named all of them. What its own pilot sees
//! is `cargo sim run --set start=afloat --input "b:46" --sheet every:4`.

use abyss::craft::fit::Fitting;
use abyss::craft::look::Paint;
use abyss::craft::{Craft, CraftKind};
use abyss::crew::At;
use abyss::surface::DAY;
use abyss::ways::heading_tilt;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Device;
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;

const VIEWS: [&str; 13] =
    ["deck", "near", "awash", "swim", "under", "side", "night", "hoist", "hung", "beneath", "dusk", "lower", "wheel"];

/// The place of a PIKE from the boat's middle, in her frame, and how it faces.
const LIES: Vec3 = vec3(-152.0, 24.0, 0.0);

fn sub(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).expect("a sub")
}

/// Member 1 at `from`, in the boat's frame, on her deck or in the water, looking at
/// a PIKE at `lies` with nobody in it.
fn seen(from: Vec3, swims: bool, lies: Vec3, tick: u32) -> World {
    let mut world = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tick = tick;
    let boat = world.crafts.home().clone();
    let id = world.add_craft(CraftKind::Pike, boat.frame().to_world(lies), boat.heading + 0.7);
    let craft = world.crafts.get_mut(id).expect("the sub");
    craft.look.paint = Paint::Coral;
    craft.fits.put(0, Fitting::PikePlating).expect("it is a PIKE's");
    for _ in 0..20 {
        world.step(&Input::NONE, &mut Vec::new());
        // Held where the picture wants it.
        world.crafts.get_mut(id).expect("the sub").pos.z = lies.z;
    }
    let (to, tick) = (sub(&world).pos, world.tick);
    let diver = world.crew.get_mut(1);
    let eyes = if swims {
        (diver.at, diver.pos) = (At::Water, boat.frame().to_world(from));
        diver.pos
    } else {
        diver.pos = from;
        boat.pose(tick).to_world(from + vec3(0.0, 0.0, 14.0))
    };
    let (heading, tilt) = heading_tilt(to - eyes);
    diver.heading = if swims { heading } else { heading - boat.heading };
    diver.tilt = tilt;
    world
}

/// A PIKE that hangs from the davit at an hour, and member 1 at `from` in the boat's
/// frame, in the water or on her deck, looking at it.
fn hung(from: Vec3, swims: bool, tick: u32) -> World {
    let mut world = World::new(1, Tuning { start: "davit".into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tick = tick;
    for _ in 0..3 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    let boat = world.crafts.home();
    let (at, faces, id) = (boat.pose(world.tick), boat.heading, boat.id);
    let eyes = at.to_world(from) + vec3(0.0, 0.0, if swims { 0.0 } else { 14.0 });
    let (heading, tilt) = heading_tilt(sub(&world).pos - eyes);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = if swims { (At::Water, eyes) } else { (At::Deck { craft: id }, from) };
    (diver.heading, diver.tilt) = (if swims { heading } else { heading - faces }, tilt);
    world
}

fn view(name: &str) -> World {
    let deck = vec3(-84.0, 0.0, 9.0);
    match name {
        "deck" => seen(deck, false, LIES, 40),
        "near" => seen(vec3(-174.0, 66.0, -3.0), true, LIES, 300),
        "awash" => seen(deck, false, vec3(-152.0, 24.0, -5.0), 40),
        "swim" => seen(vec3(-214.0, 0.0, -3.0), true, LIES, 90),
        "under" => seen(vec3(-184.0, 40.0, -30.0), true, LIES, 90),
        "night" => seen(deck, false, LIES, DAY * 3 / 4),
        // Taken nose down from the water by who stands by the davit.
        "hoist" => {
            let mut world = seen(vec3(-80.0, 17.0, 9.0), false, vec3(-60.0, 50.0, 0.0), 40);
            world.step(&Input::NONE.holding(abyss::USE), &mut Vec::new());
            for _ in 0..34 {
                world.step(&Input::NONE, &mut Vec::new());
            }
            world
        }
        "hung" => hung(vec3(-120.0, 100.0, -4.0), true, 300),
        "beneath" => hung(vec3(-40.0, 60.0, -30.0), true, 300),
        "dusk" => hung(vec3(-84.0, -8.0, 9.0), false, DAY * 3 / 4),
        "lower" => {
            let mut world = hung(vec3(-80.0, 17.0, 9.0), false, DAY * 3 / 4);
            world.step(&Input::NONE.holding(abyss::USE), &mut Vec::new());
            for _ in 0..36 {
                world.step(&Input::NONE, &mut Vec::new());
            }
            world
        }
        "wheel" => {
            let mut world = hung(vec3(31.0, 0.0, 9.0), false, 300);
            let craft = world.crafts.home().id;
            world.crew.get_mut(1).at = At::Helm { craft };
            for _ in 0..100 {
                world.step(&Input { up: true, ..Input::NONE }, &mut Vec::new());
            }
            world
        }
        // Its pilot drives it at the boat, and is member 1.
        "side" => {
            let mut world = seen(deck, false, vec3(6.0, 68.0, 0.0), 40);
            let (id, heading) = (sub(&world).id, world.crafts.home().heading);
            world.crafts.get_mut(id).expect("the sub").heading = heading - 1.2;
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos) = (At::Helm { craft: id }, Vec3::ZERO);
            for _ in 0..90 {
                world.step(&Input { up: true, ..Input::NONE }, &mut Vec::new());
            }
            world
        }
        _ => panic!("no view {name}: {VIEWS:?}"),
    }
}

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/afloat").expect("the folder can be made");
    let named: Vec<String> = std::env::args().skip(1).collect();
    for name in VIEWS.into_iter().filter(|name| named.is_empty() || named.iter().any(|one| one == name)) {
        let mut d = DrawList::new();
        view(name).draw_seat(0, &mut d);
        d.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
        rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off).write_png(format!("out/afloat/{name}.png"), 2).expect("a picture");
        println!("out/afloat/{name}.png");
    }
}
