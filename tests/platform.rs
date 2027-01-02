//! The rig, where a new crew begins: that it stands in every sea and moves nothing in
//! it, that one gets about on it and aboard it, that boats and subs meet it and get in
//! and out of its drydock, that craft are fitted out there and nowhere at sea, and that
//! nobody can be left on it with no boat and no way to earn one.

use abyss::craft::fit::Fitting;
use abyss::craft::{Craft, CraftKind, Does, grampus};
use abyss::crew::{At, Prompt};
use abyss::dens::dens;
use abyss::seabed::{self, START_BOAT, all_spots, floor_height, solid};
use abyss::supply::contracts::{CONTRACTS, ContractId};
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command, Refusal};
use abyss::{Event, Tuning, USE, World, rig};
use engine::prelude::*;

use crate::pilot;

fn started(start: &str) -> World {
    let mut world = World::new(3, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

/// A new crew of one, aboard.
fn begun() -> World {
    let mut world = started("platform");
    step(&mut world, Input { up: true, ..Input::NONE });
    step(&mut world, Input::NONE);
    world
}

fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(&[input, Input::AWAY, Input::AWAY, Input::AWAY], &mut events);
    if let Err(problem) = world.check_invariants() {
        panic!("step {}: {problem} {:?}", world.tick, world.crafts.list.iter().map(|craft| (craft.id, craft.kind, craft.pos - rig::AT, craft.heading)).collect::<Vec<_>>());
    }
    events
}

fn rest(world: &mut World, steps: u32) {
    for _ in 0..steps {
        step(world, Input::NONE);
    }
}

fn tap(world: &mut World, act: Act) {
    step(world, Input::NONE.holding(act));
    step(world, Input::NONE);
}

fn stand(world: &mut World, craft: u32, at: Vec3, heading: f32) {
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Deck { craft }, at, Vec3::ZERO);
    (diver.heading, diver.tilt) = (heading, 0.0);
}

fn swims(world: &mut World, at: Vec3) {
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Water, at, Vec3::ZERO);
}

/// Walk over the work deck to a place in the rig's frame.
fn walk(world: &mut World, to: Vec2) {
    for _ in 0..1500 {
        let diver = world.crew.get(1);
        let feet = diver.pos.ground();
        if (to - feet).length() < 3.0 {
            return;
        }
        assert_eq!(diver.at, At::Deck { craft: world.crafts.rig().id }, "off it at {feet:?}, on the way to {to:?}");
        let go = pilot::on_foot(feet, to) - feet;
        world.crew.get_mut(1).heading = trig::atan2(go.y, go.x);
        step(world, Input { up: true, ..Input::NONE });
    }
    panic!("held at {:?}, on the way to {to:?}", world.crew.get(1).pos);
}

/// What member 1 asks of supply where they are.
fn asks(world: &mut World, command: Command) -> Result<(), Refusal> {
    let place = world.supply_place(1);
    let sea = world.clone();
    let mut asked = Asked {
        tick: world.tick,
        rng: &mut world.rng,
        ids: &mut world.ids,
        tuning: &world.tuning.supply,
        events: &mut Vec::new(),
    };
    let kit = &mut world.crew.divers[0].kit;
    world.supply.act(1, &command, kit, &place, &mut asked, &|at, room| sea.clear_water(at, room))
}

/// The first two contracts met, as they would be.
fn two_met(world: &mut World) {
    for id in [ContractId::FirstClaim, ContractId::WorkingKit] {
        for &(good, count) in id.contract().wants {
            world.supply.stores.add(good, count);
        }
        assert_eq!(asks(world, Command::Send(id)), Ok(()), "{id:?}");
    }
}

/// A new crew with its boat in the drydock, member 1 on the rig.
fn boated() -> World {
    let mut world = begun();
    two_met(&mut world);
    assert_eq!(asks(&mut world, Command::Order(Stock::of(&[(Good::Tender, 1)]))), Ok(()));
    while world.crafts.tender().is_none() {
        step(&mut world, Input::NONE);
        assert!(world.tick < 60 * 60, "she never came");
    }
    world
}

