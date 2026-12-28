//! What came of five pieces built side by side, where they meet: the rig and its drydock,
//! the MARLIN's ball and the suit's launcher, trade under the water, the menu of parts,
//! and the GRAMPUS that mends herself. What each does alone is in a file of its own.

use abyss::base::parts::Part;
use abyss::craft::fit::Fitting;
use abyss::craft::panel::choices;
use abyss::craft::{Craft, CraftKind, Does};
use abyss::crew::{At, Prompt};
use abyss::seabed::floor_height;
use abyss::supply::goods::Good;
use abyss::supply::screens::{Page, part_columns};
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command, Refusal, uplink};
use abyss::{Event, Tuning, USE, World, rig, walker};
use engine::prelude::*;

fn started(start: &str) -> World {
    let mut world = World::new(3, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    world.check_invariants().unwrap_or_else(|problem| panic!("step {}: {problem}", world.tick));
    events
}

fn rest(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world, Input::NONE);
    }
}

fn tap(world: &mut World, input: Input) {
    step(world, input);
    step(world, Input::NONE);
}

fn asks(world: &mut World, command: Command) -> Result<(), Refusal> {
    let place = world.supply_place(1);
    let sea = world.clone();
    let mut asked = Asked { tick: world.tick, rng: &mut world.rng, ids: &mut world.ids, tuning: &world.tuning.supply, events: &mut Vec::new() };
    let kit = &mut world.crew.divers[0].kit;
    world.supply.act(1, &command, kit, &place, &mut asked, &|at, room| sea.clear_water(at, room))
}

fn of(world: &World, kind: CraftKind) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == kind).expect("it is there")
}

/// A craft put to rest in the drydock, its middle so high.
fn dock(world: &mut World, kind: CraftKind, z: f32) -> u32 {
    let craft = world.crafts.list.iter_mut().find(|craft| craft.kind == kind).expect("it is there");
    (craft.pos, craft.vel, craft.heading) = (rig::AT + rig::DOCK + vec3(0.0, 0.0, z), Vec3::ZERO, -std::f32::consts::FRAC_PI_2);
    craft.id
}

/// Member 1 at one of the rig's desks.
fn at_desk(world: &mut World, does: Does) {
    let craft = world.crafts.rig().id;
    let station = rig::STATIONS.iter().find(|station| station.does == does).expect("a desk");
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Deck { craft }, station.to, Vec3::ZERO);
    step(world, Input::NONE);
}

/// Fit a part from the stores at the rig's console, by its own keys. Whether it went in.
fn fits(world: &mut World, id: u32, fitting: Fitting) -> bool {
    at_desk(world, Does::Refit);
    let rig = world.crafts.rig().id;
    assert_eq!(world.prompt(1), Some(Prompt::Refit { hull: rig }));
    assert!(world.yard(rig).contains(&id), "the console does not know it");
    world.supply.stores.add(Good::of_fitting(fitting).expect("a good"), 1);
    tap(world, Input::NONE.holding(USE));
    while world.crew.get(1).panel.expect("it is open").on != id {
        tap(world, Input::NONE.holding(abyss::BUILD));
    }
    let own = world.crafts.get(id).expect("it").fits.clone();
    let have = |good: Fitting| world.stored(Good::of_fitting(good).expect("a good"));
    let place = (0..own.slots.len()).find_map(|slot| Some((slot, choices(&own, slot, &have).iter().position(|one| *one == fitting)?)));
    if let Some((slot, pick)) = place {
        (0..slot).for_each(|_| tap(world, Input { down: true, ..Input::NONE }));
        (0..=pick).for_each(|_| tap(world, Input { right: true, ..Input::NONE }));
        tap(world, Input { a: true, ..Input::NONE });
    }
    tap(world, Input { b: true, ..Input::NONE });
    assert!(world.crew.get(1).panel.is_none());
    world.crafts.get(id).expect("it").fits.has(fitting)
}

/// The MARLIN's tubes are fitted in the drydock and loaded there out of the stores.
#[test]
fn the_marlin_gets_her_tubes_and_torpedoes_in_the_drydock() {
    let mut world = started("marlin");
    let id = dock(&mut world, CraftKind::Marlin, 0.0);
    rest(&mut world, 60);
    assert!(world.may_refit(world.crafts.get(id).expect("her")), "she lies at {:?}", of(&world, CraftKind::Marlin).pos - rig::AT);
    let bare = started("marlin");
    let had = of(&bare, CraftKind::Marlin).fits.has(Fitting::Tubes);
    assert!(!had);
    assert!(fits(&mut world, id, Fitting::Tubes));
    world.supply.stores.add(Good::Torpedo, 30);
    rest(&mut world, 60 * 30);
    let her = world.crafts.get(id).expect("her");
    assert_eq!(her.rig.as_ref().expect("she is armed").tubes, her.stats(&world.tuning).tubes);
    assert!(her.stats(&world.tuning).tubes > 0);
}

