//! What a step leaves behind it that only shows, `src/stirs.rs` and `src/puffs.rs`: the
//! flinch, the blood, the body that sinks, silt and bubbles; and that none of it is in
//! the state.

use abyss::life::Kind;
use abyss::ways::facing;
use abyss::{Tuning, World};
use engine::prelude::*;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn played(world: World, script: &str) -> World {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a script"));
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

/// A PIKE in open water with one creature ahead of it.
fn with_one(kind: Kind) -> (World, u32) {
    let mut world = started("fight");
    world.life.creatures.clear();
    let craft = world.crafts.get(world.crew.get(1).helm().expect("at a helm")).expect("its PIKE");
    let at = craft.pos + facing(craft.heading, 0.0) * 90.0;
    let World { life, ids, tuning, .. } = &mut world;
    let id = life.loose(ids, &tuning.life, kind, at);
    (played(world, "wait:2"), id)
}

fn kill(world: &mut World, id: u32) {
    world.life.creatures.iter_mut().find(|one| one.id == id).expect("it lives").hp = 0;
    world.life.bury();
}

/// How many commands of a kind are in the picture of seat 0.
fn shown(world: &World, kind: &str) -> usize {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == kind)).count()
}

#[test]
fn one_that_is_hit_flinches_and_bleeds() {
    let (mut world, id) = with_one(Kind::Lancer);
    assert_eq!((shown(&world, "puff"), shown(&world, "hit")), (0, 0));
    world.life.creatures[0].hp -= 1;
    let world = played(world, "wait:4");
    assert!(shown(&world, "puff") >= 6, "{} layers of blood", shown(&world, "puff"));
    assert_eq!(shown(&world, "hit"), 1, "a flash on it");
    assert!(world.life.creatures.iter().any(|one| one.id == id));
    let world = played(world, "wait:20");
    assert_eq!(shown(&world, "hit"), 0, "and soon over");
    assert_eq!(shown(&world, "body"), 0, "it lives");
}

#[test]
fn one_that_is_killed_leaves_a_body_for_a_while() {
    for kind in [Kind::Snapper, Kind::Coiler, Kind::Jelly, Kind::GreatShark, Kind::Squid, Kind::Warden] {
        let (mut world, id) = with_one(kind);
        let alive = shown(&world, "body");
        kill(&mut world, id);
        let world = played(world, "wait:30");
        assert_eq!(alive, 0, "{kind:?}");
        assert!(world.life.creatures.iter().all(|one| one.id != id), "{kind:?} is out of the state at once");
        assert!(shown(&world, "body") > 0, "{kind:?} leaves a body");
        assert_eq!(shown(&played(world, "wait:1700"), "body"), 0, "{kind:?} is gone in the end");
    }
}

/// One that falls asleep out of sight, or is taken away, is no kill.
#[test]
fn one_that_only_goes_leaves_nothing() {
    let (mut world, _) = with_one(Kind::Snapper);
    world.life.creatures.clear();
    let world = played(world, "wait:4");
    assert_eq!((shown(&world, "body"), shown(&world, "puff")), (0, 0));
}

/// A match that makes steps again, with a friend's shot in them that came late, has the
/// body though it first stepped without the kill; and one that lives after all has none.
#[test]
fn a_kill_that_is_told_late_shows_and_one_taken_back_does_not() {
    let (world, id) = with_one(Kind::Snapper);
    let first = played(world.clone(), "wait:6");
    assert_eq!(shown(&first, "body"), 0);
    let mut again = world.clone();
    kill(&mut again, id);
    let again = played(again, "wait:8");
    assert!(shown(&again, "body") > 0, "told late");

    let (world, id) = with_one(Kind::Snapper);
    let mut first = world.clone();
    kill(&mut first, id);
    assert!(shown(&played(first, "wait:4"), "body") > 0);
    assert_eq!(shown(&played(world, "wait:8"), "body"), 0, "taken back");
}

#[test]
fn silt_is_stirred_by_what_goes_low_and_by_nothing_else() {
    let walks = played(started("walker"), "up:90");
    assert!(shown(&walks, "puff") > 0, "a walking suit's steps");
    let mut still = started("walker");
    still.life.creatures.clear();
    assert_eq!(shown(&played(still, "wait:90"), "puff"), 0, "one that stands stirs none");
}

#[test]
fn one_who_jumps_in_takes_bubbles_down() {
    let wet = played(started("deck"), "right:60 right+a:1 right:75");
    let breath = wet.bubbles.len();
    assert!(shown(&wet, "bubble") > breath + 12, "{} bubbles, {breath} of them breath", shown(&wet, "bubble"));
}

/// The same run has the same state whether anything was drawn or not, and a copy made
/// from a snapshot, which has none of this, goes on the same.
#[test]
fn none_of_it_is_in_the_state() {
    let (mut world, id) = with_one(Kind::Snapper);
    kill(&mut world, id);
    let world = played(world, "wait:10");
    let text = serde_json::to_string(&world).expect("a snapshot");
    let fields: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert!(fields.get("life").is_some() && fields.get("stirs").is_none());
    let bare: World = serde_json::from_str(&text).expect("the same world");
    assert_eq!(shown(&bare, "body"), 0);
    assert_eq!(played(bare, "up+fire:60"), played(world, "up+fire:60"));
}

/// Light adds up along a line of sight, up to all there is of it: where shafts are so
/// thin that a level line through the shallows meets too many, nearly all of the water is
/// at the most, and what is not shows as dark stains.
#[test]
fn the_shafts_of_sun_do_not_fill_the_shallows() {
    let water = Tuning::default().water;
    assert!(water.light_far / water.shafts_size < 14.0, "{} units of shafts {} wide", water.light_far, water.shafts_size);
}
