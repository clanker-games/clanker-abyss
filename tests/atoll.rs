//! The second reef as a crew comes to it: the light that is told of and seen, the way
//! there by boat, the start in its lagoon, and that it is as quiet as the first.

use abyss::crew::At;
use abyss::dens::dens;
use abyss::heights::{ATOLL, RING};
use abyss::seabed::{START_BOAT, Zone};
use abyss::{Tuning, World};
use engine::prelude::*;

use crate::pilot;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

/// The start in the lagoon has the crew on the boat, afloat, in the reef's zone, with
/// that reef on the chart.
#[test]
fn the_lagoon_is_a_start() {
    let mut world = started("lantern");
    let at = world.crafts.home().pos.ground();
    assert!((at - ATOLL).length() < RING && Zone::at(at) == Zone::Lantern, "{at:?}");
    assert!(!world.boat_aground() && world.explored.has(at));
    for _ in 0..600 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    assert!(world.crew.get(1).awake() && world.crew.get(1).aboard() == Some(world.crafts.home().id));
    check_state(&world).expect("a good world");
}

/// From where a new game begins the boat is in the lagoon in about a minute.
#[test]
fn the_boat_goes_there_in_about_a_minute() {
    let mut world = started("deck");
    let craft = world.crafts.home().id;
    world.crew.get_mut(1).at = At::Helm { craft };
    world.crew.get_mut(1).pos = Vec3::ZERO;
    let there = (0..60 * 90).find(|_| {
        let input = pilot::steer(&world, ATOLL);
        world.step(&input, &mut Vec::new());
        (world.crafts.home().pos.ground() - ATOLL).length() < RING * 0.7
    });
    println!("in the lagoon after {there:?} steps");
    assert!(there.is_some(), "she is at {:?}", world.crafts.home().pos);
}

/// A crew that has not been there hears of the light once, and one that has does not.
#[test]
fn orbit_tells_of_the_light_once() {
    let told = |been: bool| {
        let mut world = started("deck");
        world.played = 60 * 60 * 9 - 120;
        if been {
            world.explored.reveal(ATOLL, 200.0);
        }
        let mut times = 0;
        let mut was = false;
        for _ in 0..60 * 40 {
            world.step(&Input::NONE, &mut Vec::new());
            let now = world.crew.get(1).kit.notes.iter().any(|note| note.text.contains("light flashes"));
            times += u32::from(now && !was);
            was = now;
        }
        times
    };
    assert_eq!((told(false), told(true)), (1, 0));
}

/// What hunts is no nearer the lagoon, nor more of it, than about the first reef.
#[test]
fn it_is_as_quiet_as_the_first_reef() {
    let hunters = |at: Vec2, reach: f32| {
        let near = dens().iter().filter(|den| (den.home.ground() - at).length() < reach && den.kind.hunts());
        near.map(|den| den.count).sum::<u32>()
    };
    for reach in [300.0, 500.0, 700.0] {
        let (first, second) = (hunters(START_BOAT.ground(), reach), hunters(ATOLL, reach));
        println!("within {reach}: {first} and {second}");
        assert!(second <= first.max(6), "within {reach}: {second}, and {first} at the first");
    }
}
