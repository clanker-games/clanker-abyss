//! The game's `[dependencies]` are exactly `engine` and `serde`, so game code cannot
//! call another RNG, open a window or play a sound. The rule is the engine's,
//! `engine::manifest::check_dependencies`. Dev-dependencies are not limited.

use engine::manifest::check_dependencies;

#[test]
fn the_game_depends_on_engine_and_serde_and_nothing_else() {
    if let Err(problems) = check_dependencies(include_str!("../Cargo.toml")) {
        panic!("Cargo.toml: {problems}. Game code uses the engine's types and no other crate.");
    }
}

/// `Cargo.toml` makes the files of `tests/` one program, so a file that `tests/main.rs`
/// does not name would never run, and nothing would say so.
#[test]
fn every_file_of_tests_is_in_main() {
    let main = include_str!("main.rs");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    for entry in std::fs::read_dir(folder).expect("the tests folder") {
        let path = entry.expect("a file").path();
        let name = path.file_stem().and_then(|name| name.to_str()).expect("a name");
        let module = path.extension().is_some_and(|kind| kind == "rs") || path.join("mod.rs").exists();
        let line = format!("mod {name};");
        assert!(!module || name == "main" || main.lines().any(|had| had == line), "tests/{name} never runs: add `{line}` to tests/main.rs");
    }
}
