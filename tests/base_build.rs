//! Building a base: where a part may go, what joins, what a base bears, and
//! its power and air.

use abyss::Tuning;
use abyss::base::build::{self, Ghost, Sight, Why, aim, may_place, may_take, place, pointed, take};
use abyss::base::parts::{Goes, Part};
use abyss::base::{Base, BaseTuning, CELL, cell_at, part_of, plan};
use abyss::craft::deck::{DIVER_RADIUS, Frame};
use abyss::craft::hull::{HullTuning, Woe};
use abyss::craft::station::Post;
use abyss::seabed::{BASE_SITE, floor_height};
use abyss::sub::unit;
use engine::prelude::*;

fn tuning() -> (BaseTuning, HullTuning) {
    let tuning = Tuning::default();
    (tuning.base, tuning.vessels.hull)
}

const NO_ONE: &dyn Fn(Vec3, Vec3) -> bool = &|_, _| false;
const COLD: &dyn Fn(Vec2) -> bool = &|_| false;

/// A base set `up` over the ground, whatever is under it, for what does not
/// turn on the ground.
fn yard(up: f32) -> (Vec<Base>, Ids) {
    let frame = Frame::new(BASE_SITE + vec3(40.0, -60.0, up), 0.0);
    let (mut bases, mut ids) = (Vec::new(), Ids::new());
    let first = Ghost { base: None, frame, part: Part::Room, cell: [0, 0, 0], side: 0, alone: None, ok: Ok(()) };
    place(&mut bases, &first, &mut ids, &tuning().0);
    (bases, ids)
}

fn add(bases: &mut Vec<Base>, ids: &mut Ids, part: Part, cell: [i8; 3], side: u8) -> u32 {
    let ghost = Ghost { base: Some(bases[0].id), frame: bases[0].frame, part, cell, side, alone: None, ok: Ok(()) };
    let (_, id) = place(bases, &ghost, ids, &tuning().0);
    bases[0].check(&tuning().0).expect("a sound base");
    id
}

#[test]
fn every_part_has_its_numbers_in_the_tuning() {
    let (base, _) = tuning();
    for part in Part::ALL {
        // What stands on the ground by itself has its numbers in `[works]`.
        assert_eq!(base.part.contains_key(&part), part.goes() != Goes::Ground, "{}", part.title());
    }
}

#[test]
fn a_first_room_stands_on_the_ground_one_looks_at_over_all_of_it() {
    let (tuning, _) = tuning();
    let spot = BASE_SITE.ground() + vec2(-60.0, 50.0);
    let ground = floor_height(spot.x, spot.y);
    let eye = vec3(spot.x - 70.0, spot.y, ground + 45.0);
    let sight = Sight { eye, way: unit(spot.at_height(ground) - eye), room: None, lift: 0 };
    let ghost = aim(&[], Part::Room, &sight, &tuning, NO_ONE, COLD).expect("a place on the ground");
    assert_eq!((ghost.base, ghost.ok), (None, Ok(())));
    let half = CELL / 2.0;
    for (x, y) in [(half, half), (half, -half), (-half, half), (-half, -half)] {
        let at = ghost.frame.to_world(vec3(x, y, 0.0));
        assert!(at.z > floor_height(at.x, at.y), "a corner is in the ground");
    }
    // A window needs a room to go in; a tube something to join.
    assert_eq!(aim(&[], Part::Window, &sight, &tuning, NO_ONE, COLD), None);
    assert_eq!(aim(&[], Part::Tube, &sight, &tuning, NO_ONE, COLD), None);
}