fn tender(world: &World) -> &Craft {
    world.crafts.tender().expect("the boat")
}

#[test]
fn a_new_crew_begins_on_the_rig_with_no_boat() {
    let world = begun();
    assert!(world.crafts.tender().is_none());
    assert_eq!(world.crafts.list.len(), 1);
    assert_eq!(world.crew.get(1).at, At::Deck { craft: world.crafts.rig().id });
    let place = world.supply_place(1);
    assert!(place.stores && place.uplink && place.workshop && !place.base);
    // Every other start has the same rig, last, and a boat first.
    for start in ["boat", "deck", "dive", "ore", "marlin", "grampus", "base"] {
        let world = started(start);
        assert_eq!(world.crafts.list[0].kind, CraftKind::Tender, "{start}");
        assert_eq!(world.crafts.list.last().map(|craft| craft.kind), Some(CraftKind::Rig), "{start}");
        assert_eq!(world.crafts.rig().pos, rig::AT, "{start}");
    }
}

/// A save names a spot and a den by its place in the list, so the rig may shift neither.
#[test]
fn it_shifts_no_list_and_stands_on_no_ore() {
    // As they were before there was a rig.
    let mut hash = 0u64;
    for spot in all_spots() {
        let at = spot.pos();
        for bits in [at.x.to_bits(), at.y.to_bits(), at.z.to_bits()] {
            hash = (hash ^ u64::from(bits)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    for den in dens() {
        for bits in [den.home.x.to_bits(), den.home.y.to_bits(), den.home.z.to_bits(), den.count] {
            hash = (hash ^ u64::from(bits)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    assert_eq!((all_spots().len(), dens().len(), hash), SEA, "the sea's lists have changed");
    for spot in all_spots().iter().filter(|spot| spot.stands.gives().is_some()) {
        let at = spot.pos();
        assert!(!solid(at + vec3(0.0, 0.0, 6.0), 2.0) || !by_a_leg(at), "ore at {at:?} is in a leg");
    }
    for (id, spot) in seabed::standing() {
        assert!(spot.stands.gives().is_some() || !by_a_leg(spot.pos()), "{id} stands in a leg");
    }
    for den in dens().iter().filter(|den| den.kind.hunts()) {
        assert!(rig::off(den.home.ground()) >= 300.0, "{den:?} hunts by the rig");
    }
}

fn by_a_leg(at: Vec3) -> bool {
    let at = (at - rig::AT).ground();
    rig::HIGH_LEGS.iter().chain(&rig::LOW_LEGS).any(|&(x, y)| (at - vec2(x, y)).length() < rig::LEG + 2.0)
}

/// How many spots and dens there are, and a hash of where.
const SEA: (usize, usize, u64) = (20_209, 614, 0x7f55_730e_cd7b_02e9);

#[test]
fn every_leg_stands_on_the_floor_and_one_side_is_shallow() {
    for &(x, y) in rig::HIGH_LEGS.iter().chain(&rig::LOW_LEGS) {
        let floor = floor_height(rig::AT.x + x, rig::AT.y + y);
        assert!((-200.0..-25.0).contains(&floor), "the leg at ({x}, {y}) stands {floor} deep");
    }
    let deep = |x: f32| -floor_height(rig::AT.x + x, rig::AT.y);
    assert!(deep(-150.0) < 80.0 && deep(63.0) > 110.0, "{} to {}", deep(-150.0), deep(63.0));
}

/// The feet as they are drawn: in the sand all round, and not a tower over it. The
/// numbers are in `scripts/art_rig.py`, which knows nothing of the sea.
#[test]
fn every_foot_is_drawn_in_the_ground() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let names = ["rig_legs_wet", "rig_legs_wet_2", "rig_legs_wet_3", "rig_legs_wet_4"];
    let corners: Vec<Vec3> = names
        .iter()
        .filter_map(|name| assets.mesh(name))
        .flat_map(|solid| solid.corners().iter().map(|corner| rig::AT + vec3(corner.x, corner.y, corner.height)))
        .collect();
    for &(x, y) in rig::HIGH_LEGS.iter().chain(&rig::LOW_LEGS) {
        let leg = rig::AT.ground() + vec2(x, y);
        let foot: Vec<Vec3> = corners.iter().copied().filter(|at| (at.ground() - leg).length() < 13.0).collect();
        let low = foot.iter().map(|at| at.z).fold(f32::MAX, f32::min);
        let round: Vec<&Vec3> = foot.iter().filter(|at| at.z < low + 0.5).collect();
        assert!(round.len() >= 8, "{} corners under the leg at ({x}, {y})", round.len());
        for at in round {
            assert!(at.z < floor_height(at.x, at.y) - 1.0, "the foot at ({x}, {y}) hangs over the sand at {at:?}");
        }
        // Its concrete is wider than what stops a diver, so little of it shows.
        let wide = foot.iter().filter(|at| (at.ground() - leg).length() > 10.0).map(|at| at.z).fold(f32::MIN, f32::max);
        let shows = wide - floor_height(leg.x, leg.y);
        assert!((0.0..10.0).contains(&shows), "{shows} of the foot at ({x}, {y}) shows");
    }
}

#[test]
fn one_climbs_every_ladder_and_stands() {
    let ladders = rig::STATIONS.iter().filter(|station| station.does == Does::Ladder);
    for ladder in ladders {
        let mut world = begun();
        let out = (ladder.at - ladder.to).ground();
        let out = if out.x.abs() > out.y.abs() { vec2(out.x.signum(), 0.0) } else { vec2(0.0, out.y.signum()) };
        let from = rig::AT + ladder.at + (out * 12.0).at_height(-4.0);
        swims(&mut world, from);
        world.crew.get_mut(1).heading = trig::atan2(-out.y, -out.x);
        step(&mut world, Input::NONE);
        assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: world.crafts.rig().id }), "at {:?}", ladder.at);
        tap(&mut world, USE);
        rest(&mut world, 90);
        let diver = world.crew.get(1);
        assert_eq!(diver.at, At::Deck { craft: world.crafts.rig().id }, "at {:?}", ladder.at);
        assert!((diver.pos - ladder.to).length() < 1.0, "they stand at {:?}, not {:?}", diver.pos, ladder.to);
    }
}

#[test]
fn one_walks_to_every_station_and_up_to_the_top() {
    for berth in rig::BERTHS {
        let mut world = begun();
        let craft = world.crafts.rig().id;
        stand(&mut world, craft, berth, 0.0);
        rest(&mut world, 3);
        assert!((world.crew.get(1).pos - berth).length() < 0.5, "nobody stands at {berth:?}");
        for (does, wants) in [
            (Does::Orders, Prompt::Orders),
            (Does::Bench, Prompt::Bench),
            (Does::Store, Prompt::Store),
            (Does::Refit, Prompt::Refit { hull: craft }),
        ] {
            let station = rig::STATIONS.iter().find(|station| station.does == does).expect("a station");
            walk(&mut world, station.to.ground());
            assert_eq!(world.prompt(1), Some(wants), "at the {does:?}");
        }
        // The chart, by looking at it.
        walk(&mut world, vec2(-84.0, 2.0));
        world.crew.get_mut(1).heading = -std::f32::consts::FRAC_PI_2;
        assert_eq!(world.prompt(1), Some(Prompt::Chart { hull: craft }));
        // Up the stairs, round their foot.
        walk(&mut world, vec2(-40.0, 54.0));
        world.crew.get_mut(1).heading = -std::f32::consts::FRAC_PI_2;
        for _ in 0..240 {
            step(&mut world, Input { up: true, ..Input::NONE });
        }
        let at = world.crew.get(1).pos;
        assert!((at.z - rig::TOP).abs() < 0.5, "they are at {at:?} and not on the top deck");
        assert!(world.crafts.rig().holds(rig::AT + at + vec3(0.0, 0.0, -1.0), 0.5, world.tick));
    }
}

/// Off the west side the reef lies a short dive down, and whoever goes out cold by the
/// rig wakes on it.
#[test]
fn one_dives_to_the_reef_and_wakes_on_the_rig() {
    let mut world = begun();
    walk(&mut world, vec2(-124.0, -7.0));
    world.crew.get_mut(1).heading = std::f32::consts::PI;
    for _ in 0..90 {
        step(&mut world, Input { up: true, ..Input::NONE });
    }
    assert_eq!(world.crew.get(1).at, At::Water);
    let body = world.body(1);
    assert!(-floor_height(body.x, body.y) < 80.0, "the water is {} deep", -floor_height(body.x, body.y));
    let out = world.tuning.diver.out;
    world.crew.get_mut(1).health = 0;
    rest(&mut world, out + 10);
    let diver = world.crew.get(1);
    assert!(diver.awake() && diver.at == (At::Deck { craft: world.crafts.rig().id }), "{:?}", diver.at);
    // By the boat they wake on her.
    let mut world = started("deck");
    swims(&mut world, START_BOAT + vec3(0.0, 80.0, -20.0));
    world.crew.get_mut(1).health = 0;
    rest(&mut world, out + 10);
    assert_eq!(world.crew.get(1).at, At::Deck { craft: tender(&world).id });
}

#[test]
fn the_first_boat_is_bought_once_and_comes_down_in_the_drydock() {
    let mut world = begun();
    let order = || Command::Order(Stock::of(&[(Good::Tender, 1)]));
    assert_eq!(asks(&mut world, order()), Err(Refusal::NotOpen));
    two_met(&mut world);
    // What the second contract pays is what she costs, whatever the first went on.
    assert_eq!(Good::Tender.about().price, 250);
    assert!(ContractId::WorkingKit.contract().pays >= 250 && ContractId::WorkingKit.contract().opens.contains(&Good::Tender));
    world.supply.credits = 250;
    assert_eq!(asks(&mut world, Command::Order(Stock::of(&[(Good::Tender, 2)]))), Err(Refusal::OneBoat));
    assert_eq!(asks(&mut world, order()), Ok(()));
    assert_eq!(world.supply.credits, 0);
    assert_eq!(asks(&mut world, order()), Err(Refusal::OneBoat), "one on her way");
    while world.crafts.tender().is_none() {
        step(&mut world, Input::NONE);
        assert!(world.tick < 60 * 60, "she never came");
    }
    assert!(rig::in_dock(tender(&world).pos) && !world.boat_aground());
    world.supply.credits = 1000;
    assert_eq!(asks(&mut world, order()), Err(Refusal::OneBoat));
    // A save keeps it so, before she lands too.
    let again = World::load(1, Tuning::default(), &world.save().expect("a save")).expect("it opens");
    assert!(again.supply.has_boat && again.crafts.tender().is_some());
}

/// From the quay to her deck and back, with dry feet, and out to sea and in again.
#[test]
fn one_steps_aboard_sails_out_and_comes_back_in() {
    let mut world = boated();
    let (rig_id, boat) = (world.crafts.rig().id, tender(&world).id);
    walk(&mut world, vec2(4.0, -48.0));
    world.crew.get_mut(1).heading = 0.3;
    step(&mut world, Input::NONE);
    assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: boat }));
    tap(&mut world, USE);
    rest(&mut world, 60);
    assert_eq!(world.crew.get(1).at, At::Deck { craft: boat });
    // And back, looking at the quay: she heads north, so it is to port.
    world.crew.get_mut(1).heading = -std::f32::consts::FRAC_PI_2;
    step(&mut world, Input::NONE);
    let boat_at = tender(&world).pos - rig::AT;
    assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: rig_id }), "at {:?} of her, who lies at {boat_at:?}", world.crew.get(1).pos);
    // Out by the mouth in the north.
    world.crew.get_mut(1).at = At::Helm { craft: boat };
    let to = vec2(3720.0, 3500.0);
    let mut hits = 0;
    let out = (0..60 * 60).any(|_| {
        let input = pilot::steer(&world, to);
        step(&mut world, input);
        hits += u32::from(tender(&world).vel.length() < 1.0);
        (tender(&world).pos.ground() - to).length() < 160.0
    });
    assert!(out, "she is held at {:?}", tender(&world).pos);
    assert!(hits < 240, "she lay still for {hits} steps on the way out");
    // Astern of the mouth she comes in again, slowly, by hand.
    let boat_mut = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Tender).expect("her");
    (boat_mut.pos, boat_mut.heading, boat_mut.vel) = (rig::AT + rig::DOCK - vec3(0.0, 420.0, 0.0), std::f32::consts::FRAC_PI_2, Vec3::ZERO);
    for _ in 0..60 * 30 {
        let far = rig::AT.y + 20.0 - tender(&world).pos.y;
        let speed = tender(&world).vel.length();
        step(&mut world, Input { up: far > 60.0 && speed < 30.0, down: far < 10.0 && speed > 4.0, ..Input::NONE });
    }
    assert!(world.crafts.dry_docked(tender(&world)), "she lies at {:?}", tender(&world).pos - rig::AT);
    assert_eq!(world.yard(rig_id), [boat]);
}

