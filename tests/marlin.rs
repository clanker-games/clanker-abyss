//! The MARLIN as players have her: her deck, her posts, what she calls up and what it
//! brings.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::arms::Shot;
use abyss::craft::fit::{Fitting, NoFit};
use abyss::craft::{Craft, CraftKind, Does};
use abyss::crew::{At, Prompt};
use abyss::hunt::{HuntEvent, Load, answers};
use abyss::leviathans::Does as Did;
use abyss::life::{Kind, Mood, Quarry};
use abyss::marlin::{self, DECK, HARPOON, MOUNTS, BALL, WINCH};
use abyss::seabed::Zone;
use abyss::supply::contracts::ContractId;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command};
use abyss::{Event, FIRE, MINE, Tuning, World};
use engine::prelude::*;

use crate::hunters;
use hunters::{Hunter, Role, marlin, marlin_mut, quiet};

fn step(world: &mut World, input: &Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(input, &mut events);
    world.check_invariants().unwrap_or_else(|problem| panic!("{problem}"));
    events
}

/// `world` after `script`, each step checked, a save and a replay of it among them, and
/// the events.
fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        check_runner(&runner).unwrap_or_else(|problem| panic!("frame {}: {problem}", runner.frame()));
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

/// Member 1 at a post of her, in a scenario with nothing wild in it.
fn at_post(start: &str, mount: u8) -> World {
    let mut world = quiet(start);
    let id = marlin(&world).id;
    let at = &MOUNTS[usize::from(mount)];
    let diver = world.crew.get_mut(1);
    (diver.at, diver.heading, diver.pos) = (At::Mount { craft: id, mount }, at.faces, at.feet(at.faces));
    world
}

/// What each of so many members does in a step.
fn seats(count: usize, hand: impl Fn(usize) -> Input) -> Vec<Input> {
    (0..count).map(|n| Input { member: n as u8 + 1, ..hand(n) }).collect()
}

/// Loose one of a kind in the sea, on the hunt, at a place in her frame.
fn loose(world: &mut World, kind: Kind, at: Vec3) -> u32 {
    let at = marlin(world).frame().to_world(at);
    let World { life, ids, tuning, .. } = world;
    let id = life.loose(ids, &tuning.life, kind, at);
    let creature = life.creatures.last_mut().expect("it is there");
    (creature.mood, creature.pos) = (Mood::Hunt, at);
    // She is what it is after.
    marlin_mut(world).rig.as_mut().expect("a deck").prey = 3000;
    id
}

/// How a hunt went.
#[derive(Debug, Default)]
struct Hunt {
    steps: u32,
    hull: i32,
    lowest: i32,
    waves: u32,
    came: u32,
    catch: u32,
    biogel: i32,
    bites: u32,
    shots: u32,
    hits: u32,
    lost: bool,
}

fn crew(count: u8, deep: f32, load: Load) -> Vec<Hunter> {
    let roles: &[Role] = match count {
        1 => &[Role::Alone],
        2 => &[Role::Gun(HARPOON), Role::Mender(BALL)],
        3 => &[Role::Gun(HARPOON), Role::Gun(BALL), Role::Hand],
        _ => &[Role::Gun(HARPOON), Role::Gun(BALL), Role::Hand, Role::Helm],
    };
    let hand = |n: usize, role: Role| Hunter { member: n as u8 + 1, role, deep, winds: n == 0, load };
    roles.iter().enumerate().map(|(n, role)| hand(n, *role)).collect()
}

/// Let a crew of so many hunt from where a scenario puts her, till the last wave is
/// beaten.
fn hunt(start: &str, hands: &[Hunter], most: u32) -> (World, Hunt) {
    let mut world = quiet(start);
    // All of them aboard.
    let id = marlin(&world).id;
    world.step_players(&seats(hands.len(), |_| Input::NONE), &mut Vec::new());
    for hand in hands {
        let diver = world.crew.get_mut(hand.member);
        diver.at = abyss::crew::At::Deck { craft: id };
        diver.pos = vec3(-34.0, f32::from(hand.member) * 3.0 - 6.0, DECK);
    }
    let gel = world.supply.stores.count(Good::Biogel) as i32;
    let mut said = Hunt { lowest: i32::MAX, ..Hunt::default() };
    let mut events = Vec::new();
    for step in 0..most {
        let inputs = seats(hands.len(), |n| hands[n].hand(&world));
        events.clear();
        world.step_players(&inputs, &mut events);
        world.check_invariants().unwrap_or_else(|problem| panic!("step {step}: {problem}"));
        for event in &events {
            match event {
                Event::Hunt(HuntEvent::Answered { count, .. }) => {
                    said.waves += 1;
                    said.came += count;
                }
                Event::Hunt(HuntEvent::Shot { .. }) => said.shots += 1,
                Event::Hit { .. } | Event::Killed { .. } => said.hits += 1,
                Event::Bitten { .. } => said.bites += 1,
                Event::Hunt(HuntEvent::Beaten { haul, .. }) => said.catch += haul,
                Event::CraftLost { kind: CraftKind::Marlin, .. } => said.lost = true,
                _ => {}
            }
        }
        said.steps = step;
        if said.lost {
            break;
        }
        said.lowest = said.lowest.min(marlin(&world).hull.points);
        // And what floats is gaffed.
        let over = events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Beaten { .. })));
        if over {
            for _ in 0..240 {
                world.step_players(&seats(hands.len(), |_| Input::NONE), &mut events);
            }
            break;
        }
    }
    said.biogel = world.supply.stores.count(Good::Biogel) as i32 - gel;
    said.hull = if said.lost { 0 } else { marlin(&world).hull.points };
    (world, said)
}

