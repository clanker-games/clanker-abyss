//! The chart: what of the sea is on it, that it is kept, the page and the pins
//! set on it, where it is read, and what its picture gives away.

use abyss::boat::{self, DECK};
use abyss::chart::{self, FOOT_LONG, MAP, OnChart, PICTURE, UNITS, in_sea, kind_row, names, on_map};
use abyss::craft::station::Post;
use abyss::craft::{CraftKind, Does, grampus, look};
use abyss::crew::{At, Prompt};
use abyss::hud::{BAR, hints, name_buttons, shown_len};
use abyss::pins::{MOST, PinKind};
use abyss::heights::ATOLL;
use abyss::save::Kept;
use abyss::seabed::{BLUE_HOLE, CAY, EAST, SOUTH, START_BOAT, Zone, all_spots, floor_height, ground_height};
use abyss::vessels::VesselEvent;
use abyss::vessels::hands::Page;
use abyss::{Event, FIRE, MINE, Tuning, USE, World};
use engine::parts::check_gpu;
use engine::assets::Assets;
use engine::prelude::*;

const TRENCH: Vec2 = vec2(3072.0, 900.0);

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

/// A script played, with every step checked, and what came of it.
fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|framed| framed.event.clone()).collect();
    (runner.into_state(), events)
}

fn stand(does: Does) -> Vec3 {
    boat::STATIONS.iter().find(|station| station.does == does).expect("a station").to
}

fn on_deck(world: &mut World, member: u8, at: Vec3) {
    let craft = world.crafts.home().id;
    let diver = world.crew.get_mut(member);
    (diver.at, diver.pos, diver.vel) = (At::Deck { craft }, at, Vec3::ZERO);
}

/// Member 1 with the boat's chart open.
fn reading(mut world: World) -> World {
    on_deck(&mut world, 1, stand(Does::Chart));
    let (world, _) = played(world, "use:1 wait:1");
    assert_eq!(page(&world, 1), Some(Page::Chart));
    world
}

/// All four of them with it open.
fn four_reading() -> World {
    let (mut world, _) = played(started("deck"), "#1 wait:2 | #2 wait:2 | #3 wait:2 | #4 wait:2");
    for (member, off) in [(1, (0.0, 0.0)), (2, (-1.0, 1.0)), (3, (1.0, 2.0)), (4, (3.0, 1.0))] {
        on_deck(&mut world, member, stand(Does::Chart) + vec3(off.0, off.1, 0.0));
    }
    let (world, _) = played(world, "#1 use:1 wait:1 | #2 use:1 wait:1 | #3 use:1 wait:1 | #4 use:1 wait:1");
    for member in 1..=4 {
        assert_eq!(page(&world, member), Some(Page::Chart), "diver {member}");
    }
    world
}

fn page(world: &World, member: u8) -> Option<Page> {
    world.crew.get(member).panel.map(|open| open.page)
}

fn points(world: &mut World, member: u8, at: Vec2) {
    world.crew.get_mut(member).chart.cursor = on_map(at);
}

fn seen(world: &World, seat: u32) -> DrawList {
    let mut d = DrawList::new();
    world.draw_lines(seat, &mut d);
    d
}

/// A place of water by the crater's rim, and one of its land.
fn by_the_rim() -> (Vec2, Vec2) {
    let along = |x: f32| vec2(x, 3000.0);
    let shore = (0..3000).map(|x| x as f32).find(|x| floor_height(*x, 3000.0) < -8.0).expect("a shore");
    (along(shore + 8.0), along(shore - 60.0))
}

#[test]
fn a_new_crew_has_the_reef_charted_and_not_the_blue_hole() {
    for start in ["platform", "boat", "deck"] {
        let world = started(start);
        let seen = &world.explored;
        assert!(seen.has(START_BOAT.ground()) && seen.has(START_BOAT.ground() + vec2(300.0, 0.0)), "{start}");
        assert!(!seen.has(BLUE_HOLE) && !seen.has(TRENCH), "{start}");
        let share = seen.share();
        assert!(share > 0.005 && share < 0.05, "{start}: {share}");
    }
    // They are aboard for a while and it is still not found.
    let (world, _) = played(started("deck"), "wait:60");
    assert!(!world.explored.has(BLUE_HOLE));
    // One who starts in the trench has its place.
    assert!(started("trench").explored.has(started("trench").body(1).ground()));
}

