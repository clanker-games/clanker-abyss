//! Shared worlds outlive a release: the hub keeps the tuning a world was made
//! with, and a build that cannot read it does not open the world.
//! `tests/tunings/` has the `tuning.toml` of each release, and `tests/saves/`
//! what the first and the last before v0.5 saved for a crew that had a PIKE, a
//! base and a GRAMPUS, as [`Save`] writes it: `tests/whole_game.rs` played there.

use abyss::{Tuning, World};
use engine::prelude::*;

fn of_release(tag: &str) -> String {
    let path = format!("tests/tunings/{tag}.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("{path}: {error}. Before {tag} is tagged, copy tuning.toml there.")
    })
}

#[test]
fn a_world_made_in_any_release_can_still_be_read() {
    let notes = std::fs::read_to_string("NOTES.md").expect("the notes");
    let tags: Vec<_> = notes.lines().filter_map(|line| line.strip_prefix("# v")).map(|line| line.split(' ').next().unwrap()).collect();
    assert!(tags.len() >= 3, "{tags:?}");
    for tag in tags {
        if let Err(error) = parse_tuning::<Tuning>(&of_release(&format!("v{tag}"))) {
            panic!("a shared world made in v{tag} no longer opens: {error:?}. Give what is new a serde default.");
        }
    }
}

/// What a world lacks is today's, and what it has stays its own.
#[test]
fn what_an_old_world_lacks_is_as_it_is_today() {
    let (old, now) = (parse_tuning::<Tuning>(&of_release("v0.1")).expect("v0.1's tuning"), Tuning::default());
    assert_eq!(old.lamps, now.lamps);
    assert_eq!((&old.water.dark, &old.water.rooms), (&now.water.dark, &now.water.rooms));
    let light = |of: &Tuning| [of.water.net, of.water.net_size, of.water.shafts, of.water.shafts_size, of.water.light_deep, of.water.light_far];
    assert_eq!(light(&old), light(&now));
    assert_eq!((old.diver.waddle, old.diver.wade), (now.diver.waddle, now.diver.wade));
    assert_eq!((old.water.shadow_reach, now.water.shadow_reach), (80.0, 420.0));
}

/// A world of an older release is played by today's numbers, and one of today's
/// keeps its own.
#[test]
fn an_old_world_plays_by_todays_numbers() {
    let now = Tuning::default();
    let save = World::new(1, now.clone()).save().expect("a save");
    for tag in ["v0.1", "v0.2", "v0.3", "v0.4"] {
        let old = parse_tuning::<Tuning>(&of_release(tag)).expect("its tuning");
        assert!(old.life.lancer.speed > now.life.lancer.speed);
        assert_eq!(World::load(1, old, &save).expect("it opens").tuning, now, "{tag}");
    }
    let mut own = now.clone();
    own.life.lancer.speed = 7.0;
    assert_eq!(World::load(1, own.clone(), &save).expect("it opens").tuning, own);
}

/// A crew of v0.1 and one of v0.4 come back to all they had, and play on.
#[test]
fn the_saves_of_old_releases_open_and_are_played_on() {
    for tag in ["v0.1", "v0.4"] {
        let text = std::fs::read_to_string(format!("tests/saves/{tag}.json")).expect("its save");
        let save: Save = serde_json::from_str(&text).expect("a save");
        let old = parse_tuning::<Tuning>(&of_release(tag)).expect("its tuning");
        let world = World::load(3, old, &save).unwrap_or_else(|why| panic!("{tag}: {why}"));
        // All that was in it is in the next save too, beside what is new since.
        let value = |save: &Save| serde_json::from_str::<serde_json::Value>(save.json()).expect("JSON");
        holds(tag, &value(&save), &value(&world.save().expect("a save")));
        for node in &world.mining.touched {
            let spot = &abyss::seabed::all_spots()[node.spot as usize];
            assert!(spot.stands.gives().is_some(), "{tag}: there is nothing to cut at {}", node.spot);
        }
        let script = "#1 up:90 use:1 up~9,2:200 mine:60 | #2 left:80 up+a:200 | #3 right~4,0:90 fire:9 up+b:150 | #4 down:200 use:1 up:90";
        let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a script"));
        if let Err(failure) = check_per_step(&run) {
            panic!("{tag}: {failure}");
        }
    }
}

/// Whether all of `old` is in `new`, which may have more fields.
fn holds(place: &str, old: &serde_json::Value, new: &serde_json::Value) {
    use serde_json::Value;
    match (old, new) {
        (Value::Object(old), Value::Object(new)) => {
            for (key, value) in old {
                holds(&format!("{place}.{key}"), value, new.get(key).unwrap_or(&Value::Null));
            }
        }
        (Value::Array(old), Value::Array(new)) if old.len() == new.len() => {
            for (n, (old, new)) in old.iter().zip(new).enumerate() {
                holds(&format!("{place}.{n}"), old, new);
            }
        }
        _ => assert_eq!(old, new, "{place}"),
    }
}
