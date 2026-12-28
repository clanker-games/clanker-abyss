//! The large sub, docks and bases as players have them: boarding, walking,
//! the helm, the guns, breaches, wrecks, the bay, fittings, building, and all
//! of it saved, with one to four players.

use abyss::base::build::{Ghost, Why, may_take, place};
use abyss::base::parts::Part;
use abyss::base::plan::hatch_out;
use abyss::craft::deck::Frame;
use abyss::craft::drive::touching;
use abyss::craft::fit::Fitting;
use abyss::craft::{Craft, CraftKind, grampus};
use abyss::crew::{At, Prompt};
use abyss::lessons::LESSONS;
use abyss::life::{Kind, Quarry};
use abyss::seabed::{BASE_SITE, floor_height};
use abyss::supply::contracts::ContractId;
use abyss::supply::goods::{Class, Good};
use abyss::supply::screens::{Page, listed_recipes, part_columns};
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command};
use abyss::vessels::VesselEvent;
use abyss::ways::heading_tilt;
use abyss::{Event, Tuning, World, rig};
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

fn large(world: &World) -> &Craft {
    (world.crafts.list.iter()).find(|c| c.kind == CraftKind::Grampus).expect("a large sub")
}

fn large_mut(world: &mut World) -> &mut Craft {
    (world.crafts.list.iter_mut()).find(|c| c.kind == CraftKind::Grampus).expect("a large sub")
}

fn small(world: &World) -> &Craft {
    (world.crafts.list.iter()).find(|c| c.kind == CraftKind::Pike).expect("a small sub")
}

/// Stand a diver somewhere in the large sub, or in the base.
fn stand(world: &mut World, member: u8, id: u32, feet: Vec3, heading: f32) {
    let diver = world.crew.get_mut(member);
    diver.at = At::Deck { craft: id };
    diver.pos = feet;
    diver.vel = Vec3::ZERO;
    diver.heading = heading;
}

fn told(events: &[Event], is: impl Fn(&VesselEvent) -> bool) -> bool {
    events.iter().any(|event| matches!(event, Event::Vessel(event) if is(event)))
}

/// The world as a save of it makes it again.
fn saved(world: &World) -> World {
    let save = world.save().expect("it saves");
    World::load(1, world.tuning.clone(), &save).expect("the save loads")
}

#[test]
fn an_order_stands_with_no_one_at_the_helm() {
    let world = started("grampus");
    let from = large(&world).pos;
    // Two rings ahead, then off the helm and aft.
    let (gone, events) = played(world, "up:1 wait:5 up:1 wait:5 use:1 down:200");
    assert!(told(&events, |event| matches!(event, VesselEvent::Rang { order: 3, .. })));
    let diver = gone.crew.get(1);
    assert!(matches!(diver.at, At::Deck { .. }));
    assert!(diver.pos.x < 120.0, "still at x {}", diver.pos.x);
    let went = (large(&gone).pos - from).length();
    assert!(went > 25.0, "she went {went}");
    // And the diver went with her.
    assert!((gone.body(1) - large(&gone).pos).length() < 160.0);
}

#[test]
fn a_crewmate_walks_her_rooms_while_another_drives() {
    let mut world = started("grampus");
    let id = large(&world).id;
    // The second comes in, and stands aft in the workshop.
    (world, _) = played(world, "wait:1 | a:1");
    stand(&mut world, 2, id, vec3(30.0, 0.0, grampus::UPPER), 0.0);
    let (after, _) = played(world, "up:1 wait:2 up:1 wait:2 right:240 | up:120 wait:120");
    let walker = after.crew.get(2);
    assert_eq!(walker.at, At::Deck { craft: id });
    assert_eq!(walker.pos.z, grampus::UPPER);
    assert!(walker.pos.x > 55.0, "walked to x {}", walker.pos.x);
    assert!(large(&after).heading > 0.05, "she turned to {}", large(&after).heading);
}

#[test]
fn a_diver_leaves_by_the_pool_and_comes_back_by_it() {
    let mut world = started("grampus");
    let id = large(&world).id;
    let hatch = vec3(84.0, 1.0, grampus::LOWER);
    stand(&mut world, 1, id, hatch, std::f32::consts::FRAC_PI_2);
    assert_eq!(world.prompt(1), Some(Prompt::Out { hull: id }));
    let (out, events) = played(world, "use:1 wait:20");
    assert_eq!(out.crew.get(1).at, At::Water);
    assert!(events.iter().any(|event| matches!(event, Event::Dived { member: 1, .. })));
    assert_eq!(out.prompt(1), Some(Prompt::Climb { craft: id }));
    let (back, _) = played(out, "use:1 wait:2");
    assert_eq!(back.crew.get(1).at, At::Deck { craft: id });
    assert_eq!(back.crew.get(1).pos.z, grampus::LOWER);
}

#[test]
fn ladders_lead_between_her_decks() {
    let mut world = started("grampus");
    let id = large(&world).id;
    let ladder = grampus::LADDERS[0].at;
    stand(&mut world, 1, id, ladder.at_height(grampus::LOWER), 0.0);
    let (up, _) = played(world, "a:90");
    assert_eq!(up.crew.get(1).pos.z, grampus::UPPER);
    let (down, _) = played(up, "b:90");
    assert_eq!(down.crew.get(1).pos.z, grampus::LOWER);
}

#[test]
fn a_bite_breaches_the_room_it_is_at_and_a_diver_welds_it() {
    let mut world = started("grampus");
    let craft = large_mut(&mut world);
    let (deck, id) = (craft.deck().expect("rooms"), craft.id);
    let mut ids = Ids::new();
    let tuning = Tuning::default();
    let stats = craft.stats(&tuning);
    let of = abyss::craft::hull::Of { deck: &deck, stats: &stats, tuning: &tuning.vessels.hull };
    craft.hull.hit(tuning.vessels.hull.breach_every, vec3(-120.0, 30.0, 5.0), of, &mut ids, &mut Vec::new());
    // Her pumps keep up with one breach so near the surface.
    craft.hull.pumps = false;
    let breach = craft.hull.breaches[0].clone();
    assert_eq!(usize::from(breach.room), grampus::ENGINE);

    // It floods, and is dry again a while after it is welded.
    let (wet, _) = played(world, "wait:240");
    assert!(large(&wet).hull.water[grampus::ENGINE] > 0.01);
    let mut wet = wet;
    let x = breach.at.x.clamp(-138.0, -90.0);
    // From between the engines, which stand along the walls.
    stand(&mut wet, 1, id, vec3(x, 6.0, grampus::UPPER), 0.0);
    assert!(matches!(wet.prompt(1), Some(Prompt::Weld { .. })), "{:?}", wet.prompt(1));
    let (dry, events) = played(wet, "use:120 wait:200");
    assert!(told(&events, |event| matches!(event, VesselEvent::Welded { member: 1, .. })));
    assert!(large(&dry).hull.breaches.is_empty());
}

