//! The jetski as players have her: bought, ridden, stopped by shores and
//! hulls, hooked to the boat's crane, lost, and saved.

use crate::sweep;

use std::f32::consts::{PI, TAU};

use abyss::craft::dock::Host;
use abyss::craft::{Craft, CraftKind};
use abyss::crew::{At, Prompt};
use abyss::life::Kind;
use abyss::supply::{Asked, Command};
use abyss::supply::contracts::ContractId;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::heights::CAY;
use abyss::vessels::VesselEvent;
use abyss::{Event, Tuning, World, jetski};
use engine::prelude::*;

fn started(start: &str) -> World {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    let mut world = World::new(1, tuning);
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

/// `world` after `script`, every step checked, a save of it among them, and
/// the events.
fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

fn ski(world: &World) -> &Craft {
    (world.crafts.list.iter()).find(|c| c.kind == CraftKind::Jetski).expect("a jetski")
}

fn ski_mut(world: &mut World) -> &mut Craft {
    (world.crafts.list.iter_mut()).find(|c| c.kind == CraftKind::Jetski).expect("a jetski")
}

/// Member 1 orders a thing from the console.
fn order(world: &mut World, good: Good) {
    let place = world.supply_place(1);
    let sea = world.clone();
    let World { supply, crew, rng, ids, tuning, tick, .. } = world;
    let mut said = Vec::new();
    let mut asked = Asked { tick: *tick, rng, ids, tuning: &tuning.supply, events: &mut said };
    let open = |at: Vec2, room: f32| sea.clear_water(at, room);
    let order = Command::Order(Stock::of(&[(good, 1)]));
    assert_eq!(supply.act(1, &order, &mut crew.get_mut(1).kit, &place, &mut asked, &open), Ok(()));
}

/// The world of `jetski` with her laid by the boat, at a place in the boat's
/// frame, her nose as the boat's.
fn beside(at: Vec3) -> World {
    let mut world = started("jetski");
    let (pos, heading) = (world.crafts.home().frame().to_world(at), world.crafts.home().heading);
    let ski = ski_mut(&mut world);
    (ski.pos, ski.heading) = (pos.ground().at_height(0.0), heading);
    world
}

/// The place of a craft in the boat's frame.
fn by_boat(world: &World) -> Vec3 {
    world.crafts.home().frame().to_local(ski(world).pos)
}

#[test]
fn a_crew_buys_one_before_the_pike_and_she_comes_down_by_the_boat() {
    let working = ContractId::WorkingKit.contract();
    assert_eq!(working.tier, 1);
    assert!(working.opens.contains(&Good::Jetski), "it opens with the first tools");
    let (jetski, pike) = (Good::Jetski.about(), Good::Pike.about());
    assert_eq!(jetski.title, "Jetski");
    assert!(jetski.price * 2 < pike.price, "{} and {}", jetski.price, pike.price);

    let mut world = started("deck");
    world.supply.credits = jetski.price;
    assert!(!world.supply.sells(Good::Jetski), "not at the very start");
    world.supply.contracts.met.extend([ContractId::FirstClaim, ContractId::WorkingKit]);
    assert!(world.supply.sells(Good::Jetski) && !world.supply.sells(Good::Pike));
    order(&mut world, Good::Jetski);
    assert_eq!(world.supply.credits, 0);
    let (world, events) = played(world, "wait:1500");
    let ski = ski(&world);
    assert!(ski.whole() && ski.pos.z == 0.0, "{:?}", ski.pos);
    let far = (ski.pos - world.crafts.home().pos).length();
    assert!(far < 420.0, "she is {far} from the boat");
    assert!(!jetski::aground(ski.pos, ski.heading));
    assert!(!events.is_empty(), "her fall is heard");
}

#[test]
fn one_is_ridden_from_the_water_and_slipped_off_into_it() {
    let mut world = started("jetski");
    let (id, pos) = (ski(&world).id, ski(&world).pos);
    let diver = world.crew.get_mut(1);
    // Facing her: the boat's ladder is in reach too.
    (diver.at, diver.pos, diver.heading) = (At::Water, pos + vec3(14.0, 0.0, -4.0), PI);
    assert_eq!(world.prompt(1), Some(Prompt::Ride { craft: id }));
    assert!(Prompt::Ride { craft: id }.words().contains("jetski"));
    let (rides, events) = played(world, "use wait:20");
    assert_eq!(rides.crew.get(1).helm(), Some(id));
    assert!(events.iter().any(|e| matches!(e, Event::Boarded { member: 1, .. })));
    // Over the water, where one breathes and nobody shoots.
    assert!(rides.body(1).z > 4.0, "{}", rides.body(1).z);
    assert!(rides.cutter(1).is_none());
    assert_eq!(rides.prompt(1), Some(Prompt::Slip { craft: id }));
    let (out, events) = played(rides, "use wait:5");
    let diver = out.crew.get(1);
    assert_eq!(diver.at, At::Water);
    assert!((diver.pos - ski(&out).pos).ground().length() < 22.0, "{:?}", diver.pos);
    assert!(!out.crafts.hold(diver.pos, 2.9, out.tick), "they are in her hull");
    // Nor does it stop their eye, which would be right at their back.
    let (out, _) = played(out.clone(), "wait:60");
    let off = (out.view(0).0 - out.body(1)).length();
    assert!(off > 25.0, "their eye is {off} from them");
    assert!(events.iter().any(|e| matches!(e, Event::Dived { .. })));
}

#[test]
fn she_is_much_faster_than_the_boat_and_turns_in_far_less_room() {
    let (boat, own) = (Tuning::default().vessels.tender.speed, Tuning::default().vessels.jetski.speed);
    assert!(own > boat * 1.3);
    let (world, _) = played(started("jetski"), "up:240");
    let speed = ski(&world).vel.length();
    assert!(speed > own * 0.97 && speed <= own * 1.01, "{speed}");
    // A whole turn at full speed, and how wide it is.
    let (from, heading) = (ski(&world).pos, ski(&world).heading);
    let (half, _) = played(world, "up+right:140");
    let turned = (ski(&half).heading - heading).abs();
    assert!(turned > PI * 0.8, "she turned {turned}");
    let wide = (ski(&half).pos - from).length();
    assert!(wide < 420.0, "the half turn is {wide} wide");
    assert!(ski(&half).lean.x < -0.3, "she leans {} to the right", ski(&half).lean.x);
    // Let go, she comes to rest, and stays on the water throughout.
    let (still, _) = played(half, "wait:420");
    assert_eq!(ski(&still).vel, Vec3::ZERO);
    assert_eq!(ski(&still).pos.z, 0.0);
}

#[test]
fn the_cay_stops_her_from_every_side_and_she_gets_away_again() {
    let ways: Vec<u32> = (0..12).collect();
    sweep::each(&ways, |&way| {
        let mut world = started("jetski");
        let round = Vec2::from_angle(way as f32 * TAU / 12.0);
        // As near as there is water for her.
        let from = (8..60).map(|far| (CAY + round * (far as f32 * 12.0)).at_height(0.0));
        let heading = abyss::ways::wrapped(trig::atan2(-round.y, -round.x));
        let clear = |at: &Vec3| (0..8).all(|back| !jetski::aground(*at + (round * (back as f32 * 20.0)).at_height(0.0), heading));
        let from = from.clone().find(clear).expect("water by the cay");
        let from = from + (round * 120.0).at_height(0.0);
        let ski_ = ski_mut(&mut world);
        (ski_.pos, ski_.heading) = (from, heading);
        // The per-step check holds that she is never in the ground.
        let (ashore, _) = played(world, "up:420");
        let at = ski(&ashore).pos;
        assert!(!jetski::aground(at, ski(&ashore).heading));
        let (away, _) = played(ashore, "right:200 up:240");
        let gone = (ski(&away).pos - at).length();
        assert!(gone > 60.0, "from {way} she is stuck at {at:?}: {gone}");
    });
}

#[test]
fn the_boat_stops_her_and_shoves_her_aside() {
    // At full speed into the boat's side.
    let mut world = beside(vec3(0.0, -220.0, 0.0));
    let heading = world.crafts.home().heading;
    ski_mut(&mut world).heading = abyss::ways::wrapped(heading + PI / 2.0);
    let (world, events) = played(world, "up:300");
    let at = by_boat(&world);
    assert!(at.y < -28.0, "she is in the boat, at {at:?}");
    assert!(at.y > -80.0 || at.x.abs() > 60.0, "she never got there: {at:?}");
    assert!(events.iter().any(|e| matches!(e, Event::Vessel(VesselEvent::Bumped { damage: 0, .. }))), "a knock is heard");

    // The boat under way over one that lies before her bow.
    let mut world = beside(vec3(150.0, 4.0, 0.0));
    let boat = world.crafts.home().id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: boat }, vec3(31.0, 0.0, 9.0));
    let (world, _) = played(world, "up:400");
    let ski = ski(&world);
    for part in [-9.0, 0.0, 9.0] {
        let at = ski.pos + abyss::ways::facing(ski.heading, 0.0) * part;
        assert!(!world.crafts.home().holds(at, 4.0, world.tick), "she is in the boat at {:?}", by_boat(&world));
    }
}

