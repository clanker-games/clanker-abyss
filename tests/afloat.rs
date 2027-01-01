//! A PIKE at the surface: the way up and the way down, how it lies on the waves,
//! its pilot's eye, the boat and the shore that stop it, and what one can do there.
//! `src/sub.rs` has the rules, `examples/afloat.rs` pictures.

use std::collections::BTreeSet;
use std::f32::consts::{PI, TAU};

use abyss::arms::RUNS;
use abyss::craft::fit::Fitting;
use abyss::craft::{Craft, CraftKind};
use abyss::crew::{At, Prompt, SWIM_TOP};
use abyss::heights::tunnel_places;
use abyss::life::{Kind, Quarry};
use abyss::seabed::{self, CAY, Ore, floor_height};
use abyss::sub::{self, AFLOAT, BREAKS, SKIN};
use abyss::surface::swell;
use abyss::vessels::VesselEvent;
use abyss::ways::{heading_tilt, wrapped};
use abyss::{Event, FIRE, MINE, Tuning, USE, World, water};
use engine::assets::Assets;
use engine::prelude::*;

/// Deep water with nothing in it, far from the boat.
const OPEN: Vec2 = vec2(3072.0, 2300.0);

/// A sub piloted by member 1 at a place in the open sea, with no creature near.
fn at(z: f32) -> World {
    let mut world = World::new(1, Tuning { start: "afloat".into(), ..Tuning::default() });
    world.life.creatures.clear();
    let craft = mine_mut(&mut world);
    (craft.pos, craft.heading) = (OPEN.at_height(z), 0.0);
    world
}

fn mine(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).expect("a sub")
}

fn mine_mut(world: &mut World) -> &mut Craft {
    world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Pike).expect("a sub")
}

fn going(set: impl FnOnce(&mut Input)) -> Input {
    let mut input = Input::NONE;
    set(&mut input);
    input
}

fn ahead() -> Input {
    going(|input| input.up = true)
}

fn sinks() -> Input {
    going(|input| input.b = true)
}

fn rises() -> Input {
    going(|input| input.a = true)
}

/// A step, checked, with nothing alive to bite. Its events.
fn step(world: &mut World, input: &Input) -> Vec<Event> {
    world.life.creatures.clear();
    let mut events = Vec::new();
    world.step(input, &mut events);
    world.check_invariants().expect("a sound world");
    events
}

#[test]
fn it_comes_up_and_floats_with_its_canopy_out_of_the_waves() {
    let mut world = at(-40.0);
    mine_mut(&mut world).tilt = -0.6;
    let mut before = mine(&world).pos.z;
    for _ in 0..600 {
        step(&mut world, &rises());
        let z = mine(&world).pos.z;
        assert!(z >= before && z <= AFLOAT, "from {before} to {z}");
        before = z;
    }
    assert_eq!(before, AFLOAT);
    // The canopy's top, 9 over its middle, is over the water wherever the waves are.
    for tick in (0..2000).step_by(97) {
        let top = mine(&world).pose(tick).to_world(vec3(2.0, 0.0, 9.0));
        assert!(top.z > swell(top.ground(), tick) + 4.0, "at {tick} its top is at {}", top.z);
    }
}

#[test]
fn in_the_skin_of_the_sea_it_floats_up_by_itself_and_under_it_it_hangs() {
    for (z, out, dark) in [(-9.9, true, false), (-9.9, true, true), (-10.0, false, false), (-14.0, false, true)] {
        let mut world = at(z);
        // Its pilot swims off, far away.
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Water, (OPEN + vec2(300.0, 0.0)).at_height(-30.0));
        for _ in 0..400 {
            if dark {
                let hull = &mut mine_mut(&mut world).hull;
                (hull.out, hull.power) = (true, 0.0);
            }
            step(&mut world, &Input::NONE);
        }
        assert_eq!(mine(&world).hull.dark(), dark, "the power");
        assert_eq!(mine(&world).pos.z, if out { AFLOAT } else { z }, "from {z}, with no power: {dark}");
    }
}

#[test]
fn it_drives_level_on_the_water_and_a_look_well_down_or_b_takes_it_under() {
    let speed = Tuning::default().vessels.pike.speed;
    for tilt in [0.0, 0.3, 0.39, -1.2] {
        let mut world = at(AFLOAT);
        mine_mut(&mut world).tilt = tilt;
        for _ in 0..150 {
            step(&mut world, &ahead());
            assert_eq!(mine(&world).pos.z, AFLOAT, "ahead with a look {tilt} down");
        }
        assert!(mine(&world).vel.ground().length() > speed * 0.98, "at {} a second", mine(&world).vel.length());
    }
    let under = |tilt: f32, input: &Input| {
        let mut world = at(AFLOAT);
        mine_mut(&mut world).tilt = tilt;
        (1..=60).find(|_| {
            step(&mut world, input);
            mine(&world).pos.z < SKIN
        })
    };
    assert!(under(0.5, &ahead()).is_some_and(|steps| steps < 45));
    assert!(under(0.0, &sinks()).is_some_and(|steps| steps < 30));
    // Astern it is a look up that does.
    let astern = going(|input| input.down = true);
    assert!(under(-0.5, &astern).is_some() && under(0.5, &astern).is_none());
    // Looking down with a hand off the drive, as one does who cuts ore, it stays.
    assert!(under(1.2, &Input::NONE).is_none());
}