#[test]
fn what_hunts_her_bites_her_hull() {
    let mut world = started("grampus");
    // Away from the boat, where nothing hunts.
    let at = large(&world).pos;
    world.tuning.boat.safe = 10.0;
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Maw, at + vec3(-150.0, 90.0, 0.0));
    let whole = large(&world).hull.points;
    let (bitten, events) = played(world, "wait:500");
    assert!(events.iter().any(|event| {
        matches!(event, Event::Bitten { who: Quarry::Craft(_), .. })
    }));
    assert!(large(&bitten).hull.points < whole);
}

#[test]
fn the_guns_the_shock_and_the_ping_work_from_their_posts() {
    let mut world = started("grampus");
    let at = large(&world).pos;
    let racks = large(&world).torpedoes;
    assert!(racks > 0);
    let World { life, ids, tuning, .. } = &mut world;
    let near = at + vec3(0.0, 60.0, 0.0);
    life.loose(ids, &tuning.life, Kind::Snapper, near);
    let (after, events) = played(world, "ping:1 wait:2 mine:1 wait:2 fire:1 wait:10");
    assert!(told(&events, |event| matches!(event, VesselEvent::Pinged { .. })));
    assert!(told(&events, |event| matches!(event, VesselEvent::Shocked { .. })));
    assert_eq!(large(&after).torpedoes, racks - 1);
    // With a gunner at the guns the helm no longer fires.
    let mut two = after;
    (two, _) = played(two, "wait:1 | a:1");
    let id = large(&two).id;
    two.crew.get_mut(1).at = At::Helm { craft: id };
    stand(&mut two, 2, id, vec3(66.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    assert_eq!(two.prompt(2), Some(Prompt::Guns { craft: id }));
    let before = large(&two).torpedoes;
    let (fired, _) = played(two, "wait:60 fire:4 | use:1 wait:59 wait:4");
    assert_eq!(large(&fired).torpedoes, before);
    let (fired, _) = played(fired, "wait:9 | fire:1 wait:8");
    assert_eq!(large(&fired).torpedoes, before - 1);
}

#[test]
fn a_small_sub_leaves_the_bay_and_docks_in_it_again() {
    let mut world = started("grampus");
    let (id, sub) = (large(&world).id, small(&world).id);
    stand(&mut world, 1, id, vec3(14.0, -20.0, grampus::LOWER), std::f32::consts::FRAC_PI_2);
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: sub }));
    let (out, events) = played(world, "use:1 wait:5");
    assert!(told(&events, |event| matches!(event, VesselEvent::Undocked { .. })));
    assert_eq!(out.crew.get(1).at, At::Helm { craft: sub });
    assert!(small(&out).docked.is_none());
    assert_eq!(out.prompt(1), Some(Prompt::Dock { craft: sub }));
    let (back, events) = played(out, "use:1 wait:5");
    assert!(told(&events, |event| matches!(event, VesselEvent::Docked { .. })));
    assert!(small(&back).docked.is_some());
    assert_eq!(back.crew.get(1).at, At::Deck { craft: id });
    // It goes where she goes.
    let mut back = back;
    back.crew.get_mut(1).at = At::Helm { craft: id };
    let (gone, _) = played(back, "up:1 wait:2 up:1 wait:200");
    let hung = small(&gone).pos - large(&gone).pos;
    assert!(hung.length() < 40.0, "it hangs at {hung:?} from her");
}

#[test]
fn a_wreck_lies_where_it_sank_till_it_is_patched() {
    let mut world = started("grampus");
    large_mut(&mut world).hull.points = 1;
    world.tuning.vessels.grampus.rated = -1.0e6;
    let id = large(&world).id;
    let (sunk, events) = played(world, "wait:100");
    assert!(events.iter().any(|event| matches!(event, Event::CraftLost { .. })));
    assert!(large(&sunk).dead);
    let mut sunk = saved(&sunk);
    sunk.tuning.vessels.grampus.rated = 380.0;
    assert!(large(&sunk).dead, "a save forgot that she is a wreck");
    let _ = id;
    // A diver beside her patches her.
    let beside = large(&sunk).frame().to_world(vec3(0.0, 52.0, 0.0));
    (sunk, _) = played(sunk, "wait:1");
    let diver = sunk.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, beside);
    sunk.tuning.supply.gear.air[0] = 1666.0;
    sunk.crew.get_mut(1).air = 99_000;
    assert!(matches!(sunk.prompt(1), Some(Prompt::Patch { .. })), "{:?}", sunk.prompt(1));
    sunk.tuning.vessels.drive.sinks = 0.0;
    let (raised, events) = played(sunk, "use:380");
    assert!(told(&events, |event| matches!(event, VesselEvent::Raised { .. })));
    assert!(!large(&raised).dead && large(&raised).hull.points >= 50);
}

#[test]
fn a_small_sub_under_its_rating_is_crushed_and_plates_take_it_deeper() {
    let mut world = started("ore");
    world.tuning.vessels.pike.rated = 0.0;
    let (crushed, events) = played(world, "wait:200");
    assert!(told(&events, |event| matches!(event, VesselEvent::Crushed { .. })));
    assert!(small(&crushed).hull.points < crushed.tuning.vessels.pike.hull);
    let world = started("trench");
    assert!(small(&world).stats(&world.tuning).rated > world.tuning.vessels.pike.rated);
    let (_, events) = played(world, "wait:200");
    assert!(!told(&events, |event| matches!(event, VesselEvent::Crushed { .. })));
}

#[test]
fn a_lost_pike_is_replaced_for_a_quarter_and_the_line_says_so() {
    let mut world = started("ore");
    world.supply.contracts.met.extend(ContractId::all().take(6));
    let whole = world.supply.price(Good::Pike);
    world.tuning.vessels.pike.rated = 0.0;
    let id = small(&world).id;
    world.crafts.get_mut(id).expect("the sub").hull.points = 1;
    let (mut world, events) = played(world, "wait:200");
    assert!(events.iter().any(|event| matches!(event, Event::CraftLost { .. })));
    assert_eq!(world.supply.lost_pikes, 1);
    assert_eq!(world.supply.price(Good::Pike), whole / 4);
    // Two of them: one is a new one.
    let two = Stock::of(&[(Good::Pike, 2)]);
    assert_eq!(world.supply.cost(&two, &world.tuning.supply).0, whole / 4 + whole);
    // Aboard, with the credits for her, she comes before the contracts.
    let home = world.crafts.home().id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.out) = (At::Deck { craft: home }, vec3(-20.0, 0.0, 4.0), 0);
    world.supply.credits = whole / 4;
    let next = world.next_for(1).expect("a line");
    assert_eq!(next.text, "Order the PIKE from the console");
    world.supply.credits = 0;
    let next = world.next_for(1).expect("a line");
    assert!(!next.text.contains("Order the PIKE"), "{}", next.text);
}