#[test]
fn each_charts_what_is_near_them_by_what_they_are_in() {
    let alone = |craft: Option<CraftKind>, awake: bool| {
        let mut world = started("dive");
        let at = vec3(1700.0, 4600.0, -40.0);
        let id = craft.map(|kind| world.add_craft(kind, at, 0.0));
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (id.map_or(At::Water, |craft| At::Helm { craft }), if id.is_some() { Vec3::ZERO } else { at });
        if !awake {
            (diver.health, diver.out) = (0, 200);
        }
        for _ in 0..chart::EVERY {
            world.step(&Input::NONE, &mut Vec::new());
        }
        let reach = (0..20).take_while(|far| world.explored.has(at.ground() + vec2(*far as f32 * 32.0, 0.0))).count();
        reach as f32 * 32.0
    };
    let (swims, sub) = (alone(None, true), alone(Some(CraftKind::Pike), true));
    assert!((swims - chart::SWIMMING).abs() <= 64.0, "a swimmer: {swims}");
    assert!((sub - chart::SAILING).abs() <= 64.0 && sub > swims, "in a PIKE: {sub}");
    assert_eq!(alone(None, false), 0.0, "one out cold");

    // The boat charts what she sails by, and a craft with nobody in it nothing.
    let mut world = started("deck");
    let from = world.crafts.home().pos.ground();
    let empty = vec3(1700.0, 4600.0, -40.0);
    world.add_craft(CraftKind::Pike, empty, 0.0);
    let id = world.crafts.home().id;
    for _ in 0..20 {
        let boat = world.crafts.get_mut(id).expect("the boat");
        boat.pos = boat.pos + vec3(40.0, 0.0, 0.0);
        world.step(&Input::NONE, &mut Vec::new());
    }
    let sailed = world.crafts.home().pos.ground();
    assert!(sailed.x > from.x + 700.0, "she is at {sailed:?}");
    assert!(world.explored.has(sailed + vec2(200.0, 0.0)) && !world.explored.has(sailed + vec2(500.0, 0.0)));
    assert!(!world.explored.has(empty.ground()));
    // What has rooms sees furthest, and goes off the edge of the sea with no harm.
    let mut all = started("deck");
    for at in [vec2(0.0, 0.0), vec2(EAST, SOUTH), vec2(-900.0, 3000.0), vec2(12000.0, 9000.0)] {
        all.explored.reveal(at, chart::LARGE);
    }
    assert!(all.explored.has(vec2(1.0, 1.0)) && all.explored.has(vec2(EAST - 1.0, SOUTH - 1.0)));
    assert!(!all.explored.has(vec2(-1.0, 5.0)) && !all.explored.has(vec2(5.0, SOUTH)));
}

#[test]
fn the_whole_sea_is_a_hundred_parts_of_it() {
    let mut world = started("deck");
    world.explored.reveal(vec2(EAST / 2.0, SOUTH / 2.0), EAST);
    assert_eq!(world.explored.share(), 1.0);
    // All of it may be charted by one who swims: no water lies out of reach.
    let mut swum = started("deck");
    for j in 0..192 {
        for i in 0..288 {
            let at = vec2(i as f32 * 32.0 + 16.0, j as f32 * 32.0 + 16.0);
            if floor_height(at.x, at.y) < -10.0 {
                swum.explored.reveal(at, chart::SWIMMING);
            }
        }
    }
    assert_eq!(swum.explored.share(), 1.0);
}

#[test]
fn the_table_has_the_chart() {
    let world = started("deck");
    let home = world.crafts.home().id;
    let prompt = |at: Vec3| {
        let mut world = world.clone();
        on_deck(&mut world, 1, at);
        world.prompt(1)
    };
    assert_eq!(prompt(stand(Does::Chart)), Some(Prompt::Chart { hull: home }));
    let mut offered = Vec::new();
    for step in 0..60 {
        let is = prompt(vec3(2.0 + step as f32 * 0.5, 0.0, DECK));
        offered.push(is);
    }
    assert!(offered.contains(&Some(Prompt::Chart { hull: home })), "as one comes in");
    assert_eq!(*offered.last().expect("some"), Some(Prompt::Helm { craft: home }));
    // One walks up to it from the aisle.
    let mut walked = started("deck");
    on_deck(&mut walked, 1, vec3(9.5, 0.0, DECK));
    walked.crew.get_mut(1).heading = -1.57;
    let (walked, _) = played(walked, "up:40 use:1");
    assert_eq!(page(&walked, 1), Some(Page::Chart));
    assert_eq!(on_map(world.crafts.home().pos.ground()), reading(world.clone()).crew.get(1).chart.cursor, "it opens on the boat");
}

#[test]
fn the_large_sub_has_one_too() {
    let (mut world, _) = played(started("grampus"), "wait:1");
    let id = world.crew.get(1).aboard().expect("aboard");
    let post = grampus::STATIONS.iter().find(|station| station.post == Post::Chart).expect("a chart");
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Deck { craft: id }, post.feet, post.facing);
    assert_eq!(world.prompt(1), Some(Prompt::Chart { hull: id }));
    let (mut world, _) = played(world, "use:1 wait:1");
    assert_eq!(page(&world, 1), Some(Page::Chart));
    let boat = world.crafts.get(id).expect("her").pos.ground();
    assert!((world.crew.get(1).chart.cursor - on_map(boat)).length() < 1.0);
    // It closes when she is lost, and a wreck's is dark.
    world.crafts.get_mut(id).expect("her").hull.points = 1;
    world.life.creatures.clear();
    let craft = world.crafts.get_mut(id).expect("her");
    craft.pos.z = -700.0;
    craft.pos = vec3(TRENCH.x, TRENCH.y, craft.pos.z);
    for _ in 0..600 {
        world.step(&Input { member: 1, ..Input::NONE }, &mut Vec::new());
        if world.crafts.get(id).is_some_and(|craft| craft.dead) {
            break;
        }
    }
    assert!(world.crafts.get(id).expect("her").dead, "the deep crushes her");
    assert_eq!(page(&world, 1), None);
    assert!(!matches!(world.prompt(1), Some(Prompt::Chart { .. })));
}