/// Up, down, and all at once, at every tilt.
fn ways() -> Vec<(f32, Vec<(Input, u32)>)> {
    let mut ways = Vec::new();
    for tilt in [-1.25, -0.5, 0.0, 0.5, 1.25] {
        ways.push((tilt, vec![(rises(), 130), (sinks(), 90)]));
        ways.push((tilt, vec![(ahead(), 150), (sinks(), 60), (rises(), 100)]));
    }
    ways
}

#[test]
fn it_goes_into_the_swell_and_out_of_it_with_no_jump() {
    for start in 0..6_u32 {
        for (tilt, script) in ways() {
            let mut world = at(-34.0);
            world.tick = start * 131;
            mine_mut(&mut world).tilt = tilt;
            let mut was = (mine(&world).pose(world.tick), mine(&world).pos);
            for (input, steps) in script {
                for _ in 0..steps {
                    step(&mut world, &input);
                    let (now, pos) = (mine(&world).pose(world.tick), mine(&world).pos);
                    let lifted = (now.pos - was.0.pos - (pos - was.1)).length();
                    assert!(lifted < 1.0, "at a tilt of {tilt} and {} it jumped {lifted}", pos.z);
                    let most = if tilt.abs() > 0.6 { 0.25 } else { 0.09 };
                    for way in [vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0)] {
                        let turned = (now.turn.apply(way) - was.0.turn.apply(way)).length();
                        assert!(turned < most, "at a tilt of {tilt} and {} it turned {turned}", pos.z);
                    }
                    was = (now, pos);
                }
            }
            // Deep down the waves have no hold on it.
            if mine(&world).pos.z < SKIN {
                assert_eq!(mine(&world).pose(world.tick).pos, mine(&world).pos);
            }
        }
    }
}

#[test]
fn the_eye_goes_through_the_skin_of_the_water_once_and_never_stops_in_it() {
    let sees = |world: &World| world.view(0).0;
    for start in 0..12_u32 {
        for (tilt, script) in ways() {
            let mut world = at(-34.0);
            world.tick = start * 83;
            mine_mut(&mut world).tilt = tilt;
            let mut was = sees(&world) - mine(&world).pos;
            let mut over = water::over_water(sees(&world), world.tick);
            for (input, steps) in script {
                let mut hops = 0;
                for _ in 0..steps {
                    step(&mut world, &input);
                    let (eye, pos) = (sees(&world), mine(&world).pos);
                    assert!((eye.z - swell(eye.ground(), world.tick)).abs() > 2.0, "the eye is in the water's skin at {eye:?}");
                    let now = water::over_water(eye, world.tick);
                    assert_eq!(now, pos.z > BREAKS, "the canopy and the eye are on one side at {}", pos.z);
                    let moved = (eye - pos - was).length();
                    let most = if now != over { 12.0 } else if tilt.abs() > 0.6 { 7.0 } else { 4.0 };
                    assert!(moved < most, "at a tilt of {tilt} and {} the eye moved {moved}", pos.z);
                    hops += u32::from(now != over);
                    (was, over) = (eye - pos, now);
                }
                assert!(hops <= 1, "{hops} hops one way at a tilt of {tilt}");
            }
        }
    }
    // A tap of the key only dips it.
    let mut world = at(AFLOAT);
    for step_of in 0..90 {
        step(&mut world, &if step_of < 10 { sinks() } else { Input::NONE });
        assert!(water::over_water(sees(&world), world.tick));
    }
    assert_eq!(mine(&world).pos.z, AFLOAT);
}

/// How deep a corner of its drawn hull is in the part of the boat's that is in the
/// water, both as they lie on the waves.
fn in_the_boat(world: &World, corners: &[Vec3]) -> f32 {
    let (sub, boat) = (mine(world).pose(world.tick), world.crafts.home().pose(world.tick));
    let deep = corners.iter().flat_map(|corner| {
        let at = boat.to_local(sub.to_world(*corner));
        abyss::boat::BLOCKS.iter().filter(|block| block.min.z < 0.0).map(move |b| {
            let sides = [at.x - b.min.x, b.max.x - at.x, at.y - b.min.y, b.max.y - at.y, at.z - b.min.z, b.max.z - at.z];
            sides.into_iter().fold(f32::MAX, f32::min)
        })
    });
    deep.fold(0.0, f32::max)
}

/// The corners of its drawn hull, from the mesh file.
fn corners() -> Vec<Vec3> {
    let file = std::fs::read_to_string("assets/models.mesh").expect("the models");
    let (mut inside, mut corners) = (false, Vec::new());
    for line in file.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[..] {
            ["solid", name] => inside = ["sub", "sub_2", "sub_pods", "sub_pods_2", "sub_paint_0", "sub_plate"].contains(&name),
            ["corner", _, x, y, z] if inside => {
                let number = |word: &str| word.parse::<f32>().expect("a number");
                corners.push(vec3(number(x), number(y), number(z)));
            }
            _ => {}
        }
    }
    assert!(corners.len() > 200);
    corners
}

/// The boat in the open sea, with the sub at a place in her frame.
fn by_the_boat(heading: f32, off: Vec3, to: f32) -> World {
    let mut world = at(AFLOAT);
    let boat = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Tender).expect("the boat");
    (boat.pos, boat.heading) = (OPEN.at_height(0.0), heading);
    let place = boat.frame().to_world(off);
    let craft = mine_mut(&mut world);
    (craft.pos, craft.heading) = (place, wrapped(heading + to));
    world
}

