//! The GURNARD, the walking suit: that it stands, strides and leaps wherever the sea
//! has a floor, that no foot of it slides and nothing of it jumps, how it fights and
//! digs, how it comes from orbit and goes into the GRAMPUS's cradle and a base's pool,
//! and that it is kept. `src/walker.rs` has the rules, `examples/suit.rs` pictures.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::arms::Shot;
use abyss::craft::fit::{Class, Fitting};
use abyss::craft::{Craft, CraftKind, grampus};
use abyss::crew::{At, Prompt};
use abyss::heights::BASE_SITE;
use abyss::life::Kind;
use abyss::seabed::{self, floor_height};
use abyss::supply::contracts::ContractId;
use abyss::supply::drops;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::vessels::VesselEvent;
use abyss::walker::{self, Body, STANDS, TOP, limbs};
use abyss::ways::{facing, wrapped};
use abyss::{Event, FIRE, MINE, Tuning, USE, World};
use engine::prelude::*;

fn started(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn suit(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Walker).expect("a suit")
}

fn suit_mut(world: &mut World) -> &mut Craft {
    world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Walker).expect("a suit")
}

fn large(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("a large sub")
}

/// Member 1 in a suit that stands on level ground, the way it faces given.
fn on_level(heading: f32) -> World {
    let mut world = started("walker");
    let site = BASE_SITE.ground();
    let craft = suit_mut(&mut world);
    craft.pos = site.at_height(floor_height(site.x, site.y) + STANDS);
    (craft.heading, craft.tilt) = (heading, 0.0);
    steps(&mut world, 3);
    world
}

fn step(world: &mut World, input: &Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(input, &mut events);
    world.check_invariants().unwrap_or_else(|problem| panic!("step {}: {problem}", world.tick));
    events
}

fn steps(world: &mut World, count: u32) -> Vec<Event> {
    (0..count).flat_map(|_| step(world, &Input::NONE)).collect()
}

fn held(world: &mut World, input: Input, count: u32) -> Vec<Event> {
    (0..count).flat_map(|_| step(world, &input)).collect()
}

fn uses(world: &mut World) -> Vec<Event> {
    let mut events = step(world, &Input::NONE.holding(USE));
    events.extend(step(world, &Input::NONE));
    events
}

fn go(right: f32, up: f32) -> Input {
    Input { left: right < 0.0, right: right > 0.0, up: up > 0.0, down: up < 0.0, ..Input::NONE }
}

fn told(events: &[Event], is: impl Fn(&VesselEvent) -> bool) -> usize {
    events.iter().filter(|event| matches!(event, Event::Vessel(event) if is(event))).count()
}

fn saved(world: &World) -> World {
    World::load(1, world.tuning.clone(), &world.save().expect("it saves")).expect("the save loads")
}

