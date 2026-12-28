//! How the divers' figures leave the ground: up and down the rungs of a
//! ladder, over the boat's side, and in a jump, a fall and a landing.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::boat::{self, DECK};
use abyss::craft::{Does, grampus};
use abyss::crew::At;
use abyss::figure::{self, Pose};
use abyss::gait;
use abyss::ways::wrapped;
use abyss::{Tuning, USE, World};
use engine::assets::Assets;
use engine::prelude::*;

const UP: Input = Input { a: true, ..Input::NONE };
const DOWN: Input = Input { b: true, ..Input::NONE };
const AHEAD: Input = Input { up: true, ..Input::NONE };
const BACK: Input = Input { down: true, ..Input::NONE };

fn world(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn step(world: &mut World, input: Input) {
    world.step_players(&[input, Input::AWAY, Input::AWAY, Input::AWAY], &mut Vec::new());
}

/// The hands and the feet of member 1 as they are drawn, in the frame of what
/// they are aboard: a hand's grip, and the ball of a foot.
fn holds(world: &World) -> [Vec3; 4] {
    let (at, turn, stance) = world.figure(1);
    let At::Deck { craft } = world.crew.get(1).at else { panic!("not aboard") };
    let pose = world.crafts.aboard(craft).expect("it is there").pose(world.tick);
    let [right, left] = figure::hands(at, turn, &stance);
    let [foot, other] = figure::soles(at, turn, &stance).map(|[heel, toe]| heel + (toe - heel) * 0.68);
    [right, left, foot, other].map(|end| pose.to_local(end))
}

/// Member 1 on a ladder of the GRAMPUS, so high over its foot, with the floor
/// there and how high the one at its head is.
fn on_ladder(index: usize, up: f32) -> (World, f32, f32) {
    let mut world = world("grampus");
    let ladder = grampus::LADDERS[index];
    let [foot, head] = [ladder.rooms.0, ladder.rooms.1].map(|room| grampus::WITH_BAY.rooms[room].floor);
    let diver = world.crew.get_mut(1);
    let At::Helm { craft } = diver.at else { panic!("at her helm") };
    (diver.at, diver.pos) = (At::Deck { craft }, ladder.at.at_height(foot + up));
    (world, foot, head - foot)
}

/// Whether a height over a ladder's foot is that of a rung.
fn is_rung(at: f32, high: f32) -> bool {
    [0.0, high].into_iter().any(|floor| {
        let rungs = (at - floor - gait::FIRST) / gait::RUNG;
        (rungs - rungs.round()).abs() * gait::RUNG < 0.35
    })
}

#[test]
fn a_climber_holds_the_rungs_there_are() {
    for index in 0..grampus::LADDERS.len() {
        for (input, from) in [(UP, 1.0), (DOWN, 19.0)] {
            let (mut world, foot, high) = on_ladder(index, from);
            let place = grampus::LADDERS[index].at;
            step(&mut world, input);
            let mut was = holds(&world);
            let (mut steps, mut held, mut kept) = (0, 0, [0; 4]);
            for part in 0..60 {
                step(&mut world, input);
                let at = world.crew.get(1).pos.z - foot;
                let now = holds(&world);
                if at > 2.0 && at < high - 2.0 && part > 8 {
                    steps += 1;
                    let mut any = false;
                    for limb in 0..4 {
                        if (now[limb] - was[limb]).length() < 0.06 {
                            any = true;
                            kept[limb] += 1;
                            let up = now[limb].z - foot;
                            assert!(is_rung(up, high) || up < 0.6, "ladder {index}, limb {limb} holds at {up}");
                            let ahead = place.y - now[limb].y;
                            assert!((ahead - gait::RUNGS_AHEAD).abs() < 0.3, "limb {limb} is {ahead} ahead");
                        }
                    }
                    held += u32::from(any);
                }
                was = now;
            }
            assert!(steps > 12, "ladder {index}: {steps} steps on it");
            assert!(held * 10 > steps * 5, "ladder {index}: something holds in {held} of {steps} steps");
            assert!(kept.iter().all(|kept| *kept > 2), "each hand and foot takes its turn: {kept:?}");
        }
    }
}

#[test]
fn one_who_stops_on_a_ladder_hangs_still_by_all_fours() {
    for up in [5.0, 7.3, 9.1, 11.6, 13.0] {
        let (mut world, foot, high) = on_ladder(1, up);
        for _ in 0..8 {
            step(&mut world, UP);
        }
        for _ in 0..30 {
            step(&mut world, Input::NONE);
        }
        let was = holds(&world);
        step(&mut world, Input::NONE);
        for (now, was) in holds(&world).into_iter().zip(was) {
            assert!((now - was).length() < 0.05, "from {up}: still");
            assert!(is_rung(now.z - foot, high), "from {up}: holds at {}", now.z - foot);
        }
    }
}

/// One who stops anywhere and sets off again, up or down, moves no hand and no
/// foot much faster than one who climbs, and hangs with none beside its fellow.
#[test]
fn stopping_and_setting_off_throws_no_hand_across() {
    for part in 0..56 {
        let up = 1.0 + part as f32 * 0.42;
        for input in [UP, DOWN] {
            let (mut world, foot, _) = on_ladder(1, up);
            for _ in 0..30 {
                step(&mut world, Input::NONE);
            }
            let mut was = holds(&world);
            for (hands, name) in [((0, 1), "hands"), ((2, 3), "feet")] {
                let apart = (was[hands.0].z - was[hands.1].z).abs();
                assert!(apart > 1.5, "from {up}: the {name} are {apart} apart");
            }
            for (input, steps) in [(input, 9), (Input::NONE, 4), (input, 3), (Input::NONE, 12)] {
                for _ in 0..steps {
                    step(&mut world, input);
                    let at = world.crew.get(1).pos.z - foot;
                    let now = holds(&world);
                    for limb in 0..4 {
                        let far = (now[limb] - was[limb]).length();
                        assert!(far < 2.6 || !(0.5..25.5).contains(&at), "from {up} at {at}: limb {limb} goes {far}");
                    }
                    was = now;
                }
            }
        }
    }
}

/// The body faces the ladder whichever way its diver looks, and only the head
/// goes with the look, as far as a neck does.
#[test]
fn a_climber_faces_the_ladder() {
    for heading in [0.0, FRAC_PI_2, PI, -FRAC_PI_2, 2.5] {
        let (mut world, ..) = on_ladder(1, 6.0);
        world.crew.get_mut(1).heading = heading;
        for _ in 0..25 {
            step(&mut world, Input::NONE);
        }
        let (_, turn, stance) = world.figure(1);
        let At::Deck { craft } = world.crew.get(1).at else { panic!("aboard") };
        let pose = world.crafts.aboard(craft).expect("the sub").pose(world.tick);
        let ahead = pose.turn.inverse().apply(turn.apply(vec3(1.0, 0.0, 0.0)));
        assert!(ahead.y < -0.99, "looking {heading}: the body faces {ahead:?}");
        let look = wrapped(heading + FRAC_PI_2);
        // One who looks straight behind them may do so by either shoulder.
        if look.abs() < 3.0 {
            let turned = stance.look;
            assert!((turned - look.clamp(-1.2, 1.2)).abs() < 0.05, "looking {heading}: the head is turned {turned}");
        }
        assert!(stance.look.abs() <= 1.2);
    }

    // Round past straight behind, the head goes from shoulder to shoulder.
    let (mut world, ..) = on_ladder(1, 6.0);
    let mut was = None;
    for part in 0..130 {
        world.crew.get_mut(1).heading = wrapped(-FRAC_PI_2 + part as f32 * 0.05);
        step(&mut world, Input::NONE);
        let look = world.figure(1).2.look;
        assert!(was.is_none_or(|was: f32| (look - was).abs() < 0.5), "from {was:?} to {look}");
        was = Some(look);
    }
}

/// Up a ladder from the floor, off at its head, away, and back down it: no
/// hand and no foot is ever thrown across.
#[test]
fn getting_on_and_off_a_ladder_is_smooth() {
    let (mut world, foot, high) = on_ladder(1, 0.0);
    world.crew.get_mut(1).heading = 0.4;
    step(&mut world, Input::NONE);
    let from = |world: &World| holds(world).map(|end| end - world.crew.get(1).pos);
    let mut was = from(&world);
    let mut climbed = false;
    for (input, steps) in [(Input::NONE, 10), (UP, 80), (Input::NONE, 20), (AHEAD, 8), (DOWN, 80), (Input::NONE, 20)] {
        for part in 0..steps {
            step(&mut world, input);
            let now = from(&world);
            for limb in 0..4 {
                let far = (now[limb] - was[limb]).length();
                assert!(far < 2.4, "{:?} at {part}: limb {limb} goes {far}", (input.a, input.b, input.up));
            }
            was = now;
        }
        climbed |= (world.crew.get(1).pos.z - foot - high).abs() < 0.1;
    }
    assert!(climbed && (world.crew.get(1).pos.z - foot).abs() < 0.1, "up it and down again");
}

/// How far the knees give at the most in the steps after a fall from so high,
/// and whether a foot is on the deck in every one of them.
fn lands(from: f32, input: Input) -> f32 {
    let mut world = world("deck");
    for _ in 0..3 {
        step(&mut world, input);
    }
    world.crew.get_mut(1).pos.z += from;
    world.crew.get_mut(1).vel.z = -0.01;
    let mut most = 0.0_f32;
    let mut landed = 0;
    for _ in 0..90 {
        step(&mut world, input);
        let diver = world.crew.get(1);
        if diver.vel.z == 0.0 {
            landed += 1;
            let sink = world.figure(1).2.going.sink;
            most = most.max(sink);
            // The knees bend and not the deck.
            let low = lowest(&world) - diver.pos.z;
            assert!((-0.05..0.9).contains(&low), "a fall of {from}: the feet are at {low}, {landed} steps on");
        }
    }
    assert!(landed > 30 && world.figure(1).2.going.sink < 0.05, "and up again");
    most
}

/// The lowest end of a foot, in the craft's frame.
fn lowest(world: &World) -> f32 {
    let (at, turn, stance) = world.figure(1);
    let At::Deck { craft } = world.crew.get(1).at else { panic!("not aboard") };
    let pose = world.crafts.aboard(craft).expect("it is there").pose(world.tick);
    let soles = figure::soles(at, turn, &stance);
    soles.iter().flatten().map(|end| pose.to_local(*end).z).fold(f32::MAX, f32::min)
}

#[test]
fn knees_give_by_how_far_one_fell() {
    let (step, jump, drop) = (lands(0.5, Input::NONE), lands(8.8, Input::NONE), lands(16.0, Input::NONE));
    assert!(step < 0.1, "a step down: {step}");
    assert!((0.9..2.2).contains(&jump), "a jump: {jump}");
    assert!(drop > jump * 1.1, "a jump {jump} and a fall {drop}");
}

#[test]
fn a_jump_leaves_the_ground_with_the_legs_drawn_up() {
    for (run, input) in [(0, Input::NONE), (18, AHEAD), (22, AHEAD), (6, BACK)] {
        let mut world = world("deck");
        for _ in 0..run {
            step(&mut world, input);
        }
        step(&mut world, Input { a: true, ..input });
        let phase = world.figure(1).2.going.phase;
        let (mut drawn, mut aloft) = (0.0_f32, 0);
        for _ in 0..30 {
            step(&mut world, input);
            if world.crew.get(1).vel.z == 0.0 {
                break;
            }
            aloft += 1;
            let stance = world.figure(1).2;
            assert_eq!(stance.going.phase, phase, "no one runs in the air");
            if aloft > 14 {
                assert!(stance.share(Pose::Leap) > 0.95, "{:?}", stance.shares);
            }
            drawn = drawn.max(lowest(&world) - world.crew.get(1).pos.z);
        }
        assert!(aloft > 20, "{aloft} steps in the air");
        assert!(drawn > 0.6, "after {run} steps: the feet come up {drawn}");
        for _ in 0..70 {
            step(&mut world, Input::NONE);
        }
        let stance = world.figure(1).2;
        assert!(stance.share(Pose::Stand) > 0.95, "after {run} steps, stands again: {:?} {:?}", world.crew.get(1).at, stance);
    }
}

/// Member 1 in the water by the boat's side, at a place in her frame.
fn alongside(x: f32, y: f32) -> World {
    let mut world = world("deck");
    let boat = world.crafts.home();
    let (at, heading) = (boat.pose(world.tick).to_world(vec3(x, y, -5.0)), boat.heading);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, at);
    // Facing her.
    diver.heading = wrapped(heading + if x < -104.0 { 0.0 } else { -FRAC_PI_2 * y.signum() });
    for _ in 0..6 {
        step(&mut world, Input::NONE);
    }
    world
}

