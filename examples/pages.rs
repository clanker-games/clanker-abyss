//! Draws every supply page, for a look at them without playing there:
//! `cargo run -q --example pages`, into `out/pages/`.

use std::path::Path;

use abyss::supply::contracts::ContractId;
use abyss::supply::gauges::{self, Vitals};
use abyss::supply::goods::{Class, Good};
use abyss::supply::pages;
use abyss::supply::requests::{Open, RequestId};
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
        suits: true,
        base: false,
        boat: vec2(500.0, 500.0),
        ..Place::NOWHERE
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
        let mut plain = DrawList::new();
        let mut list = DrawList::new();
        list.clear(Color::hex(0x2a_8a_a8));
        let view = View {
            supply,
            kit,
            place,
            tuning: &tuning,
        };
        pages::draw(&view, 130, &mut plain);
        abyss::letters::set(&plain, &mut list);
        abyss::hud::name_buttons(&mut list, Device::Keyboard);
        let frame = rasterize_at(&list, &assets, abyss::CANVAS_SIZE, Overlay::Off);
        frame.write_png(folder.join(format!("{name}.png")), 2)
    };

    // The first minutes: a few goods in the stores, nothing met.
    supply.stores = Stock::of(&[(Good::Scrap, 5), (Good::Copper, 2), (Good::Kelp, 3)]);
    kit.screen.open(Page::Contracts, &supply);
    shot("contracts-first", &supply, &kit, &aboard)?;
    kit.screen.requests = true;
    shot("requests-before", &supply, &kit, &aboard)?;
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
    // Requests of each sort, those beside the contracts and those after them.
    let open = |ids: &[(RequestId, u32)]| ids.iter().map(|&(id, slain)| Open { id, slain }).collect();
    let mut asked = supply.clone();
    asked.requests.met = 4;
    asked.requests.open = open(&[(RequestId::SmallHole, 0), (RequestId::BluntLances, 2)]);
    kit.screen.requests = true;
    shot("requests-early", &asked, &kit, &aboard)?;
    asked.contracts.met.extend(ContractId::all());
    asked.stores.add(Good::Jade, 8);
    asked.requests.met = 19;
    for (name, sorts) in [
        ("requests-late", [(RequestId::GreenTable, 0), (RequestId::LostDrones, 1), (RequestId::NewArm, 0)]),
        ("requests-old-one", [(RequestId::TwoWeddings, 0), (RequestId::ClearSkies, 3), (RequestId::OldOne, 0)]),
        ("requests-museum", [(RequestId::SaturnRun, 0), (RequestId::OpenLane, 7), (RequestId::TheMuseum, 0)]),
    ] {
        asked.requests.open = open(&sorts);
        kit.screen.open(Page::Contracts, &asked);
        shot(name, &asked, &kit, &aboard)?;
    }
    asked.requests.open = open(&[(RequestId::GreenTable, 0)]);
    asked.requests.waits = [0, 5000, 700];
    kit.screen.letting_go = Some(RequestId::GreenTable);
    shot("requests-waiting", &asked, &kit, &aboard)?;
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
    // A base's parts, told of in the workshop and picked from in the building mode.
    for (name, supply) in [("early", Supply::new(&tuning)), ("later", supply.clone())] {
        kit.screen.open(Page::Workshop, &supply);
        kit.screen.bench = Some(Class::Base);
        shot(&format!("workshop-base-{name}"), &supply, &kit, &aboard)?;
        kit.screen.open_parts(Some(Good::Turbine), &supply);
        shot(&format!("parts-{name}"), &supply, &kit, &Place::default())?;
    }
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
    // The last tiers with nothing in the stores, which have the most to find.
    for tier in 4..=5 {
        let mut bare = Supply::new(&tuning);
        bare.contracts.met.extend(ContractId::all().filter(|id| id.contract().tier < tier));
        kit.screen.open(Page::Contracts, &bare);
        kit.screen.tier = tier;
        shot(&format!("contracts-bare-{tier}"), &bare, &kit, &aboard)?;
    }
    // Stores with something of everything.
    let mut full = supply.clone();
    for (place, good) in Good::all().enumerate() {
        full.stores.add(good, [3, 36, 480, 1200][place % 4]);
    }
    for page in [Page::Workshop, Page::Pack] {
        kit.screen.open(page, &full);
        shot(&format!("{}-full", page.title().to_lowercase()), &full, &kit, &aboard)?;
    }
    kit.screen.open_parts(Some(Good::Room), &full);
    shot("parts-full", &full, &kit, &Place::default())?;
    // A diver at work, and one in trouble.
    kit.notes.clear();
    kit.note_goods(Good::Copper, 2);
    kit.note_goods(Good::Scrap, 1);
    kit.note("Pack is nearly full");
    kit.screen.close();
    for (name, air, depth) in [("diver-well", 3100.0, 96.0), ("diver-trouble", 700.0, 342.0)] {
        let stats = kit.stats(&tuning);
        let vitals = Vitals {
            air: Some(air),
            health: air / 45.0,
            health_most: 100.0,
            depth,
            spare: 0.0,
            strain: stats.strain(depth, &tuning.gear),
        };
        let mut plain = DrawList::new();
        let mut list = DrawList::new();
        list.clear(Color::hex(0x1f_7f_a0));
        gauges::draw(&mut plain, &supply, &kit, &vitals, &tuning, 5);
        let eye = vec3(500.0, 600.0, -20.0);
        let facing = vec3(0.0, -1.0, 0.0);
        let camera = Camera3::look(eye, eye + facing);
        gauges::draw_drop_marks(&mut plain, &supply, (&camera, eye, facing), abyss::CANVAS_SIZE, 900, &tuning.drop);
        abyss::letters::set(&plain, &mut list);
        abyss::hud::name_buttons(&mut list, Device::Keyboard);
        rasterize_at(&list, &assets, abyss::CANVAS_SIZE, Overlay::Off).write_png(folder.join(format!("{name}.png")), 2)?;
    }
    // The panel over the scene once no contract is left.
    asked.credits = 123_456;
    for (name, id) in [("diver-goods", RequestId::NewArm), ("diver-hunt", RequestId::PutOutFires)] {
        asked.requests.open = vec![Open { id, slain: 0 }];
        let mut plain = DrawList::new();
        let mut list = DrawList::new();
        list.clear(Color::hex(0x1f_7f_a0));
        gauges::draw_contract(&mut plain, &asked, &kit);
        abyss::letters::set(&plain, &mut list);
        rasterize_at(&list, &assets, abyss::CANVAS_SIZE, Overlay::Off).write_png(folder.join(format!("{name}.png")), 2)?;
    }
    println!("out/pages: {} pictures", std::fs::read_dir(folder)?.count());
    Ok(())
}