/// Whatever way they come at it, a boat's hull is never in its decks, and is not held.
#[test]
fn boats_are_stopped_by_it_and_get_away() {
    for kind in [CraftKind::Tender, CraftKind::Marlin, CraftKind::Jetski] {
        for way in 0..12 {
            let mut world = started("deck");
            let heading = way as f32 * std::f32::consts::TAU / 12.0;
            let from = rig::AT - (Vec2::from_angle(heading) * 460.0).at_height(0.0) + vec3(0.0, 20.0, 0.0);
            let id = if kind == CraftKind::Tender { tender(&world).id } else { world.add_craft(kind, from, heading) };
            let craft = world.crafts.get_mut(id).expect("it");
            (craft.pos, craft.heading) = (from, heading);
            world.crew.get_mut(1).at = At::Helm { craft: id };
            let mut at = Vec::new();
            for tick in 0..900 {
                let input = if tick < 600 { Input { up: true, right: kind == CraftKind::Jetski && tick % 9 == 0, ..Input::NONE } } else { Input { down: true, right: true, ..Input::NONE } };
                step(&mut world, input);
                let craft = world.crafts.get(id).expect("it");
                assert!(rig::off(craft.pos.ground()) > 2.0 || floor_height(craft.pos.x, craft.pos.y) > -30.0, "{kind:?} from {way}: under it at {:?}", craft.pos - rig::AT);
                at.push(craft.pos);
            }
            let went = (at[899] - at[599]).length();
            assert!(went > 12.0, "{kind:?} from {way}: held at {:?}, {went} in five seconds astern", at[899] - rig::AT);
        }
    }
}