#[test]
fn it_is_never_driven_into_the_boat() {
    let corners = corners();
    for heading in [0.0, 0.7, -2.3] {
        for way in 0..8 {
            for (z, tilt, input) in [(AFLOAT, 0.0, ahead()), (-14.0, 0.0, ahead()), (AFLOAT, 0.0, going(|input| (input.up, input.right) = (true, true)))] {
                let from = Vec2::from_angle(way as f32 * TAU / 8.0 + 0.15);
                let mut world = by_the_boat(heading, (from * 170.0).at_height(z), way as f32 * TAU / 8.0 + 0.15 + PI);
                mine_mut(&mut world).tilt = tilt;
                let mut nearest = f32::MAX;
                for _ in 0..300 {
                    step(&mut world, &input);
                    let deep = in_the_boat(&world, &corners);
                    assert!(deep < 0.8, "from {way} at {z} it is {deep} in the boat");
                    let boat = world.crafts.home();
                    nearest = nearest.min((mine(&world).pos - boat.pos).length());
                }
                // From aft it meets the platform, 108 behind her middle.
                assert!(nearest < 130.0, "from {way} it came to {nearest} only");
            }
        }
    }
}

#[test]
fn it_slides_along_the_boat_and_goes_under_her_keel() {
    // Aslant at her side, on past her bow.
    let mut world = by_the_boat(0.4, vec3(-40.0, 60.0, 0.0), -0.5);
    let along = |world: &World| world.crafts.home().frame().to_local(mine(world).pos);
    for _ in 0..200 {
        step(&mut world, &ahead());
    }
    assert!(along(&world).x > 60.0, "it stuck at {:?}", along(&world));
    // Deep enough it passes right under her.
    let mut world = by_the_boat(0.4, vec3(0.0, 90.0, -27.0), -PI / 2.0);
    for _ in 0..160 {
        step(&mut world, &ahead());
    }
    let to = along(&world);
    assert!(to.y < -80.0 && (to.z + 27.0).abs() < 0.01, "under her it came to {to:?}");
    // Coming up right under her it is held by her keel, or let out by her side.
    let mut world = by_the_boat(0.4, vec3(0.0, 3.0, -60.0), 0.0);
    let corners = corners();
    for _ in 0..300 {
        step(&mut world, &rises());
        assert!(in_the_boat(&world, &corners) < 0.8);
    }
}

#[test]
fn the_boat_shoves_it_aside_and_does_not_throw_it() {
    let corners = corners();
    for (off, to) in [(vec3(150.0, 4.0, 0.0), 0.3), (vec3(150.0, -14.0, 0.0), 1.6), (vec3(140.0, 0.0, -9.0), 2.5)] {
        let mut world = by_the_boat(0.0, off, to);
        // Member 1 drives the boat at it.
        let boat = world.crafts.home().id;
        let helm = abyss::boat::STATIONS.iter().find(|station| station.does == abyss::craft::Does::Helm).expect("a helm").to;
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Helm { craft: boat }, helm);
        let mut within = 0;
        for _ in 0..240 {
            let was = mine(&world).pos;
            step(&mut world, &ahead());
            let moved = (mine(&world).pos - was).length();
            assert!(moved < 6.0, "she threw it {moved} in a step");
            within = if in_the_boat(&world, &corners) > 0.8 { within + 1 } else { 0 };
            assert!(within < 60, "it stays in her hull");
        }
        let way = world.crafts.home().pos.x - OPEN.x;
        assert!(way > 200.0, "she went {way}");
    }
}

/// Over a floor that leaves no room under her keel, and among rocks, it is not thrown
/// out from under her either: once it was put down up to 48 units off, past a rock.
#[test]
fn it_is_not_thrown_from_the_boat_over_a_rough_floor() {
    let mut rng = Rng::new(17);
    let made = at(AFLOAT);
    let (mut passes, mut met) = (0, 0);
    while passes < 500 {
        let place = vec2(rng.range_f32(900.0, 5200.0), rng.range_f32(2500.0, 5400.0));
        let deep = -floor_height(place.x, place.y);
        if !(20.0..90.0).contains(&deep) {
            continue;
        }
        let mut world = made.clone();
        let boat = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Tender).expect("the boat");
        (boat.pos, boat.heading) = (place.at_height(0.0), rng.range_f32(-PI, PI));
        let frame = boat.frame();
        let side = if passes % 2 == 0 { 1.0 } else { -1.0 };
        let from = frame.to_world(vec3(rng.range_f32(-90.0, 50.0), side * rng.range_f32(50.0, 90.0), 0.0));
        let z = floor_height(from.x, from.y) + rng.range_f32(9.0, 20.0);
        if world.boat_aground() || sub::stopped(from.ground().at_height(z), 9.0) || z > -12.0 {
            continue;
        }
        let craft = mine_mut(&mut world);
        (craft.pos, craft.heading) = (from.ground().at_height(z), wrapped(frame.heading - side * PI / 2.0 + rng.range_f32(-0.5, 0.5)));
        passes += 1;
        for part in 0..200 {
            let was = mine(&world).pos;
            step(&mut world, &ahead());
            let now = mine(&world).pos;
            let moved = (now - was).length();
            assert!(moved < 6.6, "by the boat at {place:?}, {}, from {from:?}, step {part}: {moved} in a step, to {now:?}", frame.heading);
            met += u32::from(moved < 0.3);
        }
    }
    assert!(met > 1000, "it was stopped in {met} steps only");
}