/// Hands that shoot as well as people hardly do have a crew of any size through all
/// three waves, at every depth, and bring something home.
#[test]
fn a_crew_of_any_size_hunts_from_her_deck() {
    let tries = [(1, 60.0), (2, 60.0), (3, 60.0), (4, 60.0), (1, 150.0), (2, 150.0), (4, 150.0), (1, 350.0), (2, 350.0), (4, 350.0)];
    for (count, deep) in tries {
        let (world, said) = hunt(if deep > 300.0 { "giant" } else { "fishing" }, &crew(count, deep, Load::Chum), 60 * 60 * 6);
        println!("{count} at {deep}: {said:?}");
        assert_eq!((said.waves, said.lost), (3, false), "{count} at {deep}: {said:?}");
        assert!(said.lowest > 150, "{count} at {deep}: {said:?}");
        assert!(said.catch > 0 && world.supply.stores.count(Good::Catch) == said.catch, "{count} at {deep}: {said:?}");
        assert!(said.biogel > said.came as i32 / 2, "what they leave is gaffed: {said:?}");
        // Four have more of it than one, and more to do.
        assert!(said.steps < 60 * 150, "{count} at {deep}: {said:?}");
        assert_eq!(marlin(&world).rig.as_ref().expect("a deck").load, Load::Nothing);
    }
}

/// With nobody at the guns she goes down, and not in a moment.
#[test]
fn one_who_only_watches_loses_her() {
    let hands = [Hunter { member: 1, role: Role::Watch, deep: 60.0, winds: true, load: Load::Chum }];
    let (world, said) = hunt("fishing", &hands, 60 * 60 * 10);
    println!("{said:?}");
    assert!(said.lost && said.steps > 60 * 40, "{said:?}");
    assert_eq!(world.supply.lost_marlins, 1);
    assert_eq!(world.crew.get(1).at, At::Water, "whoever was aboard swims");
}

/// The deeper and the farther out the harder, and each wave more than the last.
#[test]
fn what_answers_goes_by_the_zone_and_the_depth() {
    let tuning = Tuning::default();
    let zones = [Zone::Reef, Zone::Flats, Zone::Kelp, Zone::Graveyard, Zone::BlueHole, Zone::Wall, Zone::Hollows, Zone::Vents, Zone::Trench];
    for zone in zones {
        let hits = |deep: f32, wave: u8| -> i32 { answers(zone, deep, wave).0.iter().map(|(kind, count)| tuning.life.breed(*kind).hp * *count as i32).sum() };
        for deep in [40.0, 150.0, 350.0] {
            assert!((0..2).all(|wave| hits(deep, wave) < hits(deep, wave + 1)), "{zone:?} at {deep}: {:?}", [0, 1, 2].map(|wave| hits(deep, wave)));
            assert!(answers(zone, deep, 0).0.iter().all(|(kind, _)| !kind.calm() && kind.hunts()));
        }
        assert!(hits(40.0, 2) < hits(150.0, 2) && hits(150.0, 2) < hits(350.0, 2), "{zone:?}");
        assert!(answers(zone, 40.0, 2).1 < answers(zone, 350.0, 2).1, "{zone:?}");
    }
}