/// The large sub has room in the drydock, and orbit has room for her near the rig.
#[test]
fn the_large_sub_lies_in_the_drydock_and_can_be_ordered_from_it() {
    let world = begun();
    let draught = world.tuning.vessels.drive.draught;
    let turn = Turn3::about_z(-std::f32::consts::FRAC_PI_2);
    for down in [draught, 60.0] {
        let place = rig::AT + rig::DOCK - vec3(0.0, 0.0, down);
        for &(along, wide) in &grampus::BALLS {
            assert!(!solid(place + turn.apply(vec3(along, 0.0, 0.0)), wide), "she touches at {along}, {down} deep");
        }
    }
    let mut world = begun();
    for id in ContractId::all() {
        for &(good, count) in id.contract().wants {
            world.supply.stores.add(good, count);
        }
        asks(&mut world, Command::Send(id)).expect("it is met");
    }
    world.supply.credits = 100_000;
    for good in [Good::Tender, Good::Grampus, Good::Pike, Good::Jetski, Good::Marlin, Good::Walker] {
        for turn in 0..6 {
            let mut world = world.clone();
            world.rng = Rng::new(turn);
            assert_eq!(asks(&mut world, Command::Order(Stock::of(&[(good, 1)]))), Ok(()), "{good:?}");
            for drop in &world.supply.drops {
                assert!(good == Good::Tender || rig::off(drop.at) > 20.0, "{good:?} comes down on the rig at {:?}", drop.at);
            }
        }
    }
}

