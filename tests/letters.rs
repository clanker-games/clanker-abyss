//! What is over the scene: a window of any size draws all of it at its own.

use abyss::letters::{width, width_at};
use abyss::supply::screens::Page;
use abyss::vessels::hands::{Open, Page as Console};
use abyss::{Tuning, World};
use engine::Op;
use engine::prelude::*;

const STARTS: [&str; 34] = [
    "deck", "dive", "dusk", "deep", "jetski", "davit", "ore", "hunt", "afloat", "shore", "grampus", "base", "suits", "fitted", "fight", "ring", "marlin", "fishing", "giant", "ball", "launcher",
    "extract", "rig", "squid", "sharks", "walker", "uplink", "float", "shaft", "outpost", "gunner", "mender", "siege", "shop",
];

fn started(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    for _ in 0..3 {
        world.step_players(&[Input::NONE], &mut Vec::new());
    }
    world
}

/// One command that cannot be drawn at another size has the whole frame drawn at the
/// canvas's and enlarged: every letter of it blocky again.
fn check_sharp(what: &str, world: &World) {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    assert!(d.scaled(12).is_some(), "{what}: a frame that a window can only enlarge");
    let plain = d.commands().iter().find(|command| matches!(command.op, Op::Text { .. } | Op::Sprite { .. }));
    assert!(plain.is_none(), "{what}: {plain:?}");
}

#[test]
fn every_start_is_drawn_at_the_window_s_size() {
    for start in STARTS {
        check_sharp(start, &started(start));
    }
}

#[test]
fn every_page_and_console_is_too() {
    let mut world = started("grampus");
    for page in Page::ALL {
        let World { crew, supply, .. } = &mut world;
        crew.get_mut(1).kit.screen.open(page, supply);
        check_sharp(page.title(), &world);
    }
    world.crew.get_mut(1).kit.screen.close();
    let on = world.crafts.list.iter().find(|craft| craft.kind == abyss::craft::CraftKind::Grampus).expect("a large sub").id;
    for page in [Console::Refit, Console::Damage, Console::Chart] {
        world.crew.get_mut(1).panel = Some(Open { page, at: on, on, panel: Default::default() });
        check_sharp(&format!("{page:?}"), &world);
    }
}

/// What lays out the words by their width has it right: no letter is past it.
#[test]
fn words_are_as_wide_as_they_are_said_to_be() {
    for (words, scale) in [("HULL 100%", 1), ("Dive off the side", 1), ("COPPER x4", 1), ("REFIT", 2), ("", 1)] {
        let (mut plain, mut d) = (DrawList::new(), DrawList::new());
        plain.text_scaled(vec2(10.0, 10.0), words, scale, Color::hex(0xff_ff_ff));
        abyss::letters::set(&plain, &mut d);
        let mut right = 10.0_f32;
        for command in d.commands() {
            let Op::Polygon { points, .. } = &command.op else { panic!("{command:?}") };
            right = points.iter().fold(right, |right, at| right.max(at.x));
        }
        let wide = width_at(words, scale);
        assert!(right <= 10.0 + wide && right >= 10.0 + wide - 2.0 * scale as f32, "{words}: {right} of {wide}");
    }
    // A button has its key's room wherever it stands in a line, and between two words, a
    // space from each, 3 more on both sides for the key of one bound to a longer name.
    let key = width("{use}");
    let more = |line: &str, words: f32| width(line) - words - key;
    assert!((more("a {use} b", width("a ") + width(" b")) - 6.0).abs() < 0.01);
    assert!(more("a  {use} b", width("a  ") + width(" b")) < 3.01, "two spaces are enough");
    for line in ["{use} b", "{use}: b"] {
        assert!(more(line, width(&line[5..])).abs() < 0.01, "{line}");
    }
}

/// Every shape of an icon is read, in its own color. None of them is see-through: of two
/// side by side whose seam is in the middle of a pixel, the dark edge under them would show.
#[test]
fn icons_have_the_colors_of_their_file() {
    let text = include_str!("../src/icons.txt").replace("\r\n", "\n");
    let icons: Vec<&str> = text.split("\n\n").skip(1).collect();
    assert_eq!(icons.len(), abyss::icons::count());
    for (icon, lines) in icons.iter().enumerate() {
        let colors: Vec<String> = lines.lines().map(|line| format!("#{}", line.split(' ').next().unwrap())).collect();
        let read: Vec<String> = abyss::icons::colors(icon).iter().map(|color| color.to_string()).collect();
        assert_eq!(read, colors, "icon {icon}");
        assert!(colors.iter().all(|color| color.len() == 7), "icon {icon} has a see-through shape");
    }
}