/// The hips, the neck, the hands and the balls of the feet of member 1, in the
/// boat's frame.
fn body(world: &World) -> [Vec3; 6] {
    let (at, turn, stance) = world.figure(1);
    let pose = world.crafts.home().pose(world.tick);
    let hips = pose.to_local(at) + vec3(0.0, 0.0, 6.95);
    let neck = pose.to_local(figure::neck(at, turn, &stance));
    let [right, left] = figure::hands(at, turn, &stance).map(|hand| pose.to_local(hand));
    let [foot, other] =
        figure::soles(at, turn, &stance).map(|[heel, toe]| pose.to_local(heel + (toe - heel) * 0.68));
    [hips, neck, right, left, foot, other]
}

/// What a diver does at each step from one on.
type Hands = fn(u32) -> Input;

/// What a diver does who has just come aboard: nothing, or on ahead, or back,
/// or a jump.
const AFTER: [(&str, Hands); 8] = [
    ("stands", |_| Input::NONE),
    ("goes on", |_| AHEAD),
    ("goes back", |_| BACK),
    ("jumps", |part| if part == 3 { UP } else { Input::NONE }),
    ("goes on and stops", |part| if part < 20 { AHEAD } else { Input::NONE }),
    ("goes on and jumps", |part| Input { a: part == 1 || part == 40, ..AHEAD }),
    ("jumps back", |part| Input { a: part == 0, ..BACK }),
    ("goes to a side", |part| if part < 30 { Input { right: true, ..Input::NONE } } else { Input::NONE }),
];