#[test]
fn with_a_pike_the_line_goes_on_to_torpedoes_a_base_and_what_only_she_reaches() {
    let mut world = started("sub");
    world.supply.contracts.met = ContractId::all().take(6).collect();
    world.supply.stores = Stock::new();
    world.supply.credits = 0;
    let said = |world: &World| world.next_for(1).map(|next| next.text).unwrap_or_default();
    // Cobalt lies too deep for a bare diver, and nobody flies the sub.
    assert!(said(&world).starts_with("Take the PIKE down for") && said(&world).contains("cobalt"), "{}", said(&world));
    // An extractor, and a first base, once there is what they are made of.
    world.supply.stores = Stock::of(&[(Good::Plate, 20), (Good::Glass, 10), (Good::Garnet, 2), (Good::Wire, 3)]);
    assert_eq!(said(&world), "Dive to ore, press {build} and set an extractor on it");
    world.supply.stores.take(Good::Wire, 3);
    assert_eq!(said(&world), "Found a base: dive, press {build}, on nearly any ground");
    // Her racks are empty, and there is what a torpedo is made of.
    let id = small(&world).id;
    world.crafts.get_mut(id).expect("the sub").torpedoes = 0;
    world.supply.stores = Stock::of(&[(Good::Plate, 4), (Good::Wire, 4)]);
    assert_eq!(said(&world), "Make torpedoes for the PIKE at the bench");
    // The last kit set, and the large sub paid for: she wants deep water.
    world.supply.contracts.met = ContractId::all().take(9).collect();
    world.supply.credits = world.supply.price(Good::Grampus);
    let line = said(&world);
    assert!(line == "Order the GRAMPUS from the console" || line == "Sail to deep, open water to order a GRAMPUS", "{line}");
}

#[test]
fn the_refit_console_fits_from_the_stores_and_paints() {
    let mut world = started("sub");
    let rig = world.crafts.rig().id;
    let sub = small(&world).id;
    world.crafts.get_mut(sub).expect("the sub").pos = rig::AT + rig::DOCK + vec3(0.0, 30.0, -16.0);
    world.supply.stores.add(Good::of_fitting(Fitting::PikePlating).expect("a good"), 1);
    let console = rig::STATIONS.iter().find(|s| s.does == abyss::craft::Does::Refit);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Deck { craft: rig }, console.expect("a refit station").to);
    assert_eq!(world.prompt(1), Some(Prompt::Refit { hull: rig }));
    assert_eq!(world.yard(rig), [sub]);
    let paint = small(&world).look.paint;
    // Plating in the sub's first slot, and down to its paint.
    let script = "use:1 wait:1 right:1 wait:1 a:1 wait:1 \
                  down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 down:1 wait:1 \
                  right:1 wait:1 b:1 wait:1";
    let whole = small(&world).hull.points;
    let (after, events) = played(world, script);
    assert!(told(&events, |event| matches!(event, VesselEvent::Fitted { craft, .. } if *craft == sub)));
    assert!(small(&after).fits.has(Fitting::PikePlating));
    assert!(small(&after).hull.points > whole);
    assert_ne!(small(&after).look.paint, paint);
    assert_eq!(after.spare(Fitting::PikePlating), 0);
    assert!(after.crew.get(1).panel.is_none());
    assert_eq!(small(&saved(&after)).fits, small(&after).fits);
}

#[test]
fn the_damage_console_shuts_doors_and_stops_the_pumps() {
    let mut world = started("grampus");
    let id = large(&world).id;
    stand(&mut world, 1, id, vec3(-29.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    assert_eq!(world.prompt(1), Some(Prompt::Damage { hull: id }));
    let (after, _) = played(world, "use:1 wait:1 a:1 wait:1 down:1 wait:1 a:1 wait:1 b:1 wait:2");
    let hull = &large(&after).hull;
    assert!(!hull.pumps);
    assert_eq!(hull.shut.count_ones() as usize, grampus::DOORS.len());
    assert!(after.crew.get(1).panel.is_none());
}

#[test]
fn a_base_is_built_and_taken_down_by_hand() {
    let mut world = started("base");
    let id = world.crafts.bases[0].id;
    let pieces = world.crafts.bases[0].pieces.len();
    // From the first room, looking at a corner that is free.
    let part = Part::Locker;
    let good = Good::of_part(part).expect("a kit");
    let had = world.stored(good);
    world.crew.get_mut(1).build = Some(part);
    let diver = world.crew.get_mut(1);
    (diver.heading, diver.tilt) = (2.4, 0.4);
    assert!(world.ghost(1).is_some_and(|ghost| ghost.ok.is_ok()), "{:?}", world.ghost(1));
    let (built, events) = played(world, "fire:1 wait:2");
    assert!(told(&events, |event| matches!(event, VesselEvent::Built { part: Part::Locker, .. })));
    assert_eq!(built.crafts.bases[0].pieces.len(), pieces + 1);
    assert_eq!(built.stored(good), had - 1);
    let (taken, events) = played(built, "mine:1 wait:2");
    assert!(told(&events, |event| matches!(event, VesselEvent::Taken { .. })));
    assert_eq!(taken.crafts.bases[0].pieces.len(), pieces);
    assert_eq!(taken.stored(good), had);
    assert_eq!(taken.crafts.bases[0].id, id);
}

#[test]
fn a_diver_goes_out_by_the_hatch_and_in_again() {
    let mut world = started("base");
    let id = world.crafts.bases[0].id;
    let floor = world.crew.get(1).pos.z;
    let (heading, x) = (std::f32::consts::PI, -15.0);
    stand(&mut world, 1, id, vec3(x, 0.0, floor), heading);
    assert_eq!(world.prompt(1), Some(Prompt::Out { hull: id }));
    let (out, _) = played(world, "use:1 wait:10");
    assert_eq!(out.crew.get(1).at, At::Water);
    assert!(out.crafts.within(out.body(1)).is_none());
    assert_eq!(out.prompt(1), Some(Prompt::Climb { craft: id }));
    let (back, _) = played(out, "use:1 wait:3");
    assert_eq!(back.crew.get(1).at, At::Deck { craft: id });
    // And walks through the passage to the far room.
    let (far, _) = played(back, "up:200");
    assert!(far.crew.get(1).pos.x > 80.0, "walked to x {}", far.crew.get(1).pos.x);
}

/// A base with a pool room two levels up, over ground a sub fits under.
fn with_pool(world: &mut World) -> (u32, u32) {
    use abyss::base::build::may_place;
    world.crafts.bases.clear();
    let ground = abyss::seabed::BASE_SITE + vec3(-60.0, -90.0, 5.0);
    let frame = Frame::new(ground, 0.0);
    let World { crafts, ids, tuning, .. } = world;
    for (part, cell, side) in [
        (Part::Foundation, [0, 0, 0], 0),
        (Part::Shaft, [0, 0, 1], 0),
        (Part::Shaft, [0, 0, 2], 0),
        (Part::Room, [1, 0, 1], 0),
        (Part::Hatch, [1, 0, 1], 0),
        (Part::DockPool, [-2, 0, 2], 0),
    ] {
        let base = crafts.bases.first().map(|base| base.id);
        let ghost = Ghost { base, frame, part, cell, side, alone: None, ok: Ok(()) };
        let nobody = |_: Vec3, _: Vec3| false;
        let may = may_place(crafts.bases.first(), &ghost, &tuning.base, &nobody, &|_| false);
        assert_eq!(may, Ok(()), "{part:?}");
        place(&mut crafts.bases, &ghost, ids, &tuning.base);
    }
    let pool = crafts.bases[0].pieces.last().expect("the pool").id;
    (crafts.bases[0].id, pool)
}

#[test]
fn a_base_s_pool_takes_a_sub_from_below_and_feeds_it() {
    let mut world = started("sub");
    let (base, _) = with_pool(&mut world);
    let sub = small(&world).id;
    let berth = world.crafts.berths(world.tick)[0];
    let at = berth.drop + vec3(0.0, 0.0, -8.0);
    let craft = world.crafts.get_mut(sub).expect("the sub");
    (craft.pos, craft.hull.power, craft.hull.points) = (at, 10.0, 40);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: sub }, Vec3::ZERO);
    assert_eq!(world.prompt(1), Some(Prompt::Dock { craft: sub }));
    let (docked, _) = played(world, "use:1 wait:300");
    assert_eq!(docked.crew.get(1).at, At::Deck { craft: base });
    let craft = small(&docked);
    assert!(craft.docked.is_some());
    assert!(craft.hull.power > 40.0 && craft.hull.points > 80, "{:?}", craft.hull);
    // The dock's own console refits it, and it goes out as it came.
    assert_eq!(docked.yard(base), [sub]);
    let (out, _) = played(saved(&docked), "wait:2 use:1");
    let _ = out;
    let (out, _) = played(docked, "use:1 wait:30");
    assert_eq!(out.crew.get(1).at, At::Helm { craft: sub });
    assert!(small(&out).docked.is_none());
}