/// Every way it can go on its feet: a foot that is down stays to the hair where it is,
/// its ankle is drawn over it, both legs reach, and no part of it leaps in a step.
#[test]
fn no_foot_of_it_slides_and_nothing_of_it_jumps() {
    for (right, up) in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
        let mut world = on_level(0.7);
        let input = go(right, up);
        let from = suit(&world).pos;
        let mut was = suit(&world).clone();
        let mut drawn = limbs(&Body::of(&was), world.tick);
        let (mut strides, mut slid): (usize, f32) = (0, 0.0);
        let mut moved = [Vec3::ZERO; 6];
        for n in 0..260 {
            // It goes, it turns as it goes, and it stops.
            let turned = Input { look: (if (90..150).contains(&n) { 8 } else { 0 }, 0), ..input };
            let events = step(&mut world, if n < 200 { &turned } else { &Input::NONE });
            strides += told(&events, |event| matches!(event, VesselEvent::Strode { .. }));
            let now = suit(&world).clone();
            let parts = limbs(&Body::of(&now), world.tick);
            let name = format!("({right}, {up}), step {n}");
            assert!(now.legs.stands, "{name}: it is off its feet");
            for foot in 0..2 {
                let (a, b) = (was.legs.feet[foot], now.legs.feet[foot]);
                if a.step == 0.0 && b.step == 0.0 {
                    slid = slid.max((a.at - b.at).length());
                }
                if b.step == 0.0 {
                    let floor = floor_height(b.at.x, b.at.y);
                    assert!((b.at.z - floor).abs() < 1.6, "{name}: a foot at {} over a floor at {floor}", b.at.z);
                    // The sole that is drawn: under the ankle, or on its toes or its heel.
                    let (ankle, turn) = parts.legs[foot].foot;
                    let far = [3.0, -2.6].map(|x| {
                        let there = b.at + facing(b.heading, 0.0) * x;
                        (ankle + turn.apply(vec3(x, 0.0, -1.6)) - there).length()
                    });
                    assert!(far[0].min(far[1]) < 0.4, "{name}: toes and heel are drawn {far:?} from where they stand");
                }
            }
            let body = now.pos - was.pos;
            for (part, (a, b, most)) in [
                (drawn.waist.0, parts.waist.0, 1.1),
                (drawn.legs[0].shin.0, parts.legs[0].shin.0, 3.4),
                (drawn.legs[1].shin.0, parts.legs[1].shin.0, 3.4),
                (drawn.legs[0].foot.0, parts.legs[0].foot.0, 2.8),
                (drawn.legs[1].foot.0, parts.legs[1].foot.0, 2.8),
                (drawn.bit.0, parts.bit.0, 1.6),
            ].into_iter().enumerate() {
                let by = b - a - body;
                let (far, more) = (by.length(), (by - moved[part]).length());
                moved[part] = by;
                assert!(more < 1.3, "{name}: part {part} of it is jerked by {more}");
                assert!(far < most, "{name}: part {part} of it goes {far} in a step");
            }
            (was, drawn) = (now, parts);
        }
        assert_eq!(slid, 0.0, "a foot that stands slides");
        assert!(strides >= 8, "{strides} strides in three seconds and a half");
        let far = (suit(&world).pos - from).ground().length();
        assert!(far > 80.0, "it went {far}");
        // Come to rest, its feet are side by side under it.
        steps(&mut world, 90);
        let craft = suit(&world);
        for foot in craft.legs.feet {
            assert!((foot.at - craft.pos).ground().length() < 7.5, "it stands astride: {:?}", foot.at - craft.pos);
        }
    }
}

/// It turns on the spot by lifting its feet, and stands square when it is done.
#[test]
fn it_turns_on_the_spot_by_steps() {
    let mut world = on_level(0.0);
    let events: Vec<Event> = (0..60).flat_map(|_| step(&mut world, &Input { look: (17, 0), ..Input::NONE })).collect();
    let more = steps(&mut world, 90);
    let strides = [events, more].iter().map(|events| told(events, |event| matches!(event, VesselEvent::Strode { .. }))).sum::<usize>();
    assert!(strides >= 4, "it turned round on {strides} steps");
    let craft = suit(&world);
    assert!(wrapped(craft.legs.heading - craft.heading).abs() < 0.6, "its hips are {} off", craft.legs.heading - craft.heading);
}

/// Its jets take it over what it cannot climb, and give out; it sinks, lands, and has
/// them again after a stand.
#[test]
fn it_leaps_on_its_jets_and_comes_down() {
    let mut world = on_level(0.3);
    let low = suit(&world).pos.z;
    let (mut top, mut burned) = (low, 0);
    for _ in 0..400 {
        step(&mut world, &Input { a: true, up: true, ..Input::NONE });
        top = top.max(suit(&world).pos.z);
        burned += u32::from(suit(&world).legs.jets);
    }
    assert!((140..170).contains(&burned), "they burned for {burned} steps");
    assert!(top - low > 70.0 || top >= TOP - 1.0, "it came up {}", top - low);
    assert!(suit(&world).legs.fuel == 0.0, "held, they do not fill");
    let events = steps(&mut world, 300);
    let craft = suit(&world);
    assert!(craft.legs.stands && craft.legs.fuel == 1.0, "{:?}", craft.legs);
    assert_eq!(told(&events, |event| matches!(event, VesselEvent::Landed { hard: true, .. })), 0, "it sinks gently");
}