/// Aboard at a place and then `after`: no part of them goes through the boat,
/// none is thrown, no foot is under what it goes over, and in the end the
/// figure is where its diver is, on deck or back in the water.
fn comes_aboard(x: f32, y: f32, name: &str, after: Hands) -> Vec<[Vec3; 6]> {
    let mut world = alongside(x, y);
    step(&mut world, Input::NONE.holding(USE));
    assert!(matches!(world.crew.get(1).at, At::Deck { .. }), "aboard at once, for the game");
    let mut seen = vec![body(&world)];
    for part in 0..130 {
        let input = after(part);
        let wet = world.crew.get(1).at == At::Water;
        step(&mut world, input);
        let (now, was) = (body(&world), seen[seen.len() - 1]);
        let stance = world.figure(1).2;
        // A swimmer's place is their hips, and that of one on deck their feet.
        let dives = !wet && world.crew.get(1).at == At::Water;
        for (index, (now, was)) in now.into_iter().zip(was).enumerate() {
            let far = (now - was).length();
            // One who falls into the water goes as fast as they fell.
            let falls = if dives { 7.0 } else if wet { 0.6 } else { 0.0 };
            let most = if index < 2 { 2.3 } else { 3.6 } + falls;
            assert!(far < most, "{name}, {y}: {index} goes {far} at {part}");
        }
        seen.push(now);
        if world.crew.get(1).at == At::Water {
            continue;
        }
        let hauls = stance.share(Pose::Haul) > 0.9;
        for (index, now) in now.into_iter().enumerate() {
            for block in world.crafts.home().kind.blocks() {
                // A hand may brush by what stands beside them, by its own half,
                // and one who walks by it as anyone does. Up a step or over an
                // edge the foot behind is still low.
                let brush = match index {
                    2 | 3 if !hauls => continue,
                    2 | 3 => 0.5,
                    4 | 5 if !hauls => 2.9,
                    _ => 0.35,
                };
                let within = |at: f32, low: f32, high: f32| at > low + brush && at < high - brush;
                let inside = within(now.x, block.min.x, block.max.x)
                    && within(now.y, block.min.y, block.max.y)
                    && now.z > block.min.z
                    && now.z < block.max.z - brush.min(0.6);
                assert!(!inside, "{name}, {y}: {index} is in the boat at {part}: {now:?} in {block:?}");
            }
        }
    }
    let (at, ..) = world.figure(1);
    let diver = world.crew.get(1);
    let far = match diver.at {
        At::Water => (at - diver.pos).length(),
        _ => (world.crafts.home().pose(world.tick).to_local(at) - diver.pos).length(),
    };
    // The last of it is let go by shares.
    assert!(far < 0.3, "{name}, {y}: the figure is {far} from its diver at the end");
    seen
}