/// The suit walks in on its own feet, from the open end and from the sea's side: what
/// stands on the floor of the drydock is in it.
#[test]
fn the_suit_walks_into_the_drydock() {
    for from in [vec2(63.0, -420.0), vec2(420.0, 100.0), vec2(63.0, 420.0)] {
        let mut world = started("walker");
        let at = rig::AT.ground() + from;
        let way = rig::DOCK.ground() - from;
        let suit = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Walker).expect("it");
        suit.pos = at.at_height(floor_height(at.x, at.y) + walker::STANDS);
        (suit.heading, suit.tilt) = (trig::atan2(way.y, way.x), 0.0);
        let there = (0..60 * 60).any(|_| {
            step(&mut world, Input { up: true, ..Input::NONE });
            (of(&world, CraftKind::Walker).pos.ground() - rig::AT.ground() - rig::DOCK.ground()).length() < 40.0
        });
        assert!(there, "from {from:?} it is held at {:?}", of(&world, CraftKind::Walker).pos - rig::AT);
        rest(&mut world, 60);
        let suit = of(&world, CraftKind::Walker);
        assert!(world.may_refit(suit) && world.serviced(suit), "it stands at {:?}", suit.pos - rig::AT);
    }
}

#[test]
fn the_suit_gets_its_launcher_in_the_drydock() {
    let mut world = started("walker");
    let at = rig::AT + rig::DOCK;
    let floor = floor_height(at.x, at.y);
    let id = dock(&mut world, CraftKind::Walker, floor + walker::STANDS);
    let diver = world.crew.get_mut(1);
    diver.panel = None;
    at_desk(&mut world, Does::Refit);
    rest(&mut world, 120);
    let suit = world.crafts.get(id).expect("it");
    assert!(world.may_refit(suit), "it stands at {:?}", suit.pos - rig::AT);
    assert!(fits(&mut world, id, Fitting::Launcher));
    world.supply.stores.add(Good::Torpedo, 30);
    rest(&mut world, 60 * 30);
    let suit = world.crafts.get(id).expect("it");
    assert_eq!((suit.torpedoes, suit.torpedoes > 0), (suit.stats(&world.tuning).torpedoes, true));
}

#[test]
fn the_large_sub_gets_her_self_repair_in_the_drydock() {
    let mut world = started("grampus");
    let id = dock(&mut world, CraftKind::Grampus, -40.0);
    assert!(fits(&mut world, id, Fitting::SelfRepair));
}

/// A plating bought first is what the next goes over, on the rig as at a base.
#[test]
fn platings_go_one_over_another_in_the_drydock() {
    let mut world = started("grampus");
    let id = dock(&mut world, CraftKind::Grampus, -40.0);
    assert!(of(&world, CraftKind::Grampus).fits.has(Fitting::PlatingI));
    assert!(!fits(&mut world, id, Fitting::PlatingIII), "there is none under it");
    assert!(fits(&mut world, id, Fitting::PlatingII));
    assert_eq!(world.stored(Good::PlatingOne), 0, "the first stays under it");
    // The third waited in the stores.
    assert!(fits(&mut world, id, Fitting::PlatingIII));
}

/// What an uplink's base has no pool to fit goes to the rig, and never to the boat, which
/// fits nothing out; the page says so before one pays.
#[test]
fn fittings_ordered_under_the_water_come_to_the_rig() {
    for seed in 0..12 {
        let mut world = started("uplink");
        world.rng = Rng::new(seed);
        let boat = world.crafts.tender().expect("the boat").pos.ground();
        assert!((boat - rig::AT.ground()).length() > 600.0, "they lie side by side");
        let place = world.supply_place(1);
        let order = Stock::of(&[(Good::Hold, 1), (Good::Plate, 4)]);
        assert_eq!(uplink::goes_to(&Stock::of(&[(Good::Hold, 1)]), &place, &world.tuning.supply), "To the rig");
        assert_eq!(asks(&mut world, Command::Order(order)), Ok(()));
        for drop in &world.supply.drops {
            let by_rig = (drop.at - rig::AT.ground()).length() < 450.0;
            assert_eq!(by_rig, drop.goods.count(Good::Hold) > 0, "seed {seed}: {:?} at {:?}", drop.goods, drop.at);
        }
    }
}