#[test]
fn a_second_room_snaps_beside_the_first_and_one_can_walk_between() {
    let (mut bases, mut ids) = yard(20.0);
    let frame = bases[0].frame;
    let eye = frame.to_world(vec3(-60.0, -90.0, 30.0));
    let toward = frame.to_world(cell_at([1, 0, 0]) + vec3(4.0, -3.0, 9.0));
    let sight = Sight { eye, way: unit(toward - eye), room: None, lift: 0 };
    let ghost = aim(&bases, Part::Room, &sight, &tuning().0, NO_ONE, COLD).expect("beside it");
    assert_eq!((ghost.cell, ghost.ok), ([1, 0, 0], Ok(())));
    place(&mut bases, &ghost, &mut ids, &tuning().0);
    let inside = plan::inside(&bases[0]);
    let deck = inside.deck();
    assert_eq!((deck.rooms.len(), deck.doors.len()), (2, 1));
    let mut at = vec3(0.0, 0.0, 0.0);
    for _ in 0..60 {
        at = deck.walk(at, vec2(1.0, 0.0), DIVER_RADIUS, 0);
    }
    assert_eq!(deck.room_of(at), Some(1), "walked to {at:?}");
}

#[test]
fn a_tube_joins_all_that_is_beside_it_and_a_shaft_the_shaft_above() {
    let (mut bases, mut ids) = yard(40.0);
    add(&mut bases, &mut ids, Part::Tube, [1, 0, 0], 0);
    add(&mut bases, &mut ids, Part::Room, [2, 0, 0], 0);
    add(&mut bases, &mut ids, Part::Shaft, [1, 1, 0], 0);
    add(&mut bases, &mut ids, Part::Shaft, [1, 1, 1], 0);
    add(&mut bases, &mut ids, Part::Dome, [1, 2, 1], 0);
    add(&mut bases, &mut ids, Part::DockPool, [2, -2, 0], 0);
    let inside = plan::inside(&bases[0]);
    let deck = inside.deck();
    assert_eq!(deck.check(), Ok(()));
    assert_eq!(deck.ladders.len(), 1);
    // Room-tube, tube-room, tube-shaft, shaft-dome, and the pool to the room
    // beside it.
    assert_eq!(deck.doors.len(), 5, "{:?}", deck.doors);
    for station in &inside.stations {
        assert!(deck.stands(station.feet, DIVER_RADIUS, 0), "{:?}", station.post);
    }
    assert!(inside.stations.iter().any(|s| s.post == Post::Bay));
}

#[test]
fn what_goes_in_walls_and_corners_can_be_stood_at_on_every_side() {
    let (mut bases, mut ids) = yard(20.0);
    for side in 0..4 {
        add(&mut bases, &mut ids, Part::Hatch, [0, 0, 0], side);
        let part = [Part::Locker, Part::Fabricator, Part::Bunk, Part::Cells][side as usize];
        add(&mut bases, &mut ids, part, [0, 0, 0], side);
    }
    let inside = plan::inside(&bases[0]);
    assert_eq!(inside.stations.len(), 8);
    for station in &inside.stations {
        assert!(inside.deck().stands(station.feet, DIVER_RADIUS, 0), "{station:?}");
        assert!((-3.2..=3.2).contains(&station.facing));
    }
}

