//! Draws the consoles' pages to `out/panels/`: `cargo run -q --example panels`.

use abyss::craft::fit::{Class, Fits, Fitting};
use abyss::craft::grampus;
use abyss::craft::hull::{Hull, Of};
use abyss::craft::look::{Look, Paint};
use abyss::craft::panel::Panel;
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/panels").expect("the folder can be made");
    let tuning = Tuning::default().vessels;
    let mut fits = Fits::bare(Class::Grampus);
    fits.put(0, Fitting::PlatingI).expect("it fits");
    fits.put(5, Fitting::Tubes).expect("it fits");
    let have = |fitting: Fitting| u32::from((fitting as usize).is_multiple_of(2));
    let look = Look::fresh(Paint::Yellow, Paint::White, 5);
    let save = |name: &str, d: &DrawList| {
        rasterize_at(d, &assets, (640, 360), Overlay::Off)
            .write_png(format!("out/panels/{name}.png"), 1)
            .expect("a picture");
    };
    let mut d = DrawList::new();
    d.clear(Color::hex(0x1c_5f_7a));
    let panel = Panel { row: 1, pick: 1 };
    let then = tuning.stats(&panel.would_be(&fits, &have));
    panel.draw_refit(&mut d, &fits, &look, (&tuning.stats(&fits), &then), &have);
    save("refit", &d);

    let deck = grampus::deck(true);
    let stats = tuning.stats(&fits);
    let mut hull = Hull::whole(&stats, deck.rooms.len());
    let of = Of { deck: &deck, stats: &stats, tuning: &tuning.hull };
    let (mut ids, mut woes) = (Ids::new(), Vec::new());
    hull.hit(80, vec3(-60.0, 30.0, 5.0), of, &mut ids, &mut woes);
    hull.water[grampus::POWER] = 0.4;
    hull.water[grampus::HOLD] = 0.7;
    hull.shut = 0b1100;
    let mut d = DrawList::new();
    d.clear(Color::hex(0x1c_5f_7a));
    let lines = [("HULL 520/750".to_string(), false), ("POWER 210/400".to_string(), false), ("DEPTH 312 OF 560".to_string(), false), ("2 BREACHES".to_string(), true)];
    Panel { row: 4, pick: 0 }.draw_damage(&mut d, &look.name(), &hull, &deck, &lines);
    save("damage", &d);
}
