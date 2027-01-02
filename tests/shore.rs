//! Walking ashore: up out of the water on to the sand cay and back into it, by
//! inputs alone, with nothing that flickers, jumps or holds a diver.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::boat::DECK;
use abyss::crew::{At, HEAD, MIDDLE, SWIM_TOP};
use abyss::heights::CAY;
use abyss::seabed::{floor_height, solid};
use abyss::shore::{self, STANDS, SWIMS};
use abyss::{Event, Tuning, World, figure};
use engine::prelude::*;

fn world() -> World {
    let mut world = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

/// One in the water, or on their feet where it is too shallow, who faces a
/// heading.
fn at(place: Vec2, heading: f32) -> World {
    let mut world = world();
    put(&mut world, 1, place, heading);
    world
}

fn put(world: &mut World, member: u8, place: Vec2, heading: f32) {
    let floor = floor_height(place.x, place.y);
    let diver = world.crew.get_mut(member);
    let (at, z) = if floor > -STANDS { (At::Ashore, floor) } else { (At::Water, SWIM_TOP) };
    (diver.at, diver.pos, diver.vel) = (at, place.at_height(z), Vec3::ZERO);
    (diver.heading, diver.tilt) = (heading, 0.0);
}

/// The place on a line from the middle of the cay where the sea is so deep.
fn edge(angle: f32, deep: f32) -> Vec2 {
    let way = Vec2::from_angle(angle);
    let far = (0..800).map(|part| CAY + way * (part as f32 * 0.25)).find(|at| floor_height(at.x, at.y) <= -deep);
    far.expect("the sea")
}

/// Off the cay by an angle from its middle, facing it.
fn off(angle: f32, far: f32) -> World {
    at(CAY + Vec2::from_angle(angle) * far, angle + PI)
}

fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(&[input, Input::AWAY, Input::AWAY, Input::AWAY], &mut events);
    if let Err(problem) = world.check_invariants() {
        panic!("step {}: {problem}", world.tick);
    }
    events
}

const AHEAD: Input = Input { up: true, ..Input::NONE };

fn own(world: &World) -> (At, Vec3) {
    let diver = world.crew.get(1);
    (diver.at, diver.pos)
}

/// From every side a swimmer comes up on the sand, goes over it and swims off
/// on the other side, with no key but ahead. Each of the two comes once.
#[test]
fn a_swimmer_goes_over_the_cay_and_into_the_sea_again() {
    for side in 0..12 {
        let angle = side as f32 * PI / 6.0 + 0.1;
        let mut world = off(angle, 150.0);
        let (mut turns, mut high, mut around) = (0, f32::MIN, 0);
        let mut was = own(&world).0;
        for tick in 0..60 * 40 {
            // A trunk or a stone in the way: round it, as anyone would.
            let slow = was == At::Ashore && world.crew.get(1).vel.ground().length() < 12.0 && tick % 10 == 9;
            around = if slow { 60 } else { around };
            around -= i32::from(around > 0);
            // Over it by turns, or by one side.
            let way = tick / 200 % 3;
            step(&mut world, Input { a: slow && way == 0, right: around > 0 && way == 1, left: around > 0 && way == 2, ..AHEAD });
            let (now, pos) = own(&world);
            turns += u32::from(now != was);
            was = now;
            high = high.max(pos.z);
            if now == At::Water && turns > 0 && (pos.ground() - CAY).length() > 120.0 {
                break;
            }
        }
        let (now, pos) = own(&world);
        assert!(now == At::Water && turns == 2, "from {angle}: {turns} turns, and {now:?} at {pos:?}");
        assert!(high > 4.0, "from {angle}: they came {high} high");
        let past = (pos.ground() - CAY).dot(Vec2::from_angle(angle));
        assert!(past < 40.0, "from {angle}: they came out at {pos:?}");
    }
}

