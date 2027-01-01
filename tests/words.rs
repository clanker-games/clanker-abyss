//! The words a player reads: every button is named for the device in hand,
//! the line of what the buttons do fits, and the lesson says only what can be
//! done where the diver is.

use abyss::crew::At;
use abyss::hud::{BAR, hints, name_buttons};
use abyss::{Tuning, World};
use engine::Op;
use engine::prelude::*;

const STARTS: [&str; 31] = ["deck", "dive", "jetski", "davit", "lantern", "ore", "hunt", "afloat", "grampus", "base", "suits", "fitted", "fight", "ring", "marlin", "fishing", "giant", "ball", "launcher", "extract", "rig", "siege", "squid", "sharks", "walker", "uplink", "float", "shaft", "outpost", "gunner", "mender"];

fn after(start: &str, script: &str) -> World {
    let tuning = Tuning { start: start.into(), ..Tuning::default() };
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(World::new(1, tuning), 0, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

/// Every text of a seat's frame as a device's player reads it, by its tag.
fn texts(world: &World, seat: u32, device: Device) -> Vec<(String, String)> {
    let mut d = DrawList::new();
    world.draw_lines(seat, &mut d);
    name_buttons(&mut d, device);
    (d.commands().iter())
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => {
                let tag = command.tag.as_ref().map_or(String::new(), |tag| tag.kind.to_string());
                Some((tag, text.clone()))
            }
            _ => None,
        })
        .collect()
}

fn lesson(world: &World, seat: u32) -> Option<String> {
    let said = texts(world, seat, Device::Keyboard).into_iter().find(|(tag, _)| tag == "lesson");
    said.map(|(_, text)| text)
}

#[test]
fn every_button_is_named_for_the_keyboard_the_pad_and_the_touch_screen() {
    for start in STARTS {
        for script in ["wait:5", "wait:5 tablet:1 wait:2", "wait:5 build:1 wait:2"] {
            let world = after(start, script);
            for device in Device::ALL {
                for (tag, text) in texts(&world, 0, device) {
                    assert!(!text.contains('{'), "{start}, {script}, {device:?}: {tag} says {text}");
                }
            }
        }
    }
}

#[test]
fn the_line_of_what_the_buttons_do_fits_the_screen() {
    for start in STARTS {
        for script in ["wait:5", "wait:5 tablet:1 wait:2", "wait:5 build:1 wait:2"] {
            let world = after(start, script);
            for device in [Device::Keyboard, Device::Pad] {
                let line = BAR.line(&hints(&world, 1), device);
                assert!(line.chars().count() <= 80, "{start}, {script}, {device:?}: {line}");
            }
        }
    }
}

#[test]
fn a_lesson_is_said_only_where_it_can_be_done() {
    let cut = |world: &World| lesson(world, 0).is_some_and(|said| said.contains("on ore"));
    assert!(cut(&after("dive", "wait:5")), "in the water by ore");
    assert!(cut(&after("ore", "wait:5")), "at a small sub's laser");
    // In the rooms of the large sub and of a base there is none to cut.
    for start in ["grampus", "base"] {
        let world = after(start, "wait:5");
        assert!(!cut(&world), "{start}: {:?}", lesson(&world, 0));
    }
    // Nor with a kit in hand.
    let builds = after("base", "wait:5 build:1 wait:2");
    assert!(builds.crew.get(1).build.is_some());
    assert!(!cut(&builds));
    // A friend still on the deck is told to dive first.
    let world = after("dive", "wait:9 | up:1 wait:8");
    assert!(matches!(world.crew.get(2).at, At::Deck { .. }));
    assert_eq!(lesson(&world, 1).as_deref(), Some("Dive off the side of the boat"));
}

/// One who is on no deck is not told to dive off the boat.
#[test]
fn a_rider_and_one_ashore_are_off_the_boat() {
    let rides = after("jetski", "wait:5");
    assert_eq!(lesson(&rides, 0).as_deref(), Some("Slip off with E and dive"));
    let mut ashore = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
    let sand = abyss::heights::CAY;
    let mut events = Vec::new();
    ashore.step_players(&[Input { member: 1, ..Input::NONE }], &mut events);
    assert_eq!(lesson(&ashore, 0).as_deref(), Some("Dive off the side of the boat"));
    let diver = ashore.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Ashore, sand.at_height(abyss::seabed::floor_height(sand.x, sand.y)));
    ashore.step_players(&[Input { member: 1, ..Input::NONE }], &mut events);
    assert_eq!(ashore.crew.get(1).at, At::Ashore);
    let said = lesson(&ashore, 0).expect("a line");
    assert!(said.starts_with("Hold RMB on ore"), "{said}");
}

/// The owner's word: it is for computers, so no phone is offered the game.
#[test]
fn the_game_says_it_is_not_for_phones() {
    assert_eq!(World::TOUCH, Touch::NoPhones);
}
