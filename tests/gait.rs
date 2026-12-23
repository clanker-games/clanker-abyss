//! How the divers' limbs go round: feet that stay where they are put down,
//! whichever way a diver goes, legs that kick as a wave, and breath.

use std::f32::consts::{PI, TAU};

use abyss::crew::At;
use abyss::figure::{self, Pose, Stance, Tool};
use abyss::gait::{self, Going};
use abyss::supply::goods::Good;
use abyss::{Tuning, World};
use engine::prelude::*;

fn world(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    if start == "dive" {
        let diver = world.crew.get_mut(1);
        diver.pos.z = -14.0;
        diver.tilt = 0.0;
    }
    world
}

fn step(world: &mut World, input: Input) {
    world.step_players(&[input, Input::AWAY, Input::AWAY, Input::AWAY], &mut Vec::new());
}

/// The one who walks, `steps` on, on a floor that is level.
fn walker(pace: f32, way: f32, steps: u32) -> (Vec3, Stance) {
    let rounds = pace * steps as f32 / 60.0 / gait::stride(pace);
    let mut stance = Stance::new(Pose::Walk, 0);
    stance.going = Going { phase: rounds.rem_euclid(1.0), pace, way, ..stance.going };
    let (sin, cos) = trig::sin_cos(way);
    (vec3(cos, sin, 0.0) * (pace * steps as f32 / 60.0), stance)
}

#[test]
fn a_foot_that_is_down_stays_where_it_is() {
    for pace in [6.0, 14.0, 28.0, 42.0, -14.0, -42.0_f32] {
        for way in [0.0, 0.8, -1.5] {
            let mut was: Option<[[Vec3; 2]; 2]> = None;
            let (mut down, mut most) = (0, 0.0_f32);
            for steps in 0..240 {
                let (at, stance) = walker(pace, way, steps);
                let soles = figure::soles(at, Turn3::NONE, &stance);
                let low = soles.iter().flatten().map(|end| end.z).fold(f32::MAX, f32::min);
                assert!((-0.02..0.9).contains(&low), "pace {pace}, way {way}, step {steps}: feet at {low}");
                for (now, was) in soles.iter().flatten().zip(was.iter().flatten().flatten()) {
                    if now.z < 0.001 && was.z < 0.001 {
                        down += 1;
                        most = most.max((*now - *was).length());
                    }
                }
                was = Some(soles);
            }
            let made = pace.abs() / 60.0;
            assert!(down > 80, "pace {pace}, way {way}: a foot is down in {down} steps");
            assert!(most < made * 0.02, "pace {pace}, way {way}: a foot slides {most} as they make {made}");
        }
    }
}

#[test]
fn a_run_leaves_the_ground_and_keeps_the_head_level() {
    let heights: Vec<(f32, f32)> = (0..200)
        .map(|steps| {
            let (at, stance) = walker(42.0, 0.0, steps);
            let soles = figure::soles(at, Turn3::NONE, &stance);
            let low = soles.iter().flatten().map(|end| end.z).fold(f32::MAX, f32::min);
            (low, figure::neck(at, Turn3::NONE, &stance).z)
        })
        .collect();
    let aloft = heights.iter().filter(|(low, _)| *low > 0.05).count();
    assert!((40..120).contains(&aloft), "in the air {aloft} steps of 200");
    let (low, high) = heights.iter().fold((f32::MAX, f32::MIN), |(a, b), (_, neck)| (a.min(*neck), b.max(*neck)));
    assert!((0.1..0.6).contains(&(high - low)), "the neck goes from {low} to {high}");
}

/// Where a member's feet are in the craft's own frame, as it is drawn.
fn aboard(world: &World) -> [[Vec3; 2]; 2] {
    let (at, turn, stance) = world.figure(1);
    let diver = world.crew.get(1);
    let At::Deck { craft } = diver.at else { panic!("not aboard") };
    let pose = world.crafts.get(craft).expect("the boat").pose(world.tick);
    figure::soles(at, turn, &stance).map(|foot| foot.map(|end| pose.turn.inverse().apply(end - pose.pos)))
}