#[test]
fn a_part_is_refused_with_the_reason() {
    let (tuning, _) = tuning();
    let (mut bases, mut ids) = yard(20.0);
    add(&mut bases, &mut ids, Part::Hatch, [0, 0, 0], 0);
    let try_at = |bases: &[Base], part: Part, cell: [i8; 3], busy: bool| {
        let base = &bases[0];
        let ghost = Ghost { base: Some(base.id), frame: base.frame, part, cell, side: 0, alone: None, ok: Ok(()) };
        may_place(Some(base), &ghost, &tuning, &|_, _| busy, COLD)
    };
    assert_eq!(try_at(&bases, Part::Room, [0, 1, 0], false), Ok(()));
    assert_eq!(try_at(&bases, Part::Room, [1, 0, 0], false), Err(Why::WallTaken));
    assert_eq!(try_at(&bases, Part::Room, [0, 0, 0], false), Err(Why::Occupied));
    // Nothing may stand before a hatch, nor a hatch open on a platform.
    assert_eq!(try_at(&bases, Part::Foundation, [1, 0, 0], false), Err(Why::HatchShut));
    let (mut shut, mut more) = yard(20.0);
    add(&mut shut, &mut more, Part::Foundation, [1, 0, 0], 0);
    assert_eq!(try_at(&shut, Part::Hatch, [0, 0, 0], false), Err(Why::HatchShut));
    assert_eq!(try_at(&bases, Part::Room, [0, 1, 0], true), Err(Why::Occupied));
    assert_eq!(try_at(&bases, Part::HeatTap, [0, 1, 0], false), Err(Why::NeedsHotGround));
    assert_eq!(try_at(&bases, Part::Room, [0, 1, -1], false), Err(Why::Ground));
    assert_eq!(try_at(&bases, Part::Room, [0, 9, 0], false), Err(Why::Full));
    // A pool needs open water under it, and nothing of the base there.
    let (mut high, mut ids) = yard(42.0);
    assert_eq!(try_at(&high, Part::DockPool, [0, 1, 0], false), Err(Why::NoWayBelow));
    high[0].frame.pos.z += 16.0;
    assert_eq!(try_at(&high, Part::DockPool, [0, 1, 0], false), Ok(()));
    add(&mut high, &mut ids, Part::DockPool, [0, 1, 0], 0);
    assert_eq!(try_at(&high, Part::Room, [1, 1, -1], false), Err(Why::NoWayBelow));
}

#[test]
fn depth_limits_a_base_and_foundations_and_braces_lift_the_limit() {
    let (tuning, _) = tuning();
    let (mut bases, mut ids) = yard(20.0);
    let rated = |bases: &[Base]| bases[0].stats(&tuning).rated;
    let one = rated(&bases);
    add(&mut bases, &mut ids, Part::Room, [1, 0, 0], 0);
    let two = rated(&bases);
    add(&mut bases, &mut ids, Part::Window, [1, 0, 0], 1);
    let glazed = rated(&bases);
    add(&mut bases, &mut ids, Part::Brace, [1, 0, 0], 0);
    let braced = rated(&bases);
    assert!(one > two && two > glazed && braced > two, "{one} {two} {glazed} {braced}");
    // Put down where it is too weak, a room is refused and a brace is not.
    bases[0].frame.pos.z = -(rated(&bases) + 1.0);
    let base = &bases[0];
    let ghost = |part, cell, side| Ghost { base: Some(base.id), frame: base.frame, part, cell, side, alone: None, ok: Ok(()) };
    let brace = ghost(Part::Brace, [0, 0, 0], 1);
    assert_eq!(may_place(Some(base), &brace, &tuning, NO_ONE, COLD), Ok(()));
    let window = ghost(Part::Window, [0, 0, 0], 1);
    assert_eq!(may_place(Some(base), &window, &tuning, NO_ONE, COLD), Err(Why::TooDeep));
}

#[test]
fn too_deep_it_leaks_and_at_its_depth_it_does_not() {
    let (tuning, hulls) = tuning();
    let (mut bases, mut ids) = yard(20.0);
    add(&mut bases, &mut ids, Part::Room, [1, 0, 0], 0);
    let run = |base: &mut Base, ids: &mut Ids| {
        let mut woes = Vec::new();
        for tick in 1..=3600 {
            base.step((0, 0.0), (&tuning, &hulls), ids, tick, &mut woes);
            base.check(&tuning).expect("a sound base");
        }
        woes
    };
    assert_eq!(run(&mut bases[0], &mut ids), []);
    bases[0].frame.pos.z = -(bases[0].stats(&tuning).rated + 60.0);
    let woes = run(&mut bases[0], &mut ids);
    assert!(woes.iter().any(|woe| matches!(woe, Woe::Breached { .. })), "{woes:?}");
    assert!(bases[0].hull.water.iter().any(|share| *share > 0.01));
}

