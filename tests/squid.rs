//! The leviathans and what holds: the giant squid at a diver, a small sub and the large
//! one, how each gets loose, its flight, its death and the one that comes after it; the
//! bait; the coiler; the warden on the chase; and the sharks.

use abyss::craft::CraftKind;
use abyss::crew::At;
use abyss::leviathans::Does;
use abyss::life::{Kind, Mood, Quarry};
use abyss::seabed::{floor_height, solid};
use abyss::supply::goods::Good;
use abyss::surface::DAY;
use abyss::{Event, Tuning, World};
use engine::prelude::*;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

/// Open water high over the ground between the wall and the trench.
fn open() -> Vec3 {
    vec3(3350.0, 2190.0, floor_height(3350.0, 2190.0) + 200.0)
}

/// A world with member 1 in the open dark, dressed for it, and nothing else about.
fn alone(at: Vec3) -> World {
    let mut world = started("deep");
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Water, at, 0.0);
    quiet(&mut world);
    world
}

/// No creature about, and none that wakes.
fn quiet(world: &mut World) {
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
}

fn loose(world: &mut World, kind: Kind, at: Vec3) -> u32 {
    let World { life, ids, tuning, .. } = world;
    life.loose(ids, &tuning.life, kind, at)
}

/// Step with one input held or worked by the step, until `done` or so many steps. The
/// steps it took, and what was told.
fn until(world: &mut World, most: u32, input: impl Fn(u32, &World) -> Input, done: impl Fn(&World, &[Event]) -> bool) -> (u32, Vec<Event>) {
    let mut all = Vec::new();
    for step in 0..most {
        let mut events = Vec::new();
        world.step(&input(step, world), &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step}: {problem}");
        }
        let over = done(world, &events);
        all.extend(events);
        if over {
            return (step + 1, all);
        }
    }
    (most, all)
}

fn does(events: &[Event], kind: Kind, what: Does) -> bool {
    events.iter().any(|event| matches!(event, Event::Leviathan { kind: of, does, .. } if *of == kind && *does == what))
}

fn squid(world: &World) -> &abyss::life::Creature {
    world.life.creatures.iter().find(|creature| creature.kind == Kind::Squid).expect("the squid")
}

const STILL: fn(u32, &World) -> Input = |_, _| Input::NONE;

fn swims_on() -> Input {
    Input { up: true, ..Input::NONE }
}

#[test]
fn the_squid_is_seen_well_before_it_strikes_and_a_lone_swimmer_is_not_rid_of_it() {
    let at = open();
    let mut world = alone(at);
    loose(&mut world, Kind::Squid, at + vec3(-300.0, 0.0, -20.0));
    world.life.creatures[0].mood = Mood::Roam;
    // They swim for it, as fast as jet fins take one.
    let (seen, _) = until(&mut world, 600, |_, _| swims_on(), |_, events| does(events, Kind::Squid, Does::Stirs));
    assert!(seen < 600, "it never found them");
    let (held, _) = until(&mut world, 60 * 40, |_, _| swims_on(), |world, _| world.held_by(1).is_some());
    let swum = (world.crew.get(1).pos - at).length();
    println!("found after {seen} steps, held {held} steps later, {swum} units on");
    assert!((240..60 * 30).contains(&held), "held {held} steps after it was seen");
    assert!(swum > 150.0, "they swam {swum}");
    // Held they go nowhere, and it squeezes.
    let (from, health) = (world.crew.get(1).pos, world.crew.get(1).health);
    until(&mut world, 200, |_, _| swims_on(), |_, _| false);
    assert!((world.crew.get(1).pos - from).length() < 90.0);
    assert!(world.crew.get(1).health < health, "it does not hurt");
}

#[test]
fn a_held_diver_gets_loose_by_pulling_or_by_striking() {
    let pulled = |fights: bool, pulls: bool| {
        let at = open();
        let mut world = alone(at);
        loose(&mut world, Kind::Squid, at + vec3(140.0, 0.0, 0.0));
        until(&mut world, 60 * 20, STILL, |world, _| world.held_by(1).is_some());
        assert!(world.held_by(1).is_some());
        let whole = world.crew.get(1).health;
        let fire = Act::of(World::ACTIONS, "fire");
        let hands = move |step: u32, _: &World| {
            let mut input = Input { a: pulls && step % 12 < 6, ..Input::NONE };
            if fights {
                input = input.holding(fire);
            }
            input
        };
        let (steps, _) = until(&mut world, 60 * 25, hands, |world, _| world.held_by(1).is_none());
        (steps, whole - world.crew.get(1).health, world.crew.get(1).out)
    };
    let (still, pulls, fights) = (pulled(false, false), pulled(false, true), pulled(true, false));
    println!("still {still:?}, pulling {pulls:?}, striking {fights:?}: steps, health, out");
    // One who does nothing is done for; one who does either is loose in seconds.
    assert!(still.2 > 0, "{still:?}");
    assert!(pulls.0 < 60 * 6 && pulls.2 == 0, "{pulls:?}");
    assert!(fights.0 < 60 * 6 && fights.2 == 0, "{fights:?}");
}

