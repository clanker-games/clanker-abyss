//! The game as a whole: its assets, its files that are written from code, and
//! that a run is the same every time and from any frame.

use std::path::Path;

use abyss::crew::At;
use abyss::ground::floor_mesh;
use abyss::pins::{MOST, PinKind};
use abyss::seabed::{floor_files, floor_height};
use abyss::surface::surface_mesh;
use abyss::wreck::wreck_mesh;
use abyss::{Event, Tuning, World};
use engine::assets::{Assets, check_folder};
use engine::parts::check_gpu;
use engine::prelude::*;
use engine::seen;

fn started(start: &str) -> World {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    World::new(1, tuning)
}

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn the_sea_s_files_are_what_its_shape_gives() {
    let floor = floor_files();
    for (name, file, text) in [
        ("baked.txt", include_str!("../assets/baked.txt"), floor.baked),
        ("floor.mesh", include_str!("../assets/floor.mesh"), floor_mesh()),
        ("sea.land", include_str!("../assets/sea.land"), floor.land),
        ("caves.mesh", include_str!("../assets/caves.mesh"), floor.caves),
        ("trim.mesh", include_str!("../assets/trim.mesh"), floor.trim),
        ("rim.mesh", include_str!("../assets/rim.mesh"), abyss::rim::rim_mesh()),
        ("surface.mesh", include_str!("../assets/surface.mesh"), surface_mesh()),
        ("ship.mesh", include_str!("../assets/ship.mesh"), wreck_mesh()),
    ] {
        assert!(
            file.replace("\r\n", "\n") == text,
            "assets/{name} is not what abyss::seabed gives: \
             run `cargo run -q --release --example seabed`"
        );
    }
}

/// The picture of the chart is what the shape of the sea gives, to the pixel.
#[test]
fn the_chart_s_picture_is_what_the_sea_s_shape_gives() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let sprite = assets.sprite("chart").expect("the chart");
    let picture = abyss::chart::picture();
    let (side, down) = abyss::chart::PICTURE;
    let wrong = (0..side * down).filter(|n| sprite.pixel(0, (n % side) as u32, (n / side) as u32) != picture[*n]).count();
    assert_eq!(wrong, 0, "run `cargo run -q --release --example seabed`");
}

#[test]
fn every_start_passes_the_checks_of_a_step() {
    for start in ["platform", "boat", "deck", "shop", "dive", "dusk", "deep", "jetski", "sub", "davit", "lantern", "ore", "slope", "trench", "hunt", "afloat", "shore", "suits", "fitted", "fight", "ring", "marlin", "fishing", "giant", "ball", "launcher", "extract", "rig", "siege", "squid", "sharks", "walker", "uplink", "float", "shaft", "outpost", "gunner", "mender", "boat night", "dive night", "afloat night"] {
        let world = started(start);
        if let Err(problem) = check_state(&world) {
            panic!("start = {start}: {problem}");
        }
    }
}

#[test]
fn what_a_player_is_shows_at_every_start() {
    for (start, kind, least) in [
        ("deck", "diver", 0.6),
        ("dive", "diver", 0.6),
        ("ore", "sub", 0.6),
        ("slope", "sub", 0.6),
        ("trench", "sub", 0.6),
        ("afloat", "sub", 0.6),
    ] {
        let world = started(start);
        let id = match kind {
            "diver" => 1,
            _ => world.crew.get(1).helm().expect("at the helm of a sub"),
        };
        let seen = seen(&world);
        let mine = (seen.tag(kind, id)).unwrap_or_else(|| panic!("start = {start}: no {kind} drawn"));
        assert!(
            mine.share() > least && mine.off < 0.05,
            "start = {start}: {} of the {kind} shows, {} of it off the canvas",
            mine.share(),
            mine.off
        );
    }
}

/// A run of four that does most of what there is to do: dives, cuts, darts, a
/// sub with torpedoes and a hunter, the boat driven, a member who leaves and
/// one who comes in their seat.
fn busy() -> Run<World> {
    let tuning = Tuning {
        start: "hunt".into(),
        ..Tuning::default()
    };
    let script = "#1 mine:60 ~40,-6:10 fire:30 up+fire:40 ~-300,10:3 up+a:30 mine+left:40 \
                  | #2 up:20 up+a:30 use:1 up:60 fire:50 b:40 \
                  | #3 ~520,0 up:70 use wait:2 up+right:90 use up+a:40 \
                  | #4 left:60 away:20 #6 right+a:60 ~200,0 up:80";
    let script = Script::parse_for::<World>(script).expect("a valid script");
    Run::<World>::new(7, tuning, script)
}

#[test]
fn a_busy_run_of_four_is_the_same_twice() {
    if let Err(divergence) = check_determinism(&busy()) {
        panic!("{divergence}");
    }
}

#[test]
fn a_busy_run_of_four_goes_on_from_any_frame() {
    if let Err(failure) = check_restore(&busy()) {
        panic!("{failure}");
    }
}

#[test]
fn a_busy_run_of_four_passes_the_check_of_every_step() {
    if let Err(failure) = check_per_step(&busy()) {
        panic!("{failure}");
    }
}

/// The same run of four in a world with as many pins as there may be, whose pins,
/// kept and drawn from step to step, change nothing of it.
#[test]
fn a_busy_run_with_pins_is_the_same_twice_and_from_any_frame() {
    let plain = busy();
    let mut world = started("hunt");
    let boat = world.crafts.home().pos.ground();
    for n in 0..MOST {
        let at = boat + vec2((n % 6) as f32 * 150.0, (n / 6) as f32 * 150.0);
        world.set_pin(n as u8 % 8 + 1, at, PinKind::ALL[n % 5], &mut Vec::new()).expect("a pin");
    }
    let run = Run::from_state(world, 0, plain.script.clone());
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure}");
    }
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure}");
    }
    let mut runner = run.runner();
    runner.run_to(run.end());
    assert_eq!(runner.state().pins.len(), MOST);
    let bytes = Save::of(runner.state()).json().len();
    assert!(bytes < 200_000, "the state is {bytes} bytes of JSON");
}