/// Nor is one that lies among the rocks when the boat is driven at it.
#[test]
fn a_boat_under_way_shoves_it_among_rocks_and_through_none() {
    let mut rng = Rng::new(29);
    let made = at(AFLOAT);
    let helm = abyss::boat::STATIONS.iter().find(|station| station.does == abyss::craft::Does::Helm).expect("a helm").to;
    let (mut passes, mut shoved) = (0, 0);
    while passes < 250 {
        let place = vec2(rng.range_f32(900.0, 5200.0), rng.range_f32(2500.0, 5400.0));
        let heading = rng.range_f32(-PI, PI);
        let lies = place + Vec2::from_angle(heading) * 120.0;
        let floor = floor_height(lies.x, lies.y);
        let mut world = made.clone();
        let boat = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Tender).expect("the boat");
        (boat.pos, boat.heading) = (place.at_height(0.0), heading);
        let id = boat.id;
        let z = AFLOAT.min(floor + rng.range_f32(9.0, 30.0));
        if !(-40.0..-10.0).contains(&floor) || world.boat_aground() || sub::stopped(lies.at_height(z), 8.5) {
            continue;
        }
        let craft = mine_mut(&mut world);
        (craft.pos, craft.heading) = (lies.at_height(z), rng.range_f32(-PI, PI));
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Helm { craft: id }, helm);
        passes += 1;
        for part in 0..200 {
            let was = mine(&world).pos;
            step(&mut world, &ahead());
            let now = mine(&world).pos;
            let moved = (now - was).length();
            assert!(moved < 6.6, "from {place:?}, {heading}, at {lies:?}, step {part}: {moved} in a step, to {now:?}");
            assert!(!sub::stopped(now, 7.9), "it is in a rock at {now:?}");
            shoved += u32::from(moved > 0.5);
        }
    }
    assert!(shoved > 1000, "it was shoved in {shoved} steps only");
}

/// One that lies in the boat's stern among rocks, as a longer boat may find it as an old
/// save is opened, comes out of her with nobody in it.
#[test]
fn one_left_in_her_stern_among_rocks_comes_out() {
    for (at_, heading, off) in [((532.17, 5191.52), -0.188, vec3(-72.2, 0.2, -13.8)), ((2204.66, 5750.81), -1.978, vec3(-76.7, -5.2, -10.7))] {
        for turn in 0..8 {
            let mut world = at(AFLOAT);
            let boat = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Tender).expect("the boat");
            (boat.pos, boat.heading) = (vec2(at_.0, at_.1).at_height(0.0), heading);
            let place = boat.frame().to_world(off);
            let craft = mine_mut(&mut world);
            (craft.pos, craft.heading) = (place, turn as f32 * PI / 4.0);
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos) = (At::Water, OPEN.at_height(-30.0));
            for _ in 0..200 {
                let was = mine(&world).pos;
                step(&mut world, &Input::NONE);
                assert!((mine(&world).pos - was).length() < 6.0);
            }
            let craft = mine(&world);
            assert!(!world.crafts.home().holds(craft.pos, 5.0, world.tick), "by {at_:?}, turned {turn}: it is still in her at {:?}", craft.pos);
        }
    }
}

#[test]
fn a_large_sub_that_comes_up_does_not_keep_it_in_her_hull() {
    let mut world = at(AFLOAT);
    let mut run = |off: Vec3| {
        let id = world.add_craft(CraftKind::Grampus, OPEN.at_height(-world.tuning.vessels.drive.draught), 0.0);
        let place = world.crafts.get(id).expect("she").frame().to_world(off).ground().at_height(AFLOAT);
        mine_mut(&mut world).pos = place;
        for _ in 0..80 {
            let was = mine(&world).pos;
            step(&mut world, &Input::NONE);
            let moved = (mine(&world).pos - was).length();
            assert!(moved < 6.0, "she threw it {moved} in a step");
        }
        let (large, radius) = (world.crafts.get(id).expect("she"), world.tuning.sub.radius);
        assert!(!large.holds(mine(&world).pos, radius - 0.1, world.tick), "from {off:?} it is still in her");
        world.crafts.list.retain(|craft| craft.id != id);
    };
    run(vec3(0.0, 6.0, 0.0));
    run(vec3(60.0, -20.0, 0.0));
}