/// A crew with no boat sells and orders on the rig, what it sells goes up from there, and
/// what it orders comes down by it.
#[test]
fn the_rig_trades_before_there_is_a_boat() {
    let mut world = started("platform");
    tap(&mut world, Input { up: true, ..Input::NONE });
    at_desk(&mut world, Does::Orders);
    assert_eq!(world.prompt(1), Some(Prompt::Orders));
    world.supply.stores.add(Good::Copper, 40);
    let credits = world.supply.credits;
    assert_eq!(asks(&mut world, Command::Sell(Good::Copper, 40)), Ok(()));
    assert_eq!(world.supply.credits, credits + 40 * Good::Copper.about().worth);
    let mut up = Vec::new();
    for _ in 0..60 * 12 {
        for event in step(&mut world, Input::NONE) {
            if let Event::Supply { what: abyss::supply::SupplyEvent::LiftedOff { x, y }, .. } = event {
                up.push(vec2(x, y));
            }
        }
    }
    assert!(up.len() == 1 && (up[0] - rig::AT.ground()).length() < 140.0, "it leaves from {up:?}");
    world.supply.credits = 5000;
    assert_eq!(asks(&mut world, Command::Order(Stock::of(&[(Good::Plate, 4)]))), Ok(()));
    assert!((world.supply.drops[0].at - rig::AT.ground()).length() < 450.0);
}

/// The float of a large sub by the rig calls nobody, as by the boat.
#[test]
fn a_float_let_go_by_the_rig_calls_nobody() {
    let mut world = started("float");
    let sub = world.crew.get(1).aboard().expect("aboard");
    assert_eq!(dock(&mut world, CraftKind::Grampus, -40.0), sub);
    assert_eq!(asks(&mut world, Command::Sell(Good::Cobalt, 4)), Ok(()));
    world.crew.get_mut(1).kit.loaded_in = Some(sub);
    let mut came = None;
    for _ in 0..60 {
        for event in step(&mut world, Input::NONE) {
            if let Event::Supply { what: abyss::supply::SupplyEvent::FloatAway { came: hunters, .. }, .. } = event {
                came = Some(hunters);
            }
        }
    }
    assert_eq!(came, Some(0));
}

/// The uplink is on the menu of parts, is picked there and set in a room, and orders.
#[test]
fn an_uplink_is_picked_from_the_menu_and_set() {
    let mut world = started("uplink");
    let base = &mut world.crafts.bases[0];
    base.pieces.retain(|piece| piece.part != Part::Uplink);
    world.supply.stores.add(Good::Uplink, 1);
    step(&mut world, Input::NONE);
    assert!(world.supply_place(1).cable.is_none());
    world.crew.get_mut(1).kit.screen.close();
    tap(&mut world, Input::NONE.holding(abyss::BUILD));
    assert!(world.crew.get(1).build.is_some(), "they build");
    tap(&mut world, Input::NONE.holding(USE));
    assert_eq!(world.crew.get(1).kit.screen.page, Some(Page::Parts));
    let columns = part_columns();
    let (column, place) = (columns.iter().enumerate())
        .find_map(|(column, (_, goods))| Some((column, goods.iter().position(|good| *good == Good::Uplink)?)))
        .expect("it is on no column");
    // Over the heads of the columns, which are as long as they are, and then down.
    for (right, count) in [(true, column), (false, place)] {
        for _ in 0..count {
            step(&mut world, Input { right, down: !right, ..Input::NONE });
            rest(&mut world, 3);
        }
    }
    tap(&mut world, Input { a: true, ..Input::NONE });
    rest(&mut world, 3);
    assert_eq!(world.crew.get(1).build, Some(Part::Uplink));
    let set = (0..48).any(|way| {
        let diver = world.crew.get_mut(1);
        (diver.heading, diver.tilt) = (way as f32 * 0.131, -0.3);
        step(&mut world, Input::NONE);
        if !world.ghost(1).is_some_and(|ghost| ghost.ok.is_ok()) {
            return false;
        }
        tap(&mut world, Input::NONE.holding(abyss::FIRE));
        world.crafts.bases[0].has(Part::Uplink)
    });
    assert!(set, "it goes in no corner: {:?}", world.ghost(1));
    assert!(world.supply_place(1).uplink, "and calls orbit");
}
