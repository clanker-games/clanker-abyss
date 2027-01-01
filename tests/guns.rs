//! The GRAMPUS's gunner: the eye over her and the one under her, what they shoot at from
//! either, and what they are told.

use abyss::craft::{Craft, CraftKind, grampus};
use abyss::crew::At;
use abyss::life::Kind;
use abyss::ways::{facing, heading_tilt};
use abyss::{Event, FIRE, Tuning, USE, VIEW, World, seabed};
use engine::Op;
use engine::prelude::*;

/// Member 1 at the guns, with nothing about.
fn gunner() -> World {
    let mut world = World::new(1, Tuning { start: "gunner".into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn large(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("a large sub")
}

fn step(world: &mut World, inputs: &[Input]) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(inputs, &mut events);
    events
}

fn press(world: &mut World, act: Act) {
    step(world, &[Input::NONE.holding(act)]);
    step(world, &[Input::NONE]);
}

/// Where a seat's eye is, in her own frame.
fn eye(world: &World, seat: u32) -> Vec3 {
    large(world).frame().to_local(world.view(seat).0)
}

fn near(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 0.1
}

fn said(world: &World, seat: u32) -> Vec<String> {
    let mut d = DrawList::new();
    world.draw_lines(seat, &mut d);
    let texts = d.commands().iter().filter_map(|command| match &command.op {
        Op::Text { text, .. } | Op::Button { text, .. } => Some(text.clone()),
        _ => None,
    });
    texts.collect()
}

#[test]
fn the_view_goes_under_her_and_back() {
    let mut world = gunner();
    assert!(near(eye(&world, 0), grampus::PERISCOPE), "{:?}", eye(&world, 0));
    assert!(said(&world, 0).iter().any(|text| text.contains("TOP VIEW")));
    press(&mut world, VIEW);
    assert!(near(eye(&world, 0), grampus::BELLY_EYE), "{:?}", eye(&world, 0));
    let told = said(&world, 0);
    assert!(told.iter().any(|text| text.contains("BELLY VIEW")) && told.iter().any(|text| text == "{view}"), "{told:?}");
    // It is the same look from there.
    let camera = world.view(0).1;
    let (heading, tilt) = world.view_of(1);
    let way = (camera.at - camera.from) * (1.0 / (camera.at - camera.from).length());
    assert!((way - facing(heading, tilt)).length() < 0.01);
    press(&mut world, VIEW);
    assert!(near(eye(&world, 0), grampus::PERISCOPE));
    // Who comes back to the guns begins at the top.
    press(&mut world, VIEW);
    press(&mut world, USE);
    assert!(matches!(world.crew.get(1).at, At::Deck { .. }));
    press(&mut world, USE);
    assert!(matches!(world.crew.get(1).at, At::Guns { .. }), "{:?}", world.crew.get(1).at);
    assert!(near(eye(&world, 0), grampus::PERISCOPE));
}

/// It is the gunner's own: whoever steers her sees as they did.
#[test]
fn a_second_player_has_a_view_of_their_own() {
    let mut world = gunner();
    let craft = large(&world).id;
    let two = Input { member: 2, ..Input::NONE };
    step(&mut world, &[Input::NONE, two]);
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos, mate.heading, mate.tilt) = (At::Guns { craft }, grampus::STATIONS[1].feet, 0.0, 0.1);
    let own = world.crew.get_mut(1);
    (own.at, own.pos) = (At::Helm { craft }, grampus::STATIONS[0].feet);
    step(&mut world, &[Input::NONE, two]);
    let helm = eye(&world, 0);
    step(&mut world, &[Input::NONE, two.holding(VIEW)]);
    step(&mut world, &[Input::NONE, two]);
    assert!(near(eye(&world, 1), grampus::BELLY_EYE), "{:?}", eye(&world, 1));
    assert!(near(eye(&world, 0), helm), "the helm sees as before");
    // And the helm's own view from outside is still there.
    step(&mut world, &[Input::NONE.holding(VIEW), two]);
    step(&mut world, &[Input::NONE, two]);
    assert!(!near(eye(&world, 0), helm));
    assert!(near(eye(&world, 1), grampus::BELLY_EYE));
}

/// What is under the cross is hit from either eye, near and far, with no help of a
/// torpedo that turns.
#[test]
fn a_torpedo_goes_to_what_is_under_the_cross() {
    let mut fired = 0;
    for below in [false, true] {
        for (heading, tilt) in [(0.0, 0.0), (0.4, 0.15), (1.2, 0.1), (-1.5, 0.2), (2.8, 0.05), (0.7, 0.6), (-0.6, 0.9), (0.3, -0.3), (-2.0, -0.2)] {
            for far in [130.0, 210.0, 330.0] {
                let mut world = gunner();
                world.tuning.torpedo.seek = 0.0;
                if below {
                    press(&mut world, VIEW);
                }
                let diver = world.crew.get_mut(1);
                (diver.heading, diver.tilt) = (heading, tilt);
                let (from, look) = world.gun_sight(1).expect("at the guns");
                assert!(near(from, world.view(0).0), "the eye that is drawn is the one that aims");
                let at = from + look * far;
                // Her own hull is before the eye, or a rock.
                let clear = (1..40).all(|part| grampus::out_of(large(&world).frame().to_local(from + look * (far * part as f32 / 40.0))) > 8.0);
                let (tube, _) = world.torpedo_line(1).expect("tubes");
                if !clear || at.z > -20.0 || seabed::blocked(at, 16.0) || seabed::rock_between(from, at) || seabed::rock_between(tube, at) {
                    continue;
                }
                let World { life, ids, tuning, .. } = &mut world;
                life.loose(ids, &tuning.life, Kind::Lancer, at);
                let name = format!("below {below}, {heading} {tilt}, {far} off");
                let id = world.life.creatures[0].id;
                assert_eq!(world.torpedo_would_track(1).map(|creature| creature.id), ((tube - at).length() < 300.0).then_some(id), "{name}: the lock");
                let mut struck = false;
                let mut held = Input::NONE.holding(FIRE);
                for _ in 0..130 {
                    // It hangs there, for the test of the aim alone.
                    if let Some(creature) = world.life.creatures.first_mut() {
                        (creature.pos, creature.vel) = (at, Vec3::ZERO);
                    }
                    let events = step(&mut world, &[held]);
                    held = Input::NONE;
                    struck |= events.iter().any(|event| matches!(event, Event::Hit { .. } | Event::Killed { .. }));
                }
                assert!(struck, "{name}: missed");
                fired += 1;
            }
        }
    }
    assert!(fired >= 20, "only {fired} were clear");
}

/// Under her there is no eye in the ground: with too little water it does not open, and it
/// shuts by itself as she comes down.
#[test]
fn the_eye_under_her_is_never_in_the_floor() {
    let mut world = gunner();
    press(&mut world, VIEW);
    let id = large(&world).id;
    let (mut shut, mut told) = (false, false);
    for _ in 0..900 {
        let craft = world.crafts.get_mut(id).expect("she is there");
        craft.pos.z -= 0.25;
        step(&mut world, &[Input::NONE]);
        let below = world.at_guns(1).expect("at the guns").1;
        assert!(!below || !shut, "once shut it stays so till it is asked for");
        shut |= !below;
        told |= world.crew.get(1).kit.notes.iter().any(|note| note.text.starts_with("Belly view"));
        if below {
            assert!(!seabed::solid(world.view(0).0, 2.0));
        }
    }
    assert!(shut && !world.crew.get(1).outside);
    assert!(told, "and they are told");
    press(&mut world, VIEW);
    assert!(near(eye(&world, 0), grampus::PERISCOPE), "it does not open there");
    assert!(said(&world, 0).iter().any(|text| text.contains("NO ROOM BELOW")));
}

/// The panel counts the hunters that the other eye would show.
#[test]
fn the_panel_says_what_the_other_eye_would_show() {
    let mut world = gunner();
    let at = large(&world).pos;
    let World { life, ids, tuning, .. } = &mut world;
    for off in [vec3(60.0, 60.0, -90.0), vec3(-40.0, 80.0, -100.0), vec3(90.0, 40.0, 100.0)] {
        life.loose(ids, &tuning.life, Kind::Lancer, at + off);
    }
    assert!(said(&world, 0).iter().any(|text| text == "TOP VIEW: 2 BELOW"), "{:?}", said(&world, 0));
    world.crew.get_mut(1).outside = true;
    assert!(said(&world, 0).iter().any(|text| text == "BELLY VIEW: 1 ABOVE"), "{:?}", said(&world, 0));
}

/// Aiming along the hull or straight down from under it never sends a shot back into her.
#[test]
fn no_shot_goes_back_through_her() {
    let mut world = gunner();
    for below in [false, true] {
        world.crew.get_mut(1).outside = below;
        for turn in 0..24 {
            for tilt in [-1.2, -0.6, -0.1, 0.0, 0.3, 0.8, 1.3] {
                let diver = world.crew.get_mut(1);
                (diver.heading, diver.tilt) = (abyss::ways::wrapped(turn as f32 * 0.2618), tilt);
                let (heading, tilt) = world.view_of(1);
                let (from, way) = world.torpedo_line(1).expect("tubes");
                let off = way.dot(facing(heading, tilt));
                assert!((way.length() - 1.0).abs() < 1e-3 && off > 0.45, "{below} {heading} {tilt}: {off} {:?}", heading_tilt(way));
                let local = large(&world).frame().to_local(from);
                assert!(grampus::out_of(local) > -2.0, "{below} {heading} {tilt}: it begins in her: {local:?}");
            }
        }
    }
}
