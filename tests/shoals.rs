//! The fish in shoals: their lanes, and how they part for what swims among them.

use abyss::craft::CraftKind;
use abyss::crew::At;
use abyss::life::Kind;
use abyss::seabed::{EAST, SOUTH, Zone, floor_height, solid};
use abyss::shoals::{self, Scare, parted};
use abyss::{Tuning, World};
use engine::prelude::*;

const REEF: Vec3 = vec3(3130.0, 4290.0, -30.0);

/// Every fish of the shoals near a place, in the same order each time, with the way each
/// faces and its shoal.
fn fish(eye: Vec3, tick: u32, scares: &[Scare]) -> Vec<(Vec3, Vec3, u32)> {
    let mut d = DrawList::new();
    shoals::draw(&mut d, eye, 700.0, tick, scares, (&|_, _| false, &|_, _| false));
    (d.commands().iter())
        .filter_map(|command| match command.op {
            Op::Solid { pos, orient, .. } => Some((pos, orient.expect("a fish lies some way").apply(vec3(1.0, 0.0, 0.0)), command.tag.map_or(0, |tag| tag.id))),
            _ => None,
        })
        .collect()
}

/// Over all the sea, no lane goes through anything, and the reef is thick with fish: each
/// of its squares with room for them has some, and most of those three shoals.
#[test]
fn the_lanes_go_through_open_water() {
    let lanes = shoals::lanes(vec2(EAST, SOUTH) * 0.5, EAST.max(SOUTH));
    assert!(lanes.len() > 310, "{} shoals", lanes.len());
    let (mut all, mut struck) = (0, 0);
    for (lane, name, count) in &lanes {
        assert!(*count >= 2 && lane.long() > 60.0, "{count} {name} on {:.0}", lane.long());
        for step in 0..(lane.long() / 4.0) as u32 {
            let at = lane.at(step as f32 * 4.0);
            assert!(at.z < -8.0, "{name} at {at:?}");
            (all, struck) = (all + 1, struck + u32::from(solid(at, 3.0) || at.z < floor_height(at.x, at.y) + 4.0));
        }
    }
    // The lip of a cliff or of a tunnel's mouth may come nearer than it is looked for.
    assert!(struck * 1000 < all, "{struck} of {all} places of the lanes are in something");
    let squares = (0..(EAST / 300.0) as i32).flat_map(|i| (0..(SOUTH / 300.0) as i32).map(move |j| vec2(i as f32 + 0.5, j as f32 + 0.5) * 300.0));
    // One with its middle in the air or on a shallow has no room.
    let deep = |at: Vec2| (-1..2).all(|x| (-1..2).all(|y| floor_height(at.x + x as f32 * 75.0, at.y + y as f32 * 75.0) < -35.0));
    let (mut with, mut three, mut of) = (0, 0, 0);
    for at in squares.filter(|at| Zone::at(*at).is_reef() && deep(*at)) {
        let shoals = shoals::lanes(at, 1.0).len();
        (with, three, of) = (with + i32::from(shoals > 0), three + i32::from(shoals == 3), of + 1);
    }
    assert!(of > 6 && with == of && three * 2 > of, "of {of} squares of the reef {with} have shoals, {three} have three");
}

/// A lane closes on itself, and a fish on it never jumps or turns about in a step.
#[test]
fn fish_swim_on_without_a_jump() {
    for from in [0, 5_000, 4_000_000] {
        let mut was = fish(REEF, from, &[]);
        let mut looked = 0;
        for tick in from + 1..from + 1500 {
            let now = fish(REEF, tick, &[]);
            for (from, to, turned) in pairs(&was, &now, REEF).filter(|(from, _, _)| (*from - REEF).length() > 60.0) {
                let went = to - from;
                // Over a cliff they rise fast.
                assert!(went.ground().length() < 1.2 && went.z.abs() < 3.0, "{from:?} to {to:?} in step {tick}");
                assert!(turned > 0.9, "one at {to:?} turned about in step {tick}");
                looked += 1;
            }
            was = now;
        }
        assert!(looked > 60 * 1500, "{looked} fish");
    }
}

