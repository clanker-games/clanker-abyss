//! Shared worlds outlive a release: the hub keeps the tuning a world was made
//! with, and a build that cannot read it does not open the world.
//! `tests/tunings/` has the `tuning.toml` of each release, and `tests/saves/`
//! what the first and the last before v0.5 saved for a crew that had a PIKE, a
//! base and a GRAMPUS, as [`Save`] writes it: `tests/whole_game.rs` played there.
//! That of v0.8 is v0.4's, opened there, charted farther and saved again. Those of
//! v0.9 are two: `v0.9.json` has a MARLIN with a diver at each of the side guns she had
//! then, and a GURNARD, both fitted, and `v0.9-base.json` is its start `rig`, a base with
//! turbines, sentries and a drill rig on its cells.

use abyss::crew::At;
use abyss::supply::contracts::ContractId;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::{Tuning, World};
use engine::prelude::*;

use crate::pilot;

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
    assert_eq!(old.water.soft, now.water.soft);
    assert_eq!((old.diver.waddle, old.diver.wade), (now.diver.waddle, now.diver.wade));
    assert_eq!((old.water.shadow_reach, now.water.shadow_reach), (80.0, 420.0));
}

/// A world of an older release is played by today's numbers, and one of today's
/// keeps its own.
#[test]
fn an_old_world_plays_by_todays_numbers() {
    let now = Tuning::default();
    let save = World::new(1, now.clone()).save().expect("a save");
    for tag in ["v0.1", "v0.2", "v0.3", "v0.4", "v0.5", "v0.6"] {
        let old = parse_tuning::<Tuning>(&of_release(tag)).expect("its tuning");
        assert!(old.edition < now.edition && old.supply.drop.near < now.supply.drop.near, "{tag}");
        assert!(old.edition >= 5 || old.life.lancer.speed > now.life.lancer.speed, "{tag}");
        assert_eq!(World::load(1, old, &save).expect("it opens").tuning, now, "{tag}");
    }
    // Torpedoes do more since v0.8, in its worlds too.
    for tag in ["v0.7", "v0.8"] {
        let old = parse_tuning::<Tuning>(&of_release(tag)).expect("its tuning");
        assert!(old.edition < now.edition && old.torpedo.damage < now.torpedo.damage, "{tag}");
        assert_eq!(World::load(1, old, &save).expect("it opens").tuning, now, "{tag}");
    }
    let mut own = now.clone();
    own.life.lancer.speed = 7.0;
    assert_eq!(World::load(1, own.clone(), &save).expect("it opens").tuning, own);
}