#[test]
fn one_who_climbs_aboard_goes_over_the_rail() {
    for (name, after) in AFTER {
        for (x, y) in [(-20.0, -34.0), (-20.0, 34.0)] {
            let seen = comes_aboard(x, y, name, after);
            // They hang outside, with both hands on the bulwark, and stay on it
            // while the body goes up past them.
            assert!(seen[0][0].y.abs() > 27.0 && seen[0][0].z < 9.0, "{name}: from {:?}", seen[0][0]);
            let holds = |hand: Vec3| (24.0..26.4).contains(&hand.y.abs()) && (14.2..15.6).contains(&hand.z);
            let held = seen.iter().filter(|body| holds(body[2]) && holds(body[3]));
            let (low, high) = held.clone().fold((f32::MAX, f32::MIN), |(low, high), body| (low.min(body[0].z), high.max(body[0].z)));
            assert!(held.count() >= 10, "{name}, {y}: the hands are on the rail");
            assert!(high - low > 6.0, "{name}, {y}: they press the hips up from {low} to {high}");
            // And a foot is set on it.
            let set = seen.iter().filter(|body| holds(body[4])).count();
            assert!(set >= 3, "{name}, {y}: a foot is on the rail in {set} steps");
        }
    }
}

#[test]
fn one_who_climbs_aboard_at_the_stern_goes_up_her_ladder() {
    for (name, after) in AFTER {
        let seen = comes_aboard(-114.0, 0.0, name, after);
        // In 17 steps one in haste is up it, and no one is before.
        let climbs = seen[..17].iter().filter(|body| body[0].z < 7.5).collect::<Vec<_>>();
        assert!(climbs.len() > 8, "{name}: {} steps on the ladder", climbs.len());
        let mut on = [0; 4];
        for body in &climbs {
            // Behind the rungs, which are at -108.6 and 1.2 deep.
            assert!(body[0].x < -110.4 && body[1].x < -109.4, "{name}: {body:?}");
            for (index, hand) in body[2..4].iter().enumerate() {
                on[index] += i32::from((hand.x + 108.6).abs() < 0.7 && (hand.y.abs() - 3.6).abs() < 0.7);
            }
            for (index, foot) in body[4..].iter().enumerate() {
                let rung = (0..4).any(|k| (foot.z - (-14.0 + k as f32 * 3.8 + 0.45)).abs() < 0.35);
                on[2 + index] += i32::from(rung && (foot.x + 108.6).abs() < 0.9);
            }
        }
        assert!(on.iter().all(|on| *on >= 5), "{name}: hands on her rails, feet on her rungs: {on:?} of {}", climbs.len());
    }
}

/// One who wakes aboard by a ladder, or walks by where it leads, did not come
/// up it.
#[test]
fn only_one_who_climbs_aboard_is_seen_to() {
    let to = vec3(-20.0, -14.0, DECK);
    // Out of the water and awake, right where the ladder leads.
    let mut woken = alongside(-20.0, -34.0);
    let home = woken.crafts.home().id;
    woken.crew.get_mut(1).out = 5;
    step(&mut woken, Input::NONE);
    let diver = woken.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel, diver.out) = (At::Deck { craft: home }, to, Vec3::ZERO, 0);
    step(&mut woken, Input::NONE);
    assert_eq!(woken.figure(1).2.share(Pose::Haul), 0.0, "one who woke there");

    // The same with no waking is a climb: the place is one a haul begins at.
    let mut climbed = alongside(-20.0, -34.0);
    let diver = climbed.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Deck { craft: home }, to, Vec3::ZERO);
    step(&mut climbed, Input::NONE);
    assert!(climbed.figure(1).2.share(Pose::Haul) > 0.4, "one who came up");

    let mut walks = started_at(to + vec3(-8.0, 0.0, 0.0));
    for _ in 0..30 {
        step(&mut walks, AHEAD);
        let (at, _, stance) = walks.figure(1);
        assert_eq!(stance.share(Pose::Haul), 0.0);
        let at = walks.crafts.home().pose(walks.tick).to_local(at);
        assert!((at - walks.crew.get(1).pos).length() < 0.01, "one who walks by");
    }
}