/// Each fish of two pictures with where it went between them and how alike it faces: of
/// the shoals that are whole in both.
fn pairs<'a>(was: &'a [(Vec3, Vec3, u32)], now: &'a [(Vec3, Vec3, u32)], eye: Vec3) -> impl Iterator<Item = (Vec3, Vec3, f32)> + 'a {
    let of = |all: &'a [(Vec3, Vec3, u32)], id: u32| all.iter().filter(move |fish| fish.2 == id);
    let mut ids: Vec<u32> = now.iter().map(|fish| fish.2).collect();
    ids.dedup();
    let whole = move |id: &u32| of(was, *id).count() == of(now, *id).count() && of(now, *id).chain(of(was, *id)).all(|fish| (fish.0 - eye).length() < 600.0);
    ids.into_iter().filter(whole).flat_map(move |id| of(was, id).zip(of(now, id)).map(|(a, b)| (a.0, b.0, a.1.dot(b.1))))
}

/// The fish of a shoal go the same way.
#[test]
fn a_shoal_goes_one_way() {
    let all = fish(REEF, 900, &[]);
    let alike = |(at, faces, shoal): &(Vec3, Vec3, u32)| {
        all.iter().filter(|(other, _, of)| of == shoal && other != at && (*other - *at).length() < 14.0).map(|(_, way, _)| way.dot(*faces)).collect::<Vec<f32>>()
    };
    let near: Vec<f32> = all.iter().flat_map(alike).collect();
    let same = near.iter().filter(|dot| **dot > 0.7).count();
    assert!(near.len() > 200 && same * 100 > near.len() * 85, "{same} of {} go one way", near.len());
}

/// What is in a scare is moved out of it, what is at its rim stays, and nothing is carried
/// past what was farther out.
#[test]
fn fish_part_and_never_cross() {
    let scare = shoals::scare(REEF, Vec3::ZERO, 60.0, true);
    let mut last = 0.0;
    for far in 1..80 {
        let at = REEF + vec3(far as f32, 0.0, 0.0);
        let off = (parted(at, &[scare], 0.0, Vec3::ZERO) - REEF).length();
        assert!(off >= last && off >= far as f32, "{far} goes to {off}");
        assert!(far < 60 || (off - far as f32).abs() < 1e-3, "{far} goes to {off}");
        last = off;
    }
    assert!((parted(REEF + vec3(12.0, 0.0, 0.0), &[scare], 0.0, Vec3::ZERO) - REEF).length() > 24.0);
}