#[test]
fn power_makes_air_and_without_it_the_divers_use_it_up() {
    let (tuning, hulls) = tuning();
    let (mut bases, mut ids) = yard(20.0);
    let mut woes = Vec::new();
    let base = &mut bases[0];
    base.air = 0.5;
    for tick in 1..=1200 {
        base.step((2, 0.0), (&tuning, &hulls), &mut ids, tick, &mut woes);
    }
    assert_eq!(base.air, 1.0, "powered");
    // A great draw empties it, and then the air goes.
    for tick in 1..=(60 * 60) {
        base.step((2, 40.0), (&tuning, &hulls), &mut ids, tick, &mut woes);
    }
    assert!(base.hull.dark() && base.air < 0.7, "{} at {}", base.hull.power, base.air);
    assert!(part_of(&tuning, Part::Turbine).makes > 0.5);
}

#[test]
fn a_piece_comes_away_unless_the_base_hangs_on_it_or_it_is_not_empty() {
    let (tuning, _) = tuning();
    let (mut bases, mut ids) = yard(20.0);
    let tube = add(&mut bases, &mut ids, Part::Tube, [1, 0, 0], 0);
    let far = add(&mut bases, &mut ids, Part::Room, [2, 0, 0], 0);
    let locker = add(&mut bases, &mut ids, Part::Locker, [2, 0, 0], 2);
    bases[0].hull.water[2] = 0.5;
    bases[0].hull.shut = 0b10;
    assert_eq!(may_take(&bases[0], tube, tuning.near, NO_ONE), Err(Why::Holds));
    assert_eq!(may_take(&bases[0], far, tuning.near, NO_ONE), Err(Why::NotEmpty));
    assert_eq!(may_take(&bases[0], locker, tuning.near, NO_ONE), Ok(()));
    assert_eq!(take(&mut bases, 0, locker), Some(Part::Locker));
    assert_eq!(may_take(&bases[0], far, tuning.near, &|_, _| true), Err(Why::Occupied));
    // The first room goes: the water and the shut door stay with the others.
    let first = bases[0].pieces[0].id;
    assert_eq!(may_take(&bases[0], first, tuning.near, NO_ONE), Ok(()));
    take(&mut bases, 0, first);
    bases[0].check(&tuning).expect("a sound base");
    assert_eq!((bases[0].hull.water.clone(), bases[0].hull.shut), (vec![0.0, 0.5], 0b1));
    for id in [far, tube] {
        take(&mut bases, 0, id);
    }
    assert!(bases.is_empty(), "nothing left is no base");
}

#[test]
fn looking_at_a_piece_picks_it() {
    let (mut bases, mut ids) = yard(20.0);
    let far = add(&mut bases, &mut ids, Part::Room, [0, 1, 0], 0);
    let eye = bases[0].frame.to_world(vec3(-80.0, 48.0, 12.0));
    let sight = Sight { eye, way: vec3(1.0, 0.0, 0.0), room: None, lift: 0 };
    assert_eq!(pointed(&bases, &sight, &tuning().0), Some((0, far)));
    let away = Sight { way: vec3(-1.0, 0.0, 0.0), ..sight };
    assert_eq!(pointed(&bases, &away, &tuning().0), None);
}