/// She is bought on the second tier, comes down on open water, floats and is boarded
/// by the ladder of either side; and lost, she comes back for a quarter.
#[test]
fn she_is_bought_and_boarded() {
    let mut world = quiet("deck");
    world.supply.contracts.met = [ContractId::FirstClaim, ContractId::WorkingKit, ContractId::Footing, ContractId::DeeperLungs].into();
    world.supply.credits = 2000;
    assert!(world.supply.sells(Good::Marlin));
    let place = world.supply_place(1);
    let sea = world.clone();
    let World { supply, crew, rng, ids, tuning, tick, .. } = &mut world;
    let mut said = Vec::new();
    let mut asked = Asked { tick: *tick, rng, ids, tuning: &tuning.supply, events: &mut said };
    let open = |at: Vec2, room: f32| sea.clear_water(at, room);
    let order = Command::Order(Stock::of(&[(Good::Marlin, 1)]));
    assert_eq!(supply.act(1, &order, &mut crew.get_mut(1).kit, &place, &mut asked, &open), Ok(()));
    assert_eq!(world.supply.credits, 400);
    for _ in 0..60 * 90 {
        step(&mut world, &Input::NONE);
        if world.crafts.list.len() > 2 {
            break;
        }
    }
    let craft = marlin(&world).clone();
    assert!(!marlin::aground(craft.pos, craft.heading) && craft.pos.z == 0.0);
    for side in [-1.0, 1.0] {
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.vel) = (At::Water, craft.frame().to_world(vec3(-12.0, side * 26.0, -4.0)), Vec3::ZERO);
        assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: craft.id }));
        let (after, _) = played(world.clone(), "use wait:60");
        let diver = after.crew.get(1);
        assert_eq!(diver.at, At::Deck { craft: craft.id });
        assert!((diver.pos - vec3(-12.0, side * 10.0, DECK)).length() < 0.5, "{:?}", diver.pos);
    }
    world.supply.lost_marlins = 1;
    assert_eq!(world.supply.price(Good::Marlin), 400);
}

/// A member's hands bring them to every post from every other, over the deck and round
/// what stands on it.
#[test]
fn one_walks_to_every_post() {
    let mut world = quiet("fishing");
    marlin_mut(&mut world).hull.points = 300;
    for role in [Role::Gun(HARPOON), Role::Gun(BALL), Role::Helm, Role::Gun(BALL), Role::Gun(HARPOON), Role::Helm, Role::Gun(WINCH)] {
        let hand = Hunter { member: 1, role, deep: 0.0, winds: false, load: Load::Nothing };
        let there = (0..60 * 12).any(|_| {
            let input = hand.hand(&world);
            step(&mut world, &input);
            match (role, world.crew.get(1).at) {
                (Role::Helm, At::Helm { .. }) => true,
                (Role::Gun(gun), At::Mount { mount, .. }) => mount == gun,
                _ => false,
            }
        });
        assert!(there, "{role:?}: at {:?}", world.crew.get(1).pos);
    }
    // And the pump, held, mends her.
    let hand = Hunter { member: 1, role: Role::Mender(BALL), deep: 0.0, winds: false, load: Load::Nothing };
    for _ in 0..60 * 12 {
        let input = hand.hand(&world);
        step(&mut world, &input);
    }
    assert!(marlin(&world).hull.points > 340, "{}", marlin(&world).hull.points);
}

/// Each post is for one, and there are posts for four.
#[test]
fn a_post_is_for_one() {
    let mut world = at_post("fishing", HARPOON);
    let id = marlin(&world).id;
    world.step_players(&seats(2, |_| Input::NONE), &mut Vec::new());
    for (does, free) in [(Does::Mount(HARPOON), false), (Does::Mount(BALL), true), (Does::Mount(WINCH), true), (Does::Helm, true)] {
        let station = marlin::STATIONS.iter().find(|station| station.does == does).expect("she has it");
        let mate = world.crew.get_mut(2);
        (mate.at, mate.pos) = (At::Deck { craft: id }, station.to);
        assert_eq!(world.prompt(2).is_some(), free, "{does:?}: {:?} {:?}", world.prompt(2), world.crew.get(2));
    }
}

/// She sails as the TENDER does, faster, and neither the ground, the TENDER nor a
/// GRAMPUS is run through.
#[test]
fn she_sails_and_is_stopped() {
    let mut world = quiet("fishing");
    let id = marlin(&world).id;
    (world.crew.get_mut(1).at, world.crew.get_mut(1).pos) = (At::Helm { craft: id }, vec3(3.6, 0.0, DECK));
    let mut top: f32 = 0.0;
    for turn in 0..60 * 60 {
        // At the TENDER, and over whatever lies round her.
        let boat = marlin(&world);
        let to = world.crafts.home().pos - boat.pos;
        let turned = abyss::ways::wrapped(trig::atan2(to.y, to.x) - boat.heading) + trig::sin(turn as f32 * 0.002) * 1.2;
        let input = Input { up: turn % 900 < 800, down: turn % 900 >= 800, left: turned < -0.05, right: turned > 0.05, ..Input::NONE };
        step(&mut world, &input);
        top = top.max(marlin(&world).vel.length());
        let home = world.crafts.home();
        let middle = home.frame().to_local(marlin(&world).pos);
        assert!(middle.x < -100.0 || middle.x > 84.0 || middle.y.abs() > 30.0, "in the TENDER at {middle:?}");
    }
    assert!(top > 110.0 && top <= world.tuning.vessels.marlin.speed * 1.05, "{top}");
    world.step(&Input::NONE, &mut Vec::new());
}

