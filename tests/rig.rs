//! What a suit bay fits to a suit: the room it is in, how many a suit holds, what
//! each attachment does and does not, and that a save and a match keep them.

use abyss::base::parts::Part;
use abyss::crew::At;
use abyss::life::Kind;
use abyss::seabed::{Ore, floor_height};
use abyss::supply::goods::{Class, Good};
use abyss::supply::rig::{self, Mount};
use abyss::supply::screens::{Page, fit_row};
use abyss::supply::stock::Stock;
use abyss::supply::{Command, SupplyEvent};
use abyss::{BOOST, Event, PING, Tuning, World};
use engine::prelude::*;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

/// A diver in open water near where `fitted` starts, with these on and nothing
/// alive about.
fn wearing(goods: &[Good]) -> World {
    let mut world = started("fitted");
    world.life.creatures.clear();
    world.crew.get_mut(1).kit.rig.on = goods.to_vec();
    world
}

fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    if let Err(problem) = world.check_invariants() {
        panic!("{problem}");
    }
    events
}

fn holding(acts: &[Act]) -> Input {
    acts.iter().fold(Input::NONE, |input, act| input.holding(*act))
}

fn supply(events: &[Event]) -> impl Iterator<Item = &SupplyEvent> {
    events.iter().filter_map(|event| match event {
        Event::Supply { what, .. } => Some(what),
        _ => None,
    })
}

fn ahead() -> Input {
    Input { up: true, ..Input::NONE }
}

#[test]
fn every_attachment_has_a_place_and_can_be_made_at_a_bay_alone() {
    let all: Vec<Good> = rig::attachments().collect();
    let listed: Vec<Good> = Good::all().filter(|good| good.class() == Class::Attachment).collect();
    assert_eq!(all, listed, "the list of goods has them in the order of their places");
    for good in all {
        assert!(Mount::of(good).is_some());
        assert_eq!((good.about().price, good.bulk()), (0, 0), "{good:?} is not sold, and lies in the stores");
        let world = started("shop");
        assert!(!abyss::supply::screens::listed_recipes(&world.supply, None).contains(&good), "{good:?} is on a workshop's page");
    }
}

#[test]
fn a_better_suit_holds_more_and_a_place_holds_one() {
    let mut world = started("suits");
    // Up to the rig, and on it.
    assert!(world.crew.get(1).kit.screen.page.is_none());
    step(&mut world, holding(&[abyss::USE]));
    assert_eq!(world.crew.get(1).kit.screen.page, Some(Page::Rig));
    assert!(world.supply_place(1).suits);
    let press = |world: &mut World, good: Good| {
        let place = rig::attachments().position(|on| on == good).expect("a row");
        world.crew.get_mut(1).kit.screen.cursor = fit_row(place).center();
        let events = step(world, Input { a: true, ..Input::NONE });
        step(world, Input::NONE);
        events
    };
    let garnets = world.supply.stores.count(Good::Garnet);
    let events = press(&mut world, Good::Headlamp);
    assert!(supply(&events).any(|e| *e == SupplyEvent::Fitted { by: 1, good: Good::Headlamp }));
    assert_eq!(world.supply.stores.count(Good::Garnet), garnets - 2, "it is made of what is in the stores");
    press(&mut world, Good::ShoulderGun);
    press(&mut world, Good::Booster);
    let on = |world: &World| world.crew.get(1).kit.rig.on.clone();
    assert_eq!(on(&world), [Good::Headlamp, Good::ShoulderGun, Good::Booster]);
    // A thermal suit holds three, on whatever places.
    press(&mut world, Good::Magnet);
    assert_eq!(on(&world).len(), 3, "a fourth went on");
    assert!(world.crew.get(1).kit.screen.said.as_ref().is_some_and(|said| !said.good));
    // The other for the same place goes in its stead, and the first in the stores.
    press(&mut world, Good::EchoMask);
    assert_eq!(on(&world), [Good::ShoulderGun, Good::Booster, Good::EchoMask]);
    assert_eq!(world.supply.stores.count(Good::Headlamp), 1);
    // Pressed again it comes off, and back it goes from the stores.
    press(&mut world, Good::EchoMask);
    assert_eq!(on(&world).len(), 2);
    let garnets = world.supply.stores.count(Good::Garnet);
    press(&mut world, Good::Headlamp);
    assert_eq!((world.supply.stores.count(Good::Headlamp), world.supply.stores.count(Good::Garnet)), (0, garnets));

    // A lesser suit leaves the last fitted idle, and it is not lost.
    let tuning = world.tuning.supply.clone();
    let kit = &mut world.crew.get_mut(1).kit;
    kit.worn.wear(Good::RibbedSuit);
    assert_eq!(kit.working(&tuning), [Good::ShoulderGun, Good::Booster]);
    assert_eq!(kit.rig.on.len(), 3);
    kit.worn.take_off(abyss::supply::gear::Slot::Suit);
    assert_eq!(kit.working(&tuning).len(), 1);
}

