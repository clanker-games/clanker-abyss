//! What a step leaves behind it that only shows, `src/stirs.rs` and `src/puffs.rs`: the
//! flinch, the blood, the body that sinks, silt and bubbles; and that none of it is in
//! the state.

use abyss::arms::Burst;
use abyss::craft::CraftKind;
use abyss::crew::At;
use abyss::life::Kind;
use abyss::seabed::floor_height;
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

/// How many parts of a creature that have no light of their own are bright.
fn bright(world: &World, id: u32) -> usize {
    parts(world, |tag| tag.id == id && tag.kind != "body" && tag.kind != "puff")
        .filter(|(name, shine, _)| abyss::pieces::light(name).is_none() && shine.is_some_and(|shine| shine > 0.0))
        .count()
}

/// The solids of the picture with such a tag: the name, how it shines and how much it hides.
fn parts(world: &World, is: impl Fn(Tag) -> bool) -> impl Iterator<Item = (String, Option<f32>, Option<f32>)> {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.check_scenes().unwrap_or_else(|why| panic!("{why}"));
    let found: Vec<_> = (d.commands().iter())
        .filter(|command| command.tag.is_some_and(&is))
        .filter_map(|command| match &command.op {
            Op::Solid { name, dress, .. } => Some((name.to_string(), dress.shine, dress.glass)),
            _ => None,
        })
        .collect();
    found.into_iter()
}

#[test]
fn one_that_is_hit_flinches_and_bleeds() {
    let (mut world, id) = with_one(Kind::Lancer);
    assert_eq!((shown(&world, "puff"), bright(&world, id)), (0, 0));
    world.life.creatures[0].hp -= 1;
    let world = played(world, "wait:4");
    assert!(shown(&world, "puff") >= 6, "{} layers of blood", shown(&world, "puff"));
    assert!(bright(&world, id) > 0, "a flash of it");
    assert!(world.life.creatures.iter().any(|one| one.id == id));
    let world = played(world, "wait:20");
    assert_eq!(bright(&world, id), 0, "and soon over");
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

/// What dies beside another takes the other's pool of blood away: each has a body still.
#[test]
fn all_that_one_blast_kills_leave_a_body() {
    let (mut world, _) = with_one(Kind::Snapper);
    let first = world.life.creatures[0].pos;
    for n in 1..4 {
        let World { life, ids, tuning, .. } = &mut world;
        life.loose(ids, &tuning.life, Kind::Snapper, first + vec3(0.0, 55.0 * n as f32, 0.0));
    }
    let mut world = played(world, "wait:1");
    for (n, one) in world.life.creatures.iter_mut().enumerate() {
        (one.pos, one.hp) = (first + vec3(0.0, 55.0 * n as f32, 0.0), 0);
    }
    world.life.bury();
    let world = played(world, "wait:2");
    let mut ids: Vec<u32> = bodies(&world);
    ids.dedup();
    assert_eq!(ids.len(), 4, "{} pools of blood", world.life.blood.len());
}

fn bodies(world: &World) -> Vec<u32> {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.commands().iter().filter_map(|command| command.tag.filter(|tag| tag.kind == "body").map(|tag| tag.id)).collect()
}

/// However large, nothing of one is left over the floor when it goes, and it is seen
/// through at no time, which would show its inside.
#[test]
fn a_body_is_in_the_floor_before_it_goes() {
    for kind in [Kind::Snapper, Kind::Emberwing, Kind::GreatShark, Kind::Squid] {
        let (mut world, id) = with_one(kind);
        kill(&mut world, id);
        let (mut world, mut over, mut seen) = (played(world, "wait:2"), f32::MAX, 0);
        loop {
            world = played(world, "wait:2");
            let mut d = DrawList::new();
            world.draw(&mut d);
            let mut highest = f32::MIN;
            for command in d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == "body")) {
                if let Op::Solid { pos, dress, .. } = &command.op {
                    assert_eq!(dress.glass, None, "{kind:?}");
                    highest = highest.max(pos.z - floor_height(pos.x, pos.y));
                }
            }
            if highest == f32::MIN {
                break;
            }
            (over, seen) = (highest, seen + 1);
            assert!(seen < 1500, "{kind:?} never goes");
        }
        assert!(seen > 200 && over < 0.5, "{kind:?} went after {seen} looks with a part {over} over the floor");
    }
}