#[test]
fn feet_hold_the_deck_whichever_way_a_diver_goes() {
    for (input, way) in ways() {
        // Along the deck, to the bow and to the stern: there is no room to run
        // across it.
        for heading in [-way, PI - way] {
            let mut world = world("deck");
            world.crew.get_mut(1).heading = heading;
            step(&mut world, Input::NONE);
            let mut was = aboard(&world);
            let mut place = world.crew.get(1).pos;
            let (mut ran, mut slid, mut held) = (0, 0.0, 0);
            for _ in 0..70 {
                step(&mut world, input);
                let (now, here) = (aboard(&world), world.crew.get(1).pos);
                let made = (here - place).ground().length();
                ran = if made > 0.69 && world.crew.get(1).vel.z == 0.0 { ran + 1 } else { 0 };
                for (now, was) in now.iter().flatten().zip(was.iter().flatten()) {
                    // Once they are under way.
                    if ran > 22 && now.z - here.z < 0.03 && was.z - place.z < 0.03 {
                        held += 1;
                        slid += (*now - *was).ground().length();
                    }
                }
                (was, place) = (now, here);
            }
            assert!(held > 4, "way {way} from {heading}: a foot is down in {held} steps");
            let slides = slid / held as f32;
            assert!(slides < 0.7 * 0.08, "way {way} from {heading}: a foot slides {slides} a step");
        }
    }
}

/// The eight ways to go on a deck, and how far to the right of ahead each is.
fn ways() -> [(Input, f32); 8] {
    [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)].map(|(ahead, right)| {
        let input = Input { up: ahead > 0, down: ahead < 0, right: right > 0, left: right < 0, ..Input::NONE };
        (input, trig::atan2(right as f32, ahead as f32))
    })
}

/// From any way to any other, in the middle of a run: the legs turn little by
/// little, ahead of the diver and never round behind them, or their trunk,
/// which goes some of the way with them, would come out back to front.
#[test]
fn legs_turn_from_any_way_to_any_other_without_a_jump() {
    let mut worst = (0.0_f32, 0.0, 0.0);
    for heading in [0.0, 0.05, 2.0, 5.0] {
        for (first, from) in ways() {
            for (second, to) in ways() {
                let mut world = world("deck");
                world.crew.get_mut(1).heading = heading;
                step(&mut world, Input::NONE);
                for _ in 0..16 {
                    step(&mut world, first);
                }
                let mut was = (world.figure(1).2.going.way, feet(&world).1);
                for part in 0..16 {
                    step(&mut world, second);
                    let stance = world.figure(1).2;
                    let now = (stance.going.way, feet(&world).1);
                    let about = format!("from {from} to {to}, heading {heading}, at {part}");
                    assert!(now.0.abs() < 1.93, "{about}: the legs are turned {}", now.0);
                    if stance.share(Pose::Walk) > 0.4 {
                        assert!((now.0 - was.0).abs() < 0.251, "{about}: they turn from {} to {}", was.0, now.0);
                    }
                    for side in 0..2 {
                        let far = (now.1[side] - was.1[side]).length();
                        if far > worst.0 {
                            worst = (far, from, to);
                        }
                    }
                    was = now;
                }
            }
        }
    }
    let (far, from, to) = worst;
    assert!(far < 2.2, "from {from} to {to}: a foot goes {far} in a step");
}

/// One who has backed up and then stood goes to the side as any other does.
#[test]
fn a_stand_forgets_which_way_the_last_run_was() {
    let right = Input { right: true, ..Input::NONE };
    let back = Input { down: true, ..Input::NONE };
    let goes = |first: Input| {
        let mut world = world("deck");
        for input in [(first, 12), (Input::NONE, 60), (right, 14)] {
            for _ in 0..input.1 {
                step(&mut world, input.0);
            }
        }
        world.figure(1).2.going
    };
    let (fresh, backed) = (goes(Input::NONE), goes(back));
    assert!(fresh.pace > 30.0 && (fresh.way - PI / 2.0).abs() < 0.1, "{fresh:?}");
    assert!(backed.pace > 30.0 && (backed.way - fresh.way).abs() < 0.1, "{backed:?} and {fresh:?}");
}

/// The feet as far apart in a run to the side as in one ahead, or the legs of
/// a wide suit go through each other.
#[test]
fn legs_keep_apart_whichever_way_they_are_turned() {
    for way in [0.0, 0.8, -1.5, 1.9] {
        for steps in 0..60 {
            let (at, stance) = walker(42.0, way, steps);
            let [right, left] = figure::soles(at, Turn3::NONE, &stance).map(|foot| foot[0]);
            let apart = Turn3::about_z(-way).apply(right - left).y;
            assert!((apart - 1.8).abs() < 0.01, "way {way}, step {steps}: {apart} apart");
        }
    }
}