#[test]
fn a_pin_is_set_by_the_mouse_and_by_the_arrows_and_taken_off() {
    let world = reading(started("deck"));
    let (world, events) = played(world, "~80,-60:1 wait:1 fire:1 wait:2");
    let diver = world.crew.get(1);
    let there = in_sea(diver.chart.cursor).expect("on the map");
    assert!((diver.chart.cursor - (on_map(START_BOAT.ground()) + vec2(40.0, -30.0))).length() < 0.1);
    assert_eq!(world.pins.len(), 1);
    assert!((world.pins[0].at - there).length() < 22.0 && world.pins[0].kind == PinKind::Place);
    assert_eq!(events.iter().filter(|event| matches!(event, Event::Pinned { .. })).count(), 1, "once for a press");
    // On with the arrows: a pixel at a time and then faster, another sign, and {a}.
    let was = diver.chart.cursor;
    let (slow, _) = played(world.clone(), "left:5 wait:1");
    assert_eq!(slow.crew.get(1).chart.cursor, was - vec2(5.0, 0.0));
    let (world, _) = played(world, "left:22 wait:1 mine:9 wait:1 a:9 wait:1");
    let diver = world.crew.get(1);
    assert_eq!(diver.chart.cursor, was - vec2(12.0 + 30.0, 0.0));
    assert_eq!(world.pins.len(), 2);
    assert!(world.pins[1].kind == PinKind::Ore && (world.pins[1].at - in_sea(diver.chart.cursor).expect("on it")).length() < 22.0);
    // The nearest within reach of the pointer comes off.
    assert_eq!(world.on_chart(1), OnChart::Pin(world.pins[1].id));
    let (world, events) = played(world, "right:4 wait:1 fire:1 wait:1");
    assert!(world.pins.len() == 1 && world.pins[0].kind == PinKind::Place);
    assert!(events.iter().any(|event| matches!(event, Event::Unpinned { .. })));
    // A press on a sign's row chooses it, and sets nothing.
    for (place, kind) in PinKind::ALL.into_iter().enumerate() {
        let mut world = world.clone();
        world.crew.get_mut(1).chart.cursor = kind_row(place).center();
        let (world, _) = played(world, "fire:1 wait:1");
        assert!(world.crew.get(1).chart.kind == kind && world.pins.len() == 1);
    }
    // They stay where they stand all the while, and either button leaves.
    assert_eq!(world.crew.get(1).pos.ground(), stand(Does::Chart).ground());
    for script in ["b:1 wait:1", "use:1 wait:1"] {
        assert_eq!(page(&played(world.clone(), script).0, 1), None, "{script}");
    }
    // The pointer stays on the canvas however far it is thrown.
    for script in ["~2000,2000:3 wait:1", "~-2000,-2000:3 wait:1", "right+down:300", "left+up:300"] {
        let (world, _) = played(world.clone(), script);
        seen(&world, 0);
    }
}

#[test]
fn a_full_chart_and_the_rim_take_no_pin_and_say_why() {
    let mut world = reading(started("deck"));
    let (water, land) = by_the_rim();
    points(&mut world, 1, land);
    assert_eq!(world.chart_foot(1), ("No water there: no pin".into(), true));
    let (mut world, events) = played(world, "fire:1 wait:1");
    assert!(world.pins.is_empty());
    assert!(events.iter().any(|event| matches!(event, Event::Vessel(VesselEvent::Refused { member: 1, .. }))), "it is heard");
    points(&mut world, 1, water);
    assert!(world.chart_foot(1).0.starts_with("Not charted yet"), "{:?}", world.chart_foot(1));
    let (mut world, _) = played(world, "fire:1 wait:1");
    assert_eq!(world.pins.len(), 1, "in the water by it");
    points(&mut world, 1, CAY);
    assert_eq!(played(world.clone(), "fire:1 wait:1").0.pins.len(), 2, "on the cay");
    for n in 1..MOST {
        world.set_pin(1, vec2(1500.0 + n as f32 * 100.0, 5200.0), PinKind::Ore, &mut Vec::new()).expect("a pin");
    }
    assert_eq!(world.chart_foot(1), ("The chart is full: take a pin off first".into(), true));
    let (mut world, _) = played(world, "fire:1 wait:1");
    assert_eq!(world.pins.len(), MOST);
    // One can still be taken off.
    points(&mut world, 1, water);
    assert_eq!(played(world, "fire:1 wait:1").0.pins.len(), MOST - 1);
}

