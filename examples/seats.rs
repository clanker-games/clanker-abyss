//! How far what stands on the floor is drawn from where a player meets it, by
//! kind, and how far its foot hangs over the ground: `cargo run -q --release
//! --example seats`.

use std::collections::BTreeMap;

use abyss::World;
use abyss::seabed::{Stands, all_spots, floor_height, ground_height, roof};
use engine::assets::Assets;
use engine::prelude::*;

fn main() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let mut by: BTreeMap<String, Vec<(f32, f32)>> = BTreeMap::new();
    for spot in all_spots() {
        let mesh = assets.mesh(spot.name()).expect("its solid");
        let (lean, sunk) = spot.seat();
        let turn = Turn3::about_z(spot.angle());
        let on_rock = spot.z - floor_height(spot.x as f32, spot.y as f32) > 1.0 && roof(spot.x as f32, spot.y as f32).is_some();
        let (mut most, mut hangs) = (0.0_f32, f32::MIN);
        for corner in mesh.corners() {
            let own = turn.apply(vec3(corner.x, corner.y, corner.height) * spot.scale());
            let drawn = lean.apply(own) - vec3(0.0, 0.0, sunk);
            most = most.max((drawn - own).length());
            // The foot of it: how high it hangs over the ground there.
            let at = spot.pos() + drawn;
            let ground = if on_rock { ground_height(at.x, at.y) } else { floor_height(at.x, at.y) };
            if corner.height <= mesh.bounds().0[2] + 0.5 {
                hangs = hangs.max(at.z - ground);
            }
        }
        let kind = match spot.stands {
            Stands::Node(_) => "Node".to_string(),
            Stands::Loose(_) => "Loose".to_string(),
            stands if stands.drum().is_some() => format!("{stands:?}*"),
            stands => format!("{stands:?}"),
        };
        if hangs > 5.0 && hangs < 10.0 && most < 1.1 && std::env::args().len() > 1 {
            println!("{kind} at {:?} hangs {hangs:.1}, size {:.2}", spot.pos(), spot.scale());
        }
        by.entry(kind).or_default().push((most, hangs));
    }
    for (kind, all) in &by {
        let at = |which: fn(&(f32, f32)) -> f32, share: f32| {
            let mut values: Vec<f32> = all.iter().map(which).collect();
            values.sort_by(f32::total_cmp);
            values[((values.len() - 1) as f32 * share) as usize]
        };
        println!(
            "{kind:<12} {:>5}  off p50 {:.1} p95 {:.1} most {:.1}   hangs p50 {:.1} p95 {:.1} most {:.1}",
            all.len(), at(|v| v.0, 0.5), at(|v| v.0, 0.95), at(|v| v.0, 1.0), at(|v| v.1, 0.5), at(|v| v.1, 0.95), at(|v| v.1, 1.0)
        );
    }
}