#[test]
fn any_order_of_building_gives_a_base_that_holds() {
    // Rooms, tubes and what goes in them, drawn at random, each placed where
    // the rules let it and taken away where they do: every base in between is
    // sound.
    let (tuning, _) = tuning();
    for seed in 0..12 {
        let mut rng = Rng::new(seed);
        let (mut bases, mut ids) = yard(45.0);
        for _ in 0..60 {
            let part = Part::ALL[rng.index(Part::ALL.len())];
            let Some(base) = bases.first() else { break };
            let ghost = if matches!(part.goes(), Goes::Wall | Goes::Corner) {
                let rooms: Vec<_> = base.pieces.iter().filter(|p| p.part == Part::Room).collect();
                if rooms.is_empty() {
                    continue;
                }
                let side = rng.index(4) as u8;
                let room = rooms[rng.index(rooms.len())];
                let taken = base.pieces.iter().any(|p| {
                    p.part.goes() == part.goes() && (p.cell, p.side) == (room.cell, side)
                });
                if taken || (part.goes() == Goes::Wall && base.joined(room, side as usize)) {
                    continue;
                }
                Ghost { base: Some(base.id), frame: base.frame, part, cell: room.cell, side, alone: None, ok: Ok(()) }
            } else {
                let near = base.pieces[rng.index(base.pieces.len())].cell;
                let step = |rng: &mut Rng| rng.range_i32(-1, 2) as i8;
                let cell = [near[0] + step(&mut rng), near[1] + step(&mut rng), near[2] + step(&mut rng)];
                Ghost { base: Some(base.id), frame: base.frame, part, cell, side: 0, alone: None, ok: Ok(()) }
            };
            if may_place(Some(base), &ghost, &tuning, NO_ONE, COLD).is_ok() {
                place(&mut bases, &ghost, &mut ids, &tuning);
            }
            if let Err(problem) = bases[0].check(&tuning) {
                panic!("seed {seed}, a {}: {problem}\n{:?}", part.title(), bases[0].pieces);
            }
            if rng.chance(0.2) {
                let id = bases[0].pieces[rng.index(bases[0].pieces.len())].id;
                if may_take(&bases[0], id, tuning.near, NO_ONE).is_ok() {
                    build::take(&mut bases, 0, id);
                }
            }
        }
    }
}

/// An eye by a wall is in the sea: it once was in a passage where nothing was
/// joined, and the lamps of the sea went out and on as a diver turned there. In the
/// rooms and on the way between them an eye is within.
#[test]
fn an_eye_is_within_the_rooms_and_the_ways_between_them_and_nowhere_else() {
    let world = abyss::World::new(1, Tuning { start: "base".into(), ..Tuning::default() });
    let base = &world.crafts.bases[0];
    let within = |at: Vec3| base.within(base.frame.to_world(at));
    let inside = plan::inside(base);
    for room in &inside.rooms {
        for (i, j) in (0..=8).flat_map(|i| (0..=8).map(move |j| (i as f32 / 8.0, j as f32 / 8.0))) {
            let at = vec3(room.x.0 + (room.x.1 - room.x.0) * i, room.y.0 + (room.y.1 - room.y.0) * j, room.floor + 12.0);
            assert!(within(at), "{at:?} in the {} is out of it", room.title);
        }
    }
    for door in &inside.doors {
        let floor = inside.rooms[door.rooms.0].floor;
        assert!(within(vec3(door.at.x, door.at.y, floor + 12.0)), "the way at {:?} is out of the base", door.at);
    }
    let mut walls = 0;
    for piece in base.airy().filter(|piece| piece.part.across() == 1) {
        for side in (0..4).filter(|side| !base.joined(piece, *side)) {
            let (_, way) = plan::SIDES[side];
            let out = vec3(f32::from(way[0]), f32::from(way[1]), 0.0);
            let from = plan::half(piece.part) + 1.5;
            for step in 0..20 {
                let at = plan::middle(piece.part, piece.cell) + out * (from + step as f32) + vec3(0.0, 0.0, 12.0);
                assert!(!within(at), "{step} units out from side {side} of the {} is in it", piece.part.title());
            }
            walls += 1;
        }
    }
    println!("{} rooms, {} doors, {walls} walls", inside.rooms.len(), inside.doors.len());
    assert!(inside.rooms.len() >= 3 && inside.doors.len() >= 2 && walls >= 4);
}

