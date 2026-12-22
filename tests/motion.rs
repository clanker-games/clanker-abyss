//! How the divers' figures move: strikes, blends from pose to pose, bites,
//! going limp and being revived; and that it is only drawn, the same for a
//! friend whose hands are heard of late.

use std::f32::consts::PI;

use abyss::base::parts::Part;
use abyss::crew::At;
use abyss::figure::{self, Pose, Stance, Tool};
use abyss::life::Kind;
use abyss::supply::goods::Good;
use abyss::ways::{facing, wrapped};
use abyss::{FIRE, MINE, Tuning, USE, World};
use engine::prelude::*;

const WEAPONS: [(Option<Good>, Tool); 4] = [
    (None, Tool::Knife),
    (Some(Good::BoltGun), Tool::BoltGun),
    (Some(Good::ShockLance), Tool::ShockLance),
    (Some(Good::RailSpear), Tool::RailSpear),
];

/// Member 1 in open water off the ground, looking level, and nothing alive.
fn afloat() -> World {
    let mut world = World::new(1, Tuning { start: "dive".into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    let diver = world.crew.get_mut(1);
    diver.pos.z = -14.0;
    diver.tilt = 0.0;
    world
}

/// Two there, the second just ahead of the first and facing them.
fn two_afloat() -> World {
    let mut world = afloat();
    step(&mut world, &[Input::NONE, Input { a: true, ..Input::NONE }]);
    let (at, heading) = (world.crew.get(1).pos, world.crew.get(1).heading);
    let friend = world.crew.get_mut(2);
    (friend.at, friend.pos) = (At::Water, at + facing(heading, 0.0) * 16.0);
    (friend.heading, friend.tilt) = (wrapped(heading + PI), 0.0);
    world
}

fn step(world: &mut World, inputs: &[Input]) {
    let mut all = [Input::AWAY; 4];
    all[..inputs.len()].copy_from_slice(inputs);
    world.step_players(&all, &mut Vec::new());
}

fn holding(act: Act) -> Input {
    Input::NONE.holding(act)
}

/// A place of a figure in the frame of the diver: ahead, right and up.
fn local(world: &World, member: u8, at: Vec3) -> Vec3 {
    let diver = world.crew.get(member);
    Turn3::about_z(-diver.heading).apply(at - diver.pos)
}

fn tip(world: &World, member: u8) -> Option<Vec3> {
    let (at, turn, stance) = world.figure(member);
    figure::tool_tip(at, turn, &stance).map(|tip| local(world, member, tip))
}

fn neck(world: &World, member: u8) -> Vec3 {
    let (at, turn, stance) = world.figure(member);
    local(world, member, figure::neck(at, turn, &stance))
}

#[test]
fn every_strike_is_seen_at_once_and_is_over_before_the_next() {
    let tuning = Tuning::default();
    for (good, tool) in WEAPONS {
        let keys = match tool {
            Tool::Knife => &tuning.moves.knife,
            Tool::BoltGun => &tuning.moves.bolt,
            Tool::ShockLance => &tuning.moves.lance,
            _ => &tuning.moves.spear,
        };
        assert!(keys.is_sorted_by(|a, b| a.at < b.at) && keys[0].at > 0.0, "{tool:?}: keys out of order");
        let last = keys.last().expect("a key");
        assert_eq!(last.blow(), figure::Blow::default(), "{tool:?} does not end at rest");
        let wait = tuning.supply.hands.of(good).wait;
        assert!(last.at <= wait as f32, "{tool:?} is struck again before it is over");

        let mut world = afloat();
        if let Some(good) = good {
            world.crew.get_mut(1).kit.worn.wear(good);
        }
        for _ in 0..30 {
            step(&mut world, &[Input::NONE]);
        }
        let rest = tip(&world, 1).expect("a weapon");
        step(&mut world, &[holding(FIRE)]);
        let mut most = (0.0, 0);
        for since in 1..=wait {
            step(&mut world, &[Input::NONE]);
            let far = (tip(&world, 1).expect("a weapon") - rest).length();
            if far > most.0 {
                most = (far, since);
            }
        }
        let (far, since) = most;
        assert!(far > 1.5, "{tool:?} hardly moves: {far}");
        assert!(since <= 12, "{tool:?} is slow: its most is at {since}");
        let left = (tip(&world, 1).expect("a weapon") - rest).length();
        assert!(left < 1.0, "{tool:?} is not back at rest: {left}");
    }
}

#[test]
fn a_knife_goes_from_the_right_to_the_left_swimming_or_not() {
    for swims in [false, true] {
        let mut world = afloat();
        let ahead = Input { up: swims, ..Input::NONE };
        for _ in 0..40 {
            step(&mut world, &[ahead]);
        }
        step(&mut world, &[ahead.holding(FIRE)]);
        let sides: Vec<f32> = (0..10)
            .map(|_| {
                step(&mut world, &[ahead]);
                tip(&world, 1).expect("a knife").y
            })
            .collect();
        let right = (0..10).max_by(|a, b| sides[*a].total_cmp(&sides[*b])).expect("one");
        let left = (0..10).min_by(|a, b| sides[*a].total_cmp(&sides[*b])).expect("one");
        assert!(right < left && sides[right] - sides[left] > 7.0, "swims {swims}: {sides:?}");
    }
}

#[test]
fn who_cuts_and_strikes_at_once_shows_the_weapon_through_the_strike() {
    let mut world = afloat();
    let both = holding(FIRE).holding(MINE);
    for _ in 0..80 {
        step(&mut world, &[both]);
        assert_eq!(world.figure(1).2.tool, Some(Tool::Knife));
    }
    for _ in 0..40 {
        step(&mut world, &[holding(MINE)]);
    }
    assert_eq!(world.figure(1).2.tool, Some(Tool::Cutter));
}

#[test]
fn no_figure_snaps_from_one_pose_to_another() {
    let mut world = two_afloat();
    let ahead = Input { up: true, ..Input::NONE };
    let back = Input { down: true, ..Input::NONE };
    let aside = Input { right: true, ..Input::NONE };
    let up = Input { a: true, ..Input::NONE };
    let phases = [
        (Input::NONE, 20),
        (ahead, 50),
        (Input::NONE, 40),
        (back, 30),
        (ahead, 30),
        (aside, 30),
        (holding(MINE), 20),
        (ahead.holding(FIRE), 90),
        (up, 30),
        (Input::NONE, 40),
    ];
    let mut was = neck(&world, 1);
    for (input, steps) in phases {
        for part in 0..steps {
            step(&mut world, &[input, Input::NONE]);
            let now = neck(&world, 1);
            assert!((now - was).length() < 1.2, "{input:?} at {part}: the neck goes {:?}", now - was);
            was = now;
        }
    }
    // Out cold and back is a slow roll.
    world.crew.get_mut(1).health = 0;
    for part in 0..160 {
        if part == 90 {
            world.crew.get_mut(1).health = 30;
            world.crew.get_mut(1).out = 0;
        }
        step(&mut world, &[Input::NONE, Input::NONE]);
        let now = neck(&world, 1);
        assert!((now - was).length() < 1.2, "out cold at {part}: the neck goes {:?}", now - was);
        was = now;
        if part == 80 {
            let (_, turn, stance) = world.figure(1);
            assert!(stance.share(Pose::Limp) > 0.95 && stance.tool.is_none());
            assert!(now.z < 4.0 && turn.is_finite(), "on their back: {now:?}");
        }
    }
    assert!(world.figure(1).2.share(Pose::Limp) < 0.05, "awake again");
}

/// Bite member 1 for `damage` from an angle off the way they face.
fn bite(world: &mut World, damage: i32, from: f32) {
    let diver = world.crew.get_mut(1);
    diver.health -= damage;
    let at = diver.pos + facing(diver.heading + from, 0.0) * 14.0;
    world.life.loose(&mut world.ids, &world.tuning.life, Kind::Lancer, at);
}

#[test]
fn a_bite_throws_a_diver_away_from_what_bit_them() {
    for from in [0.0, PI / 2.0, PI, -PI / 2.0] {
        let mut world = afloat();
        for _ in 0..30 {
            step(&mut world, &[Input::NONE]);
        }
        let rest = neck(&world, 1);
        bite(&mut world, 20, from);
        // The step has the health it lost; what bit then goes its way.
        step(&mut world, &[Input::NONE]);
        world.life.creatures.clear();
        let mut most = Vec3::ZERO;
        for _ in 0..10 {
            step(&mut world, &[Input::NONE]);
            let off = neck(&world, 1) - rest;
            if off.length() > most.length() {
                most = off;
            }
        }
        let away = facing(from, 0.0) * -1.0;
        assert!(most.dot(away) > 1.0, "bitten from {from}: thrown {most:?}");
        for _ in 0..60 {
            step(&mut world, &[Input::NONE]);
        }
        assert!((neck(&world, 1) - rest).length() < 1.0, "and still again");
    }
}

/// The deep's crush, a point at a time, is no bite.
#[test]
fn a_slow_crush_does_not_throw_a_diver_about() {
    for (lost, felt) in [(1, false), (8, true)] {
        let mut world = afloat();
        for _ in 0..30 {
            step(&mut world, &[Input::NONE]);
        }
        world.crew.get_mut(1).health -= lost;
        let mut most: f32 = 0.0;
        for _ in 0..12 {
            step(&mut world, &[Input::NONE]);
            most = most.max(world.figure(1).2.knock.limbs.abs());
        }
        assert_eq!(most > 0.02, felt, "{lost} lost: {most}");
    }
}

/// A spear shot, and a few steps into its recoil.
fn recoiling() -> World {
    let mut world = two_afloat();
    world.crew.get_mut(1).kit.worn.wear(Good::RailSpear);
    for _ in 0..30 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    step(&mut world, &[holding(FIRE), Input::NONE]);
    for _ in 0..6 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    assert!(world.figure(1).2.blow.back > 1.5, "it recoils");
    world
}

/// What counts the steps to the next strike stands still while a diver builds.
#[test]
fn a_strike_runs_on_while_its_wait_stands_still() {
    let mut world = recoiling();
    let kept = world.crew.get(1).kit.strike_wait;
    for _ in 0..60 {
        world.crew.get_mut(1).build = Some(Part::Foundation);
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    assert_eq!(world.crew.get(1).kit.strike_wait, kept, "it stood still");
    assert_eq!(world.figure(1).2.blow, figure::Blow::default(), "the strike is over");
}

#[test]
fn going_out_cold_in_a_strike_is_smooth_and_the_strike_does_not_come_back() {
    let mut world = recoiling();
    world.crew.get_mut(1).health = 0;
    let mut was = neck(&world, 1);
    for part in 0..160 {
        if part == 90 {
            world.crew.get_mut(1).health = 30;
            world.crew.get_mut(1).out = 0;
        }
        step(&mut world, &[Input::NONE, Input::NONE]);
        let now = neck(&world, 1);
        // What knocks them out is felt at once; the recoil dropped is 4.5.
        assert!((now - was).length() < 1.8, "at {part}: the neck goes {:?}", now - was);
        was = now;
        if part > 60 {
            assert_eq!(world.figure(1).2.blow, figure::Blow::default(), "at {part}");
        }
    }
}

/// The wait counts down in the steps guessed and stands still in those made
/// again, so it seems to have gone up: no strike for that.
#[test]
fn a_wait_that_stood_still_unheard_is_no_new_strike() {
    for blackout in [false, true] {
        let mut world = recoiling();
        let mut guess = world.clone();
        for _ in 0..8 {
            step(&mut guess, &[Input::NONE, Input::NONE]);
        }
        let mut was = guess.figure(1).2.blow.back;
        if blackout {
            world.crew.get_mut(1).health = 0;
        }
        for part in 0..60 {
            if !blackout {
                world.crew.get_mut(1).build = Some(Part::Foundation);
            }
            step(&mut world, &[Input::NONE, Input::NONE]);
            if part < 8 {
                continue;
            }
            let back = world.figure(1).2.blow.back;
            assert!(back <= was && was - back < 0.6, "blackout {blackout} at {part}: from {was} to {back}");
            was = back;
        }
        assert_eq!(was, 0.0);
    }
}

#[test]
fn fire_held_strikes_again_each_time_the_wait_is_over() {
    for (good, tool) in WEAPONS {
        let mut world = afloat();
        if let Some(good) = good {
            world.crew.get_mut(1).kit.worn.wear(good);
        }
        let wait = world.tuning.supply.hands.of(good).wait;
        for part in 0..wait * 3 {
            step(&mut world, &[holding(FIRE)]);
            let there = world.tuning.moves.blow(tool, (part % wait) as f32);
            assert_eq!(world.figure(1).2.blow, there, "{tool:?} at {part}");
        }
    }
}

#[test]
fn a_weapon_taken_up_in_the_wait_of_another_does_not_strike() {
    for good in [Good::BoltGun, Good::ShockLance] {
        let mut world = recoiling();
        world.crew.get_mut(1).kit.worn.wear(good);
        let mut was = world.figure(1).2.blow.back;
        for part in 0..95 {
            step(&mut world, &[Input::NONE, Input::NONE]);
            let blow = world.figure(1).2.blow;
            assert!(blow.back <= was && blow.back >= 0.0, "{good:?} at {part}: {blow:?} after {was}");
            was = blow.back;
            if part > 40 {
                assert_eq!(blow, figure::Blow::default(), "{good:?} at {part}");
            }
        }
        step(&mut world, &[holding(FIRE), Input::NONE]);
        step(&mut world, &[Input::NONE, Input::NONE]);
        assert_ne!(world.figure(1).2.blow, figure::Blow::default(), "{good:?} strikes when it is struck");
    }
}

/// What points ahead keeps pointing there as the shoulders turn behind it.
#[test]
fn a_lance_is_thrust_ahead_and_a_gun_stays_on_its_mark() {
    for (good, tool) in [(Good::ShockLance, Tool::ShockLance), (Good::RailSpear, Tool::RailSpear), (Good::BoltGun, Tool::BoltGun)] {
        let mut world = afloat();
        world.crew.get_mut(1).kit.worn.wear(good);
        for _ in 0..30 {
            step(&mut world, &[Input::NONE]);
        }
        step(&mut world, &[holding(FIRE)]);
        let mut tips = vec![tip(&world, 1).expect("a weapon")];
        for _ in 0..40 {
            step(&mut world, &[Input::NONE]);
            tips.push(tip(&world, 1).expect("a weapon"));
        }
        let over = |axis: fn(&Vec3) -> f32| {
            tips.iter().map(axis).fold(f32::MIN, f32::max) - tips.iter().map(axis).fold(f32::MAX, f32::min)
        };
        let (ahead, aside) = (over(|tip| tip.x), over(|tip| tip.y));
        assert!(aside < 2.5, "{tool:?} goes {aside} aside, {ahead} ahead");
        assert!(tool != Tool::ShockLance || ahead > 5.0, "a thrust of {ahead}");
    }
}

#[test]
fn a_friend_reaches_out_to_the_one_they_revive() {
    let mut world = two_afloat();
    world.crew.get_mut(1).health = 0;
    for _ in 0..60 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    assert!(world.crew.get(1).out > 0);
    assert_eq!(world.figure(2).2.reach, 0.0);
    step(&mut world, &[Input::NONE, holding(USE)]);
    assert_eq!(world.crew.get(1).out, 0, "revived");
    for _ in 0..12 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    let (_, turn, stance) = world.figure(2);
    assert!(stance.reach > 0.95, "reaches {}", stance.reach);
    let way = world.crew.get(1).pos - world.crew.get(2).pos;
    let to = turn.apply(stance.reach_to);
    assert!(to.dot(way) > way.length() * 0.8, "to them: {to:?} of {way:?}");
    for _ in 0..40 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    assert_eq!(world.figure(2).2.reach, 0.0, "and lets go");
}

/// Member 1 out cold a while, member 2 22 units off and 3 at 10.
fn three_and_one_out() -> World {
    let mut world = two_afloat();
    step(&mut world, &[Input::NONE, Input::NONE, Input { a: true, ..Input::NONE }]);
    let (at, heading) = (world.crew.get(1).pos, world.crew.get(1).heading);
    for (member, off, far) in [(2, 0.0, 22.0), (3, PI / 2.0, 10.0)] {
        let friend = world.crew.get_mut(member);
        (friend.at, friend.pos) = (At::Water, at + facing(heading + off, 0.0) * far);
        // The far one faces them, and the near one looks away.
        friend.heading = wrapped(heading + off + if member == 2 { PI } else { 0.0 });
        (friend.tilt, friend.vel) = (0.0, Vec3::ZERO);
    }
    world.crew.get_mut(1).health = 0;
    for _ in 0..40 {
        step(&mut world, &[Input::NONE; 3]);
    }
    world
}

#[test]
fn the_hand_that_goes_out_is_the_one_who_revived_them() {
    // Heard at once, and heard after they let the button go.
    for guessed in [0, 8] {
        let world = three_and_one_out();
        let mut guess = world.clone();
        for _ in 0..guessed {
            step(&mut guess, &[Input::NONE; 3]);
        }
        let mut world = world;
        if guessed == 0 {
            // Who holds the button is who it is, whichever way they look.
            for member in [2, 3] {
                let friend = world.crew.get_mut(member);
                friend.heading = wrapped(friend.heading + PI);
            }
        }
        step(&mut world, &[Input::NONE, holding(USE), Input::NONE]);
        assert_eq!(world.crew.get(1).out, 0);
        for _ in 0..guessed + 14 {
            step(&mut world, &[Input::NONE; 3]);
        }
        let reach = |member| world.figure(member).2.reach;
        assert!(reach(2) > 0.9 && reach(3) == 0.0, "after {guessed}: {} and {}", reach(2), reach(3));
    }
}

#[test]
fn an_arm_held_out_never_drops_at_once() {
    let mut world = three_and_one_out();
    let mut was = 0.0;
    for part in 0..160 {
        // The second to be revived goes out while the first is, and at the
        // last the one who revives them.
        if part == 60 {
            world.crew.get_mut(1).health = 0;
            world.crew.get_mut(3).health = 0;
        }
        if part == 110 {
            world.crew.get_mut(2).health = 0;
        }
        let uses = matches!(part, 80 | 95);
        let second = if uses { holding(USE) } else { Input::NONE };
        step(&mut world, &[Input::NONE, second, Input::NONE]);
        let reach = world.figure(2).2.reach;
        assert!((reach - was).abs() < 0.3, "at {part}: from {was} to {reach}");
        was = reach;
        if part == 105 {
            assert!(reach > 0.9 && world.crew.get(1).out == 0 && world.crew.get(3).out == 0, "both, and still out");
        }
    }
    assert_eq!(was, 0.0);
}

#[test]
fn a_blackout_that_was_only_guessed_is_no_revival() {
    let mut world = two_afloat();
    for _ in 0..30 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    let mut guess = world.clone();
    guess.crew.get_mut(1).health = 0;
    for _ in 0..8 {
        step(&mut guess, &[Input::NONE, Input::NONE]);
    }
    assert!(guess.crew.get(1).out > 0);
    for _ in 0..30 {
        step(&mut world, &[Input::NONE, Input::NONE]);
        assert_eq!(world.figure(2).2.reach, 0.0);
    }
    assert!(world.figure(1).2.share(Pose::Limp) < 0.1);
}

/// A rollback match first steps with a guess at what a friend far away does,
/// and makes the steps again when it hears. A `Decor` is not stepped again, so
/// what is only in those steps has to show from the state.
#[test]
fn what_a_friend_does_shows_though_it_is_heard_of_late() {
    let mut world = two_afloat();
    world.crew.get_mut(1).health = 0;
    for _ in 0..60 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    // Eight steps guessed, and made again with the press in the first.
    let late = |world: &World, act: Act| {
        let (mut guess, mut heard) = (world.clone(), world.clone());
        for _ in 0..8 {
            step(&mut guess, &[Input::NONE, Input::NONE]);
        }
        step(&mut heard, &[Input::NONE, holding(act)]);
        for _ in 0..7 {
            step(&mut heard, &[Input::NONE, Input::NONE]);
        }
        heard
    };
    // The next step is the first a Decor sees of it: nine since the strike.
    let mut world = late(&world, FIRE);
    step(&mut world, &[Input::NONE, Input::NONE]);
    let there = world.tuning.moves.blow(Tool::Knife, 8.0);
    assert_eq!(world.figure(2).2.blow, there, "the strike shows, where it has got to");
    for _ in 0..60 {
        step(&mut world, &[Input::NONE, Input::NONE]);
    }
    let mut revived = late(&world, USE);
    assert_eq!(revived.crew.get(1).out, 0);
    for _ in 0..12 {
        step(&mut revived, &[Input::NONE, Input::NONE]);
    }
    assert!(revived.figure(2).2.reach > 0.9, "the hand goes out");
    assert!(revived.figure(1).2.share(Pose::Limp) < 0.8, "and they come round");
}

/// A state just made or put back has no motion, and draws its divers all the
/// same: already in the pose they are going to.
#[test]
fn a_state_put_back_shows_its_divers_at_once() {
    let mut world = afloat();
    for _ in 0..60 {
        step(&mut world, &[Input { up: true, ..Input::NONE }]);
    }
    let whole = |stance: &Stance| (stance.shares.iter().sum::<f32>() - 1.0).abs() < 1e-3;
    let went = world.figure(1).2;
    assert!(whole(&went) && went.share(Pose::Swim) > 0.95);
    let text = serde_json::to_string(&world).expect("it is written");
    assert!(!text.contains("motions"), "no part of the state");
    let back: World = serde_json::from_str(&text).expect("and read");
    assert_eq!(back, world);
    let put = back.figure(1).2;
    assert!(whole(&put) && put.share(Pose::Swim) > 0.95 && put.hold == 1.0);
}
