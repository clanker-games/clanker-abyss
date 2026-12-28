//! Trade from under the water: a base's uplink and its cable, the large sub's float,
//! and platings that go over one another.

use abyss::base::build::{self, Ghost, Why};
use abyss::base::parts::Part;
use abyss::base::{BaseTuning, cell_at};
use abyss::craft::CraftKind;
use abyss::craft::fit::{Fits, Fitting};
use abyss::crew::At;
use abyss::supply::contracts::ContractId;
use abyss::supply::drops::Phase;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::supply::uplink::{Cable, Float, Sends, lowered};
use abyss::supply::{Asked, Command, Place, Refusal, SupplyEvent};
use abyss::{Event, Tuning, USE, World, rig, seabed};
use engine::prelude::*;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn act(world: &mut World, command: &Command) -> Result<(), Refusal> {
    let place = world.supply_place(1);
    let World { supply, crew, rng, ids, tuning, tick, .. } = world;
    let mut said = Vec::new();
    let mut asked = Asked { tick: *tick, rng, ids, tuning: &tuning.supply, events: &mut said };
    let done = supply.act(1, command, &mut crew.get_mut(1).kit, &place, &mut asked, &|at, _| seabed::floor_height(at.x, at.y) < -60.0);
    let hull = crew.get(1).aboard();
    let kit = &mut crew.get_mut(1).kit;
    if kit.loaded {
        kit.loaded_in = hull;
    }
    done
}

fn wait(world: &mut World, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step(&Input::NONE, &mut events);
        world.check_invariants().expect("the world holds");
    }
    events
}

fn order(goods: &[(Good, u32)]) -> Command {
    Command::Order(Stock::of(goods))
}

fn supplies(events: &[Event]) -> impl Iterator<Item = &SupplyEvent> {
    events.iter().filter_map(|event| match event {
        Event::Supply { what, .. } => Some(what),
        _ => None,
    })
}

/// The whole way, by hands: `use` at the console opens the pages, and what is ordered
/// comes down the cable into the stores without anybody going out.
#[test]
fn what_is_ordered_at_a_base_comes_down_its_cable() {
    let mut world = started("uplink");
    let mut events = Vec::new();
    world.step(&Input::NONE.holding(USE), &mut events);
    assert!(world.crew.get(1).kit.screen.is_open(), "use at the uplink opens its pages");
    world.crew.get_mut(1).kit.screen.close();

    let cable = world.supply_place(1).cable.expect("the base has a cable");
    let (credits, had) = (world.supply.credits, world.stored(Good::Plate));
    act(&mut world, &order(&[(Good::Plate, 20), (Good::Medgel, 2)])).expect("orbit hears it");
    assert!(world.supply.credits < credits);
    assert_eq!(world.supply.drops.len(), 2);
    assert!(world.supply.drops.iter().all(|drop| drop.at == cable.at && drop.cable == Some(cable.foot)));
    let mut lowest = 0.0_f32;
    let mut cabled = 0;
    let mut last: Option<Vec3> = None;
    for _ in 0..60 * 60 {
        let mut events = Vec::new();
        world.step(&Input::NONE, &mut events);
        cabled += supplies(&events).filter(|what| matches!(what, SupplyEvent::PodCabled { .. })).count();
        let tuning = &world.tuning.supply.drop;
        let down = world.supply.drops.first().filter(|drop| drop.phase(world.tick, tuning) == Phase::Down);
        let at = down.and_then(|drop| drop.pos(world.tick, tuning));
        if let (Some(at), Some(last)) = (at, last) {
            assert!(cabled > 0 || (at - last).length() < 4.0, "it goes down smoothly: {last:?} to {at:?}");
        }
        last = at.filter(|_| cabled == 0);
        lowest = lowest.min(at.map_or(0.0, |at| at.z));
        if world.supply.drops.is_empty() {
            break;
        }
    }
    assert_eq!(cabled, 2, "both pods came down it");
    assert!((lowest - cable.foot).abs() < 4.0, "to its foot at {}: {lowest}", cable.foot);
    assert_eq!(world.stored(Good::Plate), had + 20);
}

/// What is sold there goes up the cable, and calls nobody.
#[test]
fn a_base_sells_by_its_cable_in_peace() {
    let mut world = started("uplink");
    let credits = world.supply.credits;
    act(&mut world, &Command::Sell(Good::Cobalt, 5)).expect("sold");
    assert_eq!(world.supply.credits, credits + 5 * Good::Cobalt.about().worth);
    let events = wait(&mut world, 60 * 12);
    let up: Vec<_> = supplies(&events).filter(|what| matches!(what, SupplyEvent::LiftedOff { .. })).collect();
    assert_eq!(up.len(), 1, "one lifter takes it on from the float");
    let cable = world.supply_place(1).cable.expect("a cable");
    assert!(matches!(up[0], SupplyEvent::LiftedOff { x, y } if (vec2(*x, *y) - cable.at).length() < 1.0));
    assert!(!supplies(&events).any(|what| matches!(what, SupplyEvent::FloatAway { .. })));
}