/// Up in the water nothing of it is ever over the skin, wherever it burns its jets.
#[test]
fn it_never_comes_up_out_of_the_water() {
    let mut world = on_level(0.0);
    world.tuning.walker.burns = 1e6;
    let mut highest = f32::MIN;
    for _ in 0..1500 {
        step(&mut world, &Input { a: true, ..Input::NONE });
        highest = highest.max(suit(&world).pos.z);
    }
    assert!(highest <= TOP && highest > TOP - 3.0, "it came to {highest}");
}

/// Hands that press anything, all over the sea: it is never in the ground, in a rock or
/// out of the water, never off its place by more than it can go, and never held fast.
#[test]
fn it_goes_everywhere_and_is_never_in_the_ground() {
    let mut rng = Rng::new(7);
    let mut stood = 0;
    for case in 0..36 {
        let mut world = started("walker");
        // A rough place: by a rock, a stack, the wreck, or on a slope.
        let at = loop {
            let at = vec2(rng.range_f32(500.0, 5600.0), rng.range_f32(500.0, 5600.0));
            let on = at.at_height(floor_height(at.x, at.y) + STANDS + 1.0);
            if on.z < TOP - 10.0 && !seabed::solid(on, walker::ROUND + 1.0) {
                break on;
            }
        };
        let craft = suit_mut(&mut world);
        craft.pos = at;
        craft.heading = rng.range_f32(-PI, PI);
        let (mut far, mut was): (f32, Vec3) = (0.0, at);
        let mut input = Input::NONE;
        for n in 0..420 {
            if n % 45 == 0 {
                input = go(rng.range_i32(-1, 1) as f32, if rng.chance(0.75) { 1.0 } else { -1.0 });
                input.a = rng.chance(0.4);
                input.b = rng.chance(0.2);
                input.look = (rng.range_i32(-6, 6) as i16, 0);
            }
            step(&mut world, &input);
            world.life.creatures.clear();
            let craft = suit(&world);
            assert!(!seabed::solid(craft.pos, 5.0), "case {case}, step {n}: it is in the ground at {:?}", craft.pos);
            let went = (craft.pos - was).length();
            assert!(went < 2.9, "case {case}, step {n}: it went {went} at once");
            stood += u32::from(craft.legs.stands);
            was = craft.pos;
            far = far.max((craft.pos - at).ground().length());
        }
        assert!(far > 14.0, "case {case} at {at:?}: it only went {far}");
    }
    assert!(stood > 36 * 100, "it stood for {stood} steps");
}

fn foe(world: &mut World, kind: Kind, off: Vec3) -> u32 {
    let craft = suit(world);
    let at = craft.pos + Turn3::about_z(craft.heading).apply(off);
    let World { life, ids, tuning, .. } = world;
    life.loose(ids, &tuning.life, kind, at)
}

/// One blow of its fist is the end of a lancer, which leaves what it always leaves; what
/// is behind it is not touched; and a great one takes many and is not thrown.
#[test]
fn its_fist_kills_what_is_before_it() {
    let mut world = on_level(1.0);
    let lancer = foe(&mut world, Kind::Lancer, vec3(20.0, 0.0, 4.0));
    let behind = foe(&mut world, Kind::Lancer, vec3(-60.0, 0.0, 20.0));
    let mut events = step(&mut world, &Input::NONE.holding(FIRE));
    events.extend(steps(&mut world, 12));
    assert_eq!(told(&events, |event| matches!(event, VesselEvent::Punched { .. })), 1);
    assert!(events.iter().any(|event| matches!(event, Event::Killed { creature, .. } if *creature == lancer)), "it lives");
    assert!(world.life.creatures.iter().any(|creature| creature.id == behind));
    assert_eq!(world.kills, 1);
    assert_eq!(world.supply.hands.loot.len(), 1, "it leaves its goods");

    // What is calm is pushed away, and unhurt.
    let mut world = on_level(1.0);
    let turtle = foe(&mut world, Kind::Turtle, vec3(18.0, 0.0, 4.0));
    let whole = world.tuning.life.breed(Kind::Turtle).hp;
    step(&mut world, &Input::NONE.holding(FIRE));
    steps(&mut world, 60);
    let turtle = world.life.creatures.iter().find(|creature| creature.id == turtle).expect("it lives");
    assert_eq!((turtle.hp, world.kills), (whole, 0));

    let mut world = on_level(1.0);
    let warden = foe(&mut world, Kind::Warden, vec3(46.0, 0.0, 10.0));
    let whole = world.tuning.life.breed(Kind::Warden).hp;
    let mut blows = 0;
    for _ in 0..200 {
        // It holds still for it.
        if let Some(creature) = world.life.creatures.iter_mut().find(|creature| creature.id == warden) {
            creature.vel = Vec3::ZERO;
            creature.bite_wait = 100;
        }
        let pos = world.life.creatures.iter().find(|creature| creature.id == warden).map(|creature| creature.pos);
        let events = step(&mut world, &Input::NONE.holding(FIRE));
        blows += told(&events, |event| matches!(event, VesselEvent::Punched { .. }));
        let now = world.life.creatures.iter_mut().find(|creature| creature.id == warden).expect("it lives");
        now.pos = pos.expect("a warden");
    }
    let left = world.life.creatures.iter().find(|creature| creature.id == warden).expect("it lives").hp;
    assert!((5..=6).contains(&blows), "{blows} blows");
    assert!(whole - left >= 25, "{} hits of {whole} by {blows} blows", whole - left);
}