#[test]
fn nothing_is_fitted_away_from_a_bay_or_without_power() {
    let mut world = started("shop");
    world.supply.stores.add(Good::Headlamp, 1);
    let place = world.supply_place(1);
    assert!(!place.suits);
    let mut events = Vec::new();
    let (mut rng, mut ids, tuning) = (Rng::new(1), Ids::new(), world.tuning.supply.clone());
    let mut asked = abyss::supply::Asked { tick: 0, rng: &mut rng, ids: &mut ids, tuning: &tuning, events: &mut events };
    let mut kit = world.crew.get(1).kit.clone();
    let done = world.supply.act(1, &Command::Fit(Good::Headlamp), &mut kit, &place, &mut asked, &|_, _| true);
    assert!(done.is_err() && kit.rig.on.is_empty());

    let mut world = started("suits");
    let id = world.crafts.bases[0].id;
    world.crafts.bases[0].pieces.retain(|piece| piece.part != Part::Turbine);
    world.tuning.base.makes = 0.0;
    world.crafts.hull_mut(id).expect("the base").power = 0.0;
    step(&mut world, Input::NONE);
    step(&mut world, holding(&[abyss::USE]));
    let kit = &world.crew.get(1).kit;
    assert!(kit.screen.page.is_none(), "it opened with no power");
    assert!(kit.notes.iter().any(|note| note.text.contains("no power")));
}

#[test]
fn two_do_not_stand_on_one_rig() {
    let mut world = started("suits");
    let (here, at) = (world.crew.get(1).pos, world.crew.get(1).at);
    let still = Input::NONE;
    world.step_players(&[still, Input { up: true, ..still }], &mut Vec::new());
    let mate = world.crew.get_mut(2);
    (mate.pos, mate.at, mate.heading) = (here - vec3(3.0, 0.0, 0.0), at, 0.7);
    world.step_players(&[holding(&[abyss::USE]), still], &mut Vec::new());
    assert_eq!(world.crew.get(1).kit.screen.page, Some(Page::Rig));
    assert_eq!(world.prompt(2), None, "the second is offered a rig that is taken");
}

#[test]
fn a_booster_pushes_hard_for_a_moment_and_then_waits() {
    let far = |goods: &[Good], steps: u32| {
        let mut world = wearing(goods);
        // Up into open water, where nothing is in the way.
        world.crew.get_mut(1).pos.z = floor_height(world.crew.get(1).pos.x, world.crew.get(1).pos.y) + 45.0;
        world.crew.get_mut(1).pos.z = world.crew.get(1).pos.z.min(-6.0);
        world.crew.get_mut(1).tilt = 0.0;
        for _ in 0..60 {
            step(&mut world, ahead());
        }
        let from = world.crew.get(1).pos;
        let mut pushes = 0;
        for at in 0..steps {
            let boost = if at % 2 == 0 { holding(&[BOOST]).actions } else { 0 };
            let events = step(&mut world, Input { up: true, actions: boost, ..Input::NONE });
            pushes += supply(&events).filter(|e| matches!(e, SupplyEvent::Boosted { .. })).count();
        }
        ((world.crew.get(1).pos - from).length(), pushes)
    };
    let (swum, none) = far(&[], 60);
    let (pushed, once) = far(&[Good::Booster], 60);
    println!("in a second: {swum:.0} units swum, {pushed:.0} with a booster");
    assert_eq!((none, once), (0, 1));
    assert!(pushed > swum + 45.0 && pushed < swum + 110.0, "{swum} and {pushed}");
    // Pressed all the time it goes once in 8 seconds.
    assert_eq!(far(&[Good::Booster], 470).1, 1);
    assert_eq!(far(&[Good::Booster], 490).1, 2);
}

/// Steps till a creature of a kind loose beside a diver is dead, by the gun alone.
fn shot_down(kind: Kind, goods: &[Good], most: u32) -> Option<u32> {
    let mut world = wearing(goods);
    let at = world.crew.get(1).pos + vec3(0.0, 0.0, 6.0);
    let tuning = world.tuning.life.clone();
    let id = world.life.loose(&mut world.ids, &tuning, kind, at + vec3(60.0, 0.0, 8.0));
    for n in 0..most {
        for creature in &mut world.life.creatures {
            creature.mood = abyss::life::Mood::Hunt;
            // Held where it is, so that it is the gun that is timed.
            creature.pos = at + vec3(60.0, 0.0, 8.0);
        }
        world.crew.get_mut(1).health = 100;
        step(&mut world, Input::NONE);
        world.life.creatures.retain(|creature| creature.id == id);
        if world.life.creatures.is_empty() {
            return Some(n);
        }
    }
    None
}