#[test]
fn a_large_sub_by_a_pool_is_moored_and_fed() {
    let mut world = started("grampus");
    let (base, _) = with_pool(&mut world);
    let berth = world.crafts.berths(world.tick).into_iter().filter(|berth| berth.takes == CraftKind::Pike).find(|berth| {
        matches!(berth.host, abyss::craft::dock::Host::Pool(_))
    });
    let at = berth.expect("the pool").drop;
    // Somewhere beside it she fits.
    let beside = [(-40.0, -120.0), (0.0, 125.0), (0.0, -125.0), (40.0, 120.0), (-60.0, 110.0)];
    let place = (beside.into_iter()).flat_map(|(x, y)| [-40.0, -52.0].map(|z| vec3(at.x + x, at.y + y, z)));
    let clear = |pos: &Vec3| {
        let frame = abyss::craft::deck::Frame::new(*pos, 0.0);
        abyss::craft::drive::touching(&frame, &grampus::BALLS, &world.tuning.vessels.drive).is_none()
    };
    let place = place.into_iter().find(clear).expect("room by the pool");
    let craft = large_mut(&mut world);
    craft.pos = place;
    craft.hull.power = 20.0;
    let craft = large(&world).clone();
    assert_eq!(world.crafts.moored(&craft, &world.tuning), Some(base));
    assert!(world.yard(base).contains(&craft.id));
    let (fed, _) = played(world, "wait:120");
    assert!(large(&fed).hull.power > 40.0);
}

#[test]
fn no_creature_swims_through_a_wall() {
    let mut world = started("base");
    let base = &world.crafts.bases[0];
    let middle = base.frame.to_world(vec3(0.0, 0.0, 40.0));
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Snapper, middle);
    let (after, _) = played(world, "wait:60");
    let creature = &after.life.creatures[0];
    assert!(!after.crafts.bases[0].holds(creature.pos, 2.0), "it is in a wall at {:?}", creature.pos);
}

#[test]
fn who_sleeps_in_a_bunk_wakes_there_and_a_save_keeps_it() {
    let mut world = started("base");
    let base = &world.crafts.bases[0];
    let (id, bunk) = (base.id, *base.pieces.iter().find(|p| p.part == Part::Bunk).expect("a bunk"));
    let station = abyss::base::plan::inside(base).stations.into_iter()
        .find(|s| s.post == abyss::craft::station::Post::Bunk)
        .expect("a place by the bunk");
    stand(&mut world, 1, id, station.feet, station.facing);
    assert_eq!(world.prompt(1), Some(Prompt::Bunk { piece: bunk.id }));
    let (slept, _) = played(world, "use:1 wait:2");
    assert_eq!(slept.crew.get(1).bunk, Some(bunk.id));
    // Out cold in the sea, they wake in the base.
    let mut cold = slept.clone();
    let beside = cold.crafts.bases[0].frame.to_world(vec3(-60.0, 0.0, 40.0));
    let diver = cold.crew.get_mut(1);
    (diver.at, diver.pos, diver.health) = (At::Water, beside, 0);
    cold.tuning.diver.out = 20;
    let (awake, _) = played(cold, "wait:40");
    assert_eq!(awake.crew.get(1).at, At::Deck { craft: id });
    // And from a save they come in there.
    let (again, _) = played(saved(&slept), "wait:3");
    let home = again.crafts.bases[0].id;
    assert_eq!(again.crew.get(1).at, At::Deck { craft: home });
}

#[test]
fn a_save_keeps_the_large_sub_what_she_carries_and_the_base() {
    let mut world = started("grampus");
    let mut other = started("base");
    world.crafts.bases = std::mem::take(&mut other.crafts.bases);
    (world, _) = played(world, "wait:30");
    let again = saved(&world);
    let (a, b) = (large(&world), large(&again));
    assert_eq!((&a.fits, a.look, &a.hull.water, a.torpedoes), (&b.fits, b.look, &b.hull.water, b.torpedoes));
    assert!(small(&again).docked.is_some());
    assert_eq!(again.crafts.docked_in(b.id).map(|craft| craft.kind), Some(CraftKind::Pike));
    let (one, two) = (&world.crafts.bases[0], &again.crafts.bases[0]);
    let shape = |base: &abyss::base::Base| -> Vec<_> {
        base.pieces.iter().map(|p| (p.part, p.cell, p.side)).collect()
    };
    assert_eq!(shape(one), shape(two));
    assert_eq!((one.hull.power, one.air), (two.hull.power, two.air));
}

/// Four players at once: one drives, one mans the guns, one works a console,
/// one is out in the water. It runs the same twice and from any frame.
#[test]
fn four_play_her_at_once_and_it_comes_out_the_same_from_any_frame() {
    let mut world = started("grampus");
    let id = large(&world).id;
    (world, _) = played(world, "wait:2 | a:1 | a:1 | a:1");
    stand(&mut world, 2, id, vec3(66.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    stand(&mut world, 3, id, vec3(-29.0, 16.0, grampus::UPPER), std::f32::consts::FRAC_PI_2);
    stand(&mut world, 4, id, vec3(84.0, 1.0, grampus::LOWER), std::f32::consts::FRAC_PI_2);
    let at = large(&world).pos;
    world.tuning.boat.safe = 10.0;
    for (kind, off) in [(Kind::Snapper, vec3(90.0, 120.0, 0.0)), (Kind::Lancer, vec3(-100.0, 130.0, 10.0))] {
        let World { life, ids, tuning, .. } = &mut world;
        life.loose(ids, &tuning.life, kind, at + off);
    }
    let script = "up:1 wait:3 up:1 wait:30 right:120 mine:1 wait:30 ping:1 wait:200 \
                  | wait:2 use:1 wait:4 ~200,20:10 fire:120 ~-100,0:10 fire:100 \
                  | wait:5 use:1 wait:4 a:1 wait:20 down:1 wait:4 a:1 wait:40 a:1 wait:20 b:1 up:60 \
                  | wait:8 use:1 wait:8 up:60 fire:60 down:80 use:1 wait:30 a:60";
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure}");
    }
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
}

