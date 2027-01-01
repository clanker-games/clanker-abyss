//! The fish in shoals: their lanes, and how they part for what swims among them.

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
    shoals::draw(&mut d, eye, 700.0, tick, scares, &|_, _| false);
    (d.commands().iter())
        .filter_map(|command| match command.op {
            Op::Solid { pos, orient, .. } => Some((pos, orient.expect("a fish lies some way").apply(vec3(1.0, 0.0, 0.0)), command.tag.map_or(0, |tag| tag.id))),
            _ => None,
        })
        .collect()
}

/// Over all the sea, no lane goes through anything, and there are fish wherever there
/// were: most of the squares of the reef have three shoals.
#[test]
fn the_lanes_go_through_open_water() {
    let lanes = shoals::lanes(vec2(EAST, SOUTH) * 0.5, EAST.max(SOUTH));
    println!("{} shoals, {} fish", lanes.len(), lanes.iter().map(|lane| lane.2).sum::<u32>());
    assert!(lanes.len() > 250, "{} shoals", lanes.len());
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
    let reef = shoals::lanes(REEF.ground(), 300.0);
    assert!(Zone::at(REEF.ground()).is_reef() && reef.len() > 9, "{} shoals on the reef", reef.len());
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

/// What is right at a scare is moved out of it, what is at its rim stays, and nothing
/// is carried past what was farther out.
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
    assert!((parted(REEF + vec3(1.0, 0.0, 0.0), &[scare], 0.0, Vec3::ZERO) - REEF).length() > 25.0);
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