/// What is let down calls only out of the TENDER's peace, lying still, deep enough, and
/// where nobody has just fished.
#[test]
fn a_call_is_heard_only_where_it_may_be() {
    let calling = |world: &World| marlin(world).rig.as_ref().expect("a deck").calls > 0;
    let mut world = at_post("fishing", WINCH);
    let gel = world.supply.stores.count(Good::Biogel);
    let (after, events) = played(world.clone(), "fire:2 wait:4 down:60 wait:10");
    assert!(calling(&after), "{events:?}");
    assert_eq!(after.supply.stores.count(Good::Biogel), gel - after.tuning.marlin.hunt.chum);
    assert!(events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Loaded { load: Load::Chum, .. }))));
    // Not on the way down, nor by the TENDER, nor under way.
    assert!(!calling(&played(world.clone(), "fire:2 wait:30").0));
    let mut near = after.clone();
    let home = near.crafts.home().pos;
    marlin_mut(&mut near).pos = home + vec3(0.0, 160.0, 0.0);
    step(&mut near, &Input::NONE);
    assert!(!calling(&near));
    let mut fast = after.clone();
    marlin_mut(&mut fast).vel = vec3(0.0, -90.0, 0.0);
    step(&mut fast, &Input::NONE);
    assert!(!calling(&fast));
    // Fished out, for a while and for a way round.
    world.hunt.fished.push((marlin(&world).pos.ground() + vec2(200.0, 0.0), world.tick));
    let (after, _) = played(world.clone(), "fire:2 wait:4 down:60 wait:10");
    assert!(!calling(&after));
    world.hunt.fished[0].0 = marlin(&world).pos.ground() + vec2(1000.0, 0.0);
    assert!(calling(&played(world.clone(), "fire:2 wait:4 down:60 wait:10").0));
    // With none in the stores there is none.
    world.supply.stores = Stock::new();
    let (after, _) = played(world, "fire:2 wait:4 down:60 wait:10");
    assert_eq!(marlin(&after).rig.as_ref().expect("a deck").load, Load::Nothing);
}

/// Nothing hunts her unless she calls: then what comes bites her, and only with crew
/// aboard.
#[test]
fn she_is_prey_only_while_she_calls() {
    let mut world = at_post("fishing", WINCH);
    let id = marlin(&world).id;
    loose(&mut world, Kind::Lancer, vec3(0.0, 120.0, -20.0));
    marlin_mut(&mut world).rig.as_mut().expect("a deck").prey = 0;
    let bitten = |world: &mut World| -> bool {
        (0..60 * 10).any(|_| step(world, &Input::NONE).iter().any(|event| matches!(event, Event::Bitten { who: Quarry::Craft(craft), .. } if *craft == id)))
    };
    assert!(!bitten(&mut world.clone()));
    marlin_mut(&mut world).rig.as_mut().expect("a deck").prey = 700;
    assert!(bitten(&mut world));
}

/// The harpoon goes home, its line holds what it struck and draws it in, and what is
/// too heavy for that tows her.
#[test]
fn the_harpoon_holds_what_it_strikes() {
    for (kind, heavy) in [(Kind::Coiler, false), (Kind::Maw, true)] {
        let mut world = at_post("fishing", HARPOON);
        let id = loose(&mut world, kind, vec3(210.0, 0.0, -14.0));
        world.life.creatures[0].hp = 40;
        let boat = marlin(&world).pos;
        let hand = Hunter { member: 1, role: Role::Gun(HARPOON), deep: 0.0, winds: false, load: Load::Nothing };
        let hooked = (0..60 * 6).any(|_| {
            let input = hand.hand(&world);
            step(&mut world, &input).iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Hooked { creature, .. }) if *creature == id))
        });
        assert!(hooked, "{kind:?}");
        let off = |world: &World| (world.life.creatures[0].pos - marlin(world).pos).ground().length();
        let (was, hp) = (off(&world), world.life.creatures[0].hp);
        assert!(hp < 40);
        for _ in 0..240 {
            step(&mut world, &Input::NONE.holding(MINE));
        }
        assert!(world.life.creatures[0].hp < hp, "the hook wears it down");
        let towed = (marlin(&world).pos - boat).length();
        if heavy {
            assert!(towed > 40.0, "{kind:?} tows her {towed}");
        } else {
            assert!(off(&world) < was - 40.0 && towed < 20.0, "{kind:?}: {was} to {}, she {towed}", off(&world));
        }
        // It holds for so long, and no longer.
        for _ in 0..world.tuning.marlin.hunt.line_holds {
            step(&mut world, &Input::NONE);
        }
        assert!(marlin(&world).rig.as_ref().expect("a deck").line.is_none());
    }
}

/// A repeater held down is soon too hot, and takes a while to cool.
#[test]
fn a_repeater_runs_hot() {
    let (world, events) = played(at_post("fishing", BALL), "fire:600");
    let shots = events.iter().filter(|event| matches!(event, Event::Hunt(HuntEvent::Shot { .. }))).count();
    assert!((20..46).contains(&shots), "{shots}");
    assert!(events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Hot { .. }))));
    let (world, _) = played(world, "wait:600");
    let gun = marlin(&world).rig.as_ref().expect("a deck").guns[usize::from(BALL)];
    assert!(!gun.shut && gun.heat == 0);
}