#[test]
fn all_of_them_have_one_chart() {
    let mut world = four_reading();
    let at = vec2(3400.0, 4700.0);
    points(&mut world, 1, at);
    let (mut world, _) = played(world, "#1 fire:1 wait:2 | #2 wait:3");
    let id = world.pins[0].id;
    points(&mut world, 2, at + vec2(60.0, 0.0));
    assert!(world.chart_foot(2).0.starts_with("PIN, set by diver 1,") && world.chart_foot(1).0.starts_with("PIN, set by you,"));
    // The second sees the first's pointer, in the first's color, and where they stand.
    let d = seen(&world, 1);
    for member in 1..=4 {
        assert!(d.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == "chart_hand" && tag.id == member)), "{member}'s pointer");
        assert!(d.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == "chart_crew" && tag.id == member)), "{member}'s dot");
    }
    // Once they have had time to see it, the second takes it off.
    let (world, events) = played(world, "#1 wait:33 | #2 wait:30 fire:1 wait:2");
    assert!(world.pins.is_empty());
    assert!(events.iter().any(|event| matches!(event, Event::Unpinned { member: 2, .. })), "{id}");
    // One who has shut it points at nothing.
    let (world, _) = played(world, "#1 use:1 wait:1 | #2 wait:2");
    let d = seen(&world, 1);
    assert!(!d.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == "chart_hand" && tag.id == 1)));
}

/// Two who press for one place, at once or as late as a match brings it, both mean to
/// set a pin: there is one.
#[test]
fn two_who_pin_one_place_at_once_have_a_pin() {
    for late in [0, 1, 6, 20] {
        let mut world = four_reading();
        let at = vec2(3400.0, 4700.0);
        points(&mut world, 1, at);
        points(&mut world, 2, at + vec2(60.0, 0.0));
        let (world, events) = played(world, &format!("#1 fire:1 wait:30 | #2 wait:{} fire:1 wait:3", late + 1).replace("wait:0 ", "").replace("#1 fire", "#1 wait:1 fire"));
        assert_eq!((world.pins.len(), world.pins[0].member), (1, 1), "{late} steps later: {events:?}");
        assert!(!events.iter().any(|event| matches!(event, Event::Unpinned { .. })));
    }
    // Till then the foot promises the second no press that does nothing.
    for (late, takes) in [(1, false), (20, false), (33, true)] {
        let mut world = four_reading();
        let at = vec2(3400.0, 4700.0);
        points(&mut world, 1, at);
        points(&mut world, 2, at + vec2(60.0, 0.0));
        let (world, _) = played(world, &format!("#1 fire:1 wait:{late} | #2 wait:{}", late + 1));
        let (said, _) = world.chart_foot(2);
        assert!(said.starts_with("PIN, ") && said.contains("set by diver 1,"), "{said}");
        assert_eq!(said.contains("takes it off"), takes, "{late} steps later: {said}");
        assert!(world.chart_foot(1).0.contains("takes it off"));
        assert_eq!(played(world, "#1 wait:3 | #2 fire:1 wait:2").0.pins.is_empty(), takes, "{late} steps later");
    }
    // Who set it takes it off again at once.
    let mut world = four_reading();
    points(&mut world, 1, vec2(3400.0, 4700.0));
    assert!(played(world, "#1 fire:1 wait:1 fire:1 wait:1").0.pins.is_empty());
}

/// Two who press to take one pin off, at once or as late as a match brings it, both mean
/// it gone: the second sets none there.
#[test]
fn two_who_take_one_pin_off_at_once_have_none() {
    let at = vec2(3400.0, 4700.0);
    let both = || {
        let mut world = four_reading();
        world.set_pin(1, at, PinKind::Danger, &mut Vec::new()).expect("a pin");
        points(&mut world, 1, at);
        points(&mut world, 2, at + vec2(21.0, 0.0));
        world
    };
    for late in [0, 1, 5, 15] {
        let (world, events) = played(both(), &format!("#1 wait:1 fire:1 wait:30 | #2 wait:{} fire:1 wait:3", late + 1));
        assert!(world.pins.is_empty(), "{late} steps later: {:?}", world.pins);
        assert_eq!(events.iter().filter(|event| matches!(event, Event::Unpinned { .. })).count(), 1);
    }
    // A little later, or some way off, or their own: there it is a new one.
    assert_eq!(played(both(), "#1 fire:1 wait:40 | #2 wait:33 fire:1 wait:2").0.pins.len(), 1);
    let mut world = both();
    points(&mut world, 2, at + vec2(400.0, 0.0));
    assert_eq!(played(world, "#1 fire:1 wait:4 | #2 wait:2 fire:1 wait:2").0.pins.len(), 1);
    assert_eq!(played(both(), "#1 fire:1 wait:1 fire:1 wait:1 | #2 wait:4").0.pins.len(), 1);
}

