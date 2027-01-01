//! The buttons on the screen: each named once, beside what it works; the bar quiet for one
//! who knows the moves, and whole again for one who stops; and nothing over anything else.

use abyss::crew::At;
use abyss::letters::{self, room, width};
use abyss::hud::{BAR, hints};
use abyss::keys::{Habit, IDLE, Learned};
use abyss::save::Kept;
use abyss::supply::goods::Good;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Op;
use engine::buttons::{self, Align};
use engine::prelude::*;

const STARTS: [&str; 32] = [
    "deck", "dive", "dusk", "deep", "jetski", "davit", "ore", "hunt", "afloat", "shore", "grampus", "base", "suits", "fitted", "fight", "ring", "marlin", "fishing", "giant", "ball", "launcher",
    "extract", "rig", "squid", "sharks", "walker", "uplink", "float", "shaft", "outpost", "gunner", "mender",
];
const MARKS: [&str; 13] = ["{a}", "{b}", "{fire}", "{mine}", "{use}", "{tablet}", "{build}", "{lamp}", "{ping}", "{decoy}", "{view}", "{mark}", "{boost}"];

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn step(world: &mut World, input: Input, times: u32) {
    for _ in 0..times {
        world.step_players(&[input], &mut Vec::new());
    }
}

/// Presses it and lets go of it, `times` times.
fn press(world: &mut World, input: Input, times: u32) {
    for _ in 0..times {
        step(world, input, 1);
        step(world, Input::NONE, 1);
    }
}

fn line(world: &World) -> String {
    BAR.line(&hints(world, 1), Device::Keyboard)
}