/// Who steers has the harpoon while nobody stands to it, and rolls the charges, which
/// burst by what is under her stern and are loaded again by the TENDER.
#[test]
fn who_steers_has_the_harpoon_and_the_charges() {
    let mut world = quiet("fishing");
    let id = marlin(&world).id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Helm { craft: id }, vec3(3.6, 0.0, DECK), 0.0);
    let racks = marlin(&world).torpedoes;
    for y in [-20.0, 0.0, 20.0] {
        loose(&mut world, Kind::Snapper, vec3(-90.0, y, -34.0));
    }
    let (mut after, events) = played(world.clone(), "mine:2 wait:90");
    assert!(events.iter().any(|event| matches!(event, Event::Exploded { .. })), "{events:?}");
    assert!(events.iter().filter(|event| matches!(event, Event::Killed { .. })).count() >= 2, "{events:?}");
    assert_eq!(marlin(&after).torpedoes, racks - 1);
    let home = after.crafts.home().frame().to_world(vec3(0.0, 90.0, 0.0));
    marlin_mut(&mut after).pos = home;
    let (after, _) = played(after, "wait:60");
    assert_eq!(marlin(&after).torpedoes, racks);
    let fired = |events: &[Event]| events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Shot { member: 1, .. })));
    assert!(fired(&played(world.clone(), "fire:4").1));
    // Not with a mate at it.
    world.step_players(&seats(2, |_| Input::NONE), &mut Vec::new());
    let mate = world.crew.get_mut(2);
    mate.at = At::Mount { craft: id, mount: HARPOON };
    let mut events = Vec::new();
    for _ in 0..4 {
        world.step_players(&seats(2, |n| if n == 0 { Input::NONE.holding(FIRE) } else { Input::NONE }), &mut events);
    }
    assert!(!fired(&events));
}

/// The big bait, a maw's, brings one thing up where the water is deep, and nothing
/// anywhere else.
#[test]
fn the_big_bait_brings_the_giant() {
    let mut world = at_post("giant", WINCH);
    let baits = world.supply.stores.count(Good::Bait);
    let (after, _) = played(world.clone(), "mine:2 wait:4 down:300");
    assert_eq!(after.supply.stores.count(Good::Bait), baits - 1);
    let rig = |world: &World| marlin(world).rig.clone().expect("a deck");
    assert!(rig(&after).load == Load::Bait && rig(&after).calls > 0, "{:?}", rig(&after));
    let (after, events) = played(after, "wait:1000");
    assert!(events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Answered { count: 1, .. }))), "{:?}", rig(&after));
    // Brought up again it goes back in the stores.
    let (after, _) = played(world.clone(), "mine:2 wait:4 down:60 wait:4 up:90 wait:4 mine:2 wait:2");
    assert_eq!((after.supply.stores.count(Good::Bait), rig(&after).load), (baits, Load::Nothing));
    // One a maw leaves is gaffed aboard.
    loose(&mut world, Kind::Maw, vec3(0.0, 100.0, -14.0));
    world.life.creatures[0].hp = 1;
    let id = marlin(&world).id;
    world.crew.get_mut(1).at = At::Mount { craft: id, mount: BALL };
    let hand = Hunter { member: 1, role: Role::Gun(BALL), deep: 0.0, winds: false, load: Load::Nothing };
    for _ in 0..60 * 8 {
        let input = hand.hand(&world);
        step(&mut world, &input);
    }
    assert_eq!(world.supply.stores.count(Good::Bait), baits + 1);
}

/// A save keeps her, what is on her hook, and who was at her guns, beside them.
#[test]
fn a_save_keeps_her_and_her_crew() {
    let (mut world, _) = played(at_post("giant", WINCH), "mine:2 wait:4 down:200");
    marlin_mut(&mut world).hull.points = 222;
    let id = marlin(&world).id;
    let gun = &MOUNTS[usize::from(BALL)];
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Mount { craft: id, mount: BALL }, gun.feet(gun.faces));
    let mut again = World::load(3, Tuning::default(), &world.save().expect("a save")).expect("it loads");
    let (was, now) = (marlin(&world), marlin(&again));
    assert_eq!((was.pos, was.heading, was.hull.points, was.torpedoes), (now.pos, now.heading, now.hull.points, now.torpedoes));
    let rig = now.rig.as_ref().expect("a deck");
    assert_eq!((rig.load, rig.out), (Load::Bait, 0.0));
    let craft = now.id;
    step(&mut again, &Input::NONE);
    let diver = again.crew.get(1);
    assert_eq!(diver.at, At::Deck { craft });
    assert!((diver.pos - marlin::STATIONS.iter().find(|station| station.does == Does::Mount(BALL)).expect("it").to).length() < 1.0);
}

