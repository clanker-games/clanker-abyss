//! What works by itself on the seabed: extractors, the rig of a base and turrets,
//! and the waves of hunters that come for them.

use abyss::base::parts::Part;
use abyss::craft::CraftKind;
use abyss::crew::{At, Prompt};
use abyss::life::Kind;
use abyss::seabed::{Ore, floor_height};
use abyss::sites::SITES;
use abyss::supply::goods::Good;
use abyss::vessels::VesselEvent;
use abyss::ways::heading_tilt;
use abyss::works::{Drill, Work, WorksEvent};
use abyss::{Event, Tuning, World};
use engine::prelude::*;

/// A start with nothing alive but what is sent.
fn started(start: &str) -> World {
    let tuning = Tuning { start: start.into(), ..Tuning::default() };
    let mut world = World::new(1, tuning);
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

/// `world` after `script`, every step checked, a save of it among them.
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

/// So many steps with nobody at the buttons, whose diver never runs out of air.
fn waited(world: &mut World, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        for diver in &mut world.crew.divers {
            diver.air = diver.air.max(1200);
        }
        world.step(&Input::NONE, &mut events);
    }
    events
}

fn drill(world: &World) -> &Drill {
    &world.crafts.works.drills[0]
}

fn drill_mut(world: &mut World) -> &mut Drill {
    &mut world.crafts.works.drills[0]
}

/// Put member 1 in the water by the drill, looking at it.
fn beside(world: &mut World) {
    let to = drill(world).middle();
    let far = if drill(world).is_rig() { 38.0 } else { 18.0 };
    let place = (0..16)
        .map(|way| to + Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_8).at_height(0.0) * far)
        .find(|at| !abyss::seabed::solid(*at, 6.0) && !world.crafts.hold(*at, 5.0, 0))
        .expect("room beside it");
    let (heading, tilt) = heading_tilt(to - place);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel, diver.heading, diver.tilt) = (At::Water, place, Vec3::ZERO, heading, tilt);
}

fn did(events: &[Event], is: impl Fn(&WorksEvent) -> bool) -> usize {
    events.iter().filter(|event| matches!(event, Event::Works(event) if is(event))).count()
}

/// Off, one stands still; on, it cuts a piece in its time till it is full.
#[test]
fn an_extractor_fills_up_and_stops() {
    let mut world = started("extract");
    world.tuning.works.first = u32::MAX;
    drill_mut(&mut world).held = Default::default();
    let each = world.tuning.works.ore[&Ore::Copper];
    drill_mut(&mut world).on = false;
    waited(&mut world, each * 2);
    assert_eq!(drill(&world).load(), 0);
    drill_mut(&mut world).on = true;
    waited(&mut world, each * 3);
    assert_eq!(drill(&world).load(), 3);
    let events = waited(&mut world, each * 22);
    assert_eq!(drill(&world).load(), world.tuning.works.holds);
    assert!(!drill(&world).on);
    assert_eq!(did(&events, |event| matches!(event, WorksEvent::Full { .. })), 1);
    assert_eq!(world.stored(Good::Copper), 24, "nothing of it is in the stores till it is fetched");
}

/// By hand: the ore first, then off, then on again.
#[test]
fn a_diver_takes_the_ore_and_turns_it_off_and_on() {
    let mut world = started("extract");
    beside(&mut world);
    let id = drill(&world).id;
    assert_eq!(world.prompt(1), Some(Prompt::Work { works: id, does: Work::Take }));
    let (world, events) = played(world, "use:1 wait:2");
    assert_eq!((drill(&world).load(), world.crew.get(1).kit.pack.count(Good::Copper)), (0, 9));
    assert_eq!(did(&events, |event| matches!(event, WorksEvent::Hauled { pieces: 9, .. })), 1);
    assert_eq!(world.prompt(1), Some(Prompt::Work { works: id, does: Work::Stop }));
    let (world, _) = played(world, "use:1 wait:2");
    assert!(!drill(&world).on);
    let (world, events) = played(world, "use:1 wait:2");
    assert!(drill(&world).on);
    assert_eq!(did(&events, |event| matches!(event, WorksEvent::Started { member: 1, .. })), 1);
}

/// It works for those who hold the ground: with nobody near neither ore nor waves.
#[test]
fn with_nobody_near_it_stands_still() {
    let mut world = started("extract");
    world.crew.get_mut(1).pos = SITES[3].ground.at_height(-300.0);
    let (load, hum) = (drill(&world).load(), drill(&world).hum);
    waited(&mut world, 900);
    let after = drill(&world);
    assert!(after.on);
    assert_eq!((after.load(), after.hum), (load, hum));
}