#[test]
fn a_large_sub_stops_her_too() {
    let mut world = started("grampus");
    let large = world.crafts.list.iter().find(|c| c.kind == CraftKind::Grampus).expect("a large sub").clone();
    let side = large.frame().to_world(vec3(0.0, 130.0, 0.0)).ground().at_height(0.0);
    let id = world.add_craft(CraftKind::Jetski, side, abyss::ways::wrapped(large.heading - PI / 2.0));
    // She lies as high as she floats, so that her back is in the way.
    let up = world.crafts.get_mut(large.id).expect("she");
    up.pos.z = -world.tuning.vessels.drive.draught;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: id }, jetski::SEAT);
    let (world, _) = played(world, "up:240");
    let large = world.crafts.get(large.id).expect("she");
    let ski = ski(&world);
    assert!(!large.holds(ski.pos + vec3(0.0, 0.0, 1.0), 4.5, world.tick), "{:?}", large.frame().to_local(ski.pos));
}

#[test]
fn she_and_a_sub_at_the_surface_do_not_go_through_one_another() {
    // Deep water with nothing in it.
    let place = vec2(3072.0, 2300.0);
    let meet = |ski_at: Vec2, ski_heading: f32, sub_z: f32, sub_heading: f32, input: [Input; 2]| {
        let mut world = started("jetski");
        let ski = ski_mut(&mut world);
        (ski.pos, ski.heading) = (ski_at.at_height(0.0), ski_heading);
        let id = world.add_craft(CraftKind::Pike, place.at_height(sub_z), sub_heading);
        let seats = |[one, two]: [Input; 2]| {
            let away = Input { away: true, ..Input::NONE };
            [Input { member: 1, ..one }, Input { member: 2, ..two }, away, away]
        };
        let mut events = Vec::new();
        world.step_players(&seats([Input::NONE; 2]), &mut events);
        world.crew.get_mut(2).at = At::Helm { craft: id };
        let (mut nearest, mut fastest) = (f32::MAX, 0.0_f32);
        for _ in 0..240 {
            let was = ski_of(&world);
            world.step_players(&seats(input), &mut events);
            world.check_invariants().expect("a sound world");
            let sub = world.crafts.get(id).expect("the sub").pos;
            fastest = fastest.max((ski_of(&world) - was).length());
            if sub.z > -10.5 {
                nearest = nearest.min((ski_of(&world) - sub).ground().length());
            }
        }
        (nearest, fastest)
    };
    let (go, stay) = (Input { up: true, ..Input::NONE }, Input::NONE);
    // She rides at its side; it drives at her bow.
    let (near, _) = meet(place - vec2(130.0, 0.0), 0.0, -10.0, PI / 2.0, [go, stay]);
    assert!(near > 15.0 && near < 40.0, "her middle came to {near} from its");
    let (near, fast) = meet(place - vec2(90.0, 0.0), 0.0, -10.0, PI, [stay, go]);
    assert!(near > 11.0 && near < 40.0, "its middle came to {near} from hers");
    assert!(fast < 3.1, "she was moved {fast} in a step");
    // The same on the water, where both float.
    let (near, _) = meet(place - vec2(130.0, 0.0), 0.0, 0.0, PI / 2.0, [go, stay]);
    assert!(near > 15.0 && near < 40.0, "her middle came to {near} from its");
    let (near, fast) = meet(place - vec2(90.0, 0.0), 0.0, 0.0, PI, [stay, go]);
    assert!(near > 11.0 && near < 40.0, "its middle came to {near} from hers");
    assert!(fast < 3.1, "she was moved {fast} in a step");
    // It comes up right under her: she is off it soon, and not thrown.
    let (_, fast) = meet(place + vec2(4.0, 2.0), 0.6, -40.0, 0.0, [stay, Input { a: true, ..Input::NONE }]);
    assert!(fast > 0.5 && fast < 3.1, "she was moved {fast} in a step");
}