/// One that a burst under it throws up stays in the water.
#[test]
fn a_body_does_not_fly() {
    let (mut world, _) = with_one(Kind::Snapper);
    let id = world.life.creatures[0].id;
    world.life.creatures[0].pos.z = -12.0;
    let burst = Burst { reach: 80.0, damage: 9, edge: 9, thrown: 0.0, heard: 0.0 };
    world.blast(world.life.creatures[0].pos - vec3(0.0, 0.0, 16.0), &burst, None, &mut Vec::new());
    // As if it had burst in the step to come.
    world.arms.blasts.last_mut().expect("a blast").born += 1;
    let mut world = world;
    for _ in 0..60 {
        world = played(world, "wait:1");
        let mut d = DrawList::new();
        world.draw(&mut d);
        for command in d.commands().iter().filter(|command| command.tag.is_some_and(|tag| (tag.kind, tag.id) == ("body", id))) {
            if let Op::Solid { pos, .. } = command.op {
                assert!(pos.z < 0.0, "a part of it is over the water, at {pos:?}");
            }
        }
    }
    assert!(!bodies(&world).is_empty());
}

/// Her guns kill round her: what sinks on the large sub slides off her and is not seen
/// to fall through her rooms.
#[test]
fn a_body_goes_through_no_hull_and_stays_on_none() {
    for (start, along) in [("grampus", 60.0), ("squid", 60.0), ("squid", 0.0), ("squid", -60.0)] {
        let mut world = started(start);
        world.life.creatures.clear();
        let her = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("she is there");
        let (over, ahead) = (her.pos, facing(her.heading, 0.0));
        let World { life, ids, tuning, .. } = &mut world;
        let id = life.loose(ids, &tuning.life, Kind::Shark, over + ahead * along + vec3(0.0, 0.0, 65.0));
        let mut world = played(world, "wait:1");
        kill(&mut world, id);
        world = played(world, "wait:2");
        for _ in 0..60 {
            world = played(world, "wait:10");
            let mut d = DrawList::new();
            world.draw(&mut d);
            for command in d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == "body")) {
                if let Op::Solid { pos, .. } = command.op {
                    assert_eq!(world.crafts.within(pos), None, "{start} {along}: a part of it is in a room, at {pos:?}");
                }
            }
        }
        let mut d = DrawList::new();
        world.draw_from(&mut d, (over + vec3(0.0, 200.0, 60.0), over));
        for command in d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == "body")) {
            if let Op::Solid { pos, .. } = command.op {
                assert!(pos.z < over.z + 30.0, "{start} {along}: it is still on her, at {pos:?}");
            }
        }
    }
}

/// Only a blow draws blood: not the want of air.
#[test]
fn one_who_drowns_does_not_bleed() {
    let mut world = started("dive");
    world.life.creatures.clear();
    world.crew.divers[0].air = 0;
    let before = world.crew.divers[0].health;
    let world = played(world, "wait:40");
    assert!(world.crew.divers[0].health < before, "it hurts");
    assert!(parts(&world, |tag| tag.kind == "puff").all(|(name, ..)| !name.contains("blood")));
}

/// One who swims off a beach takes no bubbles down.
#[test]
fn one_who_wades_in_makes_no_splash() {
    let mut world = started("dive");
    (world.crew.divers[0].at, world.crew.divers[0].pos.z) = (At::Ashore, -4.0);
    let mut world = played(world, "wait:1");
    assert_eq!(world.crew.divers[0].at, At::Ashore, "it wades");
    (world.crew.divers[0].pos.z, world.crew.divers[0].vel) = (-20.0, Vec3::ZERO);
    let world = played(world, "wait:3");
    assert_eq!(world.crew.divers[0].at, At::Water, "it is too deep to stand");
    assert!(parts(&world, |tag| tag.kind == "puff").all(|(name, ..)| !name.contains("foam")));
}

/// A puff has its own number for as long as it lasts, which its shape is worked from.
#[test]
fn a_puff_keeps_its_number_when_others_go() {
    let (mut world, id) = with_one(Kind::Snapper);
    kill(&mut world, id);
    let mut world = played(world, "wait:2");
    let mut first = 0;
    for _ in 0..50 {
        world = played(world, "wait:6");
        let mut d = DrawList::new();
        world.draw(&mut d);
        let least = d.commands().iter().filter_map(|c| c.tag.filter(|tag| tag.kind == "puff").map(|tag| tag.id)).min();
        let Some(least) = least else { break };
        assert!(least >= first, "{least} after {first}");
        first = least;
    }
    assert!(first > 0, "the first were spent");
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