/// Up the beach and down, and turning round in between at every depth: the
/// figure, the eye and the head go little by little.
#[test]
fn nothing_jumps_as_one_stands_up_or_swims_off() {
    // Looking level, up from low over the sand, and down.
    for (angle, tilt) in [(0.4, 0.0), (1.8, 0.0), (3.3, 0.0), (4.7, 0.0), (0.4, -0.5), (3.3, -0.3), (1.8, 0.6)] {
        for turns in [70, 100, 130, 160, 400] {
            let mut world = off(angle, 118.0);
            world.crew.get_mut(1).tilt = tilt;
            let mut was: Option<(Vec3, Vec3, Vec3)> = None;
            let (mut changes, mut last) = (0, own(&world).0);
            for tick in 0..turns * 2 + 200 {
                let input = if tick < turns { AHEAD } else { Input { down: true, ..Input::NONE } };
                step(&mut world, input);
                changes += u32::from(own(&world).0 != last);
                last = own(&world).0;
                let (eye, camera) = world.view(0);
                let (place, turn, stance) = world.figure(1);
                let neck = figure::neck(place, turn, &stance);
                let now = (eye, unit(camera.at - eye), neck);
                if let Some((eye, look, neck)) = was.filter(|_| tick > 2 && (own(&world).1.ground() - CAY).length() < 150.0) {
                    // It is never in the skin of the water, and goes through it at once.
                    let through = (now.0.z > 0.0) != (eye.z > 0.0);
                    assert!((now.0 - eye).length() < if through { 5.0 } else { 3.9 }, "{angle}, {tilt}, {turns}: at {tick} the eye goes from {eye:?} to {:?}", now.0);
                    assert!((now.1 - look).length() < 0.03, "{angle}, {tilt}, {turns}: at {tick} it turns");
                    assert!((now.2 - neck).length() < 2.2, "{angle}, {tilt}, {turns}: at {tick} the neck goes from {neck:?} to {:?}", now.2);
                }
                was = Some(now);
            }
            assert!(changes <= 2, "{angle}, {tilt}, {turns}: {changes} changes");
        }
    }
}

fn unit(way: Vec3) -> Vec3 {
    way * (1.0 / way.length())
}

/// Left alone anywhere on the edge, a diver is one or the other and stays it.
#[test]
fn one_who_stays_at_the_edge_does_not_flicker() {
    for part in 0..24 {
        let far = 40.0 + part as f32 * 3.5;
        let mut world = off(2.6, far);
        for _ in 0..30 {
            step(&mut world, Input::NONE);
        }
        let there = own(&world);
        for tick in 0..900 {
            step(&mut world, Input::NONE);
            assert_eq!(own(&world), there, "{far} off, at {tick}");
        }
    }
}

/// Wading out and in again over the line, by turns: it takes three units of
/// depth from the one to the other.
#[test]
fn the_two_are_apart() {
    let mut world = off(PI, 70.0);
    let (mut last, mut depth) = (own(&world).0, 0.0);
    let mut seen = 0;
    for tick in 0..2400 {
        let out = tick / 90 % 2 == 0;
        step(&mut world, Input { down: out, up: !out, ..Input::NONE });
        let (now, pos) = own(&world);
        let floor = -floor_height(pos.x, pos.y);
        if now != last {
            assert!(if now == At::Water { floor >= SWIMS - 0.3 } else { floor <= STANDS + 0.3 }, "{now:?} at {floor}");
            assert!(seen == 0 || (floor - depth).abs() > 2.0, "{now:?} at {floor}, after {depth}");
            (last, depth, seen) = (now, floor, seen + 1);
        }
    }
    assert!(seen < 30, "{seen} changes");
}

/// The feet are on the land as it is drawn, all over the cay: the corners of
/// each triangle over the water and the middle of it.
#[test]
fn feet_stand_on_the_sand_that_is_drawn() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let mut met = 0;
    for mesh in assets.meshes() {
        let Some((column, row)) = mesh.name().strip_prefix("isle_").and_then(|rest| rest.split_once('_')) else { continue };
        let [x, y] = [column, row].map(|n| n.parse::<f32>().expect("a number") * (abyss::surface::ISLE_CELLS * abyss::seabed::CELL) as f32);
        for facet in mesh.triangles() {
            let [a, b, c] = [0, 1, 2].map(|n| {
                let corner = &mesh.corners()[facet.corners[n]];
                vec3(corner.x + x, corner.y + y, corner.height)
            });
            for on in [(a + b + c) * (1.0 / 3.0), (a + b) * 0.5, (b + c) * 0.5] {
                if (on.ground() - CAY).length() > 130.0 {
                    continue;
                }
                met += 1;
                let floor = floor_height(on.x, on.y);
                assert!((floor - on.z).abs() < 0.03, "at {on:?} the floor is {floor}");
            }
        }
    }
    assert!(met > 150, "{met} places");
    // And one who walks is on that floor, or on what lies there.
    let mut world = off(PI, 90.0);
    for _ in 0..400 {
        step(&mut world, AHEAD);
        let (now, pos) = own(&world);
        if now == At::Ashore {
            assert!((pos.z - floor_height(pos.x, pos.y)).abs() < 0.01, "at {pos:?}");
        }
    }
}