#[test]
fn the_large_sub_is_slowed_and_breached_till_a_shock_or_time_frees_her() {
    let run = |shocks: bool| {
        let mut world = started("squid");
        quiet(&mut world);
        let id = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("her").id;
        let at = world.crafts.get(id).expect("her").pos;
        loose(&mut world, Kind::Squid, at + vec3(-190.0, 0.0, 0.0));
        let ahead = |step: u32, _: &World| Input { up: step.is_multiple_of(20) && step < 80, ..Input::NONE };
        let (held, _) = until(&mut world, 60 * 40, ahead, |world, _| world.held_by(1).is_some());
        assert!(world.held_by(1).is_some(), "it never took hold of her");
        let hull = world.crafts.get(id).expect("her").hull.points;
        let mine = Act::of(World::ACTIONS, "mine");
        until(&mut world, 200, STILL, |_, _| false);
        let speed = world.crafts.get(id).expect("her").vel.length();
        let (steps, _) = until(
            &mut world,
            60 * 30,
            move |_, _| if shocks { Input::NONE.holding(mine) } else { Input::NONE },
            |world, _| world.held_by(1).is_none(),
        );
        let craft = world.crafts.get(id).expect("her");
        println!("held after {held}, {speed} units a second in its arms, loose {steps} steps on, {} of {hull} left, {} breaches", craft.hull.points, craft.hull.breaches.len());
        assert!(craft.hull.points < hull && !craft.dead);
        assert!((squid(&world).pos - craft.pos).length() < 600.0);
        (steps, speed)
    };
    let (shocked, _) = run(true);
    let (waited, slowed) = run(false);
    assert!(shocked < 10 && waited > 300, "{shocked} {waited}");
    assert!(slowed < 45.0, "she makes {slowed} in its arms");
}

#[test]
fn a_small_sub_is_held_and_its_torpedoes_free_it() {
    let mut world = started("trench");
    let at = open();
    let id = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).expect("it").id;
    world.crafts.get_mut(id).expect("it").pos = at;
    world.crafts.get_mut(id).expect("it").heading = 0.0;
    world.crafts.get_mut(id).expect("it").tilt = 0.0;
    quiet(&mut world);
    loose(&mut world, Kind::Squid, at + vec3(150.0, 0.0, 0.0));
    let (held, _) = until(&mut world, 60 * 20, STILL, |world, _| world.held_by(1).is_some());
    let hull = world.crafts.get(id).expect("it").hull.points;
    let fire = Act::of(World::ACTIONS, "fire");
    let hp = squid(&world).hp;
    let (steps, _) = until(&mut world, 60 * 15, move |_, _| Input::NONE.holding(fire), |world, _| world.held_by(1).is_none());
    println!("held after {held}, loose {steps} on, squid {hp} to {}, hull {hull} to {}", squid(&world).hp, world.crafts.get(id).expect("it").hull.points);
    assert!(steps < 60 * 12, "{steps}");
    assert!(squid(&world).hp < hp);
}