/// Those aboard one thing are seen each by themselves, and hide neither it nor
/// one another.
#[test]
fn the_crew_s_dots_stand_apart_aboard() {
    let world = four_reading();
    let d = seen(&world, 0);
    let mut dots: Vec<(u32, Vec2)> = Vec::new();
    for command in d.commands() {
        if let (Op::Ellipse { center, .. }, Some(tag)) = (&command.op, command.tag)
            && tag.kind == "chart_crew"
            && !dots.iter().any(|(id, _)| *id == tag.id)
        {
            dots.push((tag.id, *center));
        }
    }
    assert_eq!(dots.len(), 4);
    let boat = on_map(world.crafts.home().pos.ground());
    for (n, (_, at)) in dots.iter().enumerate() {
        assert!((*at - boat).length() > 10.0, "it hides the boat");
        assert!(dots[..n].iter().all(|(_, other)| (*at - *other).length() > 6.0), "{dots:?}");
    }
}

#[test]
fn the_chart_is_kept() {
    let mut world = reading(started("deck"));
    world.explored.reveal(vec2(1500.0, 2000.0), 300.0);
    points(&mut world, 1, vec2(4000.0, 4800.0));
    let (world, _) = played(world, "fire:1 wait:1");
    let save = world.save().expect("a save");
    assert!(save.json().len() < 200_000);
    let again = World::load(5, Tuning::default(), &save).expect("it loads");
    assert_eq!(again.explored, world.explored);
    assert_eq!(again.pins, world.pins);
    assert!(again.crew.divers.iter().all(|diver| diver.panel.is_none()));
    // One whose chart is broken gets what the rest of the save tells.
    let mut kept: Kept = save.read().expect("it reads");
    kept.explored = serde_json::from_str("[1, 2, 3]").expect("a list");
    let mended = World::load(5, Tuning::default(), &Save::of(&kept)).expect("it loads");
    assert!(mended.explored.has(START_BOAT.ground()) && !mended.explored.has(vec2(1500.0, 2000.0)));
    check_state(&mended).expect("a good world");
}

/// A crew of v0.8 had a chart of the first crater alone: all of it is kept, and the
/// east is there to be charted.
#[test]
fn a_chart_of_before_the_sea_grew_is_kept() {
    let text = std::fs::read_to_string("tests/saves/v0.8.json").expect("its save");
    let save: Save = serde_json::from_str(&text).expect("a save");
    let list = serde_json::to_string(&save.read::<Kept>().expect("it reads").explored).expect("a list");
    assert_eq!(list.split(',').count(), 288, "it has the squares of the first crater");
    let mut world = World::load(3, Tuning::default(), &save).expect("it loads");
    for (at, charted) in [((1500.0, 2000.0), true), ((5900.0, 5900.0), true), ((3000.0, 5900.0), false), ((7680.0, 4470.0), false)] {
        assert_eq!(world.explored.has(vec2(at.0, at.1)), charted, "{at:?}");
    }
    world.explored.reveal(ATOLL, 200.0);
    let again = World::load(3, Tuning::default(), &world.save().expect("a save")).expect("it loads");
    assert!(again.explored.has(ATOLL) && again.explored == world.explored);
    check_state(&again).expect("a good world");
}

#[test]
fn the_saves_of_old_releases_have_what_the_crew_must_have_seen() {
    for tag in ["v0.1", "v0.4", "v0.8"] {
        let text = std::fs::read_to_string(format!("tests/saves/{tag}.json")).expect("its save");
        let save: Save = serde_json::from_str(&text).expect("a save");
        let world = World::load(3, Tuning::default(), &save).unwrap_or_else(|why| panic!("{tag}: {why}"));
        let seen = &world.explored;
        assert!(seen.has(START_BOAT.ground()), "{tag}");
        assert!(world.crafts.list.iter().all(|craft| seen.has(craft.pos.ground())), "{tag}: a craft");
        assert!(world.crafts.bases.iter().all(|base| seen.has(base.frame.pos.ground())), "{tag}: a base");
        assert!(!world.mining.touched.is_empty(), "{tag}: nothing was cut");
        for node in &world.mining.touched {
            assert!(seen.has(all_spots()[node.spot as usize].pos().ground()), "{tag}: what was cut");
        }
        assert!(seen.share() < 0.6, "{tag}: {}", seen.share());
    }
}