/// No power, no uplink; and a pod whose cable is gone floats like any other.
#[test]
fn an_uplink_wants_power_and_a_cable() {
    let mut world = started("uplink");
    act(&mut world, &order(&[(Good::Plate, 4)])).expect("ordered");
    let base = &mut world.crafts.bases[0];
    base.hull.power = 0.0;
    base.hull.out = true;
    assert!(base.hull.dark());
    assert_eq!(world.supply_place(1).sends(), Sends::Never);
    assert_eq!(act(&mut world, &order(&[(Good::Plate, 4)])), Err(Refusal::NotHere));
    let at = world.crafts.bases[0].pieces.iter().position(|piece| piece.part == Part::Uplink).expect("one");
    world.crafts.bases[0].pieces.remove(at);
    wait(&mut world, 60 * 30);
    assert_eq!(world.supply.drops.len(), 1, "it lies on the water to be fetched");
    assert_eq!(world.supply.drops[0].cable, None);
}

/// Fittings go where a craft docks: down the cable of a base with a dock pool, and to
/// the rig from any other.
#[test]
fn fittings_go_where_they_can_be_fitted() {
    let mut world = started("uplink");
    let rig = world.crafts.rig().pos.ground();
    let cable = world.supply_place(1).cable.expect("a cable");
    assert!(!cable.pool);
    act(&mut world, &order(&[(Good::Hold, 1)])).expect("ordered");
    let drop = &world.supply.drops[0];
    assert!(drop.cable.is_none() && (drop.at - rig).length() < 450.0, "by the rig");
    world.supply.drops.clear();
    let place = Place { cable: Some(Cable { pool: true, ..cable }), ..world.supply_place(1) };
    assert_eq!(place.lands(&Stock::of(&[(Good::Hold, 1)]), None), (cable.at, Some(cable.foot)));
    // A vessel comes down round the float, for it has to float.
    assert_eq!(place.lands(&Stock::new(), Some(Good::Pike)), (cable.at, None));
}

/// The large sub sends goods up from anywhere on a float that hums, one a minute, and
/// orders nothing.
#[test]
fn the_large_sub_sells_by_a_float_that_calls_hunters() {
    let mut world = started("float");
    assert_eq!(world.supply_place(1).sends(), Sends::Now);
    assert_eq!(act(&mut world, &order(&[(Good::Plate, 1)])), Err(Refusal::NoOrders));
    let credits = world.supply.credits;
    act(&mut world, &Command::Sell(Good::Cobalt, 4)).expect("sold");
    assert_eq!(world.supply.credits, credits + 4 * Good::Cobalt.about().worth);
    let events = wait(&mut world, 60);
    let came = supplies(&events).find_map(|what| match what {
        SupplyEvent::FloatAway { came, .. } => Some(*came),
        _ => None,
    });
    assert!(came.expect("it is away") > 0, "its hum calls hunters");
    assert_eq!(world.supply_place(1).sends(), Sends::Later);
    assert_eq!(act(&mut world, &Command::Sell(Good::Cobalt, 1)), Err(Refusal::FloatOut));
    let every = world.tuning.supply.float.every;
    let mut events = events;
    events.extend(wait(&mut world, every));
    assert_eq!(supplies(&events).filter(|what| matches!(what, SupplyEvent::LiftedOff { .. })).count(), 1);
    assert_eq!(world.supply_place(1).float, Float::Ready);
}

/// A contract goes up from her too, and from a base.
#[test]
fn contracts_are_met_from_under_the_water() {
    for start in ["float", "uplink"] {
        let mut world = started(start);
        world.supply.stores.add(Good::Lumen, 10);
        act(&mut world, &Command::Send(ContractId::Lightfall)).unwrap_or_else(|why| panic!("{start}: {why:?}"));
        assert!(world.supply.contracts.is_met(ContractId::Lightfall), "{start}");
    }
}

fn prices(goods: &[Good]) -> u32 {
    goods.iter().map(|good| good.about().price).sum()
}

/// Each costs only what it adds, so whoever buys the first early pays no more.
#[test]
fn the_platings_of_a_hull_add_up_to_the_last() {
    assert_eq!(prices(&[Good::PlatingOne, Good::PlatingTwo, Good::PlatingThree]), 4500);
    assert_eq!(prices(&[Good::PikePlating, Good::PikeRibs]), 3600);
    // And the last does alone what it did.
    let tuning = Tuning::default();
    let mut fits = Fits::bare(abyss::craft::fit::Class::Grampus);
    fits.put(0, Fitting::PlatingIII).expect("it fits");
    let (own, effects) = (&tuning.vessels.grampus, &tuning.vessels.fitting);
    assert_eq!(fits.stats(own, effects).rated, own.rated + 760.0);
}