/// A pod ordered from the rig comes down where its lines do not reach, so whoever ordered
/// it fetches it; one that is by it, it hauls in by itself.
#[test]
fn pods_come_down_off_it_and_it_hauls_in_what_is_by_it() {
    let waits = Tuning::default().supply.drop;
    for seed in 0..40 {
        let mut world = begun();
        two_met(&mut world);
        world.rng = Rng::new(seed);
        assert_eq!(asks(&mut world, Command::Order(Stock::of(&[(Good::SteelTank, 1)]))), Ok(()));
        rest(&mut world, waits.wait + waits.fall + 200);
        let [pod] = &world.supply.drops[..] else { panic!("seed {seed}: {:?}", world.supply.drops) };
        assert_eq!(pod.hauled, 0, "seed {seed}: it lies at {:?}", pod.at - rig::AT.ground());
        assert!((pod.at - rig::AT.ground()).length() < 450.0, "seed {seed}: a long way off");
        if seed == 0 {
            world.supply.drops[0].at = rig::AT.ground() + vec2(-180.0, -100.0);
            rest(&mut world, waits.haul + 5);
            assert!(world.supply.drops.is_empty() && world.supply.stores.count(Good::SteelTank) == 1);
        }
    }
}

#[test]
fn craft_are_fitted_out_in_the_drydock_and_by_dock_pools_only() {
    let mut world = started("grampus");
    let ship = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("her").id;
    let fits = |world: &World| world.crafts.get(ship).expect("her").fits.has(Fitting::Sonar);
    let had = fits(&world);
    assert!(!world.may_refit(world.crafts.get(ship).expect("her")), "at sea");
    // Her own console paints her there, and says where she is fitted out.
    let console = grampus::STATIONS.iter().find(|station| station.post == abyss::craft::station::Post::Refit).expect("a console").feet;
    let plating = Good::of_fitting(Fitting::PlatingII).expect("a good");
    let work = |world: &mut World| {
        stand(world, ship, console, -std::f32::consts::FRAC_PI_2);
        world.supply.stores.add(plating, 1);
        assert_eq!(world.prompt(1), Some(Prompt::Refit { hull: ship }));
        tap(world, USE);
        for input in [Input { right: true, ..Input::NONE }, Input { a: true, ..Input::NONE }] {
            step(world, input);
            step(world, Input::NONE);
        }
        tap(world, USE);
        world.crafts.get(ship).expect("her").fits.has(Fitting::PlatingII)
    };
    assert!(!work(&mut world), "fitted at sea");
    assert!(world.crew.get(1).kit.notes.iter().any(|note| note.text.contains("drydock")), "nobody says where");
    let her = world.crafts.get_mut(ship).expect("her");
    (her.pos, her.vel, her.heading) = (rig::AT + rig::DOCK - vec3(0.0, 0.0, 40.0), Vec3::ZERO, -std::f32::consts::FRAC_PI_2);
    step(&mut world, Input::NONE);
    assert!(world.may_refit(world.crafts.get(ship).expect("her")), "in the drydock");
    assert!(work(&mut world), "not fitted in the drydock");
    assert_eq!(fits(&world), had);
    // What is in her bay is fitted with her, from the rig.
    let yard = world.yard(world.crafts.rig().id);
    assert!(yard.contains(&ship) && yard.len() > 1, "{yard:?}");
}