#[test]
fn names_stand_clear_of_one_another_and_come_with_their_zone() {
    let mut world = started("deck");
    let zones: Vec<Zone> = names(&world.explored).into_iter().map(|(zone, _)| zone).collect();
    assert_eq!(zones, [Zone::Reef], "a new crew");
    world.explored.reveal(vec2(EAST / 2.0, SOUTH / 2.0), EAST);
    let all = names(&world.explored);
    // The east has kelp, a graveyard, a wall and caves of its own, each by its name.
    assert_eq!(all.len(), Zone::ALL.len() + 4);
    assert!(Zone::ALL.iter().all(|zone| all.iter().any(|(named, _)| named == zone)));
    let titles: std::collections::BTreeSet<String> = all.iter().map(|(_, lines)| format!("{} {}", lines[0].0, lines[1].0)).collect();
    assert_eq!(titles.len(), all.len());
    let boat = on_map(START_BOAT.ground());
    for (n, (_, lines)) in all.iter().enumerate() {
        for (text, rect) in lines {
            assert!(MAP.contains_rect(*rect), "{text} is off the map");
            assert!(!rect.overlaps(Rect::centered(boat, 14.0, 14.0)), "{text} is on the boat");
            for (other, theirs) in all[..n].iter().flat_map(|(_, lines)| lines) {
                assert!(!rect.overlaps(*theirs), "{text} is on {other}");
            }
        }
    }
    // The hole is a find, told by nothing but having been over it.
    let mut world = started("deck");
    world.explored.reveal(BLUE_HOLE + vec2(200.0, 0.0), 120.0);
    assert!(!names(&world.explored).iter().any(|(zone, _)| *zone == Zone::BlueHole));
    world.explored.reveal(BLUE_HOLE, 120.0);
    assert!(names(&world.explored).iter().any(|(zone, _)| *zone == Zone::BlueHole));
}

/// Where the texts of a chart stand, with what they say as a keyboard's player
/// reads it.
fn texts(world: &World, device: Device) -> Vec<(String, Rect)> {
    let mut d = seen(world, 0);
    name_buttons(&mut d, device);
    let of = |command: &Command| match (&command.op, command.tag) {
        (Op::Text { text, pos, .. }, Some(tag)) if tag.kind == "chart" => Some((text.clone(), Rect::new(pos.x, pos.y, abyss::letters::width(text), 8.0))),
        _ => None,
    };
    d.commands().iter().filter_map(of).collect()
}

#[test]
fn every_line_of_the_page_fits() {
    let mut world = reading(started("deck"));
    let mut longest = (0, String::new());
    let mut all = started("deck").explored;
    all.reveal(vec2(EAST / 2.0, SOUTH / 2.0), EAST);
    world.explored = all;
    for full in [false, true] {
        for n in 0..if full { MOST } else { 1 } {
            let far = vec2(5400.0, 700.0 + n as f32 * 150.0);
            world.set_pin(n as u8 % 8 + 1, far, PinKind::Salvage, &mut Vec::new());
        }
        for y in (2..348).step_by(9) {
            for x in (2..638).step_by(9) {
                world.crew.get_mut(1).chart.cursor = vec2(x as f32, y as f32);
                let (said, _) = world.chart_foot(1);
                assert!(!said.is_empty(), "nothing is said at {x}, {y}");
                if shown_len(&said) > longest.0 {
                    longest = (shown_len(&said), said);
                }
            }
        }
    }
    assert!(longest.0 <= FOOT_LONG, "{longest:?}");
    // The longest names, in the zone with the longest, and as many as there may be.
    let word = |words: &[&str]| (0..words.len()).max_by_key(|n| words[*n].len()).expect("some") as u8;
    for n in 0..12 {
        let kind = if n % 2 == 0 { CraftKind::Grampus } else { CraftKind::Pike };
        let id = world.add_craft(kind, vec3(4900.0, 3900.0, -60.0), 0.0);
        let craft = world.crafts.get_mut(id).expect("it");
        (craft.look.first, craft.look.second) = (word(&look::FIRST), word(&look::SECOND));
    }
    let page = Rect::new(2.0, 1.0, 636.0, 347.0);
    for cursor in [on_map(vec2(5400.0, 700.0)), kind_row(3).center(), vec2(300.0, 330.0)] {
        world.crew.get_mut(1).chart.cursor = cursor;
        for device in [Device::Keyboard, Device::Pad] {
            let texts = texts(&world, device);
            for (n, (text, rect)) in texts.iter().enumerate() {
                assert!(!text.contains('{') && page.contains_rect(*rect), "{text} at {rect:?}");
                for (other, theirs) in &texts[..n] {
                    assert!(!rect.overlaps(*theirs), "{text} is on {other}");
                }
            }
            assert!(texts.iter().any(|(text, _)| text.starts_with('+')), "it says how many it leaves out");
        }
    }
    // What the buttons do.
    let said = hints(&world, 1);
    assert_eq!(BAR.fit(said.clone()).len(), said.len());
    assert!(said.len() >= 4, "{said:?}");
}

#[test]
fn four_at_the_table_are_the_same_twice_and_from_any_frame() {
    let world = four_reading();
    let script = "#1 ~60,-40:3 fire:2 ~-30,9:4 mine:1 wait:1 fire:1 up:30 a:2 wait:9 use:1 left:20 \
                  | #2 left:40 fire:1 wait:3 fire:1 mine:1 down:20 a:1 b:1 up:30 \
                  | #3 ~60,-40:3 fire:2 wait:9 mine:3 right+down:60 fire:1 \
                  | #4 wait:20 up:9 fire:1 wait:4 away:9 #4 wait:30";
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure}");
    }
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
}

