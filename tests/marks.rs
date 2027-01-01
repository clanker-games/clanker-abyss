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

/// How bright a color is to the eye, as contrast is measured.
fn luminance(color: Color) -> f32 {
    let of = |v: u8| {
        let v = f32::from(v) / 255.0;
        // The curve of a screen, near enough: 2.2 as a square and a fifth of a cube.
        if v <= 0.04 { v / 12.92 } else { 0.8 * v * v + 0.2 * v * v * v }
    };
    0.2126 * of(color.r) + 0.7152 * of(color.g) + 0.0722 * of(color.b)
}

/// The words of a mark are read over the brightest that a lamp lights: ore, pale sand.
#[test]
fn a_marks_words_are_read_over_what_a_lamp_lights() {
    use abyss::crew::COLORS;
    use abyss::marks::WORDS_ON as ON;
    for (what, under) in [("lit lumen", Color::rgb(138, 231, 255)), ("pale sand", Color::rgb(225, 210, 170)), ("white", Color::WHITE)] {
        let share = f32::from(ON.a) / 255.0;
        let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share) as u8;
        let back = luminance(Color::rgb(mix(under.r, ON.r), mix(under.g, ON.g), mix(under.b, ON.b)));
        for (member, color) in COLORS.iter().enumerate() {
            let contrast = (luminance(*color) + 0.05) / (back + 0.05);
            println!("{what}, member {}: {contrast:.1}", member + 1);
            assert!(contrast >= 3.0, "{what}, member {}: {contrast:.1}", member + 1);
        }
    }
}

/// A thing's place among what is drawn, its box and its color.
type Placed = (usize, Rect, Color);

/// What is drawn with a tag: each plate, and each text by the box of its letters.
fn plates_and_words(world: &World, kind: &str) -> (Vec<Placed>, Vec<Placed>) {
    let mut d = DrawList::new();
    world.draw_lines(0, &mut d);
    let (mut plates, mut words) = (Vec::new(), Vec::new());
    for (n, command) in d.commands().iter().enumerate().filter(|(_, c)| c.tag.is_some_and(|tag| tag.kind == kind)) {
        match &command.op {
            Op::RoundRect { rect, color, .. } => plates.push((n, *rect, *color)),
            Op::Text { pos, text, color, .. } => words.push((n, Rect::new(pos.x, pos.y, abyss::letters::width(text), 8.0), *color)),
            _ => {}
        }
    }
    (plates, words)
}

/// The words of a mark and the name of the ore under the cross each stand on a dark
/// plate, drawn before them and wider than they are on every side.
#[test]
fn the_words_over_the_sea_have_a_dark_plate_under_them() {
    let (mut marked, _) = played(started("deep"), "wait:2 mark:1 wait:14");
    assert_eq!(marked.marks.len(), 1);
    // Looking a little past it, or the cutter's box names it.
    marked.crew.get_mut(1).heading += 0.2;
    let named = started("deep");
    for (world, kind, dark) in [(&marked, "mark", 220), (&named, "target", 150)] {
        let (plates, words) = plates_and_words(world, kind);
        assert!(!words.is_empty(), "{kind}: no words");
        for (n, word, _) in words {
            let under = plates.iter().find(|(plate, rect, color)| {
                let round = rect.x < word.x && rect.y < word.y && rect.x + rect.w > word.x + word.w && rect.y + rect.h > word.y + word.h;
                *plate < n && round && color.a >= dark && color.r.max(color.g).max(color.b) < 40
            });
            assert!(under.is_some(), "{kind}: {word:?} has no plate under it of {plates:?}");
        }
    }
}