#[test]
fn it_flees_once_in_its_ink_and_dead_it_is_gone_for_days_through_saves() {
    let at = open();
    let mut world = alone(at);
    let id = loose(&mut world, Kind::Squid, at + vec3(150.0, 0.0, 0.0));
    let hit = |world: &mut World, damage: i32| {
        let squid = world.life.creatures.iter_mut().find(|creature| creature.id == id).expect("it");
        squid.struck(damage, Vec3::ZERO, 10);
        world.life.bury();
    };
    let whole = world.tuning.life.squid.hp;
    hit(&mut world, whole * 7 / 10);
    let (_, events) = until(&mut world, 200, STILL, |_, _| false);
    assert!(does(&events, Kind::Squid, Does::Inks) && !world.life.ink.is_empty());
    assert!((squid(&world).pos - at).length() > 260.0, "it stays by them");
    // Its wounds are kept in a save.
    let kept = |world: &World| World::load(3, world.tuning.clone(), &world.save().expect("it saves")).expect("it loads");
    let again = kept(&world);
    let elder = again.life.elder(Kind::Squid).expect("it is remembered");
    assert!(elder.hp < whole / 2 && elder.fled, "{elder:?}");

    let credits = world.supply.credits;
    hit(&mut world, whole);
    let (_, events) = until(&mut world, 5, STILL, |_, _| false);
    assert!(does(&events, Kind::Squid, Does::Dies));
    assert_eq!(world.supply.credits, credits + world.tuning.life.leviathan.squid);
    assert!(world.supply.hands.loot.iter().any(|loot| loot.goods.count(Good::Core) > 0));
    assert!(world.life.gone(Kind::Squid) && !world.hang_bait(at));

    // Dead stays dead by its home, from session to session, for three of the days.
    let mut world = kept(&world);
    assert!(world.life.gone(Kind::Squid));
    let home = abyss::dens::dens().iter().find(|den| den.kind == Kind::Squid).expect("its home").home;
    let tuning = world.tuning.life.clone();
    let tend = |world: &mut World| {
        let tick = world.tick;
        world.life.tend_now(&[home], &tuning, tick, &mut world.ids);
        world.life.creatures.iter().filter(|creature| creature.kind == Kind::Squid).count()
    };
    assert_eq!(tend(&mut world), 0);
    let away = world.life.elder(Kind::Squid).expect("it").away;
    assert!(away.abs_diff(3 * DAY) < 10, "{away}");
    world.life.elders.iter_mut().find(|elder| elder.kind == Kind::Squid).expect("it").away = 2;
    let (_, events) = until(&mut world, 5, STILL, |_, _| false);
    assert!(does(&events, Kind::Squid, Does::Returns));
    world.life.awake.clear();
    world.life.creatures.clear();
    assert_eq!(tend(&mut world), 1);
    assert_eq!(squid(&world).hp, whole);
}

#[test]
fn a_maw_leaves_its_heart_and_that_brings_the_squid_from_afar() {
    let at = open();
    let mut world = alone(at);
    assert_eq!(world.tuning.life.leaves(Kind::Maw).count(Good::Bait), 1);
    assert_eq!(world.tuning.life.leaves(Kind::Lancer).count(Good::Bait), 0);
    // It is out of the pack and in the water by a press on the pack's page.
    assert!(world.hang_bait(at + vec3(60.0, 0.0, 0.0)));
    let far = (squid(&world).pos - at).length();
    assert!(far > 380.0, "it is put in sight, {far} off");
    let (steps, events) = until(&mut world, 60 * 60, STILL, |world, _| world.life.baits.is_empty());
    println!("{far} off, it had the bait after {} s", steps / 60);
    assert!(steps < 60 * 50, "it never came: {:?}", squid(&world));
    assert!(does(&events, Kind::Squid, Does::Stirs));
}

#[test]
fn a_coiler_goes_round_a_diver_until_it_is_struck() {
    let at = vec3(2100.0, 5000.0, 0.0);
    let at = vec3(at.x, at.y, floor_height(at.x, at.y) + 60.0);
    let run = |strikes: bool| {
        let mut world = alone(at);
        world.crew.get_mut(1).health = 100;
        loose(&mut world, Kind::Coiler, at + vec3(60.0, 0.0, 0.0));
        until(&mut world, 400, STILL, |world, _| world.held_by(1).is_some());
        assert!(world.held_by(1).is_some(), "it does not take hold");
        let fire = Act::of(World::ACTIONS, "fire");
        let (steps, _) = until(&mut world, 600, move |_, _| if strikes { Input::NONE.holding(fire) } else { Input::NONE }, |world, _| world.held_by(1).is_none());
        steps
    };
    let (still, struck) = (run(false), run(true));
    println!("a coiler holds {still} steps, {struck} of one who strikes");
    assert!(struck < still && still <= 270, "{struck} {still}");
}