#[test]
fn the_page_is_drawn_on_the_gpu_s_frame() {
    let mut world = four_reading();
    for n in 0..MOST {
        world.set_pin(n as u8 % 8 + 1, vec2(1800.0 + n as f32 * 120.0, 4900.0), PinKind::ALL[n % 5], &mut Vec::new());
    }
    for seat in 0..4 {
        let d = seen(&world, seat);
        check_gpu::<World>(&d).unwrap_or_else(|why| panic!("seat {seat}: {why}"));
        assert!(d.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == "chart")));
        assert!(!d.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == "compass")), "no strip over it");
    }
}

#[test]
fn it_shuts_for_one_who_is_carried_off() {
    let world = four_reading();
    let mut cold = world.clone();
    cold.crew.get_mut(1).health = 0;
    let (cold, events) = played(cold, "#1 wait:2 | #2 wait:2");
    assert!(events.iter().any(|event| matches!(event, Event::BlackedOut { member: 1, .. })));
    assert_eq!((page(&cold, 1), page(&cold, 2)), (None, Some(Page::Chart)));
    let (gone, _) = played(world, "#1 wait:4 | #2 away:4");
    assert_eq!((page(&gone, 1), page(&gone, 2)), (Some(Page::Chart), None));
}

/// Nobody steers, strikes or cuts by what they press on the chart.
#[test]
fn the_hands_at_the_chart_do_nothing_else() {
    let world = reading(started("deck"));
    let before = world.crew.get(1).clone();
    let (world, events) = played(world, "up:20 right+a:20 mine:20 ~40,40:5 tablet:1 lamp:1 mark:1 build:1 wait:2");
    let diver = world.crew.get(1);
    assert_eq!(diver.pos.ground(), before.pos.ground());
    assert!((diver.heading - before.heading).abs() < 1e-6 && diver.lamp == before.lamp);
    assert!(!diver.kit.screen.is_open() && world.marks.is_empty());
    assert!(!events.iter().any(|event| matches!(event, Event::Fired { .. } | Event::Marked { .. })));
    // What was held as it opened is no press on it.
    let mut world = started("deck");
    on_deck(&mut world, 1, stand(Does::Chart));
    world.crew.get_mut(1).kit.screen.close();
    let held = Input::NONE.holding(MINE);
    world.step(&held, &mut Vec::new());
    world.step(&held.holding(USE), &mut Vec::new());
    world.step(&held, &mut Vec::new());
    assert!(page(&world, 1) == Some(Page::Chart) && world.crew.get(1).chart.kind == PinKind::Place);
    world.step(&Input::NONE.holding(FIRE), &mut Vec::new());
    assert_eq!(world.pins.len(), 1);
}

/// The picture is of the ground from above: it does not tell where the tunnels
/// run.
#[test]
fn the_picture_hides_what_is_under_rock() {
    let (mut plain, mut d) = (DrawList::new(), DrawList::new());
    plain.sprite("chart", Vec2::ZERO);
    abyss::letters::set(&plain, &mut d);
    let picture = rasterize_at(&d, &Assets::default(), (PICTURE.0 as u32, PICTURE.1 as u32), Overlay::Off);
    let near = |at: Vec2| {
        let pixel = at * (1.0 / UNITS);
        let color = picture.pixel(pixel.x as u32, pixel.y as u32);
        // The band it is, whatever light falls on it: white or dark laid thinly over it.
        let far = |band: Color, over: f32, share: f32| {
            let part = |a: u8, b: u8| (f32::from(a) + (over - f32::from(a)) * share - f32::from(b)).abs();
            part(band.r, color.r) + part(band.g, color.g) + part(band.b, color.b)
        };
        let least = |band: Color| [(0.0, 0.0), (190.0, 0.11), (16.0, 0.17)].into_iter().map(|(over, share)| far(band, over, share)).fold(f32::MAX, f32::min);
        (0..chart::DEPTHS.len()).min_by(|a, b| least(chart::DEPTHS[*a].1).total_cmp(&least(chart::DEPTHS[*b].1))).expect("a band")
    };
    let band = |depth: f32| chart::DEPTHS.iter().position(|(to, _)| depth <= *to as f32 * 8.0).unwrap_or(chart::DEPTHS.len() - 1);
    // Along the throat, under the reef.
    let mut checked = 0;
    for part in 0..=20 {
        let at = vec2(2470.0, 4060.0) + (vec2(2520.0, 3800.0) - vec2(2470.0, 4060.0)) * (part as f32 / 20.0);
        let Some((_, top)) = abyss::seabed::roof(at.x, at.y) else { continue };
        let is = near(at);
        assert!(is.abs_diff(band(-top)) <= 1, "at {at:?}: band {is}, the rock's is {}", band(-top));
        assert!(is + 2 <= band(-floor_height(at.x, at.y)), "at {at:?} it shows the tunnel");
        checked += 1;
    }
    assert!(checked > 10, "{checked}");
}