/// A fin that is down lies on the sand and stays where it is, up the beach,
/// down it and across.
#[test]
fn fins_hold_the_sand() {
    let ways = [AHEAD, Input { down: true, ..Input::NONE }, Input { right: true, ..Input::NONE }];
    let mut all = 0;
    for input in ways {
        for angle in [0.3, 2.0, 3.6, 5.0] {
            let mut world = off(angle, 50.0);
            for _ in 0..50 {
                step(&mut world, input);
            }
            let mut was: Option<[[Vec3; 2]; 2]> = None;
            let (mut held, mut slid, mut sunk, mut over) = (0, 0.0, 0.0_f32, 0.0_f32);
            let mut last = own(&world).1;
            for _ in 0..90 {
                step(&mut world, input);
                let (now, pos) = own(&world);
                // Nothing is told of one who has come to deep water or a stone.
                if now != At::Ashore || (pos - last).ground().length() < 0.25 || pos.z > floor_height(pos.x, pos.y) + 0.01 {
                    (was, last) = (None, pos);
                    continue;
                }
                last = pos;
                let (place, turn, stance) = world.figure(1);
                let webs = figure::webs(place, turn, &stance);
                let height = |at: Vec3| at.z - floor_height(at.x, at.y);
                let low = webs.iter().flatten().map(|end| height(*end)).fold(f32::MAX, f32::min);
                sunk = sunk.min(low);
                over = over.max(low);
                if let Some(was) = was {
                    for (now, was) in webs.iter().zip(was) {
                        if height(now[0]).abs() < 0.3 && height(was[0]).abs() < 0.3 && height(now[1]) < 0.6 && height(was[1]) < 0.6 {
                            held += 1;
                            slid += (now[0] - was[0]).ground().length();
                        }
                    }
                }
                was = Some(webs);
            }
            all += held;
            assert!(held == 0 || slid / (held as f32) < 0.09, "{angle}: a fin slides {} a step", slid / held as f32);
            assert!(sunk > -0.8 && over < 0.9, "{angle}: the lowest fin is from {sunk} to {over} over the sand");
        }
    }
    assert!(all > 400, "a fin is down in {all} steps");
}

/// The figure is seen to put its fins down when it is heard to.
#[test]
fn a_step_is_heard_as_the_fin_comes_down() {
    let mut world = at(CAY + vec2(-60.0, 22.0), 0.0);
    for _ in 0..60 {
        step(&mut world, AHEAD);
    }
    let (mut heard, mut late) = (0, 0.0_f32);
    for _ in 0..80 {
        let steps = step(&mut world, AHEAD).iter().filter(|event| matches!(event, Event::Stepped { .. })).count();
        if steps > 0 {
            let (.., stance) = world.figure(1);
            let part = (stance.going.phase + 0.25).rem_euclid(0.5) - 0.25;
            heard += steps;
            late = late.max(part.abs());
        }
    }
    assert!((3..8).contains(&heard), "{heard} steps in 80");
    assert!(late < 0.08, "{late} of a round from the sound");
}

#[test]
fn one_ashore_jumps_and_lands_where_they_were() {
    let mut world = at(CAY + vec2(0.0, 24.0), 0.0);
    step(&mut world, Input::NONE);
    let from = own(&world).1;
    let mut high = 0.0_f32;
    step(&mut world, Input { a: true, ..Input::NONE });
    for _ in 0..60 {
        step(&mut world, Input::NONE);
        high = high.max(own(&world).1.z - from.z);
    }
    assert!((6.0..11.0).contains(&high), "they jump {high}");
    assert_eq!(own(&world), (At::Ashore, from));
    assert_eq!(world.crew.get(1).vel, Vec3::ZERO);
}