fn ski_of(world: &World) -> Vec3 {
    ski(world).pos
}

#[test]
fn a_rider_hooks_her_to_the_crane_and_stands_on_the_deck() {
    let world = beside(vec3(-30.0, -58.0, 0.0));
    let (id, boat) = (ski(&world).id, world.crafts.home().id);
    assert_eq!(world.prompt(1), Some(Prompt::Hook { craft: id }));
    assert!(Prompt::Hook { craft: id }.words().contains("hook"));
    let (hooked, events) = played(world, "use wait:200");
    assert_eq!(ski(&hooked).docked, Some(Host::Craft(boat)));
    assert_eq!(hooked.crew.get(1).at, At::Deck { craft: boat });
    assert!(events.iter().any(|e| matches!(e, Event::Vessel(VesselEvent::Docked { .. }))));
    // Clear of the boat's side and well over the waves.
    let at = by_boat(&hooked);
    assert!(at.y < -36.0 && at.z > 5.0 && at.z < 14.0, "she hangs at {at:?}");
    assert_eq!(hooked.prompt(1), Some(Prompt::Ride { craft: id }), "from where one lands");

    // And off again from the deck.
    let (off, _) = played(hooked, "use wait:90");
    assert_eq!(off.crew.get(1).helm(), Some(id));
    assert_eq!((ski(&off).docked, ski(&off).pos.z), (None, 0.0));
}