/// What stands out of the sea is land on the chart, the smallest rock too.
#[test]
fn every_islet_is_drawn_as_land() {
    let (mut plain, mut d) = (DrawList::new(), DrawList::new());
    plain.sprite("chart", Vec2::ZERO);
    abyss::letters::set(&plain, &mut d);
    let (wide, high) = (PICTURE.0 * 4, PICTURE.1 * 4);
    let picture = rasterize_at(&d.scaled(16).unwrap(), &Assets::default(), (wide as u32, high as u32), Overlay::Off);
    // Sand and rock are warm or gray, and all water, deep or shallow, is blue or green.
    let land = |x: usize, y: usize| {
        let color = picture.pixel(x as u32, y as u32);
        color.r > 90 && i32::from(color.g) < i32::from(color.r) + 30
    };
    let dry: Vec<bool> = (0..wide * high).map(|n| ground_height((n % wide) as f32 * UNITS / 4.0, (n / wide) as f32 * UNITS / 4.0) >= 0.0).collect();
    let (mut seen, mut pieces) = (vec![false; dry.len()], 0);
    for start in 0..dry.len() {
        let (mut left, mut piece) = (vec![start], Vec::new());
        while let Some(n) = left.pop() {
            if dry[n] && !std::mem::replace(&mut seen[n], true) {
                piece.push(n);
                let (x, y) = (n % wide, n / wide);
                left.extend([(x > 0).then(|| n - 1), (x + 1 < wide).then_some(n + 1), (y > 0).then(|| n - wide), (y + 1 < high).then_some(n + wide)].into_iter().flatten());
            }
        }
        // One of less than a pixel of the chart is not looked for.
        if piece.len() >= 16 {
            pieces += 1;
            let as_land = piece.iter().filter(|n| land(**n % wide, **n / wide)).count();
            assert!(as_land * 5 > piece.len(), "{as_land} of {} at {:?}", piece.len(), (start % wide / 4, start / wide / 4));
        }
    }
    assert!(pieces > 12, "{pieces}");
}

/// The chart with all of the sea seen is no heavy page: a few hundred shapes, and all of
/// them as sharp as the window.
#[test]
fn a_chart_with_all_of_it_seen_is_light() {
    let mut d = DrawList::new();
    chart::draw_ground(&mut d, MAP.pos(), ("chart", 0));
    assert!((100..600).contains(&d.commands().len()), "{} shapes", d.commands().len());
    assert!(d.scaled(12).is_some());
}

/// Whoever stands near the boat's chart table and looks roughly at it reads it by
/// `use`, from any side of it that one can stand at.
#[test]
fn the_boats_chart_is_read_from_anywhere_near_it() {
    let table = vec2(9.5, -12.0);
    let mut tried = 0;
    for (x, y) in (2..30).flat_map(|x| (-12..14).map(move |y| (x as f32, y as f32))) {
        let (feet, off) = (vec3(x, y, DECK), table - vec2(x, y));
        let world = started("deck");
        let figure = abyss::crew::FIGURE;
        let free = !boat::BLOCKS.iter().any(|b| {
            let near = |at: f32, least: f32, most: f32| at > least - figure.radius && at < most + figure.radius;
            near(x, b.min.x, b.max.x) && near(y, b.min.y, b.max.y) && b.max.z > DECK + 5.0 && b.min.z < DECK + figure.high
        });
        if !free || off.length() > 13.0 {
            continue;
        }
        for aside in [-0.6, 0.0, 0.6] {
            let mut world = world.clone();
            on_deck(&mut world, 1, feet);
            world.crew.get_mut(1).heading = trig::atan2(off.y, off.x) + aside;
            assert!(matches!(world.prompt(1), Some(Prompt::Chart { .. })), "at ({x}, {y}), {aside} aside: {:?}", world.prompt(1));
            tried += 1;
        }
    }
    assert!(tried > 200, "{tried} ways to look at it");
}

/// The wheel and the way to it keep `use` for who looks at them.
#[test]
fn the_chart_takes_use_from_nothing_beside_it() {
    let at = |x: f32, y: f32, heading: f32| {
        let mut world = started("deck");
        on_deck(&mut world, 1, vec3(x, y, DECK));
        world.crew.get_mut(1).heading = heading;
        world.prompt(1)
    };
    for heading in [-0.6, 0.0, 0.6] {
        for x in 24..33 {
            for y in [-5.0, 0.0, 5.0] {
                assert!(matches!(at(x as f32, y, heading), Some(Prompt::Helm { .. })), "at ({x}, {y})");
            }
        }
    }
    // On the way in, before the table and past it, nothing is offered.
    for x in [-1.0, 1.0, 2.0, 17.0, 19.0] {
        assert_eq!(at(x, 0.0, 0.0), None, "at {x} on the way in");
    }
}