#[test]
fn a_shoulder_gun_helps_and_wins_no_great_fight() {
    assert_eq!(shot_down(Kind::Snapper, &[], 300), None);
    let small = shot_down(Kind::Snapper, &[Good::ShoulderGun], 600).expect("a snapper is shot down");
    println!("a snapper lasts {small} steps before the gun");
    assert!((60..200).contains(&small));
    // The old one of the trench takes more than a minute and a half of it.
    assert_eq!(shot_down(Kind::Warden, &[Good::ShoulderGun], 5400), None);
}

#[test]
fn a_shoulder_gun_shoots_nothing_that_does_not_hunt() {
    let mut world = wearing(&[Good::ShoulderGun]);
    let at = world.crew.get(1).pos;
    let tuning = world.tuning.life.clone();
    for (n, kind) in [Kind::Turtle, Kind::Skate, Kind::Drifter].into_iter().enumerate() {
        world.life.loose(&mut world.ids, &tuning, kind, at + vec3(40.0, n as f32 * 20.0 - 20.0, 14.0));
    }
    for _ in 0..200 {
        let events = step(&mut world, Input::NONE);
        assert!(!supply(&events).any(|e| matches!(e, SupplyEvent::Shot { .. })));
    }
}

/// Bites till so many steps have gone, of a snapper that starts beside a diver, and
/// the jolts that came back.
fn bitten(goods: &[Good], steps: u32) -> (usize, usize) {
    let mut world = wearing(goods);
    let at = world.crew.get(1).pos;
    let tuning = world.tuning.life.clone();
    world.life.loose(&mut world.ids, &tuning, Kind::Lancer, at + vec3(30.0, 0.0, 12.0));
    world.life.alert(at, 400.0);
    let (mut bites, mut jolts) = (0, 0);
    for _ in 0..steps {
        world.crew.get_mut(1).health = 100;
        let events = step(&mut world, Input::NONE);
        bites += events.iter().filter(|e| matches!(e, Event::Bitten { .. })).count();
        jolts += supply(&events).filter(|e| matches!(e, SupplyEvent::Jolted { .. })).count();
    }
    (bites, jolts)
}

#[test]
fn a_jolt_coil_strikes_back_once_and_then_fills() {
    let (bites, jolts) = bitten(&[Good::JoltCoil], 1400);
    println!("{bites} bites and {jolts} jolts in 1400 steps");
    assert!(bites >= 1, "nothing bit");
    assert_eq!(jolts, 1);
    assert_eq!(bitten(&[], 600).1, 0);
}

#[test]
fn a_spare_lung_gives_thirty_seconds_and_fills_again() {
    let lasts = |goods: &[Good]| {
        let mut world = wearing(goods);
        let diver = world.crew.get_mut(1);
        diver.pos.z = diver.pos.z.min(-12.0);
        diver.air = 60;
        diver.kit.rig.spare = 1800;
        diver.kit.pack = Stock::new();
        for n in 0..4000 {
            step(&mut world, Input::NONE);
            if world.crew.get(1).air == 0 {
                return n;
            }
        }
        4000
    };
    let (bare, spare) = (lasts(&[]), lasts(&[Good::SpareLung]));
    assert!((55..65).contains(&bare), "{bare}");
    assert!((bare + 1780..bare + 1820).contains(&spare), "{spare} steps with it, {bare} without");

    // Aboard it fills in some ten seconds.
    let mut world = started("deck");
    world.crew.get_mut(1).kit.rig.on = vec![Good::SpareLung];
    for _ in 0..610 {
        step(&mut world, Input::NONE);
    }
    assert_eq!(world.crew.get(1).kit.spare(&world.tuning.supply), 1800);
}

#[test]
fn a_flask_is_kept_till_the_spare_lung_is_empty() {
    let mut world = wearing(&[Good::SpareLung]);
    let diver = world.crew.get_mut(1);
    diver.pos.z = diver.pos.z.min(-12.0);
    diver.air = 2;
    diver.kit.rig.spare = 40;
    diver.kit.pack = Stock::of(&[(Good::AirFlask, 1)]);
    for n in 0..60 {
        step(&mut world, Input::NONE);
        let diver = world.crew.get(1);
        if diver.kit.rig.spare > 0 {
            assert_eq!(diver.kit.pack.count(Good::AirFlask), 1, "step {n}");
        }
    }
    let diver = world.crew.get(1);
    assert_eq!(diver.kit.pack.count(Good::AirFlask), 0);
    assert!(diver.air > 1000);
}