/// Waves come while it hums, each larger, and grow small again when it is off.
#[test]
fn waves_come_and_grow_and_die_away() {
    let mut world = started("extract");
    let tuning = world.tuning.works.clone();
    let mut came = Vec::new();
    for _ in 0..4 {
        drill_mut(&mut world).hp = tuning.extractor_hp;
        for event in waited(&mut world, tuning.every) {
            if let Event::Works(WorksEvent::Wave { came: many, .. }) = event {
                came.push(many);
            }
        }
        world.life.creatures.clear();
        drill_mut(&mut world).held = Default::default();
    }
    assert!(came.len() >= 4 && came.last() > came.first(), "{came:?}");
    let was = drill(&world).strength(1, &tuning);
    drill_mut(&mut world).on = false;
    waited(&mut world, tuning.every + tuning.forgets * 2 + 10);
    let quiet = drill(&world);
    assert!(quiet.strength(1, &tuning) < was, "{} waves still", quiet.waves);
    // More of the crew bring more, and so does the deep.
    assert!(quiet.strength(4, &tuning) > quiet.strength(1, &tuning) * 2);
    let deep = Drill { at: vec3(0.0, 0.0, -1000.0), ..quiet.clone() };
    assert!(deep.strength(1, &tuning) >= quiet.strength(1, &tuning) * 3);
}

/// Left alone against a wave one breaks, keeps its ore, and is mended by hand.
#[test]
fn hunters_break_it_and_a_hand_mends_it() {
    let mut world = started("extract");
    world.crafts.works.turrets.clear();
    drill_mut(&mut world).hp = 12;
    let load = drill(&world).load();
    world.crew.get_mut(1).pos = drill(&world).at + vec3(-420.0, 0.0, 50.0);
    let mut events = Vec::new();
    for _ in 0..60 {
        events.extend(waited(&mut world, 60));
        if drill(&world).broken() {
            break;
        }
    }
    assert!(drill(&world).broken() && !drill(&world).on, "hp {}", drill(&world).hp);
    assert_eq!(did(&events, |event| matches!(event, WorksEvent::Broke { .. })), 1);
    assert!(drill(&world).load() >= load);
    world.life.creatures.clear();
    beside(&mut world);
    let id = drill(&world).id;
    assert_eq!(world.prompt(1), Some(Prompt::Work { works: id, does: Work::Mend }));
    let (world, events) = played(world, "use:320 wait:2");
    assert_eq!(drill(&world).hp, world.tuning.works.extractor_hp);
    assert_eq!(did(&events, |event| matches!(event, WorksEvent::Mended { member: 1, .. })), 1);
}

/// A turret shoots what comes, runs out, and is loaded with plate from the stores.
#[test]
fn a_turret_shoots_till_it_is_empty_and_plate_loads_it() {
    let mut world = started("extract");
    let gun = world.crafts.works.turrets[0].at;
    let id = world.life.loose(&mut world.ids, &world.tuning.life, Kind::Snapper, gun + vec3(60.0, 0.0, 40.0));
    let events = waited(&mut world, 200);
    assert!(!world.life.creatures.iter().any(|creature| creature.id == id));
    assert!(events.iter().any(|event| matches!(event, Event::Killed { .. })));
    assert!(world.crafts.works.turrets[0].shots < world.tuning.works.shots);
    assert!(world.kills > 0);
    world.crafts.works.turrets[0].shots = 0;
    let place = (0..16)
        .map(|way| gun + Vec2::from_angle(way as f32 * 0.4).at_height(0.9) * 13.0)
        .find(|at| !abyss::seabed::solid(*at, 6.0) && !world.crafts.hold(*at, 5.0, 0))
        .expect("room beside it");
    drill_mut(&mut world).on = false;
    let (heading, tilt) = heading_tilt(gun + vec3(0.0, 0.0, 8.0) - place);
    let diver = world.crew.get_mut(1);
    (diver.pos, diver.heading, diver.tilt) = (place, heading, tilt);
    let id = world.crafts.works.turrets[0].id;
    assert_eq!(world.prompt(1), Some(Prompt::Work { works: id, does: Work::Load }));
    let plate = world.stored(Good::Plate);
    let (world, _) = played(world, "use:1 wait:2");
    assert_eq!(world.crafts.works.turrets[0].shots, world.tuning.works.shots);
    assert_eq!(world.stored(Good::Plate), plate - 3);
}