/// A world of an older release had a boat and no rig: it gets one, and loses nothing.
#[test]
fn a_world_with_no_rig_gets_one() {
    for (off, moves) in [(vec3(0.0, 0.0, 0.0), true), (vec3(-60.0, 10.0, 0.0), true), (vec3(-900.0, 0.0, 0.0), false)] {
        let mut world = started("sub");
        let place = rig::AT + off;
        world.crafts.list[0].pos = place;
        let mut kept = world.kept();
        kept.crafts.retain(|craft| craft.kind != CraftKind::Rig);
        kept.supply.has_boat = false;
        let (count, lessons) = (kept.crafts.len(), kept.lessons.clone());
        let opened = World::from_kept(3, Tuning::default(), kept).expect("it opens");
        assert_eq!(opened.crafts.list.len(), count + 1);
        assert_eq!(opened.crafts.list[count].kind, CraftKind::Rig);
        assert!(opened.supply.has_boat && opened.lessons == lessons);
        // A boat that lay where it stands is put beside it.
        assert!(!opened.boat_aground(), "from {off:?} she lies at {:?}", opened.crafts.home().pos);
        assert_eq!((opened.crafts.home().pos - place).length() > 1.0, moves, "from {off:?}");
        opened.check_invariants().expect("all is well");
        let again = World::load(3, Tuning::default(), &opened.save().expect("a save")).expect("it opens");
        assert_eq!(again.crafts.list.len(), count + 1, "one rig is enough");
    }
}