/// Trunks, the pole and the crate stop one who walks at them from any side,
/// and what is low enough is stood on by one who jumps.
#[test]
fn what_stands_on_the_cay_stops_a_walker() {
    for (index, thing) in shore::things().iter().enumerate() {
        let middle = (thing.a + thing.b) * 0.5;
        for side in 0..8 {
            let angle = side as f32 * PI / 4.0;
            let from = middle + Vec2::from_angle(angle) * (thing.round + (thing.a - thing.b).length() * 0.5 + 6.0);
            let inside = |at: Vec2| shore::things().iter().any(|thing| shore::in_thing(at.at_height(thing.top - 0.5), 2.0));
            if inside(from) || floor_height(from.x, from.y) < 0.5 {
                continue;
            }
            let mut world = at(from, angle + PI);
            for tick in 0..120 {
                // The invariants of a step hold that they are never in it.
                step(&mut world, Input { a: tick == 50, ..AHEAD });
            }
            // And never held by it: back the way they came.
            let there = own(&world).1;
            for _ in 0..60 {
                step(&mut world, Input { down: true, ..Input::NONE });
            }
            assert!((own(&world).1 - there).length() > 5.0, "thing {index} from {angle} holds them at {there:?}, {:?} from {from:?}", own(&world).1);
        }
    }
}

/// Hands that do anything at all round the cay: never in the sand, never stuck,
/// and out at sea again when they mean to.
#[test]
fn whatever_is_pressed_by_the_cay_holds_nobody() {
    let mut rng = Rng::new(9);
    for round in 0..40 {
        let mut world = off(rng.range_f32(-PI, PI), rng.range_f32(55.0, 120.0));
        let (mut input, mut left) = (Input::NONE, 0);
        for _ in 0..1200 {
            if left == 0 {
                left = 5 + rng.index(50);
                let mut one = |share: f32| rng.chance(share);
                input = Input {
                    up: one(0.6), down: one(0.2), left: one(0.25), right: one(0.25), a: one(0.25), b: one(0.15),
                    ..Input::NONE
                };
                input.look = ((rng.range_f32(-20.0, 20.0)) as i16, rng.range_f32(-6.0, 6.0) as i16);
            }
            left -= 1;
            step(&mut world, input);
            let (eye, _) = world.view(0);
            let ashore = own(&world).0 == At::Ashore;
            assert!(!ashore || eye.z > floor_height(eye.x, eye.y) + 1.0, "round {round}: the eye is in the sand at {eye:?}");
        }
        // Out to the nearest deep water, whichever way that is.
        let pos = own(&world).1.ground();
        if own(&world).0 == At::Water {
            continue;
        }
        let out = (0..64)
            .map(|way| Vec2::from_angle(way as f32 * PI / 32.0))
            .min_by_key(|way| (1..60).find(|part| floor_height(pos.x + way.x * *part as f32 * 4.0, pos.y + way.y * *part as f32 * 4.0) < -20.0).unwrap_or(99))
            .expect("a way");
        world.crew.get_mut(1).heading = trig::atan2(out.y, out.x);
        world.crew.get_mut(1).tilt = 0.0;
        for tick in 0..900 {
            // A stone or a trunk in the way is gone round.
            let aside = tick / 40 % 4 == 3;
            step(&mut world, Input { left: aside && tick / 160 % 2 == 0, right: aside && tick / 160 % 2 == 1, ..AHEAD });
        }
        let (now, pos) = own(&world);
        assert_eq!(now, At::Water, "round {round}: they are still at {pos:?}");
        assert!(!solid(pos, 2.9), "round {round}: in the ground at {pos:?}");
    }
}