#[test]
fn a_magnet_brings_what_floats_and_lifts_what_lies_loose() {
    let gathers = |goods: &[Good]| {
        let mut world = wearing(goods);
        // Beside something loose on the floor, out of a hand's reach.
        let at = world.crew.get(1).pos;
        let loose = (world.mining.near(at.ground(), 900.0))
            .find(|node| !node.is_cut() && node.ore() != Ore::Kelp && node.heart().z < -30.0)
            .expect("something lies about");
        let diver = world.crew.get_mut(1);
        diver.pos = loose.heart() + vec3(0.0, 0.0, 38.0);
        diver.kit.pack = Stock::new();
        world.supply.hands.leave(&mut world.ids, loose.heart() + vec3(50.0, 0.0, 40.0), Stock::of(&[(Good::Biogel, 2)]), world.tick, false);
        for _ in 0..150 {
            step(&mut world, Input::NONE);
        }
        let pack = &world.crew.get(1).kit.pack;
        (pack.count(Good::Biogel), pack.count(Good::of_ore(loose.ore())))
    };
    assert_eq!(gathers(&[]), (0, 0));
    let (gel, ore) = gathers(&[Good::Magnet]);
    assert_eq!(gel, 2);
    assert!(ore > 0, "what lay loose stayed");
}

#[test]
fn a_magnet_leaves_all_be_with_a_full_pack() {
    let mut world = wearing(&[Good::Magnet]);
    let room = world.crew.get(1).kit.room(&world.tuning.supply);
    world.crew.get_mut(1).kit.pack.add(Good::Scrap, room);
    let touched = world.mining.touched.len();
    let at = world.crew.get(1).pos + vec3(50.0, 0.0, 10.0);
    world.supply.hands.leave(&mut world.ids, at, Stock::of(&[(Good::Biogel, 2)]), world.tick, false);
    for _ in 0..100 {
        step(&mut world, Input::NONE);
    }
    assert_eq!(world.mining.touched.len(), touched);
    assert!((world.supply.hands.loot[0].at.ground() - at.ground()).length() < 0.1);
}

#[test]
fn a_muffler_halves_how_far_tools_are_heard() {
    // A snapper that roams so far off hears a bolt gun, or not.
    let hears = |goods: &[Good], off: f32| {
        let mut world = wearing(goods);
        let at = world.crew.get(1).pos;
        let tuning = world.tuning.life.clone();
        world.life.loose(&mut world.ids, &tuning, Kind::Snapper, at + vec3(off, 0.0, 10.0));
        world.life.calm();
        // It sees nobody: only the noise may wake it.
        world.tuning.life.snapper.sight = 0.0;
        step(&mut world, holding(&[abyss::FIRE]));
        world.life.hunters() > 0
    };
    assert!(hears(&[], 45.0));
    assert!(!hears(&[Good::Muffler], 45.0));
    assert!(hears(&[Good::Muffler], 20.0));
}

#[test]
fn an_echo_mask_pings_once_in_ten_seconds() {
    let mut world = wearing(&[Good::EchoMask]);
    let mut pings = 0;
    for at in 0..700 {
        let events = step(&mut world, if at % 2 == 0 { holding(&[PING]) } else { Input::NONE });
        pings += supply(&events).filter(|e| matches!(e, SupplyEvent::Echoed { .. })).count();
    }
    assert_eq!(pings, 2);
    let mut world = wearing(&[]);
    step(&mut world, holding(&[PING]));
    assert!(world.crew.get(1).kit.rig.ping.is_none());
}

#[test]
fn an_echo_mask_has_its_button_first_and_then_it_picks_what_to_throw() {
    let mut world = wearing(&[Good::EchoMask]);
    let pack = &mut world.crew.get_mut(1).kit.pack;
    pack.add(Good::NoiseMaker, 1);
    pack.add(Good::Tnt, 1);
    let first = world.in_throwing_hand(1).expect("something to throw").0;
    let press = |world: &mut World| {
        step(world, holding(&[PING]));
        step(world, Input::NONE);
        world.in_throwing_hand(1).expect("something to throw").0
    };
    assert!(world.listens(1));
    assert_eq!(press(&mut world), first);
    assert!(world.crew.get(1).kit.rig.ping.is_some() && !world.listens(1));
    assert_ne!(press(&mut world), first);
}