/// At each of her posts any run of buttons leaves a world that is whole, saves and
/// plays again the same.
#[test]
fn her_posts_hold_against_any_hands() {
    for mount in [HARPOON, BALL, WINCH] {
        let mut world = at_post("fishing", mount);
        for side in [-90.0, 90.0] {
            loose(&mut world, Kind::Lancer, vec3(30.0, side, -20.0));
        }
        let script = "fire~-3,1:30 mine~4,0:20 down:40 fire~8,2:20 up:20 use:3 wait:20 up:30 use:3 fire~-6,0:20 use:3 left:30 mine:6 wait:40";
        played(world, script);
    }
}

/// She keeps out of a small sub, which goes under her keel and not through her.
#[test]
fn a_small_sub_goes_under_her_and_not_through() {
    let mut world = quiet("fishing");
    let frame = marlin(&world).frame();
    let sub = world.add_craft(CraftKind::Pike, frame.to_world(vec3(0.0, 90.0, 0.0)), marlin(&world).heading - FRAC_PI_2);
    (world.crew.get_mut(1).at, world.crew.get_mut(1).pos) = (At::Helm { craft: sub }, Vec3::ZERO);
    for _ in 0..240 {
        step(&mut world, &Input { up: true, ..Input::NONE });
    }
    let own: &Craft = world.crafts.get(sub).expect("the sub");
    let at = marlin(&world).frame().to_local(own.pos);
    assert!(at.y > 18.0, "it is held off her side: {at:?}");
}

/// Both barrels of her deck point where the gunner looks, within the way they turn.
#[test]
fn a_gun_points_where_its_gunner_looks() {
    for mount in [HARPOON, BALL] {
        let world = at_post("fishing", mount);
        let (after, events) = played(world, "~40,20 wait:30 fire:3 wait:1");
        let gun = marlin(&after).rig.as_ref().expect("a deck").guns[usize::from(mount)];
        let diver = after.crew.get(1);
        assert!(abyss::ways::wrapped(gun.aim.0 - diver.heading).abs() < 0.12, "{gun:?} {}", diver.heading);
        assert!(events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Shot { .. }))));
        // As far round as it goes and no farther.
        let (after, _) = played(after, "~400,0 wait:5 ~400,0 wait:5 ~400,0 wait:5 ~400,0 wait:5 ~400,0 wait:5");
        let off = abyss::ways::wrapped(after.crew.get(1).heading - MOUNTS[usize::from(mount)].faces).abs();
        assert!(off <= MOUNTS[usize::from(mount)].arc + 1e-3 && off < PI);
    }
}

/// A maw's heart on the hook brings the giant squid up, which takes hold of her by the
/// side, over the water's edge where her guns reach it. A crew that shoots beats it off
/// and in the end kills it, and is paid; and then nothing answers till another comes.
#[test]
fn the_giant_squid_is_fought_from_her_deck() {
    for count in [1, 2, 4] {
        let hands = crew(count, 170.0, Load::Bait);
        let mut world = quiet("giant");
        let id = marlin(&world).id;
        world.step_players(&seats(hands.len(), |_| Input::NONE), &mut Vec::new());
        for hand in &hands {
            let diver = world.crew.get_mut(hand.member);
            (diver.at, diver.pos) = (At::Deck { craft: id }, vec3(-34.0, f32::from(hand.member) * 3.0 - 6.0, DECK));
        }
        let credits = world.supply.credits;
        let (mut seized, mut inks, mut lowest, mut bites, mut dead) = (Vec::new(), Vec::new(), i32::MAX, 0, None);
        for step in 0..60 * 60 * 8 {
            let mut events = Vec::new();
            world.step_players(&seats(hands.len(), |n| hands[n].hand(&world)), &mut events);
            world.check_invariants().unwrap_or_else(|problem| panic!("step {step}: {problem}"));
            for event in &events {
                match event {
                    Event::Leviathan { does: Did::Seizes, who: Some(Quarry::Craft(held)), .. } if *held == id => seized.push(step),
                    Event::Leviathan { does: Did::Inks, .. } => inks.push(step),
                    Event::Leviathan { does: Did::Dies, .. } => dead = Some(step),
                    Event::Bitten { who: Quarry::Craft(held), .. } if *held == id => bites += 1,
                    Event::CraftLost { .. } => panic!("{count}: lost at {step}, seized {seized:?}, inks {inks:?}, squid {:?}", world.life.elder(Kind::Squid)),
                    _ => {}
                }
            }
            lowest = lowest.min(marlin(&world).hull.points);
            if dead.is_some_and(|dead| step > dead + 600) {
                break;
            }
        }
        println!("{count}: seized {seized:?}, inks {inks:?}, dead {dead:?}, lowest {lowest}, bites {bites}, {:?}", world.life.elder(Kind::Squid));
        assert!(!seized.is_empty() && dead.is_some(), "{count}");
        assert!(world.supply.credits >= credits + world.tuning.life.leviathan.squid);
        assert!(world.supply.stores.count(Good::Core) >= world.tuning.life.leviathan.cores, "what it leaves is gaffed");
        // Nothing more answers a heart.
        world.supply.stores.add(Good::Bait, 1);
        let rig = marlin_mut(&mut world).rig.as_mut().expect("a deck");
        (rig.load, rig.out, rig.waves) = (Load::Bait, 170.0, 0);
        assert!(world.call_heard(marlin(&world)).is_err());
    }
}