/// With no power she goes dark once, crawls, and comes back when there is
/// some again, not at the first trickle.
#[test]
fn a_sub_with_no_power_goes_dark_once_and_crawls() {
    let mut world = started("grampus");
    let craft = large_mut(&mut world);
    craft.hull.power = 1.0;
    let (after, events) = played(world, "up:1 wait:1 up:1 wait:1 up:1 wait:500");
    let dark = events.iter().filter(|event| {
        matches!(event, Event::Vessel(VesselEvent::Dark { .. }))
    });
    assert_eq!(dark.count(), 1);
    let craft = large(&after);
    let speed = craft.vel.length();
    assert!(craft.hull.dark() && speed > 5.0 && speed < 25.0, "{speed} at {}", craft.hull.power);
}

#[test]
fn a_sentry_shoots_what_hunts_near_the_base_while_it_has_power() {
    let mut world = started("base");
    let frame = world.crafts.bases[0].frame;
    let near = frame.to_world(vec3(60.0, -140.0, 60.0));
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Snapper, near);
    let mut dark = world.clone();
    let (after, events) = played(world, "wait:600");
    assert!(events.iter().any(|event| matches!(event, Event::Killed { .. })), "it lives");
    assert_eq!(after.kills, 1);
    assert!(after.supply.hands.loot.is_empty(), "it leaves no biogel");
    dark.crafts.bases[0].hull.power = 0.0;
    dark.tuning.base.makes = 0.0;
    dark.tuning.base.part.get_mut(&Part::Turbine).expect("its numbers").makes = 0.0;
    let (_, events) = played(dark, "wait:600");
    assert!(!events.iter().any(|event| matches!(event, Event::Hit { .. } | Event::Killed { .. })));
}

/// Order a vessel from the boat as member 1 would, and wait till it floats.
fn bought(good: Good, credits: u32, boat: Vec2) -> World {
    let mut world = started("deck");
    world.mined = 1;
    let home = &mut world.crafts.list[0];
    home.pos = (home.pos.ground() + boat).at_height(home.pos.z);
    world.supply.credits = credits;
    world.supply.contracts.met.extend(ContractId::all().take(9));
    let place = world.supply_place(1);
    assert!(place.uplink, "the boat calls orbit");
    let sea = world.clone();
    let World { supply, crew, rng, ids, tuning, tick, .. } = &mut world;
    let mut said = Vec::new();
    let mut asked = Asked { tick: *tick, rng, ids, tuning: &tuning.supply, events: &mut said };
    let open = |at: Vec2, room: f32| sea.clear_water(at, room);
    let order = Command::Order(Stock::of(&[(good, 1)]));
    let kit = &mut crew.get_mut(1).kit;
    assert_eq!(supply.act(1, &order, kit, &place, &mut asked, &open), Ok(()));
    assert_eq!(supply.credits, 0);
    played(world, "wait:1700").0
}

/// Put member 1 in the water `off` a craft, looking at a place of it.
fn beside(world: &mut World, id: u32, off: Vec3, at: Vec3) {
    let frame = world.crafts.aboard(id).expect("it is there").pose(world.tick);
    let (from, to) = (frame.to_world(off), frame.to_world(at));
    let (heading, tilt) = heading_tilt(to - from);
    let diver = world.crew.get_mut(1);
    diver.at = At::Water;
    diver.pos = from;
    diver.vel = Vec3::ZERO;
    diver.heading = heading;
    diver.tilt = tilt;
}

#[test]
fn a_pike_is_ordered_floats_free_and_is_driven_off() {
    let mut world = bought(Good::Pike, 1200, Vec2::ZERO);
    let sub = small(&world);
    let (id, from) = (sub.id, sub.pos);
    beside(&mut world, id, vec3(0.0, 24.0, 0.0), Vec3::ZERO);
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: id }));
    let (after, _) = played(world, "use:1 wait:10 up:240");
    let sub = small(&after);
    assert_eq!(after.crew.get(1).at, At::Helm { craft: id });
    assert!((sub.pos - from).length() > 60.0, "it went {}", (sub.pos - from).length());
    assert!(!sub.dead && sub.hull.points > 0, "it is whole");
}

#[test]
fn a_grampus_is_ordered_floats_free_and_is_boarded() {
    let mut world = bought(Good::Grampus, Good::Grampus.about().price, vec2(400.0, -1000.0));
    let sub = large(&world);
    let id = sub.id;
    assert!(sub.fits.slots.iter().all(Option::is_none), "she comes bare");
    let pool = vec3(84.0, 0.0, -30.0);
    beside(&mut world, id, pool, vec3(84.0, 0.0, 0.0));
    assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: id }));
    let (after, _) = played(world, "use:1 wait:10");
    assert_eq!(after.crew.get(1).at, At::Deck { craft: id });
    assert_eq!(asked(&after), Some("large_helm"));
    // Her stores are the crew's, and what she is fitted with waits there.
    assert!(after.supply_place(1).stores);
}

/// Turn member 1, where they swim, to look at a place.
fn look_at(world: &mut World, at: Vec3) {
    let (eye, _) = world.view(0);
    let (heading, tilt) = heading_tilt(at - eye);
    let diver = world.crew.get_mut(1);
    (diver.heading, diver.tilt) = (heading, tilt);
}

/// What the crew is asked to do now.
fn asked(world: &World) -> Option<&'static str> {
    world.lessons.now(LESSONS).map(|now| now.step.name)
}

#[test]
fn a_first_base_is_founded_by_hand_as_the_lessons_say() {
    let mut world = started("deck");
    world.mined = 1;
    for part in [Part::Foundation, Part::Room, Part::Hatch] {
        world.supply.stores.add(Good::of_part(part).expect("a kit"), 1);
    }
    let (mut world, _) = played(world, "wait:3");
    assert_eq!(asked(&world), Some("base_found"));
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, BASE_SITE + vec3(0.0, -70.0, 45.0));
    look_at(&mut world, BASE_SITE);
    let (mut world, _) = played(world, "build:1 wait:2 fire:1 wait:3");
    assert_eq!(world.crafts.bases.len(), 1, "{:?}", world.ghost(1));
    assert_eq!(asked(&world), Some("base_room"));
    let ground = world.crafts.bases[0].frame.pos;
    look_at(&mut world, ground + vec3(0.0, 0.0, 6.0));
    let (mut world, _) = played(world, "fire:1 wait:3");
    assert_eq!(world.crafts.bases[0].pieces.len(), 2, "{:?}", world.ghost(1));
    look_at(&mut world, ground + vec3(0.0, 0.0, 20.0));
    let (mut world, _) = played(world, "fire:1 wait:3");
    assert_eq!(world.crafts.bases[0].pieces.len(), 3, "{:?}", world.ghost(1));
    assert_eq!(asked(&world), Some("base_enter"));
    let base = &world.crafts.bases[0];
    let (id, frame) = (base.id, base.frame);
    let hatch = base.pieces.iter().find(|piece| piece.part == Part::Hatch).expect("a hatch");
    let out = frame.to_world(hatch_out(hatch));
    world.crew.get_mut(1).pos = out;
    look_at(&mut world, ground + vec3(0.0, 0.0, 20.0));
    assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: id }));
    let (world, _) = played(world, "use:1 wait:3");
    assert_eq!(world.crew.get(1).at, At::Deck { craft: id });
    assert_eq!(asked(&world), None);
}