#[test]
fn hooked_she_goes_where_the_boat_goes_and_never_through_her() {
    let (mut world, _) = played(beside(vec3(-30.0, -58.0, 0.0)), "use wait:200");
    let boat = world.crafts.home().id;
    ski_mut(&mut world).hull.points = 20;
    let hung = by_boat(&world);
    let from = world.crafts.home().pos;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: boat }, vec3(31.0, 0.0, 9.0));
    for script in ["up:120", "up+right:120", "up+left:160", "down:90", "left:60", "wait:60"] {
        world = played(world, script).0;
        let at = by_boat(&world);
        // She swings with the boat on the waves, and no farther.
        assert!((at - hung).length() < 7.0, "after {script} she hangs at {at:?}, from {hung:?}");
        assert!(at.y < -34.0);
        assert!((ski(&world).heading - world.crafts.home().heading).abs() < 0.01);
    }
    assert!((world.crafts.home().pos - from).length() > 80.0, "the boat went nowhere");
    assert!(ski(&world).hull.points > 60, "she is mended there: {}", ski(&world).hull.points);
}

#[test]
fn she_is_drawn_up_to_the_hook_and_does_not_jump_there() {
    let world = beside(vec3(-50.0, -66.0, 0.0));
    let (mut world, _) = played(world, "use");
    let mut was = ski(&world).pose(world.tick);
    for _ in 0..200 {
        world = played(world, "wait").0;
        let now = ski(&world).pose(world.tick);
        assert!((now.pos - was.pos).length() < 2.2, "she jumped {}", (now.pos - was.pos).length());
        was = now;
    }
}

