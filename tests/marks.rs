//! The marks the crew sets for one another.

use abyss::marks::On;
use abyss::{Event, Tuning, World};
use engine::prelude::*;

fn started(start: &str) -> World {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    World::new(1, tuning)
}

fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

fn shows(world: &World, seat: u32) -> bool {
    let mut d = DrawList::new();
    world.draw_seat(seat, &mut d);
    d.commands().iter().any(|c| c.tag.as_ref().is_some_and(|tag| tag.kind == "mark"))
}

#[test]
fn a_diver_marks_the_ore_they_look_at_and_a_friend_sees_it() {
    let (world, events) = played(started("dive"), "wait:2 mark:1 wait:2 | wait:2 up:1 wait:2");
    assert!(events.iter().any(|event| matches!(event, Event::Marked { member: 1, .. })));
    let [mark] = &world.marks.clone()[..] else { panic!("one mark: {:?}", world.marks) };
    assert_eq!(mark.member, 1);
    assert!(matches!(mark.on, On::Ore(_)), "{:?}", mark.on);
    assert!(shows(&world, 0));
    // The friend on the deck sees it too, once they look at it.
    let mut world = world;
    let to = mark.at - world.head(2);
    // A diver aboard is turned in the boat's own frame.
    let boat = world.crafts.home().heading;
    let friend = world.crew.get_mut(2);
    friend.heading = trig::atan2(to.y, to.x) - boat;
    friend.tilt = trig::atan2(-to.z, to.ground().length());
    assert!(shows(&world, 1));
}

#[test]
fn a_mark_set_again_goes_and_one_left_goes_in_its_time() {
    let (world, _) = played(started("dive"), "wait:2 mark:1 wait:2 mark:1 wait:2");
    assert!(world.marks.is_empty(), "set twice, it goes");
    let (world, _) = played(started("dive"), "wait:2 mark:1 wait:1510");
    assert!(world.marks.is_empty(), "it goes in its time");
}

#[test]
fn a_mark_goes_with_its_diver_and_the_ore_it_is_on() {
    let (mut world, _) = played(started("dive"), "wait:2 mark:1");
    let On::Ore(spot) = world.marks[0].on else { panic!("on ore") };
    let mut node = world.mining.at(spot);
    node.left = 0;
    world.mining.put(node);
    let (world, _) = played(world, "wait:1");
    assert!(world.marks.is_empty(), "the ore is gone");
    let (world, _) = played(started("dive"), "wait:2 | up:2 mark:1 away:3");
    assert!(world.marks.iter().all(|mark| mark.member != 2), "its diver is gone");
}