/// Crews of v0.1, v0.4, v0.8 and v0.9 come back to all they had, and play on.
#[test]
fn the_saves_of_old_releases_open_and_are_played_on() {
    for name in ["v0.1", "v0.4", "v0.8", "v0.9", "v0.9-base"] {
        let tag = name.split('-').next().expect("a tag");
        let text = std::fs::read_to_string(format!("tests/saves/{name}.json")).expect("its save");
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

/// The boat has grown since v0.6, and one that lay with her stern by a rock then would
/// lie in it now, with no way to free her: she is put where she floats, and sails.
#[test]
fn a_boat_of_an_old_release_that_lies_in_a_rock_now_is_put_beside_it() {
    let lay = [((4512.2095, 4971.4834), -1.704_996_5), ((4512.913, 4967.6206), -1.958_290_5), ((1932.4365, 3737.2554), 0.019_984_96)];
    for ((x, y), heading) in lay {
        let mut world = World::new(1, Tuning { start: "boat".into(), ..Tuning::default() });
        let place = vec3(x, y, 0.0);
        let boat = &mut world.crafts.list[0];
        (boat.pos, boat.heading) = (place, heading);
        assert!(world.boat_aground());
        let mut world = World::load(1, Tuning::default(), &world.save().expect("a save")).expect("it opens");
        let boat = world.crafts.home();
        assert!(!world.boat_aground() && (boat.pos - place).length() < 80.0, "from {place:?} to {:?}", boat.pos);
        // Opened again she lies where she lay.
        let again = World::load(1, Tuning::default(), &world.save().expect("a save")).expect("it opens");
        assert_eq!((again.crafts.home().pos, again.crafts.home().heading), (boat.pos, boat.heading));
        world.step(&Input::NONE, &mut Vec::new());
        let craft = world.crafts.home().id;
        world.crew.get_mut(1).at = At::Helm { craft };
        let from = world.crafts.home().pos.ground();
        let to = pilot::open_near(from).expect("open water");
        let there = (0..60 * 120).any(|_| {
            let input = pilot::steer(&world, to);
            world.step(&input, &mut Vec::new());
            (world.crafts.home().pos.ground() - to).length() < 70.0
        });
        assert!(there, "from {place:?} she is held at {:?}", world.crafts.home().pos);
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
        // The rig stands in every world since v0.10, last in the list.
        (Value::Array(old), Value::Array(new)) if place.ends_with(".crafts") && old.len() + 1 == new.len() => {
            assert_eq!(new[old.len()].get("kind"), Some(&Value::from("rig")), "{place}");
            for (n, (old, new)) in old.iter().zip(new).enumerate() {
                holds(&format!("{place}.{n}"), old, new);
            }
        }
        // The chart grew with the sea, and a craft may have more slots than it had: they
        // come at the end, empty.
        (Value::Array(old), Value::Array(new)) if old.len() == new.len() || (place.ends_with(".explored") || place.ends_with(".slots")) && old.len() < new.len() => {
            assert!(place.ends_with(".explored") || new[old.len()..].iter().all(Value::is_null), "{place}");
            for (n, (old, new)) in old.iter().zip(new).enumerate() {
                holds(&format!("{place}.{n}"), old, new);
            }
        }
        _ => assert_eq!(old, new, "{place}"),
    }
}

/// Heavy keel asked for alloy, cells, plate and glass till v0.8, and asks for parts made
/// at a base now: what a crew had sent up for it is in their stores again. What they had
/// bought of gear is a pattern orbit has. A crew that could order the GRAMPUS still can.
#[test]
fn a_crew_of_v0_8_loses_nothing_by_the_way_to_the_grampus_having_changed() {
    let old = |met: usize, given: &[(Good, u32)]| {
        let mut world = World::new(1, Tuning { start: "boat".into(), ..Tuning::default() });
        world.supply.contracts.met.extend(ContractId::all().take(met));
        if !given.is_empty() {
            world.supply.contracts.given.insert(ContractId::HeavyKeel, Stock::of(given));
        }
        world.supply.stores.add(Good::ThermalSuit, 1);
        // As a release before the patterns wrote it.
        let save = world.save().expect("a save");
        let mut value: serde_json::Value = serde_json::from_str(save.json()).expect("JSON");
        let state = value.get_mut("supply").and_then(|supply| supply.as_object_mut()).expect("the supply of a save");
        state.remove("patterns");
        let save: Save = serde_json::from_value(value).expect("a save");
        World::load(1, Tuning::default(), &save).expect("it opens")
    };
    let heavy = ContractId::all().position(|id| id == ContractId::HeavyKeel).expect("it is in the list");
    let world = old(heavy, &[(Good::Alloy, 5), (Good::Glass, 3)]);
    assert_eq!((world.supply.stores.count(Good::Alloy), world.supply.stores.count(Good::Glass)), (5, 3));
    assert_eq!(world.supply.contracts.given(ContractId::HeavyKeel, Good::Alloy), 0);
    assert!(world.supply.has_pattern(Good::ThermalSuit) && !world.supply.has_pattern(Good::AbyssalSuit));
    assert!(!world.supply.sells(Good::Grampus));
    assert!(old(heavy + 1, &[]).supply.sells(Good::Grampus));
}