/// Two divers far apart among the deep's creatures, in the kiln's vents and in
/// the trench, hunted all the while.
fn hunted() -> Run<World> {
    let both = Script::parse_for::<World>("#1 wait:2 | #2 wait:2").expect("a valid script");
    let run = Run::from_state(started("trench"), 0, both);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let mut world = runner.into_state();
    world.tuning.supply.gear.air[0] = 1666.0;
    let trench = world.body(1);
    let vents = vec3(1400.0, 1900.0, floor_height(1400.0, 1900.0) + 60.0);
    let diver = world.crew.get_mut(2);
    (diver.at, diver.pos) = (At::Water, vents);
    let tuning = world.tuning.life.clone();
    world.life.tend_now(&[trench, vents], &tuning, 0, &mut world.ids);
    world.life.alert(trench, 700.0);
    world.life.alert(vents, 700.0);
    let script = "#1 up:120 ~60,0:9 mine:90 left:60 fire:20 up:100 \
                  | #2 up:60 ~-90,0:6 left+a:90 fire:60 b+right:90 up:100";
    Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"))
}

#[test]
fn a_hunt_in_the_deep_is_the_same_twice_and_from_any_frame() {
    let run = hunted();
    let mut runner = run.runner();
    runner.run_to(run.end());
    let life = &runner.state().life;
    let bites = (runner.events().iter()).filter(|e| matches!(e.event, Event::Bitten { .. })).count();
    println!("{} awake, {} hunting, {bites} bites, {} embers", life.creatures.len(), life.hunters(), life.embers.len());
    assert!(life.creatures.len() > 20 && bites > 0);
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

/// A step is made again up to twelve times a frame in a match, and the world
/// is copied for each: the state stays small.
#[test]
fn the_state_is_small_enough_to_roll_back() {
    let run = busy();
    let mut runner = run.runner();
    runner.run_to(run.end());
    let bytes = Save::of(runner.state()).json().len();
    assert!(bytes < 200_000, "the state is {bytes} bytes of JSON");
}

#[test]
fn the_screen_names_what_the_buttons_do_where_the_diver_is() {
    let line = |start: &str| {
        let world = started(start);
        abyss::hud::BAR.line(&abyss::hud::hints(&world, 1), Device::Keyboard)
    };
    assert!(line("deck").contains("jump"), "on deck: {}", line("deck"));
    assert!(line("dive").contains("rise"), "in the water: {}", line("dive"));
    // The words in the row of a button, right after it.
    let beside = |start: &str, mark: &str| -> Option<String> {
        let mut list = DrawList::new();
        started(start).draw_lines(0, &mut list);
        let mut commands = list.commands().iter();
        let at = commands.find_map(|command| match &command.op {
            Op::Button { pos, text, .. } if text == mark => Some(*pos),
            _ => None,
        })?;
        (list.commands().iter()).find_map(|command| match &command.op {
            Op::Text { pos, text, .. } if pos.y == at.y && (3.0..6.0).contains(&(pos.x - at.x - abyss::letters::room(mark) / 2.0)) => Some(text.clone()),
            _ => None,
        })
    };
    assert_eq!(beside("dive", "{mine}").as_deref(), Some("Hand pick"));
    assert_eq!(beside("dive", "{fire}").as_deref(), Some("Dive knife"));
    assert_eq!(beside("ore", "{fire}").as_deref(), Some("TORPEDOES"));
}

#[test]
fn every_frame_is_drawn_on_the_gpu_over_the_water_under_it_and_in_rooms() {
    let boat = "wait:20 ~105,0:10 up:100 up:200 a:60 tablet wait:20 tablet";
    let starts = [
        ("boat", boat),
        ("shop", "wait:20 tablet wait:30"),
        ("dive", "mine:60 ~40,-6:20 fire:30 up:60"),
        ("dusk", "up:60"),
        ("deep", "up:60 lamp up:30"),
        ("sub", "up:60"),
        // Down from the crane with her pilot, into the water and up to the crane again.
        ("davit", "wait:10 use wait:200 b:30 a:90 use wait:60"),
        ("ore", "mine:60"),
        ("slope", "up+fire:60"),
        ("trench", "lamp up:60 ping up:30"),
        ("hunt", "mine:120 fire:30"),
        // Down through the skin of the water and up again.
        ("afloat", "up:40 b:60 mine:10 a:90 up+fire:60"),
        ("grampus", "up:120 ~200,0:4 up:60"),
        ("base", "up:120 ~200,0:4 up:60"),
        ("suits", "wait:10 use wait:30 a wait:70 use wait:20 ~200,0:4 up:40"),
        ("fitted", "up:20 boost up:60 wait:60 boost:2 fire:20"),
    ];
    for (start, script) in starts {
        let tuning = Tuning { start: start.into(), ..Tuning::default() };
        let script = Script::parse_for::<World>(script).expect("a valid script");
        let run = Run::<World>::new(1, tuning, script);
        let mut runner = run.runner();
        for frame in (0..run.end()).step_by(10).chain([run.end()]) {
            runner.run_to(frame);
            let mut list = DrawList::new();
            runner.state().draw(&mut list);
            if let Err(why) = check_gpu::<World>(&list) {
                panic!("start = {start}, frame {frame}: {why}");
            }
        }
    }
}