/// Nor does she keep one that lies at the boat's side as she comes there: the two hulls
/// once pushed it back and forth for good, and it stayed in hers.
#[test]
fn one_between_the_boat_and_a_large_sub_comes_out_of_both() {
    let made = {
        let mut world = by_the_boat(0.0, vec3(0.0, 45.0, 0.0), 0.0);
        let id = world.add_craft(CraftKind::Grampus, OPEN.at_height(-world.tuning.vessels.drive.draught), 0.0);
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Helm { craft: id }, abyss::craft::grampus::STATIONS[0].feet);
        world
    };
    let mut rng = Rng::new(3);
    let mut pressed = 0;
    for pass in 0..150 {
        let mut world = made.clone();
        let side = if pass % 2 == 0 { 1.0 } else { -1.0 };
        let off = vec3(rng.range_f32(-90.0, 50.0), side * rng.range_f32(38.0, 60.0), 0.0);
        // She comes at it from out there, aslant.
        let from = side * PI / 2.0 + rng.range_f32(-0.9, 0.9);
        let boat = world.crafts.home().pos;
        let place = boat + off;
        let id = world.crew.get(1).helm().expect("her helm");
        let craft = world.crafts.get_mut(id).expect("she");
        craft.pos = (place.ground() + Vec2::from_angle(from) * 260.0).at_height(craft.pos.z);
        (craft.heading, craft.order) = (wrapped(from + PI), rng.range_f32(2.0, 4.99) as u8);
        let craft = mine_mut(&mut world);
        (craft.pos, craft.heading) = (place, rng.range_f32(-PI, PI));
        for _ in 0..900 {
            let was = mine(&world).pos;
            step(&mut world, &Input::NONE);
            // Each of them shoves it as far as one may in a step.
            let moved = (mine(&world).pos - was).length();
            assert!(moved < 10.1, "pass {pass}: they threw it {moved} in a step");
        }
        let (now, tick) = (mine(&world).pos, world.tick);
        assert!(!world.crafts.walls(now, 7.5, tick), "pass {pass}: it is still in her at {:?} from the boat", now - boat);
        assert!(!world.crafts.home().holds(now, 5.0, tick), "pass {pass}: it is in the boat");
        pressed += u32::from((now - place).length() > 20.0);
    }
    assert!(pressed > 20, "she came to it {pressed} times");
}

#[test]
fn a_shore_stops_it_and_there_is_water_to_get_out_in() {
    let middle = CAY;
    for way in 0..8 {
        let out = Vec2::from_angle(way as f32 * TAU / 8.0);
        let radius = Tuning::default().sub.radius;
        // From where it floats free, that way off the cay.
        let from = (10..80).map(|far| middle + out * (far as f32 * 10.0)).find(|at| !sub::stopped(at.at_height(AFLOAT), radius));
        let mut world = at(AFLOAT);
        let craft = mine_mut(&mut world);
        craft.pos = (from.expect("water") + out * 30.0).at_height(AFLOAT);
        if sub::stopped(craft.pos, radius) {
            craft.pos = from.expect("water").at_height(AFLOAT);
        }
        craft.heading = heading_tilt((middle - craft.pos.ground()).at_height(0.0)).0;
        for _ in 0..200 {
            step(&mut world, &ahead());
        }
        let at = mine(&world).pos;
        assert!(floor_height(at.x, at.y) < -radius && mine(&world).vel.length() < 90.0);
        step(&mut world, &Input::NONE);
        step(&mut world, &Input::NONE.holding(USE));
        let diver = world.crew.get(1);
        assert!(matches!(diver.at, At::Water | At::Ashore), "from {way} they are {:?}", diver.at);
        assert!(!world.crafts.hold(diver.pos, 2.0, world.tick), "they are in a hull");
        for _ in 0..30 {
            step(&mut world, &Input::NONE);
        }
    }
}

#[test]
fn one_boards_it_from_the_water_and_leaves_it_there() {
    let mut world = at(AFLOAT);
    let id = mine(&world).id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, (OPEN + vec2(0.0, 24.0)).at_height(SWIM_TOP));
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: id }));
    let press = Input::NONE.holding(USE);
    step(&mut world, &press);
    assert_eq!(world.crew.get(1).helm(), Some(id));
    step(&mut world, &Input::NONE);
    step(&mut world, &press);
    let diver = world.crew.get(1);
    assert_eq!(diver.at, At::Water);
    assert!(diver.pos.z <= SWIM_TOP && !world.crafts.hold(diver.pos, 2.0, world.tick), "they are at {:?}", diver.pos);

    // And one whose hull is lost there swims, while it goes down.
    let mut world = at(AFLOAT);
    mine_mut(&mut world).hull.points = 1;
    let pos = mine(&world).pos;
    world.life.creatures.clear();
    let tuning = world.tuning.life.clone();
    world.life.loose(&mut world.ids, &tuning, Kind::Snapper, pos + vec3(0.0, 0.0, -30.0));
    let mut lost = false;
    for _ in 0..600 {
        let mut events = Vec::new();
        world.step(&Input::NONE, &mut events);
        world.check_invariants().expect("a sound world");
        if events.iter().any(|event| matches!(event, Event::CraftLost { .. })) {
            lost = true;
            assert_eq!(world.crew.get(1).at, At::Water);
            break;
        }
    }
    assert!(lost, "it was not lost");
    for _ in 0..120 {
        step(&mut world, &Input::NONE);
    }
    assert!(world.crafts.list.iter().any(|craft| craft.kind == CraftKind::Pike && craft.pos.z < -10.0), "it goes down");
}

#[test]
fn a_hunter_bites_one_that_floats() {
    let mut world = at(AFLOAT);
    let (id, pos) = (mine(&world).id, mine(&world).pos);
    let tuning = world.tuning.life.clone();
    world.life.creatures.clear();
    world.life.loose(&mut world.ids, &tuning, Kind::Snapper, pos + vec3(60.0, 0.0, -40.0));
    let mut events = Vec::new();
    for _ in 0..600 {
        world.step(&Input::NONE, &mut events);
    }
    let bitten = events.iter().any(|event| matches!(event, Event::Bitten { who: Quarry::Craft(it), .. } if *it == id));
    assert!(bitten, "the surface is no safe place");
}