/// Member 1 in the ball under her, as it lies when somebody has just climbed in.
fn in_the_ball(start: &str) -> World {
    let mut world = at_post(start, BALL);
    world.crew.get_mut(1).heading = 0.0;
    world
}

fn drop(world: &World) -> f32 {
    marlin(world).rig.as_ref().expect("a deck").drop
}

/// The ball goes down with whoever climbs in, turns all round and to right under her,
/// and is drawn up behind them. The eye in it is in the water, and never in her hull.
#[test]
fn the_ball_is_let_down_and_looks_all_round() {
    let mut world = quiet("fishing");
    let hand = Hunter { member: 1, role: Role::Gun(BALL), deep: 0.0, winds: false, load: Load::Nothing };
    for _ in 0..60 * 8 {
        let input = hand.hand(&world);
        step(&mut world, &input);
        if let Some((eye, _)) = world.deck_sight(1) {
            let at = marlin(&world).pose(world.tick).to_local(eye);
            assert!(at.z < -11.0 && eye.z < -4.0 && !abyss::seabed::solid(eye, 1.0), "{at:?}");
        }
    }
    assert_eq!(drop(&world), marlin::BALL_DOWN);
    let ahead = |world: &World| world.deck_sight(1).expect("they see by it").1;
    let turns = [0, 1, 2, 3].map(|_| {
        for _ in 0..12 {
            step(&mut world, &Input { look: (55, 0), ..Input::NONE });
        }
        abyss::ways::heading_tilt(ahead(&world)).0
    });
    assert!(turns.windows(2).all(|pair| abyss::ways::wrapped(pair[1] - pair[0]).abs() > 0.5), "it turns on: {turns:?}");
    for _ in 0..40 {
        step(&mut world, &Input { look: (0, 60), ..Input::NONE });
    }
    assert!(ahead(&world).z < -0.96, "right down under her: {:?}", ahead(&world));
    let (after, _) = played(world, "use:3 wait:90");
    assert!(matches!(after.crew.get(1).at, At::Deck { .. }) && drop(&after) == 0.0);
}

/// Over a shoal the ball is drawn up before it touches, wherever she is driven, and does
/// not shoot from there.
#[test]
fn a_shoal_draws_the_ball_up() {
    let mut world = in_the_ball("fishing");
    let (mut up, mut down) = (0, 0);
    for turn in 0..60 * 150 {
        // Round and round in to the shallow water west of the cay, and off its beach.
        let boat = marlin(&world);
        let to = (abyss::heights::CAY + vec2(-215.0, -90.0)).at_height(0.0) - boat.pos;
        let turned = abyss::ways::wrapped(trig::atan2(to.y, to.x) - boat.heading) + trig::sin(turn as f32 * 0.003) * 1.3;
        let input = Input { up: turn % 900 < 820, down: turn % 900 >= 820, left: turned < -0.05, right: turned > 0.05, ..Input::NONE };
        step(&mut world, &input);
        let boat = marlin(&world);
        let ball = boat.frame().to_world(marlin::ball_at(drop(&world)));
        if drop(&world) > 1.0 {
            assert!(!abyss::seabed::solid(ball, marlin::BALL_ROUND - 1.0), "step {turn}: the ball is in the ground at {ball:?}, {} down", drop(&world));
        }
        if drop(&world) < marlin::BALL_DOWN * 0.3 { up += 1 } else if drop(&world) == marlin::BALL_DOWN { down += 1 }
    }
    println!("up {up}, down {down}");
    assert!(up > 100 && down > 1000, "it went both ways: {up} up, {down} down");
    // Drawn up it is of no use.
    marlin_mut(&mut world).rig.as_mut().expect("a deck").drop = 0.0;
    let events = step(&mut world, &Input::NONE.holding(FIRE));
    assert!(!events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Shot { .. }))));
}

/// Whoever is in the ball creeps her along while nobody steers, and a mate at the helm
/// has her to themself.
#[test]
fn one_in_the_ball_steers_her_while_nobody_else_does() {
    let mut world = in_the_ball("fishing");
    let id = marlin(&world).id;
    world.step_players(&seats(2, |_| Input::NONE), &mut Vec::new());
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos) = (At::Deck { craft: id }, vec3(-34.0, 0.0, DECK));
    let gone = |world: &World, helm: bool| {
        let mut world = world.clone();
        if helm {
            (world.crew.get_mut(2).at, world.crew.get_mut(2).pos) = (At::Helm { craft: id }, vec3(3.6, 0.0, DECK));
        }
        let from = marlin(&world).pos;
        for _ in 0..240 {
            world.step_players(&seats(2, |n| if n == 0 { Input { up: true, ..Input::NONE } } else { Input::NONE }), &mut Vec::new());
        }
        ((marlin(&world).pos - from).length(), marlin(&world).vel.length())
    };
    let (far, speed) = gone(&world, false);
    let most = world.tuning.vessels.marlin.speed;
    assert!(far > 100.0 && speed > most * 0.4 && speed <= most * 0.51, "{far} at {speed}");
    assert!(gone(&world, true).0 < 5.0, "the helm has nothing pressed");
}

