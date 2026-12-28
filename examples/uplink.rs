//! Draws trade from under the water to `out/uplink/`: a base's uplink from its room, from
//! outside and on the surface with a pod on its cable, the large sub's float on its way
//! up, and the pages of both.

use abyss::base::parts::Part;
use abyss::supply::goods::Good;
use abyss::supply::screens::{Page, Shelf};
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command};
use abyss::{CANVAS_SIZE, Tuning, World, hud};
use engine::assets::Assets;
use engine::prelude::*;
use engine::Device;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn act(world: &mut World, command: &Command) {
    let place = world.supply_place(1);
    let hull = world.crew.get(1).aboard();
    let World { supply, crew, rng, ids, tuning, tick, .. } = world;
    let mut asked = Asked { tick: *tick, rng, ids, tuning: &tuning.supply, events: &mut Vec::new() };
    let kit = &mut crew.get_mut(1).kit;
    supply.act(1, command, kit, &place, &mut asked, &|_, _| true).expect("it is done");
    kit.loaded_in = hull.filter(|_| kit.loaded);
}

fn wait(world: &mut World, until: impl Fn(&World) -> bool) {
    for _ in 0..60 * 60 {
        if until(world) {
            return;
        }
        world.step(&Input::NONE, &mut Vec::new());
    }
    panic!("it never comes");
}

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/uplink").expect("the folder can be made");
    let save = |name: &str, d: &DrawList| {
        let picture = rasterize_at(d, &assets, CANVAS_SIZE, Overlay::Off);
        picture.write_png(format!("out/uplink/{name}.png"), 1).expect("a picture");
        println!("out/uplink/{name}.png");
    };
    let seen = |name: &str, world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        hud::name_buttons(&mut d, Device::Keyboard);
        save(name, &d);
    };
    let from = |name: &str, world: &World, eye: Vec3, at: Vec3| {
        let mut d = DrawList::new();
        world.draw_from(&mut d, (eye, at));
        save(name, &d);
    };

    let mut world = started("uplink");
    world.step(&Input::NONE, &mut Vec::new());
    seen("console", &world);
    let page = |world: &mut World, page: Page, shelf: Shelf, basket: &[(Good, u32)]| {
        let World { supply, crew, .. } = world;
        let screen = &mut crew.get_mut(1).kit.screen;
        screen.open(page, supply);
        (screen.shelf, screen.basket) = (shelf, Stock::of(basket));
    };
    page(&mut world, Page::Orders, Shelf::Of(abyss::supply::goods::Class::Fitting), &[(Good::PlatingOne, 1), (Good::PlatingTwo, 1), (Good::Plate, 8)]);
    seen("orders", &world);
    world.crew.get_mut(1).kit.screen.close();

    act(&mut world, &Command::Order(Stock::of(&[(Good::Plate, 20)])));
    let cable = world.supply_place(1).cable.expect("a cable");
    let roof = cable.at.at_height(cable.foot);
    let half = cable.foot * 0.55;
    wait(&mut world, |world| world.supply.drops.iter().any(|drop| drop.phase(world.tick, &world.tuning.supply.drop) == abyss::supply::drops::Phase::Down && drop.hauled > 20));
    let float = cable.at.at_height(0.0);
    from("float", &world, float + vec3(-78.0, 46.0, 30.0), float + vec3(0.0, 0.0, 6.0));
    wait(&mut world, |world| world.supply.drops.first().is_some_and(|drop| drop.pos(world.tick, &world.tuning.supply.drop).is_some_and(|at| at.z < half)));
    let out = world.crafts.bases[0].pieces.iter().find(|piece| piece.part == Part::Uplink).map(|_| vec3(120.0, 70.0, 26.0)).expect("one");
    from("base", &world, roof + out, roof + vec3(0.0, 0.0, 14.0));

    let mut world = started("float");
    world.step(&Input::NONE, &mut Vec::new());
    page(&mut world, Page::Orders, Shelf::Sell, &[]);
    seen("sell", &world);
    world.crew.get_mut(1).kit.screen.close();
    act(&mut world, &Command::Sell(Good::Cobalt, 5));
    wait(&mut world, |world| world.supply.risers.first().is_some_and(|riser| world.tick.wrapping_sub(riser.born) > 14));
    let at = world.supply.risers[0].pos(world.tick).expect("under the water");
    from("rises", &world, at + vec3(-96.0, 84.0, 6.0), at - vec3(0.0, 0.0, 12.0));
    seen("aboard", &world);
}