/// Member 1 on the boat's deck, at a place in her frame, facing her bow.
fn started_at(place: Vec3) -> World {
    let mut world = world("deck");
    let diver = world.crew.get_mut(1);
    (diver.pos, diver.heading) = (place, 0.0);
    step(&mut world, Input::NONE);
    world
}

/// A friend's climb aboard that is heard of late, when they have gone on, shows
/// from the start and outside the rail.
#[test]
fn a_climb_aboard_heard_of_late_is_seen() {
    let world = alongside(-20.0, -34.0);
    let (mut guess, mut heard) = (world.clone(), world);
    for _ in 0..10 {
        step(&mut guess, Input::NONE);
    }
    step(&mut heard, Input::NONE.holding(USE));
    for _ in 0..9 {
        step(&mut heard, AHEAD);
    }
    // The next step is the first the figures see of it.
    step(&mut heard, AHEAD);
    let hips = body(&heard)[0];
    assert!(heard.figure(1).2.share(Pose::Haul) > 0.4 && hips.y < -27.0, "from {hips:?}");
}

/// One who runs, jumps and lands still running, from every part of a stride,
/// has no foot thrown across as they come down.
#[test]
fn a_runner_lands_on_the_leg_that_is_ahead() {
    let mut landed = 0;
    for (input, from) in [(AHEAD, -66.0), (BACK, 0.0)] {
        for run in 4..36 {
            let mut world = started_at(vec3(from, 0.0, DECK));
            for _ in 0..run {
                step(&mut world, input);
            }
            step(&mut world, Input { a: true, ..input });
            let feet = |world: &World| {
                let body = body(world);
                [body[4], body[5]].map(|foot| foot - world.crew.get(1).pos)
            };
            let (mut was, mut down) = (feet(&world), 0);
            for part in 0..70 {
                step(&mut world, input);
                if !matches!(world.crew.get(1).at, At::Deck { .. }) {
                    break;
                }
                let now = feet(&world);
                for (now, was) in now.into_iter().zip(was) {
                    let far = (now - was).length();
                    assert!(far < 2.0, "after {run} steps, at {part}: a foot goes {far}");
                }
                was = now;
                down += u32::from(world.crew.get(1).vel.z == 0.0);
            }
            landed += u32::from(down > 5);
        }
    }
    assert!(landed > 50, "{landed} landings");
}

/// A jump as they come up, with the view turned away, turns no one about in a
/// step as they land.
#[test]
fn one_who_jumps_on_their_way_aboard_lands_as_they_flew() {
    for turn in [-1.0, 0.5, 1.0] {
        for jump in 0..30 {
            let mut world = alongside(-20.0, 34.0);
            step(&mut world, Input::NONE.holding(USE));
            let from = |world: &World| {
                let body = body(world);
                [body[2], body[3], body[4], body[5]].map(|end| end - body[0])
            };
            let mut was = from(&world);
            for part in 0..90 {
                if part < 20 {
                    world.crew.get_mut(1).heading += turn * FRAC_PI_2 / 20.0;
                }
                step(&mut world, if part == jump { UP } else { Input::NONE });
                let now = from(&world);
                for (now, was) in now.into_iter().zip(was) {
                    let far = (now - was).length();
                    assert!(far < 2.6, "turned {turn}, a jump at {jump}: {far} at {part}");
                }
                was = now;
            }
        }
    }
}

/// One who comes aboard sees themself all the way, whatever they do.
#[test]
fn one_who_comes_aboard_is_in_their_own_picture() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    for (x, y) in [(-114.0, 0.0), (-20.0, -34.0), (-20.0, 34.0)] {
        for tilt in [0.0, -0.3, 0.3] {
            for (name, after) in &AFTER[..2] {
                let mut world = alongside(x, y);
                world.crew.get_mut(1).tilt = tilt;
                step(&mut world, Input::NONE.holding(USE));
                // Until they walk the deck, where a bench may be in the way.
                for part in 0..37 {
                    if part % 6 == 0 {
                        let mut list = DrawList::new();
                        world.draw_seat(0, &mut list);
                        let seen = engine::eyes::seen_at(&list, assets, World::CANVAS_SIZE);
                        let own = seen.tag("diver", 1).map_or(0, |diver| diver.seen);
                        assert!(own > 1000, "{name}, from {x}, {y}, tilt {tilt}: {own} pixels of them at {part}");
                    }
                    step(&mut world, after(part));
                }
            }
        }
    }
}