/// Dropped on them from above with `b`, it hurts all it lands by.
#[test]
fn a_hard_landing_hurts_what_is_under_it() {
    let mut world = on_level(0.0);
    held(&mut world, Input { a: true, ..Input::NONE }, 110);
    let floor = floor_height(suit(&world).pos.x, suit(&world).pos.y);
    let high = suit(&world).pos.z - STANDS - floor;
    let near = foe(&mut world, Kind::Snapper, vec3(16.0, 12.0, -high));
    let other = foe(&mut world, Kind::Snapper, vec3(-14.0, -12.0, -high));
    let mut events = Vec::new();
    for _ in 0..120 {
        for creature in &mut world.life.creatures {
            // They wait where they are.
            creature.mood = abyss::life::Mood::Recoil { steps: 3 };
            creature.vel = Vec3::ZERO;
        }
        events.extend(step(&mut world, &Input { b: true, ..Input::NONE }));
    }
    assert_eq!(told(&events, |event| matches!(event, VesselEvent::Landed { hard: true, .. })), 1);
    for id in [near, other] {
        assert!(events.iter().any(|event| matches!(event, Event::Killed { creature, .. } if *creature == id)), "{id} lives");
    }
    assert!(suit(&world).legs.brace > 0.9, "and it stands braced");
}

/// Its plates turn a little of each bite, and most of one when it is braced.
#[test]
fn a_braced_one_takes_less() {
    let bitten = |braced: bool| {
        let mut world = on_level(0.0);
        held(&mut world, Input { b: braced, ..Input::NONE }, 20);
        let warden = foe(&mut world, Kind::Warden, vec3(40.0, 0.0, 8.0));
        let whole = suit(&world).hull.points;
        for _ in 0..600 {
            step(&mut world, &Input { b: braced, ..Input::NONE });
            if suit(&world).hull.points < whole {
                break;
            }
        }
        assert!(world.life.creatures.iter().any(|creature| creature.id == warden));
        whole - suit(&world).hull.points
    };
    let bite = Tuning::default().life.breed(Kind::Warden).hull;
    let (stands, braced) = (bitten(false), bitten(true));
    assert_eq!(stands, bite - 5);
    assert!(braced * 2 < stands, "{braced} braced and {stands} not");
}

/// Its drill takes the node it starts by to pieces, into its own hold.
#[test]
fn it_drills_ore_into_its_hold() {
    let mut world = started("walker");
    held(&mut world, go(0.0, 1.0), 45);
    let events = held(&mut world, Input::NONE.holding(MINE), 260);
    let mined = events.iter().filter(|event| matches!(event, Event::Mined { .. })).count();
    assert!(mined >= 4, "{mined} shards");
    assert!(suit(&world).hold.count(Good::Cobalt) >= 4, "{:?}", suit(&world).hold);
    assert_eq!(world.crew.get(1).kit.pack.count(Good::Cobalt), 0);
}