/// `world` for `steps`, member `gone` out of their seat, every step checked.
fn without(mut world: World, members: &[u8], steps: u32) -> World {
    for _ in 0..steps {
        let seat = |at: usize| members.get(at).filter(|member| **member > 0);
        let inputs: [Input; 4] = std::array::from_fn(|at| {
            seat(at).map_or(Input::AWAY, |member| Input { member: *member, ..Input::NONE })
        });
        world.step_players(&inputs, &mut Vec::new());
        assert_eq!(world.check_invariants(), Ok(()));
    }
    world
}

/// The large sub far from the boat and under way, member 1 at her helm and
/// member 2 walking aft.
fn under_way() -> World {
    let mut world = started("grampus");
    let id = large(&world).id;
    large_mut(&mut world).order = 3;
    world.crafts.list[0].pos = vec3(1000.0, 5000.0, 0.0);
    world.crew.get_mut(1).at = At::Helm { craft: id };
    world.crew.get_mut(2).known = true;
    stand(&mut world, 2, id, vec3(-29.0, 16.0, grampus::UPPER), 1.0);
    without(world, &[1, 2], 30)
}

#[test]
fn who_drops_out_of_a_voyage_comes_back_where_they_were() {
    let world = under_way();
    let id = large(&world).id;
    let feet = world.crew.get(2).pos;
    let gone = without(world, &[1], 200);
    assert!(!gone.crew.get(2).here());
    let back = without(gone, &[1, 2], 5);
    assert_eq!((back.crew.get(2).at, back.crew.get(2).pos), (At::Deck { craft: id }, feet));
    // One who has never been here comes in where the crew is.
    let new = without(back, &[1, 2, 5], 5);
    assert_eq!(new.crew.get(5).at, At::Deck { craft: id });
    // The helm of one who left is free, and they come back beside it.
    let taken = without(new, &[0, 2, 5], 5);
    assert_eq!(taken.crew.pilot(id).map(|pilot| pilot.member), None);
    let back = without(taken, &[1, 2, 5], 5);
    assert_eq!(back.crew.get(1).at, At::Deck { craft: id });
    assert_eq!(back.prompt(1), Some(Prompt::Helm { craft: id }));
}

#[test]
fn a_voyage_goes_on_from_its_save() {
    let mut world = under_way();
    let sub = small(&world).id;
    // Member 3 is out in the small sub.
    let at = large(&world).pos + vec3(0.0, 150.0, 0.0);
    let pike = world.crafts.get_mut(sub).expect("the small sub");
    (pike.docked, pike.pos) = (None, at);
    let diver = world.crew.get_mut(3);
    (diver.known, diver.at, diver.pos) = (true, At::Helm { craft: sub }, Vec3::ZERO);
    let world = without(world, &[1, 2, 3], 2);
    let feet = world.crew.get(2).pos;
    let again = without(saved(&world), &[1, 2, 3], 3);
    let (id, sub) = (large(&again).id, small(&again).id);
    assert_eq!((again.crew.get(1).at, again.crew.get(2).at), (At::Deck { craft: id }, At::Deck { craft: id }));
    assert_eq!(again.crew.get(2).pos, feet);
    assert_eq!(again.crew.get(3).at, At::Helm { craft: sub });
    assert_eq!(large(&again).order, 3, "she goes on as she was going");
}

#[test]
fn she_stops_when_the_last_of_the_crew_is_off_her() {
    let world = under_way();
    let alone = without(world, &[0, 2], 5);
    assert_eq!(large(&alone).order, 3, "one is still aboard");
    let empty = without(alone, &[0, 0, 5], 300);
    assert!(large(&empty).vel.length() < 5.0, "{:?}", large(&empty).vel);
}

#[test]
fn who_goes_out_cold_on_a_voyage_wakes_aboard_her() {
    let mut world = under_way();
    let id = large(&world).id;
    let at = large(&world).frame().to_world(vec3(0.0, 70.0, 0.0));
    let diver = world.crew.get_mut(2);
    (diver.at, diver.pos, diver.health) = (At::Water, at, 1);
    diver.air = 0;
    let out = without(world, &[1, 2], 60);
    assert!(out.crew.get(2).out > 0);
    let left = out.crew.get(2).out;
    let woke = without(out, &[1, 2], left + 2);
    assert_eq!(woke.crew.get(2).at, At::Deck { craft: id });
}

/// A diver in the way of the large sub is pushed aside and not swallowed.
#[test]
fn she_pushes_a_swimmer_out_of_her_way() {
    for (ahead, aside, up) in [(230.0, 0.0, 0.0), (230.0, 12.0, 10.0), (230.0, -20.0, -15.0), (230.0, 5.0, 25.0)] {
        let mut world = under_way();
        large_mut(&mut world).order = 4;
        let at = large(&world).frame().to_world(vec3(ahead, aside, up));
        let diver = world.crew.get_mut(2);
        (diver.at, diver.pos, diver.vel) = (At::Water, at, Vec3::ZERO);
        let mut inside = 0;
        for _ in 0..500 {
            world = without(world, &[1, 2], 1);
            let local = large(&world).frame().to_local(world.crew.get(2).pos);
            inside = if grampus::out_of(local) < 0.0 { inside + 1 } else { 0 };
            assert!(inside < 30, "in her hull at {local:?}");
        }
        assert_eq!(world.crew.get(2).at, At::Water);
    }
}

#[test]
fn ore_does_not_glint_through_a_wall_of_a_room_or_a_hull() {
    let glints = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        let tagged = |kind: &str| list.commands().iter().filter(|c| c.tag.as_ref().is_some_and(|tag| tag.kind == kind)).count();
        tagged("glint")
    };
    for start in ["base", "grampus"] {
        let world = started(start);
        // In every way a diver may look from where they stand.
        for turn in 0..8 {
            let mut world = world.clone();
            world.crew.get_mut(1).heading = turn as f32 * 0.785;
            assert_eq!(glints(&world), 0, "{start}, turned {turn} eighths");
        }
    }
    assert!(glints(&started("dive")) > 0, "a diver in the water sees them");
}

