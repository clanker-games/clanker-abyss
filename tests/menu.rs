//! The menu Esc opens, a depth line, and the tablet as its page (the engine's
//! A201).

use engine::prelude::*;
use abyss::supply::screens::{Page, Press, View, widgets};
use abyss::{Tuning, World, menu};

fn world(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.to_string(), ..Tuning::default() });
    for _ in 0..5 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    world
}

#[test]
fn every_word_of_the_menu_is_on_the_water_or_the_panel() {
    let world = world("dive");
    let rows = World::MENU.rows.unwrap();
    for count in 1..=8 {
        let words = (0..count).map(|_| ("Quit to title".to_string(), None)).collect();
        let note = Some(("Unsaved play is lost".to_string(), true));
        let view = menu_view(&rows, "Paused by player 2, who left", words, 0, note);
        let mut d = DrawList::new();
        world.draw_menu(0, &view, &mut d);
        d.check_vectors().unwrap();
        for command in d.commands() {
            if let Op::Polygon { points, .. } = &command.op {
                let on = points.iter().all(|at| {
                    (at.x > 0.0 && at.x < 260.0 && at.y >= 0.0 && at.y <= 360.0) || menu::DIVE.contains(*at)
                });
                assert!(on, "{count} rows: something is off its panel");
            }
        }
    }
}

#[test]
fn the_panel_says_the_air_the_depth_and_the_pack() {
    let world = world("dive");
    let lines = menu::dive_lines(&world, 1);
    let names: Vec<&str> = lines.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names[..3], ["Air", "Depth limit", "Pack"]);
    assert_eq!(lines.len(), 4, "a contract is under way: {lines:?}");
    assert!(lines[3].1.starts_with("0 of "), "{lines:?}");
}

/// On the tablet of a paused game a tab is turned by the mouse, and nothing
/// there wears, buys or takes a thing.
#[test]
fn the_tablet_in_the_menu_is_looked_at_and_changes_nothing() {
    let mut world = world("dive");
    let good = abyss::supply::goods::Good::Medgel;
    world.crew.get_mut(1).kit.pack.add(good, 2);
    let mut open = OpenPage::new(&world, 0, World::PAGES[0]);
    let widget = |world: &World, press: Press| {
        let kit = &world.crew.get(1).kit;
        let place = world.supply_place(1);
        let view = View { supply: &world.supply, kit, place: &place, tuning: &world.tuning.supply };
        let all = widgets(&kit.screen, &view);
        let found = all.into_iter().find(|widget| widget.press == press);
        found.unwrap_or_else(|| panic!("no {press:?}")).rect.center()
    };
    let click = |open: &mut OpenPage<World>, at: Vec2| {
        let over = Input { pointer: Some((at.x as i32, at.y as i32)), ..Input::NONE };
        assert_eq!(open.step(over), PageStep::Stay);
        let fire = Input { actions: abyss::FIRE.bit(), ..over };
        assert_eq!(open.step(fire), PageStep::Stay);
    };
    let screen = |open: &OpenPage<World>| open.state().crew.get(1).kit.screen.clone();
    assert_eq!(screen(&open).page, Some(Page::Pack));

    let at = widget(open.state(), Press::Packed(good));
    click(&mut open, at);
    assert_eq!(open.state().crew.get(1).kit.pack.count(good), 2, "none was used");
    assert_eq!(screen(&open).said.unwrap().text, "Paused: resume to do that");

    let at = widget(open.state(), Press::Page(Page::Workshop));
    click(&mut open, at);
    assert_eq!(screen(&open).page, Some(Page::Workshop));
    let close = Input { b: true, ..Input::NONE };
    assert_eq!(open.step(close), PageStep::Close);
    assert!(!world.crew.get(1).kit.screen.is_open());
}

/// The tablet of the menu opened over the boat's chart is the pack, and the
/// chart is still open when the game goes on.
#[test]
fn the_tablet_in_the_menu_leaves_the_chart_open() {
    let world = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
    let script = Script::parse_for::<World>("up:60 wait:5 use:1 wait:1").unwrap();
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
    }
    let world = runner.into_state();
    let chart = |world: &World| world.crew.get(1).panel.map(|open| open.page);
    assert_eq!(chart(&world), Some(abyss::vessels::hands::Page::Chart));

    let mut open = OpenPage::new(&world, 0, World::PAGES[0]);
    assert_eq!(open.state().crew.get(1).kit.screen.page, Some(Page::Pack));
    assert_eq!(chart(open.state()), None);
    assert_eq!(open.step(Input { b: true, ..Input::NONE }), PageStep::Close);
    assert_eq!(chart(&world), Some(abyss::vessels::hands::Page::Chart));
    assert!(!world.crew.get(1).kit.screen.is_open());
}