/// Out through the hatch, and in again, from beside it in the water.
#[test]
fn a_swimmer_gets_in_and_out() {
    let mut world = on_level(0.5);
    let id = suit(&world).id;
    assert_eq!(world.prompt(1), Some(Prompt::ClimbOut { craft: id }));
    uses(&mut world);
    assert_eq!(world.crew.get(1).at, At::Water);
    let left = suit(&world).pos;
    steps(&mut world, 60);
    assert!((suit(&world).pos - left).length() < 0.5, "it waits where it was left");
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: id }));
    uses(&mut world);
    assert_eq!(world.crew.get(1).at, At::Helm { craft: id });
}

/// Bought from orbit once its contract is met, it sinks from its cradle to its feet.
#[test]
fn it_comes_from_orbit_and_stands_on_the_floor() {
    let mut world = started("deck");
    assert!(!world.supply.sells(Good::Walker));
    world.supply.contracts.met.extend(ContractId::all().take_while(|id| *id != ContractId::VentWorks));
    assert!(world.supply.sells(Good::Walker) && !world.supply.sells(Good::WalkerPlating));
    assert_eq!(drops::packed(&Stock::of(&[(Good::Walker, 1)]), 10).1, [Good::Walker]);
    let id = world.crafts.list.iter().map(|craft| craft.id).max();
    world.supply.credits = world.supply.price(Good::Walker);
    let mut events = Vec::new();
    // As the console sends it.
    let landed = abyss::supply::SupplyEvent::Arrived { good: Good::Walker, x: BASE_SITE.x, y: BASE_SITE.y, heading: 0.4 };
    world.supplied(vec![landed], &mut events);
    steps(&mut world, 400);
    let craft = suit(&world);
    assert!(Some(craft.id) > id && craft.legs.stands);
    assert!((craft.pos.z - STANDS - floor_height(craft.pos.x, craft.pos.y)).abs() < 1.0);
}

/// Into the GRAMPUS from under her and out again, beside a PIKE in her bay. There it is
/// mended, charged and emptied.
#[test]
fn it_docks_in_the_cradle_and_is_boarded_from_inside() {
    let mut world = started("grampus");
    let (ship, id) = (large(&world).id, suit(&world).id);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Deck { craft: ship }, vec3(52.5, 5.0, grampus::LOWER), FRAC_PI_2);
    steps(&mut world, 2);
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: id }));
    let events = uses(&mut world);
    assert_eq!(told(&events, |event| matches!(event, VesselEvent::Undocked { .. })), 1);
    assert_eq!(world.crew.get(1).at, At::Helm { craft: id });
    let frame = large(&world).frame();
    assert!(frame.to_local(suit(&world).pos).z < -36.0 - walker::ROUND, "it is under her hull");
    // The PIKE stays, and its place is not offered to the suit.
    assert!(world.crafts.docked_in(ship).is_some() && world.crafts.cradled_in(ship).is_none());
    assert_eq!(world.prompt(1), Some(Prompt::Dock { craft: id }));
    let craft = suit_mut(&mut world);
    (craft.hull.points, craft.hull.power) = (100, 20.0);
    craft.hold.add(Good::Cobalt, 5);
    let events = uses(&mut world);
    assert_eq!(told(&events, |event| matches!(event, VesselEvent::Docked { .. })), 1);
    assert_eq!(world.crew.get(1).at, At::Deck { craft: ship });
    steps(&mut world, 400);
    let craft = suit(&world);
    assert!(craft.hull.points > 140 && craft.hull.power > 25.0, "{:?}", craft.hull);
    assert_eq!((craft.held(), world.supply.stores.count(Good::Cobalt)), (0, 5));
    assert!(world.yard(ship).contains(&id), "her console refits it");
    // Folded into the room: over her floor, and under its ceiling.
    let parts = limbs(&Body::of(craft), world.tick);
    let frame = large(&world).frame();
    for (foot, _) in parts.legs.map(|leg| leg.foot) {
        assert!((frame.to_local(foot).z - 1.6 - grampus::LOWER).abs() < 0.4, "a foot at {:?}", frame.to_local(foot));
    }
    assert!(frame.to_local(parts.waist.0).z + 13.0 < grampus::LOWER + grampus::HIGH);
    // It goes where she goes, and is there again in a save.
    let again = saved(&world);
    assert!(again.crafts.cradled_in(large(&again).id).is_some() && again.crafts.docked_in(large(&again).id).is_some());
}

