//! Draws where every button is named, to `out/hints/`: each place a diver may be, for
//! the keyboard and for a gamepad, as one new to it sees it and as one who knows the
//! moves does, `cargo run -q --release --example hints`, or only those whose name holds
//! a word, `-- dive`.

use abyss::crew::At;
use abyss::hud::name_buttons;
use abyss::keys::Learned;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

const PLACES: &[(&str, &str, &str)] = &[
    ("deck", "deck", "wait:20"),
    ("dive", "dive", "wait:20"),
    ("dusk", "dusk", "wait:20"),
    ("fight", "fight", "wait:20 use:1 wait:60"),
    ("fitted", "fitted", "wait:20"),
    ("helm", "deck", "up:40"),
    ("jetski", "jetski", "wait:20"),
    ("sub", "ore", "wait:20"),
    ("gun", "fight", "wait:20"),
    ("afloat", "afloat", "wait:20"),
    ("davit", "davit", "wait:20 use:1 wait:20"),
    ("large", "grampus", "wait:20"),
    ("ring", "ring", "wait:20"),
    ("walker", "walker", "wait:20"),
    ("marlin", "fishing", "wait:20"),
    ("marlin-helm", "fishing", "wait:20"),
    ("harpoon", "fishing", "wait:20"),
    ("ladder", "grampus", "~-900,0:3 wait:20"),
    ("winch", "fishing", "wait:20 use:1 wait:20"),
    ("base", "base", "wait:20"),
    ("build", "base", "wait:20 build:1 wait:20"),
    ("found", "dive", "wait:20 ~0,40:20 build:1 wait:20"),
    ("shore", "shore", "wait:20"),
    ("extract", "extract", "wait:20"),
    ("pack", "dusk", "wait:20 tablet:1 wait:20"),
];

/// What a script does not come to in a moment: a boat's wheel, things to throw, a wound.
fn arrange(name: &str, world: &mut World) {
    let boat = world.crafts.home().id;
    let diver = world.crew.get_mut(1);
    let give = |pack: &mut Stock, goods: &[Good]| goods.iter().for_each(|good| pack.add(*good, 2));
    match name {
        "marlin-helm" => diver.at = At::Helm { craft: diver.aboard().expect("aboard") },
        "harpoon" => diver.at = At::Mount { craft: diver.aboard().expect("aboard"), mount: 0 },
        "ladder" => (diver.at, diver.pos) = (At::Deck { craft: diver.aboard().expect("aboard") }, vec3(37.0, -17.0, abyss::craft::grampus::LOWER)),
        "helm" => diver.at = At::Helm { craft: boat },
        "fitted" => {
            diver.kit.rig.on = vec![Good::EchoMask, Good::Booster, Good::Magnet];
            give(&mut diver.kit.pack, &[Good::Tnt, Good::Medgel]);
            diver.health = 40;
        }
        "found" => {
            world.supply.stores.add(Good::Foundation, 2);
            give(&mut world.crew.get_mut(1).kit.pack, &[Good::Medgel]);
        }
        _ => {}
    }
}

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/hints").expect("the folder can be made");
    let only = std::env::args().nth(1).unwrap_or_default();
    for (name, start, script) in PLACES.iter().filter(|place| place.0.contains(&only)) {
        let tuning = Tuning { start: (*start).into(), ..Tuning::default() };
        let mut world = World::new(1, tuning);
        arrange(name, &mut world);
        let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a script"));
        let mut runner = run.runner();
        runner.run_to(run.end());
        let mut world = runner.into_state();
        for (device, end) in [(Device::Keyboard, ""), (Device::Pad, "-pad"), (Device::Keyboard, "-knows")] {
            if end == "-knows" {
                world.crew.get_mut(1).learned = Learned::all();
            }
            let mut d = DrawList::new();
            world.draw_seat(0, &mut d);
            name_buttons(&mut d, device);
            rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off).write_png(format!("out/hints/{name}{end}.png"), 2).expect("a picture");
        }
    }
}