#[test]
fn a_torpedo_runs_on_under_the_waves_and_one_aimed_down_finds_the_floor() {
    for tilt in [-0.9, 0.0, 0.8] {
        let mut world = at(AFLOAT);
        mine_mut(&mut world).tilt = tilt;
        let from = mine(&world).pos;
        let mut events = step(&mut world, &Input::NONE.holding(FIRE));
        for _ in 0..140 {
            for torpedo in &world.arms.torpedoes {
                assert!(torpedo.pos.z <= RUNS && (torpedo.way.length() - 1.0).abs() < 0.01);
            }
            events.extend(step(&mut world, &Input::NONE));
        }
        let burst = events.iter().find_map(|event| match event {
            Event::Exploded { at: [x, y, z], .. } => Some(vec3(*x, *y, *z)),
            _ => None,
        });
        let burst = burst.expect("it burst");
        let floor = floor_height(burst.x, burst.y);
        if tilt > 0.0 {
            assert!(burst.z - floor < 12.0 || (burst - from).length() > 400.0, "at {burst:?} over {floor}");
        } else {
            assert_eq!(burst.z, RUNS, "a look {tilt} down");
            assert!((burst - from).length() > 400.0, "it ran {}", (burst - from).length());
        }
    }
}

#[test]
fn ore_in_the_shallows_is_cut_from_the_surface() {
    let radius = Tuning::default().sub.radius;
    // A node 30 to 60 deep with water over it, seen from a little to its side.
    let nodes = (0..seabed::all_spots().len() as u32).map(abyss::mining::Node::whole);
    let place = nodes.filter(|node| node.is_cut() && node.ore() == Ore::Copper && (-60.0..-30.0).contains(&node.heart().z)).find_map(|node| {
        (0..8).map(|way| node.heart().ground() + Vec2::from_angle(way as f32 * PI / 4.0) * 24.0).find_map(|at| {
            let from = at.at_height(AFLOAT);
            (!sub::stopped(from, radius) && !seabed::floor_between(from, node.heart())).then_some((from, node.heart()))
        })
    });
    let (from, heart) = place.expect("copper in the shallows");
    let mut world = at(AFLOAT);
    let tuning = world.tuning.sub.clone();
    let craft = mine_mut(&mut world);
    craft.pos = from;
    sub::face(craft, heart, &tuning);
    let mut mined = false;
    for _ in 0..400 {
        mined |= step(&mut world, &Input::NONE.holding(MINE)).iter().any(|event| matches!(event, Event::Mined { .. }));
    }
    assert!(mined, "nothing was cut from {from:?} at {heart:?}");
    assert_eq!(mine(&world).pos.z, AFLOAT, "it floats as it cuts");
}

#[test]
fn it_is_told_once_as_the_canopy_breaks_the_water_each_way() {
    let mut world = at(-34.0);
    let mut told = Vec::new();
    let mut run = |world: &mut World, input: &Input, steps: u32| {
        for _ in 0..steps {
            for event in step(world, input) {
                if let Event::Vessel(vessel @ (VesselEvent::Surfaced { .. } | VesselEvent::Submerged { .. })) = &event {
                    assert_eq!(World::sound(&event), Some("splash_in"));
                    assert_eq!(World::sound_place(&event), Some(vessel.at()));
                    told.push(matches!(vessel, VesselEvent::Surfaced { .. }));
                }
            }
        }
    };
    run(&mut world, &rises(), 200);
    run(&mut world, &sinks(), 6);
    run(&mut world, &Input::NONE, 100);
    run(&mut world, &sinks(), 60);
    assert_eq!(told, [true, false]);
}

/// Seen from over the water, what of its hull is in it is drawn under the water
/// alone, and what is out of it in the clear.
#[test]
fn over_the_water_only_what_is_out_of_it_is_drawn() {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    assert_eq!(abyss::pieces::DRY.len(), 15, "every solid of it but the propeller");
    let mut told = BTreeSet::new();
    for z in [AFLOAT, -4.0, -8.0] {
        let mut world = at(z);
        mine_mut(&mut world).fits.put(0, Fitting::PikePlating).expect("it is its own");
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        let (mut scene, mut wet, mut dry) = (0, 0, 0);
        for command in d.commands() {
            match &command.op {
                Op::Scene { .. } => scene += 1,
                Op::Solid { name: solid, .. } if solid.starts_with("sub") => {
                    let slab = solid.contains("__over");
                    // The sky is a scene, then what is under the water, then what is over it.
                    assert_eq!(slab, scene == 3, "{solid} in scene {scene}");
                    if slab { dry += 1 } else { wet += 1 }
                    if slab {
                        told.insert(solid.to_string());
                        let solid = assets.mesh(solid).expect("a solid");
                        let low = solid.corners().iter().map(|corner| corner.height).fold(f32::MAX, f32::min);
                        assert!(world.crafts.list.iter().any(|craft| craft.pos.z + low >= -1.01), "{low}");
                    }
                }
                _ => {}
            }
        }
        assert!(wet > 8 && (dry > 0) == (z > -7.0), "{wet} and {dry} at {z}");
    }
    assert!(told.len() > 20);
}