#[test]
fn one_hangs_from_the_hook_and_no_more() {
    let (mut world, _) = played(beside(vec3(-30.0, -58.0, 0.0)), "use wait:200");
    let first = ski(&world).id;
    let at = world.crafts.home().frame().to_world(vec3(-20.0, -72.0, 0.0)).ground().at_height(0.0);
    let second = world.add_craft(CraftKind::Jetski, at, 0.0);
    assert_eq!(world.prompt(1), Some(Prompt::Ride { craft: first }));
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: second }, jetski::SEAT);
    assert_eq!(world.prompt(1), Some(Prompt::Slip { craft: second }));
    // Nor does a PIKE take it, nor she a berth of a PIKE's.
    let sub = world.add_craft(CraftKind::Pike, at.ground().at_height(-14.0), 0.0);
    ski_mut(&mut world).docked = None;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: sub }, Vec3::ZERO);
    assert_eq!(world.prompt(1), Some(Prompt::LeaveHelm { craft: sub }));
}

#[test]
fn the_ladder_is_still_found_with_her_on_the_hook() {
    let (mut world, _) = played(beside(vec3(-30.0, -58.0, 0.0)), "use wait:200");
    let boat = world.crafts.home().clone();
    for at in [vec3(-20.0, -34.0, -4.0), vec3(0.0, -36.0, -4.0), vec3(-114.0, 0.0, -4.0)] {
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Water, boat.frame().to_world(at));
        diver.tilt = -0.3;
        assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: boat.id }), "at {at:?}");
    }
}

#[test]
fn a_save_keeps_her_on_the_water_and_on_the_hook() {
    let loaded = |world: &World| World::load(5, Tuning::default(), &world.save().expect("a save")).expect("its own save");
    let (loose, _) = played(started("jetski"), "up:200 right:30");
    let again = loaded(&loose);
    assert_eq!(ski(&again).pos.ground(), ski(&loose).pos.ground());
    assert_eq!(ski(&again).docked, None);

    let (mut hooked, _) = played(beside(vec3(-30.0, -58.0, 0.0)), "use wait:200");
    ski_mut(&mut hooked).look.paint = abyss::craft::look::Paint::Teal;
    hooked.supply.lost_jetskis = 1;
    let again = loaded(&hooked);
    assert_eq!(ski(&again).docked, Some(Host::Craft(again.crafts.home().id)));
    assert_eq!(ski(&again).look.paint, abyss::craft::look::Paint::Teal);
    assert_eq!(again.supply.lost_jetskis, 1);
    // And she hangs there still once the crew is back.
    let (on, _) = played(again, "wait:30");
    assert!((by_boat(&on) - by_boat(&hooked)).length() < 6.0, "{:?} and {:?}", by_boat(&on), by_boat(&hooked));
}

#[test]
fn what_bites_can_sink_her_and_another_costs_a_quarter() {
    // Out of the ring round the boat where nothing hunts.
    let mut world = beside(vec3(0.0, -420.0, 0.0));
    let id = ski(&world).id;
    let whole = world.supply.price(Good::Jetski);
    ski_mut(&mut world).hull.points = 4;
    let near = ski(&world).pos + vec3(30.0, 0.0, -14.0);
    world.life.loose(&mut world.ids, &world.tuning.life.clone(), Kind::Snapper, near);
    // It hunts what cuts or is near: here, her.
    let (after, events) = played(world, "wait:400");
    assert!(events.iter().any(|e| matches!(e, Event::CraftLost { kind: CraftKind::Jetski, .. })), "{events:?}");
    assert_eq!(after.crew.get(1).at, At::Water);
    assert!(after.crafts.get(id).is_none_or(|ski| ski.sinking > 0 && ski.pos.z < 0.0));
    assert_eq!(after.supply.price(Good::Jetski), whole / 4);
    let mut after = after;
    after.life.creatures.clear();
    let (gone, _) = played(after, "wait:640");
    assert!(gone.crafts.get(id).is_none(), "she is gone at the last");
}