/// Wherever a large sub may be sent down, she floats clear of rock and floor
/// whichever way she lies: a thin stack once stood in her.
#[test]
fn a_large_sub_never_comes_down_in_a_rock() {
    let world = World::new(1, Tuning::default());
    let drive = &world.tuning.vessels.drive;
    let (mut open, mut bad) = (0, Vec::new());
    let (across, down) = ((abyss::seabed::EAST / 32.0) as i32, (abyss::seabed::SOUTH / 32.0) as i32);
    for place in 0..across * down {
        let at = vec2((place % across) as f32, (place / across) as f32) * 32.0;
        // Nor does the small one, nor a jetski, which come down in less water.
        let small = !world.clear_water(at, 40.0) || !abyss::seabed::blocked(at.at_height(-16.0), world.tuning.sub.radius);
        assert!(small, "a PIKE at {at:?}");
        let rides = !world.clear_water(at, 20.0) || (0..16).all(|way| !abyss::jetski::aground(at.at_height(0.0), way as f32 * 0.4));
        assert!(rides, "a jetski at {at:?}");
        if !world.clear_water(at, 200.0) {
            continue;
        }
        open += 1;
        let hit = (0..16).any(|way| {
            let frame = Frame::new(at.at_height(-drive.draught), way as f32 * std::f32::consts::PI / 8.0);
            touching(&frame, &grampus::BALLS, drive).is_some()
        });
        if hit {
            bad.push(at);
        }
    }
    println!("{open} places, {} of them in a rock", bad.len());
    assert!(open > 2000, "{open} places for her in all the sea");
    assert!(bad.is_empty(), "{} of {open} places: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

/// A swimmer over the flats, with a contract that lets the crew build.
fn builder(stores: &[(Good, u32)]) -> World {
    let mut world = started("deck");
    world.supply.contracts.met.insert(ContractId::Footing);
    world.supply.stores = Stock::of(stores);
    let at = BASE_SITE + vec3(-70.0, 0.0, 60.0);
    let (heading, tilt) = heading_tilt(BASE_SITE - at);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, at, heading, tilt);
    world
}

/// With no kit in the stores a simple part is made of what is there, as it is set,
/// and a first one stands as high as it was lifted.
#[test]
fn a_part_is_made_of_plate_as_it_is_set_and_lifted_by_hand() {
    let world = builder(&[(Good::Scrap, 2), (Good::Plate, 4)]);
    assert!(world.has_part(Part::Foundation) && !world.has_part(Part::Room));
    let (low, _) = played(world.clone(), "build:1 wait:2 fire:1 wait:2");
    let (high, events) = played(world, "build:1 wait:2 ping:1 wait:1 ping:1 wait:1 ping:1 wait:1 decoy:1 wait:1 fire:1 wait:2");
    let floor = |world: &World| world.crafts.bases[0].frame.pos.z;
    assert!((floor(&high) - floor(&low) - 16.0).abs() < 1.0, "{} and {}", floor(&high), floor(&low));
    assert!(events.iter().any(|event| matches!(event, Event::Vessel(VesselEvent::Built { part: Part::Foundation, .. }))));
    // Three plates went, and what is left is short for more.
    assert_eq!((high.stored(Good::Plate), high.stored(Good::Scrap)), (1, 2));
    assert_eq!(high.crew.get(1).build, Some(Part::Tube), "{:?}", high.kits());
}

/// What the stores are short for is shown, and is not set.
#[test]
fn a_part_the_stores_are_short_for_is_not_set() {
    let world = builder(&[(Good::Plate, 1)]);
    let (world, events) = played(world, "build:1 wait:2 fire:1 wait:2");
    assert_eq!(world.crew.get(1).build, Some(Part::Foundation));
    assert!(world.crafts.bases.is_empty());
    assert!(events.iter().any(|event| matches!(event, Event::Vessel(VesselEvent::Refused { .. }))));
}

/// A swimmer over the flats by a base of one room on its foundation, with kits of a few
/// parts, the first of them in hand.
fn near_a_base(parts: &[Part]) -> World {
    let mut world = builder(&parts.iter().map(|part| (Good::of_part(*part).expect("a kit"), 3)).collect::<Vec<_>>());
    let frame = Frame::new(BASE_SITE + vec3(0.0, 0.0, 6.0), 0.0);
    let World { crafts, ids, tuning, .. } = &mut world;
    for (part, cell) in [(Part::Foundation, [0, 0, 0]), (Part::Room, [0, 0, 1])] {
        let base = crafts.bases.first().map(|base| base.id);
        let ghost = Ghost { base, frame, part, cell, side: 0, alone: None, ok: Ok(()) };
        place(&mut crafts.bases, &ghost, ids, &tuning.base);
    }
    world.crew.get_mut(1).build = Some(parts[0]);
    world
}

/// Swim to a place on the ground so far from the base's middle and look down at it.
fn over_ground(world: &mut World, off: Vec2) {
    let to = BASE_SITE.ground() + off;
    let to = to.at_height(floor_height(to.x, to.y));
    let at = to + vec3(-40.0, 10.0, 50.0);
    let (heading, tilt) = heading_tilt(to - at);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel, diver.heading, diver.tilt) = (At::Water, at, Vec3::ZERO, heading, tilt);
}

/// The first place round the base, so far from its middle, where the part in hand may
/// stand by itself.
fn room_for_one(world: &mut World, far: f32) -> Vec2 {
    (0..24)
        .map(|way| Vec2::from_angle(way as f32 * 0.26) * far)
        .find(|off| {
            over_ground(world, *off);
            world.ghost(1).is_some_and(|ghost| ghost.alone.is_some() && ghost.ok.is_ok())
        })
        .unwrap_or_else(|| panic!("no room {far} off: {:?}", world.ghost(1)))
}

/// A turbine, a sentry and a rig need not touch their base: they stand by themselves on
/// the ground near it, work as they do on it, and a save keeps where.
#[test]
fn what_stands_outside_may_stand_by_itself_near_its_base() {
    let mut world = near_a_base(&[Part::Turbine, Part::Sentry, Part::Rig]);
    let without = world.crafts.bases[0].stats(&world.tuning.base).makes;
    for (part, far) in [(Part::Turbine, 130.0), (Part::Sentry, 200.0), (Part::Rig, 150.0)] {
        world.crew.get_mut(1).build = Some(part);
        room_for_one(&mut world, far);
        let (built, events) = played(world, "fire:1 wait:2");
        assert!(told(&events, |event| matches!(event, VesselEvent::Built { .. })), "{part:?}: {events:?}");
        world = built;
        world.life.creatures.clear();
        let base = &world.crafts.bases[0];
        let piece = base.pieces.last().expect("it is there");
        assert_eq!((piece.part, piece.alone.is_some()), (part, true));
        let off = piece.foot().ground().length();
        assert!((off - far).abs() < 25.0, "{part:?} stands {off} off");
    }
    let base = &world.crafts.bases[0];
    assert!(base.stats(&world.tuning.base).makes > without, "the turbine feeds the base");
    let kept = saved(&world);
    let feet = |world: &World| world.crafts.bases[0].pieces.iter().map(|piece| (piece.part, piece.alone)).collect::<Vec<_>>();
    assert_eq!(feet(&kept), feet(&world));
    // The rig is one that works, where it stands.
    let drill = kept.crafts.works.drills.first().expect("the base has its rig");
    let rig = base.pieces.iter().find(|piece| piece.part == Part::Rig).expect("its piece");
    let foot = base.frame.to_world(rig.foot());
    assert!((drill.at.ground() - foot.ground()).length() < 1.0, "{:?} and {foot:?}", drill.at);
    // The sentry shoots from its own place at what the base would be too far from.
    let mut world = kept;
    let gun = world.crafts.bases[0].pieces.iter().find(|piece| piece.part == Part::Sentry).expect("its piece").foot();
    let gun = world.crafts.bases[0].frame.to_world(gun);
    let away = (gun.ground() - BASE_SITE.ground()).normalized() * 60.0;
    world.crafts.bases[0].hull.power = 100.0;
    let World { life, ids, tuning, .. } = &mut world;
    life.loose(ids, &tuning.life, Kind::Snapper, gun + away.at_height(50.0));
    let (after, _) = played(world, "wait:300");
    assert!(after.kills > 0, "the sentry shoots");
}