/// A shark through the middle of a shoal opens it: none is near it, the water it came
/// through stays empty a while, and then they close again. None of them jumps at it.
#[test]
fn a_shark_scatters_them_and_they_come_back() {
    let mut world = World::new(1, Tuning { start: "dive".into(), ..Tuning::default() });
    world.life.creatures.clear();
    let diver = world.crew.get(1).pos;
    let way = vec3(0.8, 0.6, 0.0);
    let id = {
        let World { life, ids, tuning, .. } = &mut world;
        life.loose(ids, &tuning.life, Kind::Shark, diver)
    };
    let middle = |tick: u32| {
        let all = shoals::middles(diver.ground(), 500.0, tick);
        all.iter().filter(|(_, name)| *name == "fish_blush").map(|(at, _)| *at).min_by(|a, b| (*a - diver).length().total_cmp(&(*b - diver).length())).unwrap()
    };
    let (mut nearest, mut fastest, mut before, mut through) = (f32::MAX, 0.0f32, 0, Vec3::ZERO);
    let mut was: Vec<(Vec3, Vec3, u32)> = Vec::new();
    let close = |all: &[(Vec3, Vec3, u32)], at: Vec3, reach: f32| all.iter().filter(|(fish, _, _)| (*fish - at).length() < reach).count();
    for step in 0..420u32 {
        let mut runner = Run::from_state(world, 0, Script::parse_for::<World>("wait:1").unwrap()).runner();
        runner.run_to(1);
        world = runner.into_state();
        world.life.creatures.retain(|one| one.id == id);
        let along = step as f32 - 120.0;
        let at = middle(world.tick) + way * along.min(260.0);
        if let Some(shark) = world.life.creatures.first_mut() {
            (shark.pos, shark.vel) = (at, way * 60.0);
        }
        let now = fish(diver, world.tick, &world.scares());
        if step == 20 {
            before = close(&fish(diver, world.tick, &[]), middle(world.tick), 30.0);
        }
        if (118..123).contains(&step) {
            nearest = nearest.min(now.iter().map(|(fish, _, _)| (*fish - at).length()).fold(f32::MAX, f32::min));
            through = at;
        }
        if step == 150 {
            assert!(close(&now, through, 16.0) <= 1, "{} are where it went", close(&now, through, 16.0));
        }
        for (from, to, _) in pairs(&was, &now, diver) {
            fastest = fastest.max((to - from).length());
        }
        was = now;
    }
    assert!(fastest < 5.0, "one went {fastest:.1} in a step");
    assert!(nearest > 12.0, "one is {nearest:.1} from the shark");
    let after = close(&was, middle(world.tick), 30.0);
    assert!(before > 6 && after * 10 >= before * 8, "{before} round its middle, and {after} after");
}

/// A world that was only just loaded has its fish, out of the diver's way.
#[test]
fn a_world_just_loaded_has_scares() {
    let world = World::new(1, Tuning { start: "dive".into(), ..Tuning::default() });
    let text = serde_json::to_string(&world).unwrap();
    assert!(!text.contains("alarms"));
    let loaded: World = serde_json::from_str(&text).unwrap();
    assert!(loaded.scares().iter().any(|scare| (scare.at - loaded.crew.get(1).pos).length() < 1.0));
}

/// As it goes on from there, none of them is anywhere else in the next step.
#[test]
fn nothing_jumps_as_a_loaded_world_goes_on() {
    let mut world = World::new(1, Tuning { start: "dive".into(), ..Tuning::default() });
    world.life.creatures.clear();
    let world = after(world, 200);
    let loaded: World = serde_json::from_str(&serde_json::to_string(&world).unwrap()).unwrap();
    let eye = loaded.crew.get(1).pos;
    let was = fish(eye, loaded.tick, &loaded.scares());
    let next = after(loaded, 1);
    let now = fish(eye, next.tick, &next.scares());
    let most = pairs(&was, &now, eye).map(|(from, to, _)| (to - from).length()).fold(0.0, f32::max);
    assert!(was.len() > 50 && most < 2.0, "one of {} goes {most:.1}", was.len());
}

fn after(world: World, count: u32) -> World {
    steps(world, &format!("wait:{count}"))
}

fn steps(world: World, script: &str) -> World {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).unwrap());
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

/// Among hunters by the dozen, round a large sub and with a diver in the middle of their
/// lane, no fish is over on the other side in a step.
#[test]
fn nothing_scares_them_into_a_jump() {
    for start in ["sharks", "grampus", "slope", "dive"] {
        let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
        let mut eyes = vec![world.body(1)];
        if start == "dive" {
            let lanes = shoals::lanes(world.body(1).ground(), 300.0);
            world.crew.get_mut(1).pos = lanes[0].0.at(50.0);
        } else {
            eyes.extend(world.life.creatures.iter().filter(|one| one.kind.hunts()).take(3).map(|one| one.pos));
        }
        let mut was: Vec<_> = eyes.iter().map(|eye| fish(*eye, world.tick, &world.scares())).collect();
        let mut looked = 0;
        for _ in 0..300 {
            world = after(world, 1);
            let scares = world.scares();
            for (eye, was) in eyes.iter().zip(&mut was) {
                let now = fish(*eye, world.tick, &scares);
                for (from, to, _) in pairs(was, &now, *eye) {
                    looked += 1;
                    assert!((to - from).length() < 5.0, "{start}: one went {:.1} in step {}", (to - from).length(), world.tick);
                }
                *was = now;
            }
        }
        assert!(looked > 300 * 30, "{start}: {looked}");
    }
}