/// Its lower half is seen through the water, so nothing of what is behind that may be
/// drawn over the water: the boat's ladders and a friend once lay on its pod.
#[test]
fn what_is_behind_it_in_the_water_is_not_drawn_over_it() {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    // What of some solids is drawn over the water: how many, and how low each reaches.
    let over = |world: &World, tag: (&str, u32), starts: &str| -> Vec<f32> {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        let mut scene = 0;
        let mut lows = Vec::new();
        for command in d.commands() {
            match &command.op {
                Op::Scene { .. } => scene += 1,
                Op::Solid { name, pos, orient, scale, .. } if scene == 3 && name.starts_with(starts) && command.tag.is_some_and(|had| (had.kind, had.id) == tag) => {
                    let turn = orient.unwrap_or(Turn3::NONE);
                    let corners = assets.mesh(name).expect("a solid").corners().iter();
                    let lowest = corners.map(|corner| (*pos + turn.apply(vec3(corner.x, corner.y, corner.height) * *scale)).z);
                    lows.push(lowest.fold(f32::MAX, f32::min));
                }
                _ => {}
            }
        }
        assert_eq!(scene, 3, "the eye is over the water");
        lows
    };
    // By the boat's ladder of rope, seen from the water beyond it.
    let mut world = by_the_boat(0.4, vec3(-20.0, 60.0, 0.0), 0.0);
    world.tick = 300;
    let frame = world.crafts.home().frame();
    let boat = world.crafts.home().id;
    let looks = |world: &mut World, member: u8, from: Vec3, to: Vec3| {
        let (from, to) = (frame.to_world(from), frame.to_world(to));
        let (heading, tilt) = heading_tilt(to - from);
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, from, heading, tilt);
    };
    looks(&mut world, 1, vec3(-20.0, 110.0, -3.0), vec3(-20.0, 30.0, 2.0));
    for ladder in ["boat_rope", "boat_ladder"] {
        let lows = over(&world, ("boat", boat), ladder);
        assert!(!lows.is_empty() && lows.iter().all(|low| *low > -7.0), "{ladder}: {lows:?}");
    }
    // A friend in the water: behind it, and then beside it.
    world.step_players(&[1, 2].map(|member| Input { member, ..Input::NONE }), &mut Vec::new());
    looks(&mut world, 1, vec3(-20.0, 160.0, -3.0), vec3(-20.0, 68.0, 0.0));
    mine_mut(&mut world).pos = frame.to_world(vec3(-20.0, 90.0, 0.0));
    looks(&mut world, 2, vec3(-20.0, 68.0, -7.0), vec3(60.0, 68.0, -7.0));
    let behind = over(&world, ("diver", 2), "diver").len();
    looks(&mut world, 2, vec3(40.0, 68.0, -7.0), vec3(120.0, 68.0, -7.0));
    let beside = over(&world, ("diver", 2), "diver").len();
    assert!(beside > 10 && behind * 3 < beside, "{behind} parts of them behind it and {beside} beside it");
}

#[test]
fn a_save_keeps_it_afloat_and_in_mid_fall() {
    for z in [AFLOAT, 20.0] {
        let mut world = at(z);
        for _ in 0..3 {
            step(&mut world, &Input::NONE);
        }
        assert!(z == AFLOAT || mine(&world).pos.z > 15.0);
        let save = world.save().expect("a save");
        let mut again = World::load(5, Tuning::default(), &save).expect("its own save");
        assert!((mine(&again).pos - mine(&world).pos).length() < 0.01);
        for _ in 0..120 {
            step(&mut again, &Input::NONE);
        }
        assert_eq!(mine(&again).pos.z, AFLOAT);
    }
}

#[test]
fn one_let_go_of_over_the_water_falls_on_it_and_keeps_its_way() {
    let mut world = at(24.0);
    mine_mut(&mut world).vel = vec3(30.0, 0.0, 0.0);
    let mut fell = 0;
    while mine(&world).pos.z > AFLOAT {
        let was = mine(&world).pos;
        step(&mut world, &Input::NONE);
        assert!((mine(&world).pos.x - was.x - 0.5).abs() < 0.01);
        fell += 1;
    }
    assert!((30..70).contains(&fell), "it fell for {fell} steps");
}

/// What of the hint bar a pilot reads there.
#[test]
fn the_bar_says_dive_on_the_water_and_rise_under_it() {
    let words = |world: &World| format!("{:?}", abyss::hud::hints(world, 1));
    let up = words(&at(AFLOAT));
    assert!(up.contains("dive") && !up.contains("rise"), "{up}");
    let under = words(&at(-30.0));
    assert!(under.contains("rise") && under.contains("sink") && !under.contains("dive"), "{under}");
}

/// The eye is never in the boat with her hull behind it: it comes nearer at once and
/// draws back little by little.
#[test]
fn the_boat_does_not_stand_between_the_pilot_s_eye_and_the_sub() {
    let mut world = by_the_boat(0.0, vec3(0.0, 40.0, 0.0), 0.0);
    let turns = going(|input| input.look = (9, 0));
    let (mut was, mut nearest) = (None, f32::MAX);
    for _ in 0..280 {
        step(&mut world, &turns);
        let (eye, _) = world.view(0);
        assert!(!world.crafts.home().holds(eye, 1.0, world.tick), "the eye is in the boat at {eye:?}");
        let off = eye - mine(&world).pos;
        if let Some(was) = was.replace(off) {
            let back = off.ground().length() - Vec3::ground(was).length();
            assert!(back < 7.0, "it jumped back {back}");
            nearest = nearest.min(off.ground().length());
        }
    }
    assert!(nearest < 40.0, "nothing was in its way: it came to {nearest}");
}