/// What a gun that works by itself kills leaves no biogel, for a base left running earned
/// without end; a maw's heart is there, and a hunt that orbit asks for counts it.
#[test]
fn what_a_turret_kills_leaves_no_biogel() {
    let mut world = started("extract");
    let gun = world.crafts.works.turrets[0].at;
    let mut fell = |kind: Kind, hp: Option<i32>| {
        world.life.creatures.clear();
        world.supply.hands.loot.clear();
        world.crafts.works.turrets[0].shots = 90;
        let kills = world.kills;
        let id = world.life.loose(&mut world.ids, &world.tuning.life, kind, gun + vec3(60.0, 0.0, 40.0));
        let creature = world.life.creatures.iter_mut().find(|creature| creature.id == id).expect("it is there");
        creature.hp = hp.unwrap_or(creature.hp);
        waited(&mut world, 200);
        assert_eq!(world.kills, kills + 1, "a {kind:?} falls");
        let loot = &world.supply.hands.loot;
        loot.iter().flat_map(|loot| loot.goods.lines().collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    assert_eq!(fell(Kind::Snapper, None), []);
    assert_eq!(fell(Kind::Maw, Some(1)), [(Good::Bait, 1)]);
}

/// A PIKE that lies by one takes its load by itself.
#[test]
fn a_pike_beside_it_takes_the_load() {
    let mut world = started("extract");
    let to = drill(&world).at + vec3(0.0, 0.0, 62.0);
    let pike = world.add_craft(CraftKind::Pike, to, 0.0);
    let load = drill(&world).load();
    let events = waited(&mut world, 8 * (load + 2));
    let hold = &world.crafts.get(pike).expect("the sub").hold;
    assert_eq!(hold.count(Good::Copper), load);
    assert_eq!(did(&events, |event| matches!(event, WorksEvent::Hauled { .. })), 1);
}

/// Look at a place from so far off, over the floor.
fn look(world: &mut World, to: Vec3, off: Vec3) {
    let at = to + off;
    let (heading, tilt) = heading_tilt(to - at);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel, diver.heading, diver.tilt) = (At::Water, at, Vec3::ZERO, heading, tilt);
}

/// A builder's hands: an extractor on ore and nowhere else, one on a node, and away
/// again once it is empty; a turret on any level ground.
#[test]
fn they_are_set_by_hand_with_no_base() {
    let mut world = started("extract");
    world.crafts.works = Default::default();
    let field = SITES[0].field;
    let node = (world.mining.near(field, 80.0))
        .filter(|node| node.is_cut())
        .min_by(|a, b| (a.pos().ground() - field).length().total_cmp(&(b.pos().ground() - field).length()))
        .expect("a node of the field");
    look(&mut world, node.heart(), vec3(-50.0, 0.0, 40.0));
    world.crew.get_mut(1).build = Some(Part::Extractor);
    let ghost = world.ghost(1).expect("a ghost");
    assert_eq!((ghost.ok, ghost.starts()), (Ok(()), false));
    let kits = world.stored(Good::Extractor);
    let (mut world, events) = played(world, "fire:1 wait:2");
    assert!(events.iter().any(|event| matches!(event, Event::Vessel(VesselEvent::Built { part: Part::Extractor, .. }))));
    assert_eq!((world.crafts.works.drills.len(), world.stored(Good::Extractor)), (1, kits - 1));
    assert!(!drill(&world).on, "it waits for a hand to start it");
    // The node has one now.
    look(&mut world, node.heart(), vec3(-50.0, 0.0, 40.0));
    let (world, _) = played(world, "fire:1 wait:2");
    let near = world.crafts.works.drills.iter().filter(|drill| drill.spots == [node.spot]).count();
    assert_eq!(near, 1);
    // Away with it.
    let (world, _) = played(world, "mine:1 wait:2");
    assert!(world.crafts.works.drills.iter().all(|drill| drill.spots != [node.spot]));
    // A turret goes on the open ground, where an extractor finds no ore.
    let mut world = world;
    let ground = SITES[0].ground;
    let ground = ground.at_height(floor_height(ground.x, ground.y));
    look(&mut world, ground, vec3(-50.0, 0.0, 50.0));
    assert!(world.ghost(1).expect("a ghost").ok.is_err());
    world.crew.get_mut(1).build = Some(Part::Turret);
    let (world, _) = played(world, "fire:1 wait:2");
    assert_eq!(world.crafts.works.turrets.len(), 1);
}

/// A rig cuts all the nodes near a base, straight into the stores, on its power.
#[test]
fn a_rig_fills_the_stores_on_the_power_of_its_base() {
    let mut world = started("rig");
    world.tuning.works.first = u32::MAX;
    assert_eq!(drill(&world).spots.len(), world.tuning.works.rig_ores);
    let raw = |world: &World| [Good::Copper, Good::Silica, Good::Garnet].map(|good| world.stored(good)).iter().sum::<u32>();
    let was = raw(&world);
    waited(&mut world, 3600);
    let cut = raw(&world) - was;
    let says = drill(&world).a_minute(&world.tuning.works);
    println!("{cut} pieces in a minute, {says:.1} said");
    assert!((cut as f32 - says).abs() <= 2.0, "{cut} of {says}");
    // With no power it stands still.
    world.crafts.bases[0].hull.power = 0.0;
    world.crafts.bases[0].hull.out = true;
    assert!(world.crafts.bases[0].hull.dark());
    assert!(!world.drills_now(drill(&world)));
    // And taken away it is gone.
    let rig = drill(&world).rig;
    let at = world.crafts.bases[0].pieces.iter().position(|piece| Some(piece.id) == rig).expect("its piece");
    world.crafts.bases[0].pieces.remove(at);
    waited(&mut world, 1);
    assert!(world.crafts.works.drills.is_empty());
}

/// Every one of them comes back from a save as it was.
#[test]
fn a_save_keeps_them_all() {
    for start in ["extract", "rig", "siege", "tower"] {
        let mut world = started(start);
        waited(&mut world, 700);
        let save = world.save().expect("it saves");
        let back = World::load(1, world.tuning.clone(), &save).expect("it opens");
        let same = |a: &Drill, b: &Drill| {
            (a.at, a.on, a.hum, a.waves, a.hp, &a.held, &a.spots, a.cut) == (b.at, b.on, b.hum, b.waves, b.hp, &b.held, &b.spots, b.cut)
        };
        assert_eq!(world.crafts.works.drills.len(), back.crafts.works.drills.len());
        assert!(world.crafts.works.drills.iter().zip(&back.crafts.works.drills).all(|(a, b)| same(a, b)), "{start}");
        assert_eq!(world.crafts.works.turrets.len(), back.crafts.works.turrets.len());
        // The rig is tied to its own piece again, and not made twice.
        let mut back = back;
        waited(&mut back, 2);
        assert_eq!(world.crafts.works.drills.len(), back.crafts.works.drills.len());
    }
}
/// An extractor on the node nearest the middle of a site's field, with so many turrets
/// round it, and the crew's member 1 a little off, whom nothing hurts and who does
/// nothing: the seconds till it broke, if it did in `minutes`, the pieces it cut, and
/// the hunters that fell. It is emptied as it fills, and the turrets are loaded.
fn siege(site: usize, turrets: usize, minutes: u32, crew: bool) -> (Option<u32>, u32, u32) {
    let mut world = started("extract");
    world.crafts.works = Default::default();
    let field = SITES[site].field;
    let mut nodes: Vec<_> = world.mining.near(field, 90.0).filter(|node| node.is_cut()).collect();
    nodes.sort_by(|a, b| (a.pos().ground() - field).length().total_cmp(&(b.pos().ground() - field).length()));
    let node = nodes[0];
    look(&mut world, node.heart(), vec3(-50.0, 0.0, 40.0));
    let set = |world: &mut World, part: Part, to: Vec3| {
        for k in 0..24 {
            let off = if part == Part::Turret { Vec2::from_angle(k as f32 * 0.7) * (k as f32 * 2.0) } else { Vec2::ZERO };
            let to = if off == Vec2::ZERO { to } else { (to.ground() + off).at_height(floor_height(to.x + off.x, to.y + off.y)) };
            look(world, to, vec3(-50.0, 0.0, 60.0));
            world.crew.get_mut(1).build = Some(part);
            if world.ghost(1).is_some_and(|ghost| ghost.ok.is_ok()) {
                let build = Script::parse_for::<World>("fire:1 wait:1").expect("a script");
                let run = Run::from_state(world.clone(), 0, build);
                let mut runner = run.runner();
                (0..2).for_each(|_| runner.step());
                *world = runner.into_state();
                world.crew.get_mut(1).build = None;
                return;
            }
        }
        panic!("no room for a {part:?}");
    };
    set(&mut world, Part::Extractor, node.heart());
    for k in 0..turrets {
        let to = node.pos().ground() + Vec2::from_angle(k as f32 * std::f32::consts::TAU / turrets as f32 + 0.6) * 48.0;
        set(&mut world, Part::Turret, to.at_height(floor_height(to.x, to.y)));
    }
    world.life.creatures.clear();
    look(&mut world, node.heart(), if crew { vec3(-70.0, 0.0, 40.0) } else { vec3(-460.0, 0.0, (-node.heart().z - 30.0).min(500.0)) });
    drill_mut(&mut world).on = true;
    for step in 0..minutes * 3600 {
        let diver = world.crew.get_mut(1);
        (diver.air, diver.health, diver.vel) = (9000, 100, Vec3::ZERO);
        let mut events = Vec::new();
        world.step(&Input::NONE, &mut events);
        if drill(&world).broken() {
            return (Some(step / 60), drill(&world).pieces, world.kills);
        }
        if drill(&world).load() > 20 {
            drill_mut(&mut world).held = Default::default();
            for turret in &mut world.crafts.works.turrets {
                turret.shots = 90;
            }
        }
    }
    (None, drill(&world).pieces, world.kills)
}

/// On the reef's edge two turrets hold for good, and none is soon too few; far down
/// one does not hold for long.
#[test]
fn turrets_hold_one_and_fewer_do_not() {
    let table: Vec<_> = [(0, 0, 4), (0, 2, 8), (3, 1, 6)].map(|(site, turrets, minutes)| (site, turrets, siege(site, turrets, minutes, false))).into();
    for (site, turrets, came) in &table {
        println!("{} turrets {turrets}: {came:?}", SITES[*site].title);
    }
    let broke = |n: usize| table[n].2.0;
    assert!(broke(0).is_some_and(|at| (50..200).contains(&at)), "{table:?}");
    assert_eq!(broke(1), None, "{table:?}");
    assert!(broke(2).is_some(), "{table:?}");
}

/// The rig of the copper field with its three sentries, for ten minutes: what its base
/// has of power, and what falls.
#[test]
fn a_rig_is_held_by_its_sentries() {
    let mut world = started("rig");
    look(&mut world, SITES[0].ground.at_height(-60.0), vec3(300.0, 0.0, 20.0));
    let mut least = f32::MAX;
    for minute in 0..10 {
        let events = waited(&mut world, 3600);
        world.crew.get_mut(1).health = 100;
        least = least.min(world.crafts.bases[0].hull.power);
        println!(
            "minute {minute}: rig {} of 400, power {:.0}, waves {}, killed {}, credits {}, {:?}",
            drill(&world).hp,
            world.crafts.bases[0].hull.power,
            drill(&world).waves,
            world.kills,
            world.supply.credits,
            events.iter().filter(|event| matches!(event, Event::Works(WorksEvent::Broke { .. }))).count()
        );
    }
    assert!(!drill(&world).broken());
}

/// By the sulfur pan are caves with thin mouths. None of a wave wakes in one, and none
/// that swims into one stays there, or the waves after it would wait for it.
#[test]
fn no_hunter_of_a_wave_stays_in_the_rock() {
    let mut world = started("siege");
    // Those that are stuck are looked for with the dens.
    world.tuning.life.upkeep_every = Tuning::default().life.upkeep_every;
    let sentries = world.crafts.bases[0].pieces.iter().filter(|piece| piece.part == Part::Sentry).count();
    assert_eq!(sentries, 4);
    let place = world.crew.get(1).pos;
    let (mut known, mut caved) = (Vec::new(), std::collections::BTreeMap::new());
    for _ in 0..480 * 60 {
        let diver = world.crew.get_mut(1);
        (diver.air, diver.health, diver.pos, diver.vel) = (9000, 100, place, Vec3::ZERO);
        drill_mut(&mut world).hp = 400;
        world.crafts.bases[0].hull.power = 200.0;
        world.step(&Input::NONE, &mut Vec::new());
        for creature in world.life.creatures.iter().filter(|creature| creature.raids.is_some()) {
            let inside = abyss::seabed::in_cave(creature.pos);
            if !known.contains(&creature.id) {
                known.push(creature.id);
                assert!(!inside, "{:?} wakes in a cave at {:?}", creature.kind, creature.pos);
            }
            let steps = caved.entry(creature.id).or_insert(0);
            *steps = if inside { *steps + 1 } else { 0 };
            assert!(*steps < 20 * 60, "{:?} is stuck in the rock at {:?}", creature.kind, creature.pos);
        }
    }
    let waves = drill(&world).waves;
    println!("{waves} waves, {} hunters", known.len());
    assert!(waves >= 9, "{waves} waves in 8 minutes");
}
