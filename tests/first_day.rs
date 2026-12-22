//! The first day played from the start as players would, by hands made of
//! code: each swims, looks and presses as the world before them asks. What
//! they do is then a script, checked as any run is. It says how long a new
//! crew takes to its first ore stowed.

use abyss::crew::{At, Prompt};
use abyss::mining::Node;
use abyss::supply::SupplyEvent;
use abyss::{FIRE, MINE, Tuning, USE, World};
use engine::prelude::*;

/// Turns a hand's view toward a heading and a tilt, no faster than a wrist.
fn look(world: &World, member: u8, to: Vec3) -> (i16, i16) {
    let (heading, tilt) = world.view_of(member);
    let way = to - world.head(member);
    let want = trig::atan2(way.y, way.x);
    let down = trig::atan2(-way.z, way.ground().length());
    let turn = (want - heading + 3.0 * std::f32::consts::PI).rem_euclid(2.0 * std::f32::consts::PI)
        - std::f32::consts::PI;
    let counts = |angle: f32| ((angle / world.tuning.diver.sensitivity) as i32).clamp(-60, 60) as i16;
    (counts(turn), counts(down - tilt))
}

/// The nearest that hunts, where it is near enough to shoot at.
fn hunter(world: &World, member: u8) -> Option<Vec3> {
    let body = world.body(member);
    (world.life.creatures.iter())
        .filter(|creature| creature.hunting() && (creature.pos - body).length() < 120.0)
        .map(|creature| creature.pos)
        .min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length()))
}

/// One hand: what it holds this step.
fn hand(world: &World, member: u8, step: u32) -> Input {
    let diver = world.crew.get(member);
    if !diver.here() || !diver.awake() {
        return Input { up: diver.seat.is_none(), ..Input::NONE };
    }
    // A press is one step in eight, so it is let go between.
    let press = step.is_multiple_of(8);
    let gear = diver.gear(&world.tuning);
    let full = diver.kit.pack.bulk() >= gear.carry;
    let short = diver.air < gear.air * 2 / 5;
    let hurt = diver.health < gear.health / 2;
    let mut hand = Input::NONE;
    match diver.at {
        At::Deck { craft } => {
            let craft = world.crafts.get(craft).expect("the deck stood on");
            let pose = craft.pose(world.tick);
            let laden = diver.carried() > 0;
            let rested = diver.air >= gear.air && diver.health >= gear.health * 9 / 10;
            if laden && world.prompt(member) == Some(Prompt::Store) {
                return if press { hand.holding(USE) } else { hand };
            }
            // To the locker with ore, or off the stern when rested.
            let goal = if laden {
                vec3(-34.0, 10.0, 20.0)
            } else if rested && diver.pos.x > -60.0 && diver.pos.y.abs() > 4.0 {
                vec3(diver.pos.x - 6.0, 0.0, 20.0)
            } else if rested {
                vec3(-140.0, 0.0, 20.0)
            } else {
                return hand;
            };
            hand.look = look(world, member, pose.to_world(goal));
            hand.up = hand.look.0.abs() < 40;
        }
        // One that hunts and is near is shot at, unless it is time to go.
        At::Water if !full && !short && !hurt && hunter(world, member).is_some() => {
            let at = hunter(world, member).expect("one hunts");
            hand.look = look(world, member, at);
            hand.down = (at - world.body(member)).length() < 30.0;
            let on = hand.look.0.abs() < 40 && hand.look.1.abs() < 40;
            return if press && on { hand.holding(FIRE) } else { hand };
        }
        At::Water if full || short || hurt => {
            // Home along the surface, and up the ladder.
            if matches!(world.prompt(member), Some(Prompt::Climb { .. })) {
                return if press { hand.holding(USE) } else { hand };
            }
            let home = world.crafts.home().pos;
            hand.look = look(world, member, vec3(home.x, home.y, -10.0));
            hand.up = true;
            hand.a = world.body(member).z < -20.0;
        }
        At::Water => {
            let body = world.body(member);
            let near = |node: &Node| (node.heart() - body).length();
            let Some(node) = (world.mining.near(body.ground(), 900.0))
                .filter(|node| node.is_cut() && node.left > 0 && node.heart().z > -170.0)
                .min_by(|a, b| near(a).total_cmp(&near(b)))
            else {
                return hand;
            };
            hand.look = look(world, member, node.heart());
            let far = near(&node);
            hand.up = far > 28.0;
            // Over what stands in the way.
            hand.a = far > 80.0 && diver.vel.length() < 15.0;
            if far < 40.0 {
                hand = hand.holding(MINE);
            }
        }
        At::Helm { .. } | At::Guns { .. } => {}
    }
    hand
}

/// The first day of a crew of `players`, until ore has been
/// stowed `loads` times, and the script of it.
fn day(players: usize, loads: u32) -> (World, Script, u32) {
    let mut world = World::new(11, Tuning::default());
    let mut script = Script::new();
    let mut events = Vec::new();
    let mut paid = 0;
    let mut first = 0;
    for step in 0..60 * 60 * 10 {
        let mut inputs = vec![Input::NONE; World::PLAYERS as usize];
        for (seat, input) in inputs.iter_mut().enumerate().take(players) {
            *input = hand(&world, seat as u8 + 1, step);
        }
        events.clear();
        world.step_players(&inputs, &mut events);
        script.add(&inputs, 1);
        for event in &events {
            if matches!(event, abyss::Event::Supply { what: SupplyEvent::Stowed { .. }, .. }) {
                paid += 1;
                if first == 0 {
                    first = step;
                }
            }
        }
        if paid >= loads {
            break;
        }
    }
    println!(
        "{players} divers: first ore stowed at {} s, {paid} loads at {} s, {} pieces in the stores, {} cold",
        first / 60,
        world.played / 60,
        world.supply.stores.lines().map(|(_, count)| count).sum::<u32>(),
        world.losses
    );
    assert!(paid >= loads, "{paid} loads in ten minutes");
    (world, script, first)
}

fn holds(script: Script, end: &World) {
    let run = Run::<World>::new(11, Tuning::default(), script);
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
    let mut runner = run.runner();
    runner.run_to(run.end());
    assert_eq!(state_hash(runner.state()), state_hash(end));
}

#[test]
fn one_diver_makes_a_first_day() {
    let (world, script, first) = day(1, 2);
    assert!(first < 60 * 150, "the first ore is stowed within two and a half minutes");
    assert_eq!(world.losses, 0);
    holds(script, &world);
}

#[test]
fn crews_of_two_three_and_four_make_a_first_day() {
    for players in 2..=4 {
        let (world, script, _) = day(players, players as u32);
        assert_eq!(world.crew.here().len(), players);
        holds(script, &world);
    }
}