/// She lies on the floor with no water under her: it goes out beside her and comes in
/// from there.
#[test]
fn it_goes_out_beside_one_that_lies_on_the_floor() {
    let mut world = started("grampus");
    let site = BASE_SITE.ground();
    let id = suit(&world).id;
    let ship = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Grampus).expect("a large sub");
    ship.pos = site.at_height(floor_height(site.x, site.y) + 43.0);
    let ship = ship.id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Deck { craft: ship }, vec3(52.5, 5.0, grampus::LOWER), FRAC_PI_2);
    steps(&mut world, 2);
    uses(&mut world);
    steps(&mut world, 200);
    assert_eq!(world.crew.get(1).at, At::Helm { craft: id });
    let off = large(&world).frame().to_local(suit(&world).pos);
    assert!(off.y.abs() > 40.0 && suit(&world).legs.stands, "it stands at {off:?} from her");
    assert_eq!(world.prompt(1), Some(Prompt::Dock { craft: id }));
    uses(&mut world);
    assert!(suit(&world).docked.is_some());
}

/// Kept with its driver at its controls and with what is fitted, wherever it stands.
#[test]
fn it_is_kept() {
    let mut world = on_level(0.9);
    suit_mut(&mut world).fits.put(0, Fitting::WalkerPlating).expect("it goes in its slot");
    held(&mut world, go(0.0, 1.0), 70);
    let again = saved(&world);
    let (a, b) = (suit(&world), suit(&again).clone());
    assert!((a.pos - b.pos).length() < 0.01 && a.fits == b.fits, "{:?} and {:?}", a.pos, b.pos);
    let mut again = again;
    steps(&mut again, 30);
    assert_eq!(again.crew.get(1).at, At::Helm { craft: suit(&again).id });
    assert!(suit(&again).legs.stands);
    // Plated it goes to the trench's floor.
    let deepest = seabed::DEEPEST;
    assert!(b.stats(&again.tuning).rated >= deepest, "it bears {} of {deepest}", b.stats(&again.tuning).rated);
    assert!(Fitting::Tubes.fits(Class::Pike) && !Fitting::Tubes.fits(Class::Walker));
}

/// One that is lost goes down with its driver beside it, and orbit sends another for less.
#[test]
fn a_lost_one_is_replaced_for_a_quarter() {
    let mut world = on_level(0.0);
    let price = world.supply.price(Good::Walker);
    world.tuning.vessels.walker.rated = 0.0;
    suit_mut(&mut world).hull.points = 1;
    let events = steps(&mut world, 200);
    assert!(events.iter().any(|event| matches!(event, Event::CraftLost { kind: CraftKind::Walker, .. })));
    assert_eq!(world.crew.get(1).at, At::Water);
    assert_eq!((world.supply.lost_walkers, world.supply.price(Good::Walker)), (1, price / 4));
    steps(&mut world, 700);
    assert!(world.crafts.list.iter().all(|craft| craft.kind != CraftKind::Walker), "it is gone");
}