/// One who swims or drives against a rock among them stops and goes by turns, and the fish
/// do not go to and fro with it.
#[test]
fn nothing_held_at_a_rock_has_them_jump() {
    let place = vec3(5982.5, 4880.0, -100.0);
    for start in ["dive", "slope"] {
        let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
        let diver = world.crew.get_mut(1);
        (diver.heading, diver.tilt) = (std::f32::consts::FRAC_PI_2, 0.5);
        let drives = match diver.at {
            At::Helm { craft } => Some(craft),
            _ => None,
        };
        match drives {
            Some(id) => {
                let craft = world.crafts.list.iter_mut().find(|craft| craft.id == id).unwrap();
                (craft.pos, craft.vel, craft.heading, craft.tilt) = (place, Vec3::ZERO, std::f32::consts::FRAC_PI_2, 0.5);
            }
            None => (diver.pos, diver.vel) = (place, Vec3::ZERO),
        }
        let (mut was, mut looked) = (Vec::new(), 0);
        for step in 0..400 {
            world.life.creatures.clear();
            world = steps(world, "up:1");
            world.life.creatures.clear();
            let eye = world.body(1);
            let now = fish(eye, world.tick, &world.scares());
            // Not as it is put there: it was nowhere before.
            for (from, to, _) in pairs(&was, &now, eye).filter(|(from, ..)| step > 40 && (*from - eye).length() < 120.0) {
                looked += 1;
                assert!((to - from).length() < 5.0, "{start}: one went {:.1} in step {step}", (to - from).length());
            }
            was = now;
        }
        assert!(looked > 400, "{start}: {looked}");
    }
}

/// A shoal whose lane goes through the large sub goes over and under her, and not through
/// her plates.
#[test]
fn a_shoal_goes_round_the_large_sub() {
    let mut world = World::new(1, Tuning { start: "grampus".into(), ..Tuning::default() });
    let lanes = shoals::lanes(vec2(EAST, SOUTH) * 0.5, EAST.max(SOUTH));
    // She lies across a lane with room over and under her, where its shoal comes by.
    let clear = |at: Vec3| at.z < -50.0 && [-120.0, 0.0, 120.0].iter().all(|x| [-120.0, 0.0, 120.0].iter().all(|y| at.z > floor_height(at.x + x, at.y + y) + 46.0));
    let room = |lane: &shoals::Lane| (0..(lane.long() / 20.0) as u32).map(|n| n as f32 * 20.0).find(|far| clear(lane.at(*far)));
    let mut inside = (0, 0);
    let crossed = lanes.iter().filter(|lane| lane.2 > 20).filter_map(|(lane, ..)| room(lane).map(|far| (lane, far)));
    for (lane, far) in crossed.take(4) {
        let (at, next) = (lane.at(far), lane.at(far + 4.0));
        let way = next - at;
        let (heading, _) = abyss::ways::heading_tilt(vec3(-way.y, way.x, 0.0));
        for _ in 0..300 {
            world.life.creatures.clear();
            let sub = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Grampus).unwrap();
            (sub.pos, sub.vel, sub.heading, sub.tilt) = (at, Vec3::ZERO, heading, 0.0);
            world.tick += 12;
            let scares = world.scares();
            assert!(scares.iter().any(|scare| scare.round > 0.0 && scare.much == 1.0));
            let hits = |scares: &[Scare]| fish(at, world.tick, scares).iter().filter(|(fish, ..)| world.crafts.walls(*fish, 0.0, world.tick)).count();
            inside = (inside.0 + hits(&scares), inside.1 + hits(&[]));
        }
    }
    println!("{inside:?}");
    assert!(inside.1 > 1000 && inside.0 * 10 < inside.1, "{} of {} are in her", inside.0, inside.1);
}