#[test]
fn a_headlamp_lights_with_no_lamp_and_reaches_further_with_one() {
    let mut world = wearing(&[Good::Headlamp]);
    let tuning = world.tuning.supply.clone();
    let kit = &mut world.crew.get_mut(1).kit;
    let both = kit.lit(&tuning);
    kit.worn.take_off(abyss::supply::gear::Slot::Lamp);
    let head = kit.lit(&tuning);
    kit.rig.on.clear();
    assert_eq!(kit.lit(&tuning), 0.0);
    assert!(head >= tuning.gear.lamp[1] && both > head);
}

#[test]
fn what_is_fitted_is_kept_in_a_save_and_an_old_save_has_none() {
    let mut world = started("suits");
    let kit = &mut world.crew.get_mut(1).kit;
    kit.rig.on = vec![Good::Booster, Good::JoltCoil];
    kit.rig.boost_wait = 200;
    world.supply.stores.add(Good::Magnet, 1);
    kit.rig.spare = 0;
    let save = world.save().expect("a save");
    let back = World::load(9, Tuning::default(), &save).expect("it loads");
    let rig = &back.crew.get(1).kit.rig;
    assert_eq!(rig.on, [Good::Booster, Good::JoltCoil]);
    assert_eq!(rig.boost_wait, 0, "waits are not kept");
    assert_eq!(back.supply.stores.count(Good::Magnet), world.supply.stores.count(Good::Magnet));
    assert!(back.crafts.bases[0].has(Part::SuitBay));

    // One from before there were bays says nothing of them.
    let mut old: serde_json::Value = serde_json::from_str(save.json()).expect("JSON");
    let mut gone = 0;
    fn without(value: &mut serde_json::Value, gone: &mut u32) {
        match value {
            serde_json::Value::Object(map) => {
                *gone += u32::from(map.remove("rig").is_some());
                map.values_mut().for_each(|value| without(value, gone));
            }
            serde_json::Value::Array(list) => list.iter_mut().for_each(|value| without(value, gone)),
            _ => {}
        }
    }
    without(&mut old, &mut gone);
    assert!(gone > 0, "nothing of it is in a save");
    let old: Save = serde_json::from_value(old).expect("a save");
    let back = World::load(9, Tuning::default(), &old).expect("an old one loads");
    assert!(back.crew.get(1).kit.rig.on.is_empty());
}

#[test]
fn a_fight_with_all_of_it_on_is_the_same_twice_and_from_any_frame() {
    let mut world = started("fitted");
    world.crew.get_mut(1).kit.rig.on = vec![Good::ShoulderGun, Good::Booster, Good::Magnet];
    let at = world.crew.get(1).pos;
    let tuning = world.tuning.life.clone();
    for n in 0..4 {
        world.life.loose(&mut world.ids, &tuning, Kind::Lancer, at + vec3(90.0, n as f32 * 25.0 - 40.0, 20.0));
    }
    world.life.alert(at, 400.0);
    let script = "up~3,1:40 boost up~-4,0:60 fire up:40 ping left~2,0:60 boost mine:60 up+boost:200 down~6,0:120 boost up:60";
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    let mut runner = run.runner();
    runner.run_to(run.end());
    let shots = (runner.events().iter()).filter(|e| matches!(&e.event, Event::Supply { what: SupplyEvent::Shot { .. }, .. })).count();
    println!("{shots} shots");
    assert!(shots > 2);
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

#[test]
fn a_fitting_with_the_arms_at_work_is_the_same_from_any_frame() {
    let script = Script::parse_for::<World>("wait:4 use wait:20 a:2 wait:9 down down down a:2 wait:30 a:2 wait:60 use up:20").expect("a valid script");
    let run = Run::from_state(started("suits"), 0, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let fits = (runner.events().iter())
        .filter(|e| matches!(&e.event, Event::Supply { what: SupplyEvent::Fitted { .. } | SupplyEvent::Unfitted { .. }, .. }))
        .count();
    assert_eq!(fits, 3);
    if let Err(failure) = check_restore(&run) {
        panic!("{failure}");
    }
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
}

#[test]
fn a_bay_s_corners_are_its_own_and_its_walls_take_a_hatch() {
    let world = started("suits");
    let base = &world.crafts.bases[0];
    let bay = base.pieces.iter().find(|piece| piece.part == Part::SuitBay).expect("a bay");
    assert!(base.pieces.iter().any(|piece| piece.part == Part::Hatch && piece.cell == bay.cell));
    assert!(matches!(world.crew.get(1).at, At::Deck { .. }));
}