/// A sub under way at a place, its pilot looking a way.
fn under_way(pos: Vec3, heading: f32, tilt: f32) -> World {
    let mut world = at(-40.0);
    let craft = mine_mut(&mut world);
    (craft.pos, craft.heading, craft.tilt) = (pos, heading, tilt);
    world
}

/// A drive by its name: how it begins, and what is held for how many steps.
type Drive = (String, World, Vec<(Input, u32)>);

/// The eye once stood in a boulder or an arch that the sub had just passed, and the
/// picture was all rock. It comes nearer at once, and goes back little by little.
#[test]
fn no_rock_holds_the_pilot_s_eye_as_they_drive_through_the_reef() {
    let ahead = |x: i16, y: i16| going(|input| (input.up, input.look) = (true, (x, y)));
    let mut drives: Vec<Drive> = Vec::new();
    // Low over the reef, from its middle every way, with a look about.
    for way in 0..16 {
        let from = vec3(3072.0, 4500.0, 0.0);
        let from = from.ground().at_height(floor_height(from.x, from.y) + 24.0);
        let weaves = (0..14).map(|n| (ahead(if n % 2 == 0 { 9 } else { -9 }, [0, 3, -3][n % 3]), 40)).collect();
        drives.push((format!("the reef, way {way}"), under_way(from, way as f32 * TAU / 16.0, 0.0), weaves));
    }
    // Level over the arches of the reef and through the large ones, there and back.
    let arches = [((3080.0, 4584.0), 1.5), ((2776.0, 4344.0), 0.1), ((2960.0, 3520.0), 0.2 + PI / 2.0), ((2560.0, 2880.0), 0.5 + PI / 2.0)];
    for ((x, y), heading) in arches {
        for heading in [heading, heading + PI] {
            let by = |far: f32, z: f32| (vec2(x, y) + Vec2::from_angle(heading) * far).at_height(z);
            let free = |z: &f32| (-14..=14).all(|part| !seabed::solid(by(part as f32 * 5.0, *z), 9.0));
            let z = (0..80).map(|up| floor_height(x, y) + 9.0 + up as f32).find(free);
            let z = z.unwrap_or_else(|| panic!("no way by the arch at {x}, {y}"));
            drives.push((format!("the arch at {x}, {y}, {heading}"), under_way(by(-70.0, z), heading, 0.0), vec![(ahead(0, 0), 200)]));
        }
    }
    // The way of the picture that showed it: down by the arch at the blue hole's rim
    // and up again.
    let start = World::new(1, Tuning { start: "afloat".into(), ..Tuning::default() });
    let up = going(|input| (input.up, input.a) = (true, true));
    drives.push(("down and up by the arch".into(), start, vec![(ahead(0, 0), 10), (ahead(0, 30), 6), (ahead(0, 0), 44), (ahead(0, -60), 6), (up, 60)]));
    // Up against the walls of the tunnels, under their roofs.
    for (n, (place, _)) in tunnel_places().enumerate() {
        for way in 0..4 {
            let heading = way as f32 * TAU / 4.0 + n as f32;
            drives.push((format!("the tunnel at {place:?}, {heading}"), under_way(place, heading, 0.0), vec![(ahead(3, 0), 60)]));
        }
    }
    let (mut held, mut nearer, mut leaps, mut steps, mut most) = (0, 0, 0, 0, 0.0_f32);
    for (name, mut world, script) in drives {
        let mut was: Option<(Vec3, bool)> = None;
        for (input, long) in script {
            // How far the pilot's look itself swings it.
            let swings = Vec2::new(f32::from(input.look.0), f32::from(input.look.1)).length() * world.tuning.sub.sensitivity * 75.0;
            for _ in 0..long {
                step(&mut world, &input);
                let (eye, craft) = (world.view(0).0, mine(&world));
                assert!(!seabed::solid(eye, 2.0), "{name}: the eye is in rock at {eye:?}, step {steps}");
                assert!(!seabed::floor_between(craft.pos, eye), "{name}: rock between {:?} and the eye at {eye:?}", craft.pos);
                held += u32::from(seabed::solid(sub::eye_line(craft, &world.tuning.camera, sub::lift(craft, &world.tuning.camera)).1, 0.0));
                let (off, up) = (eye - craft.pos, sub::up(craft));
                nearer += u32::from(off.length() < 50.0);
                if let Some((was, _)) = was.filter(|was| was.1 == up) {
                    // It comes nearer at once, and does nothing else so.
                    if off.length() < was.length() - 4.0 {
                        leaps += 1;
                    } else {
                        most = most.max((off - was).length() - swings);
                    }
                }
                was = Some((off, up));
                steps += 1;
            }
        }
    }
    println!("{steps} steps: {held} would be in rock, {nearer} nearer, {leaps} leaps, else {most} a step");
    assert!(held > 100 && nearer > 100, "rock is in the way in {held} steps, and it came nearer in {nearer}");
    assert!(most < 4.0, "the eye moved {most} in a step");
    assert!(leaps * 200 < steps, "{leaps} leaps in {steps} steps");
}