/// The hands and feet of one who jumps again as they land go on from how they
/// came down, and one who hops on and on is caught up with.
#[test]
fn one_who_jumps_again_at_once_is_not_thrown_about() {
    for input in [Input::NONE, AHEAD] {
        for wait in 1..7 {
            let mut world = started_at(vec3(-66.0, 0.0, DECK));
            for _ in 0..12 {
                step(&mut world, input);
            }
            step(&mut world, Input { a: true, ..input });
            let from = |world: &World| {
                let body = body(world);
                [body[2], body[3], body[4], body[5]].map(|end| end - body[0])
            };
            let (mut was, mut down, mut jumps) = (from(&world), 0, 0);
            for part in 0..100 {
                down = if world.crew.get(1).vel.z == 0.0 { down + 1 } else { 0 };
                let again = down == wait && jumps == 0;
                jumps += u32::from(again);
                step(&mut world, Input { a: again, ..input });
                let now = from(&world);
                for (now, was) in now.into_iter().zip(was) {
                    let far = (now - was).length();
                    assert!(far < 2.0, "again {wait} steps after: {far} at {part}");
                }
                was = now;
            }
            assert_eq!(jumps, 1);
        }
    }

    let mut world = alongside(-20.0, -34.0);
    step(&mut world, Input::NONE.holding(USE));
    let mut held = false;
    for part in 0..400 {
        world.crew.get_mut(1).heading += 0.1;
        held = !held && world.crew.get(1).vel.z == 0.0;
        step(&mut world, Input { a: held, ..AHEAD });
        let at = world.crafts.home().pose(world.tick).to_local(world.figure(1).0);
        let far = (at - world.crew.get(1).pos).length();
        assert!(part < 150 || far < 0.01, "still {far} behind at {part}");
    }
}

/// A friend's tag is over their figure while they come aboard.
#[test]
fn a_friends_tag_goes_with_their_figure() {
    let mut world = alongside(-20.0, -34.0);
    let both = |one: Input| [one, Input { member: 2, ..Input::NONE }, Input::AWAY, Input::AWAY];
    let go = |world: &mut World, one: Input| world.step_players(&both(one), &mut Vec::new());
    go(&mut world, Input::NONE);
    let craft = world.crafts.home().id;
    let friend = world.crew.get_mut(2);
    (friend.at, friend.pos, friend.vel) = (At::Deck { craft }, vec3(10.0, 0.0, DECK), Vec3::ZERO);
    friend.heading = PI + 0.5;
    go(&mut world, Input::NONE.holding(USE));
    let mut checked = 0;
    for _ in 0..50 {
        go(&mut world, AHEAD);
        let (_, camera) = world.view(1);
        let over = world.figure(1).0 + vec3(0.0, 0.0, 20.0);
        let mut list = DrawList::new();
        world.draw_seat(1, &mut list);
        let tag = list.commands().iter().find_map(|command| match (&command.op, command.tag) {
            (Op::Triangle { c, .. }, Some(tag)) if tag.kind == "mate" && tag.id == 1 => Some(*c),
            _ => None,
        });
        if let (Some(at), Some(tag)) = (camera.project(over, World::CANVAS_SIZE), tag) {
            checked += 1;
            assert!((at.x - tag.x).abs() < 6.0, "the tag is at {tag:?}, the figure at {at:?}");
        }
    }
    assert!(checked > 20, "{checked} pictures with a tag");
}

/// Nobody stands in a thing who is put on the boat, and nobody goes through
/// her rail from there, or from in her bench.
#[test]
fn the_rail_holds_from_wherever_one_is_put() {
    use abyss::boat::{BERTHS, BLOCKS, STATIONS};
    use abyss::crew::FIGURE;
    let mut places: Vec<Vec3> = STATIONS.iter().map(|station| station.to).chain(BERTHS).collect();
    for at in &places {
        let held = BLOCKS.iter().find(|b| {
            at.x > b.min.x - FIGURE.radius
                && at.x < b.max.x + FIGURE.radius
                && at.y > b.min.y - FIGURE.radius
                && at.y < b.max.y + FIGURE.radius
                && b.max.z > at.z + abyss::craft::STEP_UP
                && b.min.z < at.z + FIGURE.high
        });
        assert!(held.is_none(), "{at:?} is in {held:?}");
    }
    places.push(vec3(-24.0, 14.0, DECK));
    for at in places.into_iter().filter(|at| at.x > -94.0) {
        for way in [-1.0, 1.0] {
            for slant in [-0.6, -0.2, 0.0, 0.2, 0.6] {
                let mut now = at;
                for _ in 0..120 {
                    now = abyss::craft::walk(BLOCKS, FIGURE, now, vec2(slant, way) * 0.7, 0.0).at;
                    // Over the stern's rail, which is lower, one may step.
                    assert!(now.y.abs() < 24.3 || now.x < -90.0, "from {at:?} by {slant}, {way}: over the side at {now:?}");
                }
            }
        }
    }
}

/// One who comes aboard with their back to the boat is seen from over what
/// stands on deck, from no nearer than a few strides, as soon as they are over
/// the rail.
#[test]
fn one_who_comes_aboard_backwards_is_seen_from_over_the_deck() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let mut told = Vec::new();
    for (x, y) in [(-114.0, 0.0), (-20.0, -34.0), (-34.0, -34.0), (-20.0, 34.0), (-34.0, 34.0)] {
        for turn in [-0.5, 0.0, 0.5] {
            for (name, after) in &AFTER[..2] {
                let mut world = alongside(x, y);
                world.crew.get_mut(1).heading += PI + turn;
                step(&mut world, Input::NONE.holding(USE));
                let mut was: Option<Vec3> = None;
                for part in 0..60 {
                    let boat = world.crafts.home().pose(world.tick);
                    let eye = boat.to_local(world.view(0).0);
                    let neck = body(&world)[1];
                    let far = (eye - neck).length();
                    let leap = was.map_or(0.0, |was| (eye - was).length());
                    let own = if part % 13 == 0 && part < 40 {
                        let mut list = DrawList::new();
                        world.draw_seat(0, &mut list);
                        engine::eyes::seen_at(&list, assets, World::CANVAS_SIZE).tag("diver", 1).map_or(0, |d| d.seen)
                    } else {
                        9999
                    };
                    if world.crew.get(1).at != At::Water && part < 40 && (far < 20.0 || leap > 15.0 || (part > 12 && own < 300)) {
                        told.push(format!("{x},{y} {turn} {name} {part}: {far:.0} off, leaps {leap:.0}, {own} pixels, eye {eye:.0?}"));
                    }
                    was = Some(eye);
                    step(&mut world, after(part));
                }
            }
        }
    }
    assert!(told.is_empty(), "{} of them:\n{}", told.len(), told.join("\n"));
}