/// Orbit sells none that would lie on nothing, however it is asked.
#[test]
fn no_plating_is_had_without_what_it_goes_over() {
    let mut world = started("uplink");
    world.supply.contracts.met.extend(ContractId::all());
    let three = |world: &mut World| act(world, &order(&[(Good::PlatingThree, 1)]));
    assert_eq!(three(&mut world), Err(Refusal::NothingUnder));
    assert_eq!(act(&mut world, &order(&[(Good::PlatingTwo, 1), (Good::PlatingThree, 1)])), Err(Refusal::NothingUnder));
    let credits = world.supply.credits;
    act(&mut world, &order(&[(Good::PlatingOne, 1), (Good::PlatingTwo, 1), (Good::PlatingThree, 1)])).expect("all three at once");
    assert_eq!(credits - world.supply.credits, 4500 + world.tuning.supply.drop.fee);
    // What is on its way counts, and is spoken for: there is none under a second.
    assert_eq!(three(&mut world), Err(Refusal::NothingUnder));
    // What a craft wears counts too.
    let mut world = started("grampus");
    assert_eq!(world.supply_place(1).fitted[0], 1);
    let sub = world.crew.get(1).aboard().expect("aboard");
    world.crafts.get_mut(sub).expect("her").fits.put(0, Fitting::PlatingII).expect("it fits");
    assert_eq!(world.supply_place(1).fitted[..3], [1, 1, 0]);
}

/// At the refit console a plating goes over the one that is on, and all of them come
/// off together: nothing is ever made or lost by it.
#[test]
fn platings_go_on_and_come_off_in_layers() {
    let bare = Fits::bare(abyss::craft::fit::Class::Grampus);
    let all = [Fitting::PlatingI, Fitting::PlatingII, Fitting::PlatingIII];
    for (have, offered) in [
        (vec![2], vec![]),
        (vec![0, 2], vec![0]),
        (vec![0, 1], vec![0, 1]),
        (vec![0, 1, 2], vec![0, 1, 2]),
    ] {
        let stores = |fitting: Fitting| u32::from(have.iter().any(|at| all[*at] == fitting));
        let choices = abyss::craft::panel::choices(&bare, 0, &stores);
        assert_eq!(choices, offered.iter().map(|at| all[*at]).collect::<Vec<_>>(), "with {have:?}");
    }
    let mut fits = bare.clone();
    fits.put(0, Fitting::PlatingI).expect("it fits");
    assert_eq!(fits.change(0, Fitting::PlatingIII), (vec![Fitting::PlatingIII, Fitting::PlatingII], vec![]));
    fits.put(0, Fitting::PlatingIII).expect("it fits");
    // A lesser one in the stores is no choice for a hull that has the best.
    assert!(abyss::craft::panel::choices(&fits, 0, &|_| 1).is_empty());
    assert_eq!(fits.change(0, Fitting::PlatingI).1, vec![Fitting::PlatingIII, Fitting::PlatingII]);
}

/// By hands at the console of a dock: III goes on over I, and comes off as three.
#[test]
fn by_hand_a_hull_is_plated_over_and_stripped() {
    let mut world = started("grampus");
    let sub = world.crew.get(1).aboard().expect("aboard");
    for good in [Good::PlatingTwo, Good::PlatingThree] {
        world.supply.stores.add(good, 1);
    }
    let refit = abyss::craft::grampus::STATIONS.iter().find(|station| station.post == abyss::craft::station::Post::Refit).expect("a console");
    let diver = world.crew.get_mut(1);
    diver.at = At::Deck { craft: sub };
    (diver.pos, diver.heading) = (refit.feet, refit.facing);
    // In the drydock, for at sea she is only painted.
    let her = world.crafts.get_mut(sub).expect("her");
    (her.pos, her.vel, her.heading) = (rig::AT + rig::DOCK - vec3(0.0, 0.0, 40.0), Vec3::ZERO, -std::f32::consts::FRAC_PI_2);
    let press = |world: &mut World, input: Input| {
        world.step(&input, &mut Vec::new());
        world.step(&Input::NONE, &mut Vec::new());
    };
    let button = |set: &dyn Fn(&mut Input)| {
        let mut input = Input::NONE;
        set(&mut input);
        input
    };
    press(&mut world, Input::NONE.holding(USE));
    // The hull is the first row: right to II, right to III, and on with it.
    press(&mut world, button(&|input| input.right = true));
    press(&mut world, button(&|input| input.right = true));
    press(&mut world, button(&|input| input.a = true));
    let plates = |world: &World| [Good::PlatingOne, Good::PlatingTwo, Good::PlatingThree].map(|good| world.stored(good));
    assert!(world.crafts.get(sub).expect("her").fits.has(Fitting::PlatingIII));
    assert_eq!(plates(&world), [0, 0, 0]);
    // Left of what is on it is to take it out.
    press(&mut world, button(&|input| input.left = true));
    press(&mut world, button(&|input| input.a = true));
    assert_eq!(world.crafts.get(sub).expect("her").fits.slots[0], None);
    assert_eq!(plates(&world), [1, 1, 1]);
}