/// A PIKE and the boat driven at the beach where one wades. The boat lies too
/// deep to come near; the PIKE goes by and round them, and holds them nowhere.
#[test]
fn a_hull_at_the_beach_traps_nobody() {
    let mut met = 0;
    for pike in [true, false] {
        for angle in [PI, 2.2, 0.0, FRAC_PI_2, -0.8] {
            for deep in [2.0, 6.0, 9.5] {
                let mut world = World::new(1, Tuning { start: "sub".into(), ..Tuning::default() });
                world.life.creatures.clear();
                world.tuning.life.upkeep_every = u32::MAX;
                let out = Vec2::from_angle(angle);
                let place = edge(angle, deep);
                put(&mut world, 1, place, angle + PI);
                let craft = world.crafts.list.iter_mut().find(|craft| craft.kind.walked() != pike).expect("a hull");
                let z = if pike { -16.0 } else { 0.0 };
                // The boat with water under all of her, to her bow.
                let floats = |at: Vec3| pike || (0..10).all(|part| {
                    let keel = at.ground() - out * (part as f32 * 10.0);
                    floor_height(keel.x, keel.y) < -24.0
                });
                let free = (60..300).map(|far| (place + out * far as f32).at_height(z)).find(|at| !solid(at.ground().at_height(-20.0), 19.0) && floats(*at)).expect("room");
                (craft.pos, craft.heading) = (free, angle + PI);
                let id = craft.id;
                let inputs = |one: Input| [one, Input { up: true, a: true, ..Input::NONE }];
                for tick in 0..600 {
                    if tick == 1 {
                        world.crew.get_mut(2).at = At::Helm { craft: id };
                    }
                    world.step_players(&inputs(Input::NONE), &mut Vec::new());
                    if let Err(problem) = world.check_invariants() {
                        panic!("{angle}, {deep}: at {tick}: {problem}");
                    }
                }
                let hull = world.crafts.get(id).expect("the hull").pos;
                let there = own(&world).1;
                met += u32::from((hull - there).ground().length() < 40.0);
                // Whoever was before it walks off, up the beach.
                for _ in 0..120 {
                    world.step_players(&inputs(AHEAD), &mut Vec::new());
                }
                let went = (own(&world).1 - there).ground().length();
                assert!(went > 20.0, "{angle}, {deep}: held {:?} at {there:?} by {id} at {hull:?}, {went} in 2 s", own(&world));
            }
        }
    }
    assert!(met >= 5, "{met} hulls came to them");
}

/// Off the side of a boat that lies at the beach: on to the sand, on their feet.
#[test]
fn one_who_jumps_off_a_deck_at_the_beach_lands_on_their_feet() {
    for angle in [0.3, 1.6, 2.8, 4.4] {
        let mut world = world();
        // Nearer than she goes by herself: her side over the shallows.
        let place = edge(angle, 1.0) + Vec2::from_angle(angle) * 26.0;
        let boat = &mut world.crafts.list[0];
        (boat.pos, boat.heading) = (place.at_height(0.0), angle + FRAC_PI_2);
        let mut landed = None;
        for tick in 0..240 {
            if own(&world).0 == At::Ashore {
                landed = landed.or(Some(tick));
            }
            let goes = landed.is_none();
            step(&mut world, Input { right: goes, a: goes && tick % 40 == 20, ..Input::NONE });
        }
        assert!(landed.is_some() && own(&world).0 == At::Ashore, "{angle}: {:?}", own(&world));
    }
}

/// The boat run up against the stacks and the crater's rim: whoever jumps off her
/// at the rock comes down in the water beside it, not on top and not in it.
#[test]
fn one_who_jumps_off_a_deck_at_a_cliff_lands_in_the_water() {
    for (stack, angle) in [(vec2(1890.0, 3700.0), 0.39), (vec2(1890.0, 3700.0), 5.5), (vec2(2170.0, 5240.0), 1.96), (vec2(4500.0, 5100.0), PI)] {
        let mut world = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
        world.life.creatures.clear();
        step(&mut world, Input::NONE);
        let boat = &mut world.crafts.list[0];
        boat.pos = (stack + Vec2::from_angle(angle) * 330.0).at_height(boat.pos.z);
        boat.heading = angle + PI;
        let id = boat.id;
        world.crew.get_mut(1).at = At::Helm { craft: id };
        for _ in 0..1200 {
            step(&mut world, AHEAD);
        }
        let mut dived = 0;
        for heading in [0.0, FRAC_PI_2, -FRAC_PI_2] {
            let mut world = world.clone();
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos, diver.vel) = (At::Deck { craft: id }, vec3(0.0, 0.0, DECK), Vec3::ZERO);
            (diver.heading, diver.tilt) = (heading, 0.0);
            let mut high = 0.0_f32;
            for tick in 0..500 {
                if own(&world).0 != At::Water {
                    step(&mut world, Input { a: tick % 20 == 5, ..AHEAD });
                    high = high.max(world.body(1).z);
                }
            }
            let (now, pos) = own(&world);
            // The rock may be so near that they cannot get off that side.
            let aboard = now == At::Deck { craft: id };
            dived += u32::from(!aboard);
            assert!((aboard || now == At::Water) && high < 45.0, "{stack:?} from {angle}, facing {heading}: {now:?} at {pos:?}, {high} high");
        }
        assert!(dived > 0, "{stack:?} from {angle}: held aboard");
    }
}

