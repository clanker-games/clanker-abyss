//! Draws the game's solids side by side to `out/gallery/gallery.png`, from a
//! corner and with no water, for looking at the models alone:
//! `cargo run -q --example gallery`.

use abyss::World;
use abyss::seabed::Ore;
use abyss::water::{LIGHT, LIT, SHADE};
use engine::assets::Assets;
use engine::prelude::*;

const SIZE: (u32, u32) = (960, 540);

fn main() {
    let assets = match Assets::load(World::ASSETS) {
        Ok(assets) => assets,
        Err(errors) => {
            eprintln!("{errors}");
            std::process::exit(1);
        }
    };
    let mut d = DrawList::new();
    d.clear(Color::hex(0x1c_5f_7a));
    let middle = vec3(150.0, 70.0, 0.0);
    d.scene(Camera3::look(middle + vec3(-230.0, 330.0, 260.0), middle).height(215.0))
        .light(LIGHT)
        .soft()
        .tint(LIT, SHADE);
    d.block(vec3(150.0, 70.0, -14.0), vec3(420.0, 280.0, 2.0), Color::hex(0xb5_a0_70));

    // The back row: the sub and the creatures, each with its tail or propeller.
    let turn = Turn3::about_z(0.5);
    let mut x = 0.0;
    for (body, tail, joint, wide) in [
        ("sub", "sub_prop", 17.2, 60.0),
        ("snapper", "snapper_tail", 8.3, 40.0),
        ("lancer", "lancer_tail", 17.6, 64.0),
        ("maw", "maw_tail", 30.4, 80.0),
    ] {
        let at = vec3(x + wide / 2.0, 0.0, 10.0);
        d.solid(body, at).orient(turn);
        d.solid(tail, at + turn.apply(vec3(-joint, 0.0, 0.0))).orient(turn);
        x += wide;
    }
    d.solid("torpedo", vec3(x + 10.0, 0.0, 10.0)).orient(turn);

    // The middle row: what stands on the floor.
    let mut x = -20.0;
    for name in [
        "kelp", "coral_fan", "coral_fan_o", "coral_tube", "coral_brain", "rock_a", "rock_b",
        "boulder", "glow_weed",
    ] {
        d.solid(name, vec3(x, 75.0, -13.0)).scale(1.2).turn(0.4);
        x += 40.0;
    }

    // The front row: each ore, the dock's dome and the small things.
    let mut x = -10.0;
    for ore in Ore::ALL {
        d.solid("ore_base", vec3(x, 150.0, -13.0));
        for (dx, dy, lean) in [(0.0, 0.0, 0.0), (4.5, 1.0, 0.55), (-3.5, 3.0, -0.5)] {
            d.solid(ore.shard(), vec3(x + dx, 150.0 + dy, -9.0))
                .orient(Turn3::about(vec3(0.0, 1.0, 0.0), lean));
        }
        x += 40.0;
    }
    d.solid("dock_dome", vec3(x + 20.0, 150.0, -13.0));
    d.solid("minnow", vec3(x + 70.0, 150.0, 0.0)).scale(2.0);
    d.solid("blast", vec3(x + 95.0, 150.0, 0.0)).scale(6.0);
    d.solid("bubble", vec3(x + 120.0, 150.0, 0.0)).scale(3.0);
    d.end_scene();

    let frame = rasterize_at(&d, &assets, SIZE, Overlay::Off);
    std::fs::create_dir_all("out/gallery").expect("the folder can be made");
    frame
        .write_png("out/gallery/gallery.png", 1)
        .expect("the picture can be written");
    println!("out/gallery/gallery.png");
}