/// A run into a rail comes to a stand there, and a stand breathes.
#[test]
fn one_who_is_stopped_by_a_rail_stands_and_breathes() {
    let mut world = world("deck");
    let ahead = Input { up: true, ..Input::NONE };
    for _ in 0..400 {
        step(&mut world, ahead);
    }
    assert!(matches!(world.crew.get(1).at, At::Deck { .. }), "still aboard");
    let stance = world.figure(1).2;
    assert!(stance.share(Pose::Stand) > 0.95, "{stance:?}");
    assert!((0.8..1.6).contains(&breaths(&mut world)), "and breathes");
}

/// The breaths a member takes in 4 s of standing.
fn breaths(world: &mut World) -> f32 {
    let mut rounds = 0.0;
    for _ in 0..240 {
        let was = world.figure(1).2.going.breath;
        step(world, Input::NONE);
        rounds += (world.figure(1).2.going.breath - was).rem_euclid(1.0);
    }
    rounds
}

#[test]
fn one_who_has_run_breathes_harder() {
    let mut world = world("deck");
    let rested = breaths(&mut world);
    for turn in 0..12 {
        for _ in 0..25 {
            step(&mut world, Input { up: turn % 2 == 0, down: turn % 2 == 1, ..Input::NONE });
        }
    }
    let winded = breaths(&mut world);
    assert!(winded > rested * 1.3, "{rested} breaths rested and {winded} after a run");
}

/// The rounds of a member's strokes in `steps` steps of an input.
fn strokes(world: &mut World, input: Input, steps: u32) -> f32 {
    let mut rounds = 0.0;
    for _ in 0..steps {
        let was = world.figure(1).2.going.phase;
        step(world, input);
        rounds += (world.figure(1).2.going.phase - was).rem_euclid(1.0);
    }
    rounds
}

#[test]
fn better_fins_carry_a_diver_farther_on_each_kick() {
    let ahead = Input { up: true, ..Input::NONE };
    let mut kicked = Vec::new();
    for fins in [None, Some(Good::JetFins)] {
        let mut world = world("dive");
        if let Some(fins) = fins {
            world.crew.get_mut(1).kit.worn.wear(fins);
        }
        strokes(&mut world, ahead, 60);
        let from = world.crew.get(1).pos;
        let rounds = strokes(&mut world, ahead, 120);
        kicked.push((rounds, (world.crew.get(1).pos - from).length()));
    }
    let [(plain, near), (finned, far)] = kicked[..] else { panic!("two") };
    assert!(far > near * 1.05, "the fins are faster: {near} and {far}");
    assert!((plain - finned).abs() < plain * 0.05, "{plain} and {finned} kicks");
    let mut still = world("dive");
    let held = strokes(&mut still, Input::NONE, 120);
    assert!(held > 0.5 && held < plain * 0.6, "{held} strokes holding still, {plain} swimming");
}

/// The fin follows the ankle: a kick runs down the leg.
#[test]
fn a_kick_is_a_wave_that_runs_down_the_leg() {
    let round = |phase: u32| {
        let stance = Stance::new(Pose::Swim, phase);
        let foot = figure::soles(Vec3::ZERO, Turn3::NONE, &stance)[0][0];
        let fin = figure::fins(Vec3::ZERO, Turn3::NONE, &stance)[0];
        (foot.z, fin.z)
    };
    let places: Vec<(f32, f32)> = (0..256).map(round).collect();
    let top = |which: fn(&(f32, f32)) -> f32| {
        (0..256).max_by(|a, b| which(&places[*a]).total_cmp(&which(&places[*b]))).expect("one") as f32
    };
    let late = (top(|p| p.1) - top(|p| p.0)).rem_euclid(256.0) / 256.0 * TAU;
    assert!((0.1..1.6).contains(&late), "the fin is {late} radians behind the foot");
    let swept = |which: fn(&(f32, f32)) -> f32| {
        let all = places.iter().map(which);
        all.clone().fold(f32::MIN, f32::max) - all.fold(f32::MAX, f32::min)
    };
    assert!(swept(|p| p.1) > swept(|p| p.0) + 0.5, "and goes farther");
}