/// One who comes down from a jump right by the rail may lie half in it: they
/// walk away from it, and no further into it or through it.
#[test]
fn the_rail_holds_after_a_jump_beside_it() {
    let mut beside = 0;
    for (x, y, way) in [(-20.0, -12.0, -1.0), (-25.0, 12.0, 1.0), (20.0, -20.5, -1.0), (20.0, 20.5, 1.0)] {
        for leans in 1..36 {
            let mut world = alongside(0.0, 60.0);
            let craft = world.crafts.home().id;
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos, diver.vel) = (At::Deck { craft }, vec3(x, y, DECK), Vec3::ZERO);
            diver.heading = way * std::f32::consts::FRAC_PI_2;
            let ahead = Input { up: true, ..Input::NONE };
            for part in 0..100 {
                let jumps = Input { a: part == 0, up: part < leans, ..Input::NONE };
                step(&mut world, jumps);
            }
            let diver = world.crew.get(1);
            // Over it, for one who means to.
            if !matches!(diver.at, At::Deck { .. }) || diver.pos.z > DECK + 0.5 {
                continue;
            }
            beside += u32::from(diver.pos.y.abs() > 21.2);
            for _ in 0..90 {
                step(&mut world, ahead);
            }
            let diver = world.crew.get(1);
            assert!(matches!(diver.at, At::Deck { .. }), "from ({x}, {y}), {leans} steps ahead: through the rail");
        }
    }
    assert!(beside > 5, "some come down in the rail's reach: {beside}");
}

/// Wherever one stands on the boat, in a box or by one, they can walk off.
#[test]
fn no_one_is_stuck_on_the_deck() {
    use abyss::boat::BLOCKS;
    use abyss::crew::FIGURE;
    for x in -47..=14 {
        for y in -11..=11 {
            let at = vec3(x as f32 * 2.0, y as f32 * 2.0, DECK);
            let far = (0..16).map(|way| {
                let (sin, cos) = trig::sin_cos(way as f32 * PI / 8.0);
                let mut now = at;
                for _ in 0..60 {
                    now = abyss::craft::walk(BLOCKS, FIGURE, now, vec2(cos, sin) * 0.7, 0.0).at;
                }
                (now - at).ground().length()
            });
            let far = far.fold(0.0, f32::max);
            assert!(far > 8.0, "{at:?}: {far}");
        }
    }
}

/// Who jumps up on the helm's desk, with their head in the roof over it, walks
/// off it again the way they came.
#[test]
fn no_one_is_stuck_on_the_helms_desk() {
    for (from, jump) in [(31.0, 0), (31.0, 8), (26.0, 3), (28.0, 12), (20.0, 15)] {
        let mut world = alongside(0.0, 60.0);
        let craft = world.crafts.home().id;
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.vel) = (At::Deck { craft }, vec3(from, 0.0, DECK), Vec3::ZERO);
        diver.heading = 0.0;
        for part in 0..60 {
            step(&mut world, Input { up: true, a: part == jump, ..Input::NONE });
        }
        let on = world.crew.get(1).pos;
        assert!((on.z - 19.0).abs() < 0.5 && on.x > 36.0, "on the desk: {on:?}");
        for _ in 0..90 {
            step(&mut world, Input { down: true, ..Input::NONE });
        }
        let off = world.crew.get(1).pos;
        assert!((off.z - DECK).abs() < 0.5 && off.x < 20.0, "from {from}, jumping at {jump}: {off:?}");
    }
}

/// Who comes aboard and backs into the wheelhouse is not seen from in its roof.
#[test]
fn the_eye_is_never_in_the_wheelhouse_roof() {
    let mut in_house = 0;
    for (y, turns) in [(-31.0, [8, 9, 10]), (31.0, [6, 7, 8])] {
        for x in [-20.0, -10.0, 0.0, 8.0] {
            for turn in turns {
                let mut world = alongside(x, y);
                world.crew.get_mut(1).heading = world.crafts.home().heading + turn as f32 * PI / 8.0;
                step(&mut world, Input::NONE.holding(USE));
                for part in 0..90 {
                    step(&mut world, Input { down: true, ..Input::NONE });
                    if world.crew.get(1).at == At::Water {
                        continue;
                    }
                    let eye = world.crafts.home().pose(world.tick).to_local(world.view(0).0);
                    let over = eye.x > 0.5 && eye.x < 45.5 && eye.y.abs() < 19.0;
                    assert!(!over || !(30.9..33.1).contains(&eye.z), "from {x},{y} turned {turn}, at {part}: {eye:?}");
                    in_house += usize::from(over);
                }
            }
        }
    }
    assert!(in_house > 40, "{in_house} looks in the wheelhouse");
}