/// Nobody is left with no boat and no way to earn: what lies within a swim of the rig, and
/// no deeper than one dives with nothing on, makes the first two contracts and then the
/// price of the boat again and again, for it grows back.
#[test]
fn what_lies_by_the_rig_earns_a_boat_with_nothing_on() {
    let world = begun();
    let deep = world.tuning.supply.gear.depth[0];
    let within = |reach: f32| {
        let mut all = Stock::new();
        for node in world.mining.near(rig::AT.ground(), reach).filter(|node| node.hold().z > 8.0 - deep) {
            all.add(Good::of_ore(node.ore()), node.left.max(1));
        }
        all
    };
    let near = within(900.0);
    println!("within 60 m: {:?}\nwithin 112 m: {near:?}", within(480.0));
    let mut wants = Stock::new();
    for &(good, count) in CONTRACTS[0].wants {
        wants.add(good, count);
    }
    // Two of scrap a plate, of copper a wire and of silica a glass.
    for (good, count) in [(Good::Scrap, 6), (Good::Copper, 6), (Good::Silica, 4)] {
        wants.add(good, count);
    }
    for (good, count) in wants.lines() {
        assert!(near.count(good) >= count * 3 / 2, "{} of {good:?} by the rig", near.count(good));
    }
    let worth: u32 = near.lines().map(|(good, count)| good.about().worth * count).sum();
    assert!(worth >= 3 * Good::Tender.about().price, "all of it is worth {worth}");
}

/// It tells its crew to buy the boat, where she is and to take her out, and never nothing.
#[test]
fn the_lines_lead_from_the_rig_to_the_boat() {
    let said = |world: &World| abyss::lessons::line(world, 1).map(|(text, at, _)| (text, at));
    let mut world = begun();
    assert!(said(&world).expect("a line").0.contains("Dive off the rig"));
    world.mined = 1;
    two_met(&mut world);
    world.supply.credits = 250;
    rest(&mut world, 12);
    // The lessons of the first day are over once they have spent and wear a thing.
    world.supply.earned = 1000;
    world.crew.get_mut(1).kit.worn.wear(Good::SteelTank);
    rest(&mut world, 12);
    assert_eq!(said(&world).expect("a line").0, "Order your first boat, a TENDER, from the console");
    world.supply.credits = 100;
    let line = said(&world).expect("a line").0;
    assert!(line.contains("TENDER") && line.contains("100 of 250"), "{line}");
    world.supply.credits = 250;
    assert_eq!(asks(&mut world, Command::Order(Stock::of(&[(Good::Tender, 1)]))), Ok(()));
    assert_eq!(said(&world).expect("a line").0, "Your boat is on her way down from orbit");
    while world.crafts.tender().is_none() {
        step(&mut world, Input::NONE);
    }
    let (line, at) = said(&world).expect("a line");
    assert!(line.starts_with("Take the boat to the kelp") || line.starts_with("Dive for"), "{line}");
    assert!(at.is_some());
}