/// Tubes on the ball are loaded out of the stores by the TENDER, beside her depth charges,
/// fire where the gunner looks and after what hunts, and are kept; with sulfur warheads
/// they burst wider. With none fitted there is nothing to fire.
#[test]
fn tubes_give_the_ball_torpedoes() {
    let mut world = in_the_ball("fishing");
    let id = marlin(&world).id;
    world.crew.get_mut(1).tilt = 0.1;
    let (bare, events) = played(world.clone(), "wait:60 mine:3 wait:2");
    assert!(!events.iter().any(|event| matches!(event, Event::Fired { .. })) && bare.torpedo_would_track(1).is_none());
    // Fitted, and empty till she has been by the TENDER.
    let craft = marlin_mut(&mut world);
    craft.fits.put(3, Fitting::Tubes).expect("they go in a weapon slot of hers");
    assert_eq!(craft.fits.put(4, Fitting::Tubes), Err(NoFit::Already));
    let (dry, events) = played(world.clone(), "wait:60 mine:3 wait:2");
    assert!(events.iter().any(|event| matches!(event, Event::Dry { member: 1, .. })), "{events:?}");
    let racks = marlin(&dry).stats(&dry.tuning);
    assert_eq!((racks.torpedoes, racks.tubes), (world.tuning.vessels.marlin.torpedoes, 6));
    let mut by = dry;
    marlin_mut(&mut by).pos = by.crafts.home().frame().to_world(vec3(0.0, 90.0, 0.0));
    marlin_mut(&mut by).torpedoes = 5;
    let stored = by.supply.stores.count(Good::Torpedo);
    let (by, _) = played(by, "wait:900");
    let tubes = |world: &World| marlin(world).rig.as_ref().expect("a deck").tubes;
    assert_eq!((marlin(&by).torpedoes, tubes(&by)), (racks.torpedoes, 6));
    assert_eq!(by.supply.stores.count(Good::Torpedo), stored - 3 - 6);
    let again = World::load(3, Tuning::default(), &by.save().expect("a save")).expect("it loads");
    assert_eq!(tubes(&again), 6);
    // At something that hunts, a little off the cross.
    for (sulfur, shot) in [(false, Shot::Torpedo), (true, Shot::Sulfur)] {
        let mut world = world.clone();
        let craft = marlin_mut(&mut world);
        craft.rig.as_mut().expect("a deck").tubes = 6;
        if sulfur {
            craft.fits.put(4, Fitting::Warheads).expect("they go in the other");
        }
        for _ in 0..60 {
            step(&mut world, &Input::NONE);
        }
        let prey = loose(&mut world, Kind::Maw, vec3(170.0, 25.0, -50.0));
        assert_eq!(world.torpedo_would_track(1).map(|creature| creature.id), Some(prey));
        let hp = world.life.creatures[0].hp;
        let mut events = Vec::new();
        for turn in 0..90 {
            world.life.creatures[0].bite_wait = 60;
            events.extend(step(&mut world, &if turn < 3 { Input::NONE.holding(MINE) } else { Input::NONE }));
        }
        assert!(events.iter().any(|event| matches!(event, Event::Fired { shot: fired, member: 1, .. } if *fired == shot)), "{events:?}");
        assert!(events.iter().any(|event| matches!(event, Event::Exploded { .. })), "{shot:?}");
        assert!(world.life.creatures.iter().find(|creature| creature.id == prey).is_none_or(|creature| creature.hp < hp), "{shot:?} strikes it");
        assert_eq!(tubes(&world), 5);
        assert_eq!(world.crafts.get(id).expect("her").torpedoes, racks.torpedoes, "her charges are where they were");
    }
}

/// What a new crew is told to do is not written across the ball's glass, and is there
/// again for one who climbs out.
#[test]
fn no_lesson_lies_across_the_glass_of_the_ball() {
    let told = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        format!("{d:?}").contains("\"lesson\"")
    };
    let mut world = World::new(1, Tuning { start: "ball".into(), ..Tuning::default() });
    for _ in 0..30 {
        step(&mut world, &Input::NONE);
    }
    assert!(!told(&world));
    step(&mut world, &Input::NONE.holding(abyss::USE));
    assert!(matches!(world.crew.get(1).at, At::Deck { .. }) && told(&world));
}
