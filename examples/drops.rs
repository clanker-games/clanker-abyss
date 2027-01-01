//! Draws a pod's and a vessel's fall as strips of pictures, over a plain sea
//! with a stand-in for the boat: `cargo run -q --example drops`, into
//! `out/drops/`.

use std::path::Path;

use abyss::supply::Supply;
use abyss::supply::drops::{Drop, Lift};
use abyss::supply::goods::Good;
use abyss::supply::show;
use abyss::supply::stock::Stock;
use abyss::water::{LIGHT, LIT, SHADE};
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

const SIZE: (u32, u32) = (480, 270);
const BOAT: Vec3 = vec3(0.0, 0.0, 0.0);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = Path::new("out/drops");
    std::fs::create_dir_all(folder)?;
    let assets = Assets::load(World::ASSETS).map_err(|errors| errors.to_string())?;
    let tuning = Tuning::default().supply;
    for (name, vessel, at) in [
        ("pod", None, vec2(150.0, -60.0)),
        ("jetski", Some(Good::Jetski), vec2(200.0, -80.0)),
        ("pike", Some(Good::Pike), vec2(230.0, -90.0)),
        ("grampus", Some(Good::Grampus), vec2(520.0, -200.0)),
    ] {
        let mut supply = Supply::new(&tuning);
        let goods = if vessel.is_some() { Stock::new() } else { Stock::of(&[(Good::Fins, 1)]) };
        supply.drops.push(Drop {
            id: 3,
            by: 0,
            at,
            seen: 10,
            lands: 10 + tuning.drop.fall,
            goods,
            vessel,
            hauled: 0,
            line: false, cable: None
        });
        let lands = 10 + tuning.drop.fall;
        let ticks = [90, 230, 330, 460, lands - 20, lands + 14, lands + 45, lands + 150];
        for (place, tick) in ticks.into_iter().enumerate() {
            if vessel.is_none() && place == 7 {
                supply.drops[0].hauled = 20;
                supply.lifts.push(Lift {
                    at: vec3(-30.0, -10.0, 12.0),
                    born: tick - 70,
                });
            }
            let mut d = DrawList::new();
            let eye = if vessel == Some(Good::Grampus) { vec3(-60.0, 260.0, 60.0) } else { vec3(at.x - 100.0, at.y + 70.0, 34.0) };
            let look = (supply.drops[0].pos(tick, &tuning.drop))
                .map_or(at.at_height(0.0), |pos| pos * 0.7 + at.at_height(0.0) * 0.3);
            d.scene(Camera3::look(eye, look))
                .light(LIGHT)
                .shadows(260.0)
                .soft()
                .tint(LIT, SHADE)
                .haze(Color::hex(0xbf_e3_ee), 300.0, 2200.0)
                .sky(Color::hex(0x5a_b4_e4), Color::hex(0xbf_e3_ee));
            d.block(vec3(0.0, 0.0, -4.0), vec3(5000.0, 5000.0, 8.0), Color::hex(0x2f_8f_b4));
            for part in ["boat_hull", "boat_hull_2", "boat_house", "boat_house_2", "boat_desks", "boat_rails", "boat_gear", "boat_gear_2", "boat_stores", "boat_stores_2"] {
                d.solid(part, BOAT);
            }
            show::draw(&mut d, &supply, &[BOAT + vec3(-52.0, 20.0, 34.0)], eye, 900.0, tick, &tuning.drop);
            d.end_scene();
            let frame = rasterize_at(&d, &assets, SIZE, Overlay::Off);
            frame.write_png(folder.join(format!("{name}-{place}.png")), 1)?;
        }
    }
    println!("out/drops");
    Ok(())
}