/// A save of before the layers: whoever has a III keeps all of it, and is given what
/// lies under it, once.
#[test]
fn an_old_save_pays_for_no_plating_twice() {
    let mut world = started("deck");
    world.supply.layered = false;
    world.supply.stores.add(Good::PlatingThree, 1);
    world.supply.stores.add(Good::PikeRibs, 1);
    let sub = world.add_craft(CraftKind::Grampus, world.crafts.home().pos + vec3(900.0, 0.0, -20.0), 0.0);
    world.crafts.get_mut(sub).expect("her").fits.put(0, Fitting::PlatingII).expect("it fits");
    let open = |world: &World| World::load(1, Tuning::default(), &world.save().expect("a save")).expect("it opens");
    let first = open(&world);
    let has = |world: &World| [Good::PlatingOne, Good::PlatingTwo, Good::PlatingThree, Good::PikePlating, Good::PikeRibs].map(|good| world.stored(good));
    assert_eq!(has(&first), [1, 1, 1, 1, 1]);
    assert!(first.crafts.list.iter().any(|craft| craft.fits.has(Fitting::PlatingII)), "what is fitted stays");
    assert_eq!(has(&open(&first)), [1, 1, 1, 1, 1], "and not given again");
}

/// One is enough for a base, and its cable goes up through open water.
#[test]
fn an_uplink_goes_where_its_cable_can() {
    let world = started("uplink");
    let base = &world.crafts.bases[0];
    let tuning: &BaseTuning = &world.tuning.base;
    let nobody = |_: Vec3, _: Vec3| false;
    let ghost = Ghost { base: Some(base.id), frame: base.frame, part: Part::Uplink, cell: [0, 0, 1], side: 2, alone: None, ok: Ok(()) };
    assert_eq!(build::may_place(Some(base), &ghost, tuning, &nobody, &seabed::hot), Err(Why::HasUplink));
    let mut without = base.clone();
    without.pieces.retain(|piece| piece.part != Part::Uplink);
    assert_eq!(build::may_place(Some(&without), &ghost, tuning, &nobody, &seabed::hot), Ok(()));
    // Under rock there is none.
    let roofed = (0..seabed::EAST as i32 / 40)
        .flat_map(|x| (0..seabed::SOUTH as i32 / 40).map(move |y| vec2(x as f32 * 40.0, y as f32 * 40.0)))
        .find(|at| seabed::roof(at.x, at.y).is_some())
        .expect("the sea has a tunnel");
    let mut under = ghost;
    under.frame.pos = roofed.at_height(seabed::floor_height(roofed.x, roofed.y) + 6.0) - cell_at([0, 0, 1]);
    let why = abyss::supply::uplink::may_stand(None, &under.frame, under.cell, 0);
    assert_eq!(why, Err(Why::Roofed));
}

/// A room built over the console takes the cable up with it.
#[test]
fn the_cable_goes_up_from_the_topmost_roof() {
    let world = started("uplink");
    let mut base = world.crafts.bases[0].clone();
    let foot = base.cable().expect("a cable").foot;
    let cell = base.pieces.iter().find(|piece| piece.part == Part::Uplink).expect("one").cell;
    base.pieces.push(abyss::base::Piece { id: 9999, part: Part::Room, cell: [cell[0], cell[1], cell[2] + 1], side: 0, alone: None });
    assert_eq!(base.cable().expect("a cable").foot, foot + abyss::base::LEVEL);
    assert!(lowered(0) == 0.0 && lowered(600) < -400.0);
}

/// By a match's rules: the same steps give the same world, and from any frame.
#[test]
fn trade_under_water_is_the_same_on_every_machine() {
    for start in ["uplink", "float"] {
        let mut world = started(start);
        let goods = [(Good::Plate, 3)];
        let _ = act(&mut world, &order(&goods));
        act(&mut world, &Command::Sell(Good::Copper, 3)).expect("sold");
        // From just before it comes down on the float to its way down the cable.
        wait(&mut world, 900);
        let run = Run::from_state(world, 0, Script::parse_for::<World>("wait:400").expect("a script"));
        if let Err(failure) = check_per_step(&run) {
            panic!("{start}: {failure}");
        }
    }
}