#[test]
fn the_legs_kick_by_turns() {
    for pose in [Pose::Swim, Pose::Tread] {
        // How far ahead of the hips each thigh swings its foot, at each phase.
        let tops = [0, 1].map(|side| {
            let ahead = |phase: u32| {
                let stance = Stance::new(pose, phase);
                let foot = figure::soles(Vec3::ZERO, Turn3::NONE, &stance)[side][0];
                if pose == Pose::Swim { -foot.z } else { foot.x }
            };
            (0..256).max_by(|a, b| ahead(*a).total_cmp(&ahead(*b))).expect("one") as f32 / 256.0
        });
        let after = (tops[1] - tops[0]).rem_euclid(1.0);
        assert!((0.4..0.6).contains(&after), "{pose:?}: the left leg is {after} of a round after the right");
    }
}

/// While the legs kick, the head and what is in the hand hold still.
#[test]
fn a_swimmer_keeps_their_head_and_their_aim() {
    for pose in [Pose::Swim, Pose::Tread] {
        let places: Vec<[Vec3; 2]> = (0..64)
            .map(|part| {
                let stance = Stance::new(pose, part * 4).holding(Tool::BoltGun);
                let tip = figure::tool_tip(Vec3::ZERO, Turn3::NONE, &stance).expect("a gun");
                [figure::neck(Vec3::ZERO, Turn3::NONE, &stance), tip]
            })
            .collect();
        for which in 0..2 {
            for (a, b) in places.iter().flat_map(|a| places.iter().map(move |b| (a, b))) {
                let far = (a[which] - b[which]).length();
                assert!(far < 1.2, "{pose:?}: {} goes {far}", ["the neck", "the gun"][which]);
            }
        }
    }
}

/// Where the feet are, from a diver's place and in the frame of the way they
/// look, and whether they are in the water.
fn feet(world: &World) -> (bool, [Vec3; 2]) {
    let (at, turn, stance) = world.figure(1);
    let back = Turn3::about_z(-world.view_of(1).0);
    (stance.wet, figure::soles(at, turn, &stance).map(|foot| back.apply(foot[0] - at)))
}

/// No foot jumps as a diver sets off, turns about and stops, on a deck or in
/// the water.
#[test]
fn feet_never_jump() {
    let ahead = Input { up: true, ..Input::NONE };
    let back = Input { down: true, ..Input::NONE };
    let right = Input { right: true, ..Input::NONE };
    let left = Input { left: true, ..Input::NONE };
    let up = Input { a: true, ..Input::NONE };
    let moves = [
        (ahead, 30), (back, 30), (right, 17), (left, 30), (Input::NONE, 20), (back, 15), (left, 14),
        (ahead, 16), (Input { right: true, ..back }, 20), (right, 20), (Input::NONE, 40), (up, 30),
    ];
    for start in ["deck", "dive"] {
        let mut world = world(start);
        step(&mut world, Input::NONE);
        let mut was = feet(&world);
        for (input, steps) in moves {
            for part in 0..steps {
                step(&mut world, input);
                let now = feet(&world);
                assert_eq!(now.0, start == "dive", "{start} at {part}");
                for side in 0..2 {
                    let far = (now.1[side] - was.1[side]).length();
                    assert!(far < 2.2, "{start} at {part}: foot {side} goes {far}");
                }
                was = now;
            }
        }
    }
}

/// Over the side of the boat and into the water: the feet from the middle of
/// the diver, who may be lifted onto the rail at once.
#[test]
fn a_dive_off_the_boat_is_smooth() {
    let mut world = world("deck");
    let right = Input { right: true, ..Input::NONE };
    let soles = |world: &World| {
        let (at, turn, stance) = world.figure(1);
        figure::soles(at, turn, &stance).map(|foot| foot.map(|end| end - world.body(1)))
    };
    for _ in 0..60 {
        step(&mut world, right);
    }
    let mut was = soles(&world);
    let mut wet = false;
    for part in 0..76 {
        step(&mut world, Input { a: part == 0, ..right });
        wet |= world.crew.get(1).at == At::Water;
        let now = soles(&world);
        for (now, was) in now.iter().flatten().zip(was.iter().flatten()) {
            let far = (*now - *was).length();
            assert!(far < 2.0, "at {part}, wet {wet}: a foot goes {far}");
        }
        was = now;
    }
    assert!(wet, "they went over the side");
}