/// The feet of two suits side by side, one a friend's: every step is the same whichever
/// frame a match goes back to.
#[test]
fn a_run_of_it_is_the_same_again_from_any_step() {
    let script = Script::parse_for::<World>("up:60 up+right:30 up+a:50 ~9,2:20 b:60 fire mine:40 down:50 wait:40").expect("a script");
    let run = Run::from_state(started("walker"), 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
}

/// It is boarded by whoever looks at it from a few steps off, all round the front of its
/// cradle, and not by one who looks away or is at the ladder to go up.
#[test]
fn it_is_boarded_from_anywhere_before_its_cradle() {
    let mut world = started("grampus");
    let (ship, id) = (large(&world).id, suit(&world).id);
    let hangs = large(&world).frame().to_local(suit(&world).pos);
    let mut stand = |feet: Vec3, heading: f32| {
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.heading) = (At::Deck { craft: ship }, feet, heading);
        world.prompt(1)
    };
    for x in [40.0, 44.0, 48.0, 52.5, 57.0] {
        for y in [6.0, 2.0, -3.0, -8.0] {
            let feet = vec3(x, y, grampus::LOWER);
            let to = hangs - feet;
            let looks = abyss::ways::heading_tilt(to).0;
            assert_eq!(stand(feet, looks), Some(Prompt::Board { craft: id }), "from {feet:?}");
        }
    }
    assert_eq!(stand(vec3(47.0, -3.0, grampus::LOWER), -FRAC_PI_2), None);
    let at_ladder = stand(vec3(40.0, -17.0, grampus::LOWER), 1.1);
    assert!(matches!(at_ladder, Some(Prompt::Ladder { up: true, .. })), "{at_ladder:?}");
}

/// A launcher goes in its weapon slot, and each press sends a small torpedo after what
/// hunts before it, for as many as it has; the TENDER makes two of each torpedo in the
/// stores. With none on its shoulder there is nothing to fire.
#[test]
fn a_launcher_fires_small_torpedoes() {
    let mut world = World::new(1, Tuning { start: "launcher".into(), ..Tuning::default() });
    world.tuning.life.upkeep_every = u32::MAX;
    let racks = suit(&world).torpedoes;
    assert_eq!(racks, world.tuning.vessels.fitting[&Fitting::Launcher].torpedoes);
    let before = world.life.creatures.len();
    let mut events = Vec::new();
    // Turned to the nearest of them, as its driver would.
    for step in 0..60 * 8 {
        let near = world.torpedo_would_track(1).map(|creature| creature.pos);
        let nearest = || world.life.creatures.iter().filter(|c| c.hunting()).map(|c| c.pos).min_by(|a, b| (*a - suit(&world).pos).length().total_cmp(&(*b - suit(&world).pos).length()));
        let mut input = Input::NONE;
        if let Some(at) = near.or_else(nearest) {
            let (heading, tilt) = abyss::ways::heading_tilt(at - suit(&world).pos);
            let counts = |by: f32| (by * 0.3 / world.tuning.sub.sensitivity).clamp(-60.0, 60.0) as i16;
            input.look = (counts(abyss::ways::wrapped(heading - suit(&world).heading)), counts(tilt - suit(&world).tilt));
        }
        if step % 12 < 2 {
            input = input.holding(abyss::BUILD);
        }
        world.step(&input, &mut events);
        world.check_invariants().unwrap_or_else(|problem| panic!("step {step}: {problem}"));
    }
    let fired = events.iter().filter(|event| matches!(event, Event::Fired { shot: Shot::Small, member: 1, .. })).count() as u32;
    let killed = events.iter().filter(|event| matches!(event, Event::Killed { .. })).count();
    println!("{fired} fired, {killed} of {before} killed");
    assert_eq!((fired, suit(&world).torpedoes), (racks, 0));
    assert!(killed >= 2, "{killed} killed by {fired}");
    assert!(events.iter().any(|event| matches!(event, Event::Dry { member: 1, .. })));
    // By the boat it is loaded again.
    world.life.creatures.clear();
    world.supply.stores = abyss::supply::stock::Stock::of(&[(Good::Torpedo, 10)]);
    let beside = world.crafts.home().pos + vec3(0.0, 60.0, 0.0);
    suit_mut(&mut world).pos = beside.ground().at_height(floor_height(beside.x, beside.y) + 13.0);
    steps(&mut world, 600);
    assert_eq!((suit(&world).torpedoes, world.supply.stores.count(Good::Torpedo)), (racks, 10 - racks / 2));
    assert_eq!(suit(&saved(&world)).torpedoes, racks);
    // Without one the button does nothing.
    let mut bare = started("walker");
    let events: Vec<Event> = (0..30).flat_map(|_| { let mut events = Vec::new(); bare.step(&Input::NONE.holding(abyss::BUILD), &mut events); events }).collect();
    assert!(!events.iter().any(|event| matches!(event, Event::Fired { .. } | Event::Dry { .. })));
}