/// A builder lifts a first piece over the ground a metre at a time, and it stands as
/// high as its legs span.
#[test]
fn a_first_piece_is_lifted_over_the_ground_as_far_as_its_legs_span() {
    let (tuning, _) = tuning();
    let spot = BASE_SITE.ground() + vec2(-60.0, 50.0);
    let ground = floor_height(spot.x, spot.y);
    let eye = vec3(spot.x - 70.0, spot.y, ground + 45.0);
    let at = |lift: u8, part: Part| {
        let sight = Sight { eye, way: unit(spot.at_height(ground) - eye), room: None, lift };
        aim(&[], part, &sight, &tuning, NO_ONE, COLD).expect("a place on the ground")
    };
    let low = at(0, Part::Foundation);
    assert!(low.starts());
    for lift in 0..=6 {
        let ghost = at(lift, Part::Foundation);
        assert_eq!(ghost.ok, Ok(()), "{lift} m up");
        assert!((ghost.frame.pos.z - low.frame.pos.z - f32::from(lift) * build::METRE).abs() < 0.01);
    }
    let short = BaseTuning { legs: 20.0, ..tuning.clone() };
    let sight = Sight { eye, way: unit(spot.at_height(ground) - eye), room: None, lift: 3 };
    let ghost = aim(&[], Part::Room, &sight, &short, NO_ONE, COLD).expect("a place");
    assert_eq!(ghost.ok, Err(Why::TooHigh));
    // Lifted, a pool room may be the first: there is room for a sub under it.
    assert_eq!(at(0, Part::DockPool).ok, Err(Why::NoWayBelow));
    assert_eq!(at(6, Part::DockPool).ok, Ok(()));
}

/// Rooms stand on rooms, and one climbs from the lowest to the highest and back.
#[test]
fn rooms_stack_and_one_climbs_through_all_of_them() {
    let (tuning, _) = tuning();
    let (mut bases, mut ids) = yard(20.0);
    let frame = bases[0].frame;
    // Looked for from outside, over the first.
    let eye = frame.to_world(vec3(-90.0, 0.0, 40.0));
    let sight = Sight { eye, way: unit(frame.to_world(cell_at([0, 0, 1]) + vec3(0.0, 0.0, 11.0)) - eye), room: None, lift: 0 };
    let ghost = aim(&bases, Part::Room, &sight, &tuning, NO_ONE, COLD).expect("over it");
    assert_eq!((ghost.cell, ghost.ok), ([0, 0, 1], Ok(())));
    place(&mut bases, &ghost, &mut ids, &tuning);
    add(&mut bases, &mut ids, Part::Dome, [0, 0, 2], 0);
    let inside = plan::inside(&bases[0]);
    let deck = inside.deck();
    assert_eq!((deck.check(), deck.ladders.len()), (Ok(()), 2));
    let climb = |mut at: Vec3, by: f32| {
        for _ in 0..400 {
            at = deck.climb(at, by).unwrap_or(at);
        }
        at
    };
    let top = climb(vec3(3.0, 2.0, 0.0), 0.5);
    assert_eq!((top.z, deck.room_of(top)), (52.0, Some(2)));
    let foot = climb(top, -0.5);
    assert_eq!((foot.z, deck.room_of(foot)), (0.0, Some(0)));
    // A sentry on a roof has no legs to reach the ground, but a pool stands on nothing.
    let (mut high, mut ids) = yard(20.0);
    let over = |bases: &[Base], part| {
        let ghost = Ghost { base: Some(bases[0].id), frame: bases[0].frame, part, cell: [0, 0, 1], side: 0, alone: None, ok: Ok(()) };
        may_place(Some(&bases[0]), &ghost, &tuning, NO_ONE, COLD)
    };
    assert_eq!(over(&high, Part::Sentry), Ok(()));
    assert_eq!(over(&high, Part::DockPool), Err(Why::NoWayBelow));
    add(&mut high, &mut ids, Part::Sentry, [0, 0, 1], 0);
}
