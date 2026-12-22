//! The inside of a craft: what a walker may stand on, doors, ladders, and a
//! frame that turns with no one sliding in it.

use std::f32::consts::PI;

use abyss::craft::grampus;
use abyss::craft::deck::{Deck, DIVER_RADIUS, Door, Frame, Ladder, Room, Stand, Through};
use engine::prelude::*;

const ROOMS: &[Room] = &[
    Room { title: "FORE", x: (2.0, 40.0), y: (-20.0, 20.0), floor: 0.0, ceiling: 22.0 },
    Room { title: "AFT", x: (-40.0, -2.0), y: (-20.0, 20.0), floor: 0.0, ceiling: 22.0 },
    Room { title: "LOW", x: (-40.0, -2.0), y: (-20.0, 20.0), floor: -26.0, ceiling: -4.0 },
];
const DECK: Deck<'static> = Deck {
    rooms: ROOMS,
    doors: &[Door { at: vec2(0.0, 0.0), through: Through::X, thick: 2.0, rooms: (0, 1) }],
    ladders: &[Ladder { at: vec2(-30.0, 10.0), rooms: (2, 1) }],
    stands: &[Stand { room: 0, x: (20.0, 30.0), y: (-5.0, 5.0) }],
};

/// Walk `by` a step for `steps` steps.
fn walked(from: Vec3, by: Vec2, steps: u32, shut: u64) -> Vec3 {
    (0..steps).fold(from, |at, _| DECK.walk(at, by, DIVER_RADIUS, shut))
}

#[test]
fn a_walker_is_stopped_by_walls_and_by_what_stands_in_a_room() {
    assert_eq!(DECK.check(), Ok(()));
    let wall = walked(vec3(10.0, 0.0, 0.0), vec2(0.0, 0.5), 200, 0);
    assert!((wall.y - (20.0 - DIVER_RADIUS)).abs() < 0.51, "stopped at {}", wall.y);
    let table = walked(vec3(10.0, 0.0, 0.0), vec2(0.5, 0.0), 200, 0);
    assert!(table.x <= 20.0 - DIVER_RADIUS && table.x > 16.0, "stopped at {}", table.x);
}

#[test]
fn an_open_door_lets_a_walker_through_and_a_shut_one_does_not() {
    let from = vec3(10.0, 0.0, 0.0);
    let through = walked(from, vec2(-0.5, 0.0), 60, 0);
    assert_eq!(DECK.room_of(through), Some(1));
    let stopped = walked(from, vec2(-0.5, 0.0), 60, 1);
    assert_eq!(DECK.room_of(stopped), Some(0));
    // Beside the door there is only wall.
    let beside = walked(vec3(10.0, 12.0, 0.0), vec2(-0.5, 0.0), 60, 0);
    assert_eq!(DECK.room_of(beside), Some(0));
}

#[test]
fn a_ladder_joins_two_floors_and_holds_whoever_is_on_it() {
    let foot = vec3(-28.0, 8.0, -26.0);
    assert_eq!(DECK.climb(foot, -1.0), None, "down from the foot");
    let mut at = DECK.climb(foot, 1.0).expect("the ladder is in reach");
    assert_eq!(DECK.walk(at, vec2(1.0, 0.0), DIVER_RADIUS, 0), at, "it holds its climber");
    for _ in 0..40 {
        at = DECK.climb(at, 1.0).unwrap_or(at);
    }
    assert_eq!(at.z, 0.0);
    assert_eq!(DECK.room_of(at), Some(1));
    assert_ne!(DECK.walk(at, vec2(1.0, 0.0), DIVER_RADIUS, 0), at, "off its head one walks");
    assert_eq!(DECK.climb(vec3(-10.0, -10.0, 0.0), 1.0), None, "away from it");
}

#[test]
fn a_place_in_a_frame_is_the_same_place_however_the_frame_turns() {
    let at = vec3(30.0, -12.0, 4.0);
    for turn in -8..=8 {
        let frame = Frame::new(vec3(900.0, 400.0, -200.0), turn as f32 * PI / 8.0);
        let back = frame.to_local(frame.to_world(at));
        assert!((back - at).length() < 0.001, "turned {turn}: {back:?}");
    }
    let quarter = Frame::new(vec3(0.0, 0.0, 0.0), PI / 2.0);
    assert!((quarter.to_world(vec3(1.0, 0.0, 0.0)) - vec3(0.0, 1.0, 0.0)).length() < 0.001);
}

/// One who walks at a door a little off its middle is eased through it, and
/// one who walks at the wall beside it is not.
#[test]
fn a_walker_does_not_catch_on_a_door_s_edge() {
    let deck = grampus::deck(true);
    let walked = |y: f32, shut: u64| {
        let mut at = vec3(44.0, y, grampus::UPPER);
        for _ in 0..60 {
            at = deck.walk(at, vec2(0.7, 0.0), DIVER_RADIUS, shut);
        }
        at.x
    };
    for y in [-7.5, -4.0, -2.01, 0.0, 3.0, 7.5] {
        assert!(walked(y, 0) > 60.0, "caught at {y}: {}", walked(y, 0));
    }
    assert!(walked(12.0, 0) < 50.0);
    assert!(walked(3.0, 1 << 1) < 50.0, "through a shut door");
}