/// Nor one who jumps on a desk in it, whose head is in the roof.
#[test]
fn one_on_the_helm_s_desk_sees_the_wheelhouse_and_not_its_roof() {
    for (y, tilt) in [(3.0, 0.0), (8.0, -0.4), (-6.0, 0.4)] {
        let mut world = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
        step(&mut world, Input::NONE);
        let diver = world.crew.get_mut(1);
        (diver.pos, diver.heading, diver.tilt) = (vec3(29.0, y, DECK), 0.0, tilt);
        let mut was = None;
        for part in 0..160 {
            // Up on it, and off it again backward.
            step(&mut world, Input { up: part < 90, down: part >= 90, a: part == 5, ..Input::NONE });
            let eye = world.crafts.home().pose(world.tick).to_local(world.view(0).0);
            assert!(eye.z < 30.0, "from {y}, at {part}: the eye is at {eye:?}");
            if let Some(was) = was.replace(eye) {
                assert!((eye - was).length() < 2.5, "from {y}, at {part}: it leaps from {was:?} to {eye:?}");
            }
            if part == 89 {
                assert_eq!(world.crew.get(1).pos.z, 19.0, "they are on the desk");
            }
        }
        assert!((world.crew.get(1).pos.z - DECK).abs() < 0.1);
    }
}

/// Once her ladder was of the rails, which are drawn over the water alone, so a
/// swimmer under it saw no way up.
#[test]
fn a_swimmer_under_the_water_sees_a_ladder_wherever_one_climbs_aboard() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    // From under the water on every side of her, and from the surface.
    for (x, y, z) in [(-130.0, 0.0, -20.0), (0.0, -90.0, -30.0), (0.0, 90.0, -30.0), (120.0, 20.0, -25.0), (-30.0, 60.0, 0.5)] {
        let mut world = world("deck");
        let boat = world.crafts.home();
        let (pose, heading) = (boat.pose(world.tick), boat.heading);
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Water, pose.to_world(vec3(x, y, z)));
        diver.heading = wrapped(heading + vec2(-x, -y).angle());
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        // The corners of the ladders drawn, in her frame.
        let mut corners: Vec<Vec3> = Vec::new();
        for command in list.commands() {
            let Op::Solid { name, pos, orient, scale, .. } = command.op else { continue };
            if !name.starts_with("boat_ladder") && !name.starts_with("boat_rope") {
                continue;
            }
            for corner in assets.mesh(name).expect("a known solid").corners() {
                let at = vec3(corner.x, corner.y, corner.height) * scale;
                let at = pose.to_local(pos + orient.unwrap_or(Turn3::NONE).apply(at));
                corners.push(at);
            }
        }
        for station in boat::STATIONS.iter().filter(|station| station.does == Does::Ladder) {
            // It hangs right outside of where one comes to stand.
            let stern = station.at.y == 0.0;
            let by = |at: Vec3| {
                if stern { at.y.abs() < 5.0 && at.x < -104.0 } else { (at.x - station.to.x).abs() < 5.0 && at.y * station.at.y > 24.0 * 24.0 }
            };
            let heights = || corners.iter().filter(|at| by(**at)).map(|at| at.z);
            let (low, high) = (heights().fold(f32::MAX, f32::min), heights().fold(f32::MIN, f32::max));
            assert!(low < -16.0 && high > 8.0, "by {:?}, from ({x}, {y}, {z}): from {low} to {high}", station.at);
        }
    }
}

/// Up and down the shaft of a base an eye is in a room or in the well between two all the
/// way, and never in the floor: that showed a wall and then the sea for a moment.
#[test]
fn an_eye_goes_through_a_shaft_by_its_well() {
    use abyss::craft::interior::{WELL, lid_for};
    let mut world = world("shaft");
    let from = world.crew.get(1).pos.z;
    let mut most = 0.0f32;
    for way in ["up", "down"] {
        let mut steps = 0;
        step(&mut world, Input::NONE.holding(USE));
        for _ in 0..80 {
            step(&mut world, Input::NONE);
            let base = &world.crafts.bases[0];
            let eye = world.view(0).0;
            assert!(base.within(eye), "{way}: the eye is out in the sea at {eye:?}");
            let at = base.frame.to_local(eye);
            let inside = abyss::base::plan::inside(base);
            let deck = inside.deck();
            if deck.room_at(at).is_none() {
                steps += 1;
                let ((x0, x1), (y0, y1)) = WELL;
                let by = |off: Vec2| off.x > x0 && off.x < x1 && off.y > y0 && off.y < y1;
                assert!(deck.ladders.iter().any(|ladder| by(at.ground() - ladder.at)), "{way}: the eye is in the floor at {at:?}");
            }
            most = most.max(world.crew.get(1).pos.z - from);
        }
        assert!(steps > 3, "{way}: it went through no floor");
    }
    assert!(most > 25.0, "climbed {most}");
    // Its grating is shut for who stands on either floor, and open as their head is at it.
    assert_eq!((lid_for(0.0, 26.0), lid_for(26.0, 26.0)), (0.0, 0.0));
    assert!((6..23).all(|up| lid_for(up as f32 + 1.0, 26.0) > 0.0 || up < 8), "it is shut on their head");
}
