//! The game as a whole: its assets, its files that are written from code, and
//! that a run is the same every time and from any frame.

use std::path::Path;

use abyss::seabed::{caves_mesh, sea_land};
use abyss::surface::surface_mesh;
use abyss::wreck::wreck_mesh;
use abyss::{Tuning, World};
use engine::assets::check_folder;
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
    for (name, file, text) in [
        ("sea.land", include_str!("../assets/sea.land"), sea_land()),
        ("caves.mesh", include_str!("../assets/caves.mesh"), caves_mesh()),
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

#[test]
fn every_start_passes_the_checks_of_a_step() {
    for start in ["dock", "ore", "slope", "trench", "hunt"] {
        let world = started(start);
        if let Err(problem) = check_state(&world) {
            panic!("start = {start}: {problem}");
        }
    }
}

#[test]
fn the_sub_shows_at_every_start() {
    for start in ["dock", "ore", "slope", "trench"] {
        let world = started(start);
        let seen = seen(&world);
        let sub = seen.tag("sub", 0).unwrap_or_else(|| panic!("start = {start}: no sub drawn"));
        assert!(
            sub.share() > 0.6 && sub.off == 0.0,
            "start = {start}: {} of the sub shows, {} of it off the canvas",
            sub.share(),
            sub.off
        );
    }
}

#[test]
fn a_run_with_mining_torpedoes_and_a_hunter_is_the_same_twice_and_from_any_frame() {
    let tuning = Tuning {
        start: "hunt".into(),
        ..Tuning::default()
    };
    let script = "mine:90 ~40,-6:20 fire:30 up+fire:60 ~-300,10:3 up+a:60 mine+left:40";
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::<World>::new(7, tuning, script);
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
fn the_hint_bar_names_the_laser_s_use_by_what_is_ahead() {
    let at_dock = started("dock");
    let line = abyss::hud::BAR.line(&abyss::hud::hints(&at_dock), Device::Keyboard);
    assert!(line.contains("laser, at ore"), "at the dock: {line}");
    let at_ore = started("ore");
    let line = abyss::hud::BAR.line(&abyss::hud::hints(&at_ore), Device::Keyboard);
    assert!(line.contains("cut ore"), "at a node: {line}");
}
