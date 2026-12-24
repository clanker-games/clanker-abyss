//! Shared worlds outlive a release: the hub keeps the tuning a world was made
//! with, and a build that cannot read it does not open the world.
//! `tests/tunings/` has the `tuning.toml` of each release.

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