/// What one does ashore: breathes, mends, is not hunted, and has no weapon to
/// hand; and a friend out cold in the water beside is brought round.
#[test]
fn ashore_is_a_place_to_rest() {
    let mut world = at(CAY + vec2(4.0, 20.0), 0.0);
    let diver = world.crew.get_mut(1);
    (diver.air, diver.health) = (100, 40);
    for _ in 0..600 {
        step(&mut world, Input::NONE);
    }
    let diver = world.crew.get(1);
    assert_eq!(diver.air, diver.gear(&world.tuning).air);
    assert!(diver.health > 45, "{} health", diver.health);
    assert!(shore::by_camp(diver.pos.ground()));
    assert!(world.cutter(1).is_none());
    let events = step(&mut world, Input::NONE.holding(abyss::FIRE));
    assert!(!events.iter().any(|event| matches!(event, Event::Supply { .. } | Event::Fired { .. })), "{events:?}");
    assert!((world.head(1).z - world.crew.get(1).pos.z - HEAD).abs() < 0.01);

    // A mate adrift by the beach.
    let mut world = at(edge(PI, 5.0), 0.0);
    for _ in 0..4 {
        step(&mut world, Input::NONE);
    }
    assert_eq!(own(&world).0, At::Ashore, "{:?}", own(&world).1);
    let place = own(&world).1.ground() + vec2(-14.0, 0.0);
    world.step_players(&[Input::NONE, Input { a: true, ..Input::NONE }], &mut Vec::new());
    put(&mut world, 2, place, 0.0);
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos.z, mate.health, mate.out) = (At::Water, SWIM_TOP - 0.5, 0, 500);
    world.step_players(&[Input::NONE.holding(abyss::USE), Input::NONE], &mut Vec::new());
    assert!(world.crew.get(2).awake(), "{:?}", world.prompt(1));
}

/// A save made ashore has them there again, and one made before there was a way
/// ashore still opens.
#[test]
fn a_save_made_ashore_comes_back_ashore() {
    let mut world = off(PI, 80.0);
    for _ in 0..200 {
        step(&mut world, AHEAD);
    }
    let (now, there) = own(&world);
    assert_eq!(now, At::Ashore);
    let save = world.save().expect("a save");
    let mut again = World::load(3, Tuning::default(), &save).expect("it opens");
    step(&mut again, Input::NONE);
    assert_eq!(own(&again), (At::Ashore, there));
}

/// Two on the beach at once, late to one another: the same world as at once.
#[test]
fn two_ashore_are_the_same_from_any_step() {
    let play = |world: &mut World, from: u32, to: u32| {
        for tick in from..to {
            let one = Input { up: true, a: tick % 50 == 0, look: (3, 0), member: 1, ..Input::NONE };
            let two = Input { up: tick % 100 < 70, down: tick % 100 > 85, a: tick % 77 == 1, member: 2, ..Input::NONE };
            world.step_players(&[one, two], &mut Vec::new());
            if let Err(problem) = world.check_invariants() {
                panic!("step {tick}: {problem}");
            }
        }
    };
    let mut world = off(PI, 100.0);
    play(&mut world, 0, 2);
    put(&mut world, 2, CAY + vec2(80.0, 30.0), PI);
    play(&mut world, 2, 200);
    let text = serde_json(&world);
    let mut again = world.clone();
    play(&mut world, 200, 600);
    play(&mut again, 200, 600);
    assert_eq!(serde_json(&world), serde_json(&again));
    assert_ne!(text, serde_json(&world));
    // Each is seen by the other on their feet, and is somewhere.
    let (place, ..) = world.figure(2);
    assert!((place - world.crew.get(2).pos).length() < MIDDLE + 6.0);
}

fn serde_json(world: &World) -> String {
    format!("{:?}", (&world.crew, &world.rng))
}