/// Every text and button of a seat's frame, by its tag, with its marks not yet named. What
/// one is told to do next is a sentence, and may name a button too.
fn said(world: &World, seat: u32) -> Vec<String> {
    let mut d = DrawList::new();
    world.draw_lines(seat, &mut d);
    let told = |command: &&engine::Command| command.tag.as_ref().is_none_or(|tag| tag.kind != "lesson");
    (d.commands().iter().filter(told))
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } | Op::Button { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// A diver with every kind of thing at once: two attachments with buttons, two things to
/// throw, a wound and a medgel.
fn laden() -> World {
    let mut world = started("fitted");
    let diver = world.crew.get_mut(1);
    diver.kit.rig.on = vec![Good::Booster, Good::EchoMask, Good::ShoulderGun];
    for good in [Good::Tnt, Good::NoiseMaker, Good::Medgel] {
        diver.kit.pack.add(good, 2);
    }
    diver.health = 30;
    step(&mut world, Input::NONE, 3);
    world
}

fn scenes() -> Vec<(String, World)> {
    let mut scenes = vec![("laden".to_string(), laden())];
    for start in STARTS {
        let mut world = started(start);
        step(&mut world, Input::NONE, 5);
        let mut builds = world.clone();
        scenes.push((start.to_string(), world));
        press(&mut builds, Input::NONE.holding(abyss::BUILD), 1);
        scenes.push((format!("{start}, building"), builds));
    }
    let mut helm = started("fishing");
    let craft = helm.crew.get(1).aboard().expect("aboard");
    helm.crew.get_mut(1).at = At::Helm { craft };
    step(&mut helm, Input::NONE, 2);
    scenes.push(("at the MARLIN's helm".into(), helm));
    let mut gunner = started("ring");
    let craft = gunner.crew.get(1).aboard().expect("aboard");
    gunner.crew.get_mut(1).at = At::Guns { craft };
    step(&mut gunner, Input::NONE, 2);
    scenes.push(("at the GRAMPUS's guns".into(), gunner));
    scenes
}

#[test]
fn each_button_is_named_once() {
    for (name, world) in scenes() {
        let said = said(&world, 0);
        for mark in MARKS {
            let times: usize = said.iter().map(|text| text.matches(mark).count()).sum();
            assert!(times <= 1, "{name}: {mark} is named {times} times in {said:?}");
        }
    }
}

#[test]
fn what_is_carried_has_its_button_beside_it() {
    let said = said(&laden(), 0);
    for mark in ["{fire}", "{mine}", "{tablet}", "{decoy}", "{ping}", "{boost}", "{use}"] {
        assert!(said.iter().any(|text| text == mark), "{mark} in {said:?}");
    }
    let bar = line(&laden());
    assert!(!["strike", "cut", "throw", "pack", "boost", "medgel"].iter().any(|word| bar.contains(word)), "{bar}");
}

/// The words, the buttons and the backs of the HUD at the foot of the picture, for a
/// keyboard and for a pad.
#[test]
fn no_words_of_the_screen_lie_on_others_or_leave_it() {
    for (name, world) in scenes() {
        let mut d = DrawList::new();
        world.draw_lines(0, &mut d);
        let hud = |kind: &str| ["hud", "gauge", "throw", "heal", "held"].contains(&kind);
        let mut lines: Vec<(Rect, String)> = Vec::new();
        for command in d.commands().iter().filter(|command| command.tag.as_ref().is_some_and(|tag| hud(tag.kind))) {
            // A key is as wide as its longest name on any device.
            let (rect, text) = match &command.op {
                Op::Text { pos, text, .. } => (Rect::new(pos.x, pos.y, width(text), 7.0), text),
                Op::Button { pos, text, look } => {
                    let left = if look.align == Align::Right { room(text) - 1.0 } else { room(text) / 2.0 };
                    (Rect::new(pos.x - left, pos.y, room(text), 7.0), text)
                }
                _ => continue,
            };
            assert!(canvas_rect(CANVAS_SIZE).contains_rect(rect), "{name}: {text:?} at {rect:?}");
            if let Some((_, other)) = lines.iter().find(|other| other.0.overlaps(rect)) {
                panic!("{name}: {text:?} lies on {other:?}");
            }
            lines.push((rect, text.clone()));
        }
    }
}

#[test]
fn a_move_leaves_the_bar_once_it_is_known_and_each_by_itself() {
    let mut world = started("dive");
    step(&mut world, Input::NONE, 2);
    assert_eq!(line(&world), "Z rise  X sink");
    let rise = Input { a: true, ..Input::NONE };
    press(&mut world, rise, u32::from(Habit::Rise.enough()) - 1);
    assert_eq!(line(&world), "Z rise  X sink");
    press(&mut world, rise, 1);
    assert_eq!(line(&world), "X sink");
    // Held, it is one press.
    step(&mut world, Input { b: true, ..Input::NONE }, 60);
    assert_eq!(line(&world), "X sink");
    press(&mut world, Input { b: true, ..Input::NONE }, 4);
    assert_eq!(hints(&world, 1), []);
}

#[test]
fn who_stops_is_told_again_until_they_move() {
    let mut world = started("dive");
    world.crew.get_mut(1).learned = Learned::all();
    step(&mut world, Input::NONE, IDLE - 1);
    assert_eq!(hints(&world, 1), []);
    step(&mut world, Input::NONE, 1);
    assert_eq!(line(&world), "Z rise  X sink");
    step(&mut world, Input { look: (3, 0), ..Input::NONE }, 1);
    assert_eq!(hints(&world, 1), []);
}

/// It is each member's own: a friend who is new to it is told all of it.
#[test]
fn a_friend_learns_for_themself() {
    let mut world = started("dive");
    let up = Input { a: true, ..Input::NONE };
    for _ in 0..6 {
        // A friend comes in at the first thing they do.
        world.step_players(&[up, Input { left: true, ..Input::NONE }], &mut Vec::new());
        world.step_players(&[Input::NONE, Input::NONE], &mut Vec::new());
    }
    assert!(world.crew.get(1).learned.knows(Habit::Rise));
    assert_eq!(world.crew.get(2).learned, Learned::default());
    let friend = BAR.line(&hints(&world, 2), Device::Keyboard);
    assert!(friend.contains("jump"), "{:?}: {friend}", world.crew.get(2).at);
}

/// The button of `use` is in the line under the middle, and in the bar when something else
/// must be said there.
#[test]
fn a_way_out_is_named_even_under_a_warning() {
    let mut world = started("fight");
    press(&mut world, Input::NONE.holding(abyss::USE), 1);
    step(&mut world, Input::NONE, 60);
    assert_eq!(world.crew.get(1).at, At::Water);
    assert!(!line(&world).contains("board"), "{}", line(&world));
    world.crew.get_mut(1).air = 60;
    assert!(line(&world).contains("E board"), "{}", line(&world));
}

#[test]
fn a_save_keeps_what_is_known_and_one_from_before_opens() {
    let mut world = started("dive");
    world.crew.get_mut(1).learned = Learned::all();
    step(&mut world, Input::NONE, 1);
    let mut kept = serde_json::to_value(world.kept()).expect("it is JSON");
    let back = |kept: serde_json::Value| {
        let kept: Kept = serde_json::from_value(kept).expect("a save");
        World::from_kept(1, Tuning::default(), kept).expect("a world")
    };
    assert_eq!(back(kept.clone()).crew.get(1).learned, Learned::all());
    kept["crew"][0].as_object_mut().expect("a diver").remove("learned");
    assert_eq!(back(kept).crew.get(1).learned, Learned::default());
}

/// A key on the screen, drawn for names as a player has them: round the name, or none.
fn cap(button: &Op, names: &buttons::Names) -> Option<Rect> {
    let Op::Button { pos, text, look } = button else { panic!("{button:?} is no button") };
    let mut d = DrawList::new();
    d.button(*pos, text, look);
    d.name_marks(names);
    d.commands().iter().find_map(|command| match command.op {
        Op::RoundRect { rect, .. } => Some(rect),
        _ => None,
    })
}

fn named(name: Option<&str>) -> buttons::Names {
    let mut names = buttons::Names::begin(World::ACTIONS, Device::Keyboard);
    for action in World::ACTIONS {
        names.set_action(action, name);
    }
    names
}

/// A list as it is put on the frame, in the letters of the game.
fn set(plain: &DrawList) -> DrawList {
    let mut d = DrawList::new();
    letters::set(plain, &mut d);
    d
}

/// The box of each letter of a list, and of each line and corner of an icon.
fn letters_of(d: &DrawList) -> Vec<Rect> {
    (d.commands().iter())
        .filter_map(|command| match &command.op {
            Op::Polygon { points, color } if color.a > 200 => {
                let (mut low, mut high) = (points[0], points[0]);
                for point in points.iter() {
                    low = vec2(low.x.min(point.x), low.y.min(point.y));
                    high = vec2(high.x.max(point.x), high.y.max(point.y));
                }
                Some(Rect::new(low.x, low.y, high.x - low.x, high.y - low.y))
            }
            _ => None,
        })
        .collect()
}

/// That a key with a long name on it lies on no letter and no icon, nor under a panel
/// that is drawn after it.
fn lies_clear(what: &str, d: &DrawList, name: &str) -> u32 {
    let (long, others) = (named(Some(name)), letters_of(d));
    let mut keys = 0;
    for (at, command) in d.commands().iter().enumerate() {
        let Op::Button { text, .. } = &command.op else { continue };
        let Some(key) = cap(&command.op, &long) else { continue };
        keys += 1;
        // Less the round of its ends, where no more than a hair of a letter is under it.
        let inner = Rect::new(key.x + 0.5, key.y + 1.0, key.w - 1.0, key.h - 2.0);
        if let Some(other) = others.iter().find(|other| other.overlaps(inner)) {
            panic!("{what}: the key of {text} with {name}, {key:?}, lies on a letter at {other:?}");
        }
        for later in &d.commands()[at..] {
            if let Op::RoundRect { rect, .. } = later.op {
                assert!(!rect.overlaps(inner), "{what}: the key of {text} with {name}, {key:?}, is under {rect:?}");
            }
        }
    }
    keys
}

/// One who bound a key with a long name sees it on a key as wide as that, beside what it
/// does and on none of the words by it, and one who bound nothing sees no empty key.
#[test]
fn a_button_bound_anew_has_a_key_as_wide_as_its_name_and_covers_no_words() {
    let (long, none) = (named(Some("Space")), named(None));
    let begins = buttons::Names::begin(World::ACTIONS, Device::Keyboard);
    let (mut seen, mut wider) = (0, 0);
    for (name, world) in scenes() {
        let mut plain = DrawList::new();
        world.draw_lines(0, &mut plain);
        let d = set(&plain);
        for command in d.commands() {
            let Op::Button { text, look, .. } = &command.op else { continue };
            let Some(was) = cap(&command.op, &begins) else { panic!("{name}: {text} has no key") };
            // In a column of them it is as wide as the widest.
            assert!(was.w > room(text) - 2.01, "{name}: {text} is {} wide", was.w);
            // The three the engine names itself are not bound here.
            if ["{a}", "{b}", "{start}"].contains(&text.as_str()) {
                continue;
            }
            assert_eq!(cap(&command.op, &none), None, "{name}: {text}");
            let key = cap(&command.op, &long).expect("a key for Space");
            (seen, wider) = (seen + 1, wider + u32::from(key.w > was.w));
            assert!(canvas_rect(CANVAS_SIZE).contains_rect(key), "{name}: {text} at {key:?}");
            if look.align == Align::Right {
                assert!((key.x + key.w - was.x - was.w).abs() < 0.01, "{name}: {text} grew to the right");
            }
        }
        for long in ["Space", "Shift", "Right", "Enter"] {
            lies_clear(&name, &d, long);
        }
    }
    assert!(seen > 40 && wider > 20, "{seen} buttons, {wider} of them wider");
}

/// The same between the words of a sentence, as the lessons and the chart have them.
#[test]
fn a_key_in_a_sentence_lies_between_its_words() {
    for said in ["hold {use} medgel", "BROKEN: HOLD {use} TO MEND IT", "Hold {mine} on ore to cut it loose", "HIGHER {decoy} LOWER", "Put it on: {tablet} opens your pack", "mouse  {fire} pin  {mine} next sign  {use} leave"] {
        for scale in [1, 2] {
            let mut plain = DrawList::new();
            plain.text_scaled(vec2(40.0, 40.0), said, scale, Color::WHITE);
            let d = set(&plain);
            let end = letters_of(&d).iter().map(|letter| letter.x + letter.w).fold(0.0, f32::max);
            assert!((40.0 + letters::width_at(said, scale) - end).abs() < 2.0, "{said}: {end}");
            for name in ["Space", "Shift", "Right", "Enter"] {
                assert!(lies_clear(said, &d, name) > 0);
            }
        }
    }
}