#[test]
fn a_rider_is_seen_astride_her_by_themselves_and_by_a_friend() {
    let (world, _) = played(started("jetski"), "#1 up:60 | #2 wait:60");
    for seat in 0..2 {
        let mut d = DrawList::new();
        world.draw_seat(seat, &mut d);
        assert!(d.tagged("diver").count() > 0, "seat {seat}");
    }
    let (eye, _) = world.view(0);
    let off = eye - ski(&world).pos;
    assert!(off.ground().length() > 30.0 && off.z > 6.0, "her rider sees from behind: {off:?}");
    // Their hips are on the saddle.
    let (at, ..) = world.figure(1);
    assert!((at - ski(&world).pos).length() < 8.0);
}

/// The foam of a frame as seat 0 sees it, each piece's place.
fn foam(world: &World) -> Vec<Vec3> {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    let places = d.tagged("foam").filter_map(|command| match command.op {
        Op::Block { center, .. } => Some(center),
        _ => None,
    });
    places.collect()
}

#[test]
fn her_wake_stays_where_she_left_it_as_she_stops() {
    let (world, _) = played(started("jetski"), "up:200");
    let from = ski(&world).pos;
    let laid = |world: &World| foam(world).into_iter().filter(|at| (*at - from).ground().length() < 30.0).count();
    assert!(laid(&world) > 8, "no foam behind her");
    let (world, _) = played(world, "wait:50");
    assert!((ski(&world).pos - from).length() > 70.0);
    assert!(laid(&world) > 8, "her wake went with her");
    let (world, _) = played(world, "wait:120");
    assert_eq!(laid(&world), 0, "it never went");
}

#[test]
fn let_go_under_way_she_goes_on_with_the_boat() {
    let (mut world, _) = played(beside(vec3(-30.0, -58.0, 0.0)), "use wait:200");
    let boat = world.crafts.home().id;
    let stands = world.crew.get(1).pos;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: boat }, vec3(31.0, 0.0, 9.0));
    let mut world = played(world, "up:200").0;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Deck { craft: boat }, stands);
    world = played(world, "use").0;
    for _ in 0..40 {
        let was = ski(&world).pos;
        world = played(world, "up").0;
        let far = (ski(&world).pos - was).ground().length();
        assert!(far > 1.0, "she stood still in the air: {far}");
    }
    assert_eq!(ski(&world).pos.z, 0.0);
}

#[test]
fn a_swimmer_between_her_and_the_ladder_has_the_one_they_face() {
    let mut world = beside(vec3(-20.0, -52.0, 0.0));
    let (id, boat) = (ski(&world).id, world.crafts.home().clone());
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.tilt) = (At::Water, boat.frame().to_world(vec3(-20.0, -37.0, -4.0)), 0.0);
    diver.heading = abyss::ways::wrapped(boat.heading + PI / 2.0);
    assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: boat.id }));
    let diver = world.crew.get_mut(1);
    diver.heading = abyss::ways::wrapped(boat.heading - PI / 2.0);
    assert_eq!(world.prompt(1), Some(Prompt::Ride { craft: id }));
}

#[test]
fn one_who_dives_from_her_sees_where_she_waits() {
    let mut world = started("jetski");
    let ski = ski(&world).clone();
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, ski.pos + abyss::ways::facing(ski.heading, 0.0) * -100.0 + vec3(0.0, 0.0, -12.0));
    (diver.heading, diver.tilt) = (ski.heading, 0.0);
    let marked = |world: &World| {
        let mut d = DrawList::new();
        world.draw_lines(0, &mut d);
        d.tagged("way").any(|command| matches!(&command.op, Op::Text { text, .. } if text.contains("JETSKI")))
    };
    assert!(marked(&world));
    // Not while a friend rides her.
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos, mate.seat, mate.known) = (At::Helm { craft: ski.id }, jetski::SEAT, Some(1), true);
    assert!(!marked(&world));
}