/// Why one may not stand where a builder looks: no base, too far from it, on another,
/// and the base may not go away from under those that hang on it.
#[test]
fn what_stands_by_itself_is_refused_with_the_reason() {
    let mut world = near_a_base(&[Part::Turbine, Part::Room]);
    let why = |world: &World| world.ghost(1).and_then(|ghost| ghost.ok.err());
    let off = room_for_one(&mut world, 140.0);
    let (mut world, _) = played(world, "fire:1 wait:2");
    over_ground(&mut world, off);
    assert_eq!(why(&world), Some(Why::Occupied), "on another");
    // A room neither goes over it, and only the last of the base's cells is held by it.
    world.crew.get_mut(1).build = None;
    let near = world.tuning.base.near;
    let ids: Vec<u32> = world.crafts.bases[0].pieces.iter().map(|piece| piece.id).collect();
    let may = |world: &World, id: u32| may_take(&world.crafts.bases[0], id, near, &|_, _| false);
    assert_eq!(may(&world, ids[2]), Ok(()), "it comes away");
    assert_eq!(may(&world, ids[1]), Ok(()), "the foundation is near it too");
    world.crafts.bases[0].pieces.remove(1);
    assert_eq!(may(&world, ids[0]), Err(Why::Holds), "it is the last near it");
    world.crew.get_mut(1).build = Some(Part::Turbine);
    let mut said = Vec::new();
    for way in 0..12 {
        over_ground(&mut world, Vec2::from_angle(way as f32 * 0.5) * 330.0);
        said.extend(why(&world));
    }
    assert!(said.contains(&Why::TooFar), "{said:?}");
    world.crafts.bases.clear();
    over_ground(&mut world, off);
    assert_eq!(why(&world), Some(Why::NeedsBase));
}

/// `use` while building opens a page of every part, that works by the arrows and by the
/// mouse; the one picked is in hand, and nothing else is done meanwhile.
#[test]
fn use_opens_a_menu_of_the_parts_to_build() {
    let kits = [(Good::Foundation, 2), (Good::Turbine, 2), (Good::Plate, 9)];
    let world = builder(&kits);
    let (open, _) = played(world, "build:1 wait:2 use:1 wait:2");
    let screen = &open.crew.get(1).kit.screen;
    assert_eq!(screen.page, Some(Page::Parts));
    let at = open.crew.get(1).pos;
    // The foundation is in hand, the turbine two columns on in the first row.
    let (picked, events) = played(open.clone(), "right:1 wait:3 right:1 wait:3 a:1 wait:20");
    let diver = picked.crew.get(1);
    assert_eq!((diver.build, diver.kit.screen.page), (Some(Part::Turbine), None));
    assert!(picked.crafts.bases.is_empty() && !told(&events, |event| matches!(event, VesselEvent::Built { .. })));
    assert!((diver.pos - at).length() < 12.0, "they swam off at the menu");
    // The left button picks too, and does not set what it picked in the same press.
    let (picked, events) = played(open.clone(), "~156,0:1 wait:2 ~156,0:1 wait:2 fire:1 wait:3");
    assert_eq!((picked.crew.get(1).build, picked.crew.get(1).kit.screen.page), (Some(Part::Hatch), None));
    assert!(!told(&events, |event| matches!(event, VesselEvent::Built { .. } | VesselEvent::Refused { .. })));
    // `use` or `b` closes it with the part as it was, and one that is locked is not picked.
    for close in ["use:1 wait:2", "b:1 wait:2"] {
        let (closed, _) = played(open.clone(), close);
        assert_eq!((closed.crew.get(1).kit.screen.page, closed.crew.get(1).build), (None, Some(Part::Foundation)), "{close}");
    }
    let (locked, _) = played(open, "down:1 wait:3 down:1 wait:3 down:1 wait:3 down:1 wait:3 a:1 wait:3");
    assert_eq!(locked.crew.get(1).kit.screen.page, Some(Page::Parts));
    // The pages at a terminal are as they were: this one is none of them.
    let (away, _) = played(locked, "use:1 wait:2 build:1 wait:2 tablet:1 wait:2");
    assert_eq!(away.crew.get(1).kit.screen.page, Some(Page::Pack));
}

/// Every part there is stands on the menu once, and on the workshop's shelf of a base's.
#[test]
fn the_menu_and_the_workshop_have_every_part() {
    let on_menu: Vec<Good> = part_columns().into_iter().flat_map(|(_, goods)| goods).collect();
    let supply = &started("deck").supply;
    let told = listed_recipes(supply, Some(Class::Base));
    for part in Part::ALL {
        let good = Good::of_part(part).expect("a kit");
        assert_eq!(on_menu.iter().filter(|own| **own == good).count(), 1, "{part:?}");
        assert_eq!(told.iter().filter(|own| **own == good).count(), 1, "{part:?}");
    }
    assert!(listed_recipes(supply, None).iter().all(|good| good.base_part().is_none()));
}

/// Bought late, fitted in a room slot like any other, and at work with nobody by: she
/// welds herself, says so, and is whole again.
#[test]
fn a_large_sub_with_self_repair_mends_herself() {
    use abyss::craft::fit::NoFit;
    use abyss::supply::contracts::opened_by;
    assert_eq!(opened_by(Good::SelfRepair), Some(ContractId::Lightfall));
    let mut world = started("mender");
    let fits = &large(&world).fits;
    let room = fits.slots.iter().position(|slot| *slot == Some(Fitting::SelfRepair)).expect("it is fitted");
    assert_eq!(fits.may(room - 1, Fitting::SelfRepair), Err(NoFit::Already));
    assert_eq!(large(&world).hull.breaches.len(), 2);
    let was = large(&world).hull.points;
    world.life.creatures.clear();
    let mut plain = world.clone();
    large_mut(&mut plain).fits.take(room);
    let (after, events) = played(world, "wait:1500");
    assert_eq!(events.iter().filter(|event| matches!(event, Event::Vessel(VesselEvent::Mended { .. }))).count(), 2);
    assert!(large(&after).hull.breaches.is_empty() && large(&after).hull.points > was, "{:?}", large(&after).hull);
    let (after, events) = played(plain, "wait:1500");
    assert!(!told(&events, |event| matches!(event, VesselEvent::Mended { .. })));
    assert_eq!(large(&after).hull.breaches.len(), 2, "without it they stay open");
    assert!(large(&after).hull.points <= was);
    // A save keeps it fitted.
    let world = saved(&started("mender"));
    assert!(large(&world).fits.has(Fitting::SelfRepair));
}
