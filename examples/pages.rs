//! Draws every supply page, for a look at them without playing there:
//! `cargo run -q --example pages`, into `out/pages/`.

use std::path::Path;

use abyss::supply::contracts::ContractId;
use abyss::supply::goods::{Class, Good};
use abyss::supply::pages;
use abyss::supply::screens::{Page, SHELVES, Shelf, View, widgets};
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command, Kit, Place, Supply};
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = Path::new("out/pages");
    std::fs::create_dir_all(folder)?;
    let tuning = Tuning::default().supply;
    let (mut rng, mut ids, mut events) = (Rng::new(1), Ids::new(), Vec::new());
    let aboard = Place {
        stores: true,
        uplink: true,
        workshop: true,
        boat: vec2(500.0, 500.0),
    };
    let mut supply = Supply::new(&tuning);
    let mut kit = Kit::default();
    let mut act = |supply: &mut Supply, kit: &mut Kit, command: Command| {
        let mut asked = Asked {
            tick: 100,
            rng: &mut rng,
            ids: &mut ids,
            tuning: &tuning,
            events: &mut events,
        };
        supply.act(0, &command, kit, &aboard, &mut asked, &|_, _| true)
    };
    let assets = Assets::load(World::ASSETS).map_err(|errors| errors.to_string())?;
    let shot = |name: &str, supply: &Supply, kit: &Kit, place: &Place| {
        let mut list = DrawList::new();
        list.clear(Color::hex(0x2a_8a_a8));
        let view = View {
            supply,
            kit,
            place,
            tuning: &tuning,
        };
        pages::draw(&view, 130, &mut list);
        let frame = rasterize_at(&list, &assets, abyss::CANVAS_SIZE, Overlay::Off);
        frame.write_png(folder.join(format!("{name}.png")), 2)
    };

    // The first minutes: a few goods in the stores, nothing met.
    supply.stores = Stock::of(&[(Good::Scrap, 5), (Good::Copper, 2), (Good::Kelp, 3)]);
    kit.screen.open(Page::Contracts, &supply);
    shot("contracts-first", &supply, &kit, &aboard)?;
    kit.screen.open(Page::Workshop, &supply);
    shot("workshop-first", &supply, &kit, &aboard)?;

    // Well into the third tier.
    for id in ContractId::all().take(6) {
        for &(good, count) in id.contract().wants {
            supply.stores.add(good, count);
        }
        act(&mut supply, &mut kit, Command::Send(id)).map_err(|refusal| refusal.text())?;
    }
    for (good, count) in [
        (Good::Cobalt, 7),
        (Good::Copper, 34),
        (Good::Scrap, 41),
        (Good::Biogel, 9),
        (Good::Plate, 12),
        (Good::Wire, 6),
        (Good::Glass, 3),
        (Good::TwinTank, 1),
        (Good::Fins, 1),
        (Good::Room, 1),
        (Good::Medgel, 4),
    ] {
        supply.stores.add(good, count);
    }
    for good in [Good::PlatedSuit, Good::SteelTank, Good::Satchel, Good::Cutter] {
        kit.worn.wear(good);
    }
    kit.pack = Stock::of(&[(Good::Medgel, 3), (Good::Flare, 5), (Good::AirFlask, 2), (Good::Cobalt, 4)]);
    kit.screen.basket = Stock::of(&[(Good::Medgel, 4), (Good::Pike, 1), (Good::Window, 2)]);
    act(&mut supply, &mut kit, Command::Order(Stock::of(&[(Good::Fins, 1)]))).map_err(|r| r.text())?;
    act(&mut supply, &mut kit, Command::Make(Good::Cutter)).map_err(|r| r.text())?;
    act(&mut supply, &mut kit, Command::Make(Good::Plate)).map_err(|r| r.text())?;
    supply.jobs[0].left /= 3;

    kit.screen.open(Page::Contracts, &supply);
    shot("contracts-later", &supply, &kit, &aboard)?;
    kit.screen.open(Page::Orders, &supply);
    for (place, shelf) in SHELVES.into_iter().enumerate() {
        kit.screen.shelf = shelf;
        if shelf == Shelf::Of(Class::Vessel) {
            kit.screen.say("On its way: lands in 17 s", true);
        }
        shot(&format!("orders-{place}"), &supply, &kit, &aboard)?;
    }
    kit.screen.open(Page::Workshop, &supply);
    shot("workshop-later", &supply, &kit, &aboard)?;
    kit.screen.open(Page::Pack, &supply);
    let view = View {
        supply: &supply,
        kit: &kit,
        place: &aboard,
        tuning: &tuning,
    };
    let last = widgets(&kit.screen, &view).last().map(|widget| widget.rect.center());
    kit.screen.cursor = last.unwrap_or(kit.screen.cursor);
    shot("pack-aboard", &supply, &kit, &aboard)?;
    kit.screen.open(Page::Pack, &supply);
    shot("pack-away", &supply, &kit, &Place::default())?;
    println!("out/pages: {} pictures", std::fs::read_dir(folder)?.count());
    Ok(())
}