#[test]
fn the_warden_chases_far_and_a_narrow_cave_is_safe_from_it() {
    let at = vec3(3072.0, 1000.0, -700.0);
    let mut world = alone(at);
    loose(&mut world, Kind::Warden, at + vec3(500.0, 0.0, 0.0));
    world.life.creatures[0].mood = Mood::Hunt;
    let bitten = |_: &World, events: &[Event]| events.iter().any(|event| matches!(event, Event::Bitten { who: Quarry::Diver(1), .. }));
    let (steps, _) = until(&mut world, 60 * 40, |_, _| swims_on(), bitten);
    assert!(steps < 60 * 40, "it was swum away from");

    // In the narrow way out of the throat nothing so wide comes in.
    let cave = vec3(2400.0, 3300.0, -280.0);
    assert!(!solid(cave, 3.0));
    let mut world = alone(cave);
    loose(&mut world, Kind::Warden, vec3(2380.0, 2900.0, -290.0));
    world.life.creatures[0].mood = Mood::Hunt;
    let gives_up = |world: &World, _: &[Event]| world.life.creatures[0].mood == Mood::Roam;
    let (waits, _) = until(&mut world, 60 * 80, STILL, gives_up);
    println!("caught after {steps} steps in the open, and it waits {waits} by the cave");
    assert!((60 * 10..60 * 80).contains(&waits), "it waits {waits}");
    let (steps, _) = until(&mut world, 60 * 40, STILL, bitten);
    assert_eq!(steps, 60 * 40, "it came into the cave");
    assert_eq!(world.crew.get(1).health, 100);
}

#[test]
fn a_shark_rings_first_and_blood_makes_it_bold() {
    let run = |blood: bool| {
        let mut world = started("sharks");
        let at = world.crew.get(1).pos;
        world.life.creatures.retain(|creature| creature.kind == Kind::Shark && (creature.pos - at).length() < 260.0);
        world.tuning.life.upkeep_every = u32::MAX;
        assert!(world.life.creatures.len() >= 2);
        if blood {
            world.life.bleed(at);
        }
        let (steps, events) = until(&mut world, 60 * 40, STILL, |_, events| events.iter().any(|event| matches!(event, Event::Bitten { .. })));
        assert!(events.iter().any(|event| matches!(event, Event::Spotted { kind: Kind::Shark, .. })));
        steps
    };
    let (wary, bold) = (run(false), run(true));
    println!("the first bite after {wary} steps, and {bold} with blood in the water");
    assert!(bold + 150 < wary && wary < 60 * 25, "{bold} {wary}");
}

#[test]
fn a_lancer_that_runs_into_rock_lies_dazed() {
    // One with a rock between it and where it goes.
    let mut world = alone(open());
    let spot = abyss::seabed::all_spots().iter().find(|spot| {
        let at = spot.pos() + vec3(0.0, 0.0, 12.0);
        solid(at, 0.0) && !solid(at + vec3(90.0, 0.0, 0.0), 8.0) && !solid(at + vec3(60.0, 0.0, 0.0), 8.0) && (-420.0..-180.0).contains(&at.z)
    });
    let at = spot.expect("a rock").pos() + vec3(0.0, 0.0, 12.0);
    let diver = world.crew.get_mut(1);
    diver.pos = at + vec3(-60.0, 0.0, 30.0);
    let id = loose(&mut world, Kind::Lancer, at + vec3(80.0, 0.0, 0.0));
    let lancer = world.life.creatures.iter_mut().find(|creature| creature.id == id).expect("it");
    lancer.goal = at + vec3(-80.0, 0.0, 0.0);
    lancer.vel = vec3(-200.0, 0.0, 0.0);
    lancer.mood = Mood::Charge { steps: 50 };
    let (_, events) = until(&mut world, 50, STILL, |_, _| false);
    assert!(events.iter().any(|event| matches!(event, Event::Stunned { kind: Kind::Lancer, .. })), "{:?}", world.life.creatures);
    let lancer = world.life.creatures.iter_mut().find(|creature| creature.id == id).expect("it");
    let hp = lancer.hp;
    assert!(matches!(lancer.mood, Mood::Dazed { .. }));
    lancer.struck(1, Vec3::ZERO, 10);
    assert_eq!(lancer.hp, hp - 2);
}

/// The fight with it runs the same twice, from any frame and through JSON.
#[test]
fn a_fight_with_the_squid_is_the_same_from_any_frame() {
    let mut world = started("squid");
    let at = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("her").pos;
    quiet(&mut world);
    loose(&mut world, Kind::Squid, at + vec3(-170.0, 0.0, 0.0));
    let script = Script::parse_for::<World>("up:1 wait:20 up:1 wait:380 mine:1 wait:300 fire:200 wait:200").expect("a script");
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

