//! The divers and the boat: coming aboard, walking, diving, swimming,
//! breathing, cutting by hand, the boat's stations and its helm, and friends
//! who come, go and help.

use std::f32::consts::PI;

use abyss::craft::CraftKind;
use abyss::crew::{At, Prompt, SWIM_TOP};
use abyss::life::Kind;
use abyss::mining::Node;
use abyss::seabed::{Ore, Ores, solid};
use abyss::{Event, Tuning, World, boat, seabed};
use engine::prelude::*;

/// The first node of the sea that is cut.
fn cut_first(world: &World) -> Node {
    (0..200)
        .map(|spot| world.mining.at(spot))
        .find(Node::is_cut)
        .expect("a node among the first spots")
}

/// So many pieces of copper and of cobalt.
fn ores(copper: u32, cobalt: u32) -> Ores {
    let mut ores = Ores::default();
    ores[Ore::Copper.index()] = copper;
    ores[Ore::Cobalt.index()] = cobalt;
    ores
}

fn tuned(start: &str) -> Tuning {
    Tuning {
        start: start.into(),
        ..Tuning::default()
    }
}

fn started(start: &str) -> World {
    let mut world = World::new(1, tuned(start));
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

/// `world` after `script`, every step checked, and the events.
fn played(world: World, script: &str) -> (World, Vec<Event>) {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

/// The counts of the mouse that turn a view by `angle`.
fn counts(world: &World, angle: f32) -> i32 {
    (angle / world.tuning.diver.sensitivity) as i32
}

#[test]
fn a_game_begins_with_the_boat_and_each_player_comes_aboard_it() {
    let world = World::new(1, tuned("boat"));
    assert!(world.crew.here().is_empty());
    let (joined, events) = played(world, "wait:2 | up:2");
    assert_eq!(joined.crew.here(), [1, 2]);
    let home = joined.crafts.home().id;
    for member in [1, 2] {
        assert_eq!(joined.crew.get(member).at, At::Deck { craft: home });
    }
    assert!(events.contains(&Event::Joined { member: 2, seat: 1 }));
    assert_ne!(joined.crew.get(1).pos, joined.crew.get(2).pos);
}

/// The seats of a game played alone hold nothing: nobody stands at them.
#[test]
fn alone_there_is_one_diver() {
    let (alone, _) = played(World::new(1, tuned("boat")), "up:30");
    assert_eq!(alone.crew.here(), [1]);
}

#[test]
fn a_diver_stands_on_the_deck_and_its_rails_stop_a_walk() {
    // Ahead is the wheelhouse; to the side, the rail.
    let (side, _) = played(started("deck"), "right:200");
    let pos = side.crew.get(1).pos;
    assert_eq!(pos.z, boat::DECK);
    assert!(pos.y > 12.0 && pos.y < 24.2, "walked to {}", pos.y);
}

#[test]
fn a_jump_over_the_rail_is_a_dive_and_the_ladder_leads_back() {
    let world = started("deck");
    let (dived, events) = played(world, "right:60 right+a:1 right:75");
    let diver = dived.crew.get(1);
    assert_eq!(diver.at, At::Water, "at {:?}", diver.pos);
    assert!(events.iter().any(|e| matches!(e, Event::Dived { member: 1, .. })));
    let home = dived.crafts.home().id;
    assert_eq!(dived.prompt(1), Some(Prompt::Climb { craft: home }));
    let (back, _) = played(dived, "use wait:30");
    assert_eq!(back.crew.get(1).at, At::Deck { craft: home });
}

#[test]
fn the_stern_platform_is_walked_down_to_and_off() {
    let world = started("deck");
    let turn = counts(&world, PI);
    let (off, _) = played(world, &format!("~{turn},0 up:150"));
    assert_eq!(off.crew.get(1).at, At::Water, "at {:?}", off.crew.get(1).pos);
}

#[test]
fn a_swimmer_floats_at_the_surface_and_never_leaves_the_water() {
    let (up, _) = played(started("dive"), "a:400");
    let diver = up.crew.get(1);
    assert_eq!(diver.pos.z, SWIM_TOP);
    let turn = counts(&up, 1.0);
    let (still, _) = played(up, &format!("~0,-{turn} up:120"));
    assert_eq!(still.crew.get(1).pos.z, SWIM_TOP);
}

#[test]
fn air_runs_down_in_the_deep_and_comes_back_at_the_surface() {
    let world = started("dive");
    let full = world.tuning.diver.air;
    let (down, _) = played(world, "wait:300");
    assert_eq!(down.crew.get(1).air, full - 300);
    let (up, _) = played(down, "a:400");
    assert_eq!(up.crew.get(1).air, full);
}

#[test]
fn with_no_air_a_diver_is_hurt_goes_out_cold_and_wakes_aboard_with_an_empty_pack() {
    let mut world = started("dive");
    world.tuning.diver.out = 60;
    world.crew.get_mut(1).air = 10;
    world.crew.get_mut(1).pack = ores(2, 0);
    let (after, events) = played(world, "wait:600");
    assert!(events.iter().any(|e| matches!(e, Event::BlackedOut { member: 1, ore: 2, .. })), "{events:?}");
    assert!(events.contains(&Event::Woke { member: 1 }));
    let diver = after.crew.get(1);
    assert_eq!(diver.at, At::Deck { craft: after.crafts.home().id });
    assert_eq!((diver.health, diver.pack), (after.tuning.diver.health, Ores::default()));
}

#[test]
fn a_friend_revives_a_diver_who_is_out_cold() {
    let world = started("dive");
    // Member 2 comes, and is put by member 1.
    let (mut world, _) = played(world, "#1 wait | #2 wait");
    let at = world.crew.get(1).pos;
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos) = (At::Water, at + vec3(0.0, 0.0, 14.0));
    let hurt = world.crew.get_mut(1);
    (hurt.health, hurt.out) = (0, 500);
    assert_eq!(world.prompt(2), Some(Prompt::Revive { member: 1 }));
    let (after, events) = played(world, "#1 wait:3 | #2 use wait:2");
    assert!(events.iter().any(|e| matches!(e, Event::Revived { member: 1, by: 2, .. })));
    assert!(after.crew.get(1).awake() && after.crew.get(1).health > 0);
}

#[test]
fn a_diver_cuts_ore_by_hand_and_stows_it_aboard_for_credits() {
    let mut world = started("dive");
    world.tuning.laser.shard_steps = 20;
    let (cut, events) = played(world, "mine:90");
    assert_eq!(cut.crew.get(1).pack, ores(2, 0), "{events:?}");
    let mut aboard = cut;
    let home = aboard.crafts.home().id;
    let diver = aboard.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Deck { craft: home }, vec3(-34.0, 12.0, boat::DECK), Vec3::ZERO);
    assert_eq!(aboard.prompt(1), Some(Prompt::Store));
    let (stowed, _) = played(aboard, "use wait:2");
    assert_eq!((stowed.store.credits, stowed.store.ore), (4, ores(2, 0)));
    assert_eq!(stowed.crew.get(1).pack, Ores::default());
}

#[test]
fn darts_kill_a_snapper() {
    let mut world = started("dive");
    let diver = world.crew.get(1);
    let ahead = diver.pos + abyss::ways::facing(diver.heading, 0.0) * 50.0;
    world.crew.get_mut(1).tilt = 0.0;
    world.life.loose(&mut world.ids, &world.tuning.life.clone(), Kind::Snapper, ahead);
    let (after, events) = played(world, "fire:120");
    assert_eq!(after.kills, 1, "{events:?}");
}

#[test]
fn at_the_helm_the_boat_is_driven_and_carries_everyone_aboard() {
    let (mut world, _) = played(started("deck"), "#1 wait | #2 wait");
    let home = world.crafts.home().id;
    world.crew.get_mut(1).pos = vec3(31.0, 0.0, boat::DECK);
    assert_eq!(world.prompt(1), Some(Prompt::Helm { craft: home }));
    let (from, stood) = (world.crafts.home().pos, world.crew.get(2).pos);
    let (under_way, _) = played(world, "#1 use up:200 up+right:60 | #2 wait:261");
    assert_eq!(under_way.crew.get(1).helm(), Some(home));
    let boat = under_way.crafts.home();
    assert!((boat.pos - from).length() > 100.0, "went {}", (boat.pos - from).length());
    assert!((boat.heading + PI / 2.0).abs() > 0.1, "it did not turn");
    // Whoever stood still on the deck still stands there, and went with it.
    assert_eq!(under_way.crew.get(2).pos, stood);
    assert!((under_way.body(2) - boat.pos).length() < 90.0);
    // One wheel, one hand: the second is offered nothing there.
    let mut second = under_way;
    second.crew.get_mut(2).pos = vec3(28.0, 6.0, boat::DECK);
    assert_eq!(second.prompt(2), None);
}

#[test]
fn a_sub_is_boarded_from_the_water_and_left_into_it() {
    let world = started("sub");
    let craft = world.crafts.list.iter().find(|c| c.kind == CraftKind::Pike).expect("a sub").clone();
    let mut world = world;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, craft.pos + vec3(0.0, 24.0, 0.0));
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: craft.id }));
    let (inside, _) = played(world, "use up:60");
    assert_eq!(inside.crew.get(1).helm(), Some(craft.id));
    assert!((inside.crafts.get(craft.id).expect("the sub").pos - craft.pos).length() > 20.0);
    let (out, events) = played(inside, "use wait:5");
    assert_eq!(out.crew.get(1).at, At::Water);
    assert!(events.iter().any(|e| matches!(e, Event::Dived { .. })));
}

#[test]
fn a_member_who_comes_back_in_another_seat_has_what_they_carried() {
    let (mut world, _) = played(started("boat"), "#3 wait | #5 wait");
    world.crew.get_mut(3).pack = ores(4, 0);
    let (after, events) = played(world, "away:5 #7 wait:5 | away:5 #3 wait:5");
    assert_eq!(after.crew.here(), [7, 3]);
    assert_eq!(after.crew.get(3).pack, ores(4, 0));
    assert!(events.contains(&Event::Left { member: 5 }));
}

#[test]
fn a_diver_takes_what_lies_loose_by_hand_until_the_pack_is_full() {
    let mut world = started("dive");
    let carry = world.tuning.diver.carry;
    let boat = world.crafts.home().pos.ground();
    // A loose piece and a stand of kelp, each with room beside it.
    let near = |world: &World, ore: Ore| {
        let mut nodes: Vec<Node> = (world.mining.near(boat, 2200.0))
            .filter(|node| !node.is_cut() && node.ore() == ore)
            .filter(|node| !solid(node.heart() + vec3(-12.0, 0.0, 6.0), 4.0))
            .collect();
        nodes.sort_by(|a, b| (a.pos().ground() - boat).length().total_cmp(&(b.pos().ground() - boat).length()));
        nodes[0]
    };
    let beside = |world: &mut World, node: &Node| {
        let diver = world.crew.get_mut(1);
        diver.pos = node.heart() + vec3(-12.0, 0.0, 6.0);
        (diver.heading, diver.tilt, diver.vel) = (0.0, 0.4, Vec3::ZERO);
    };
    let scrap = near(&world, Ore::Scrap);
    beside(&mut world, &scrap);
    let prompt = world.prompt(1);
    assert!(matches!(prompt, Some(Prompt::Take { ore: Ore::Scrap, .. })), "{prompt:?}");
    let (mut world, events) = played(world, "use:1 wait:2");
    let took = events.iter().filter(|e| matches!(e, Event::Took { member: 1, ore: Ore::Scrap, .. })).count();
    assert_eq!((took, world.crew.get(1).pack[Ore::Scrap.index()], world.mined), (1, 1, 1));
    assert_eq!(world.mining.touched.len(), 1);
    assert_eq!(world.mining.noise, 0.0, "a hand makes no noise");
    let gone = world.mining.touched[0].spot;
    assert!(world.mining.near(boat, 2200.0).all(|node| node.spot != gone));

    let kelp = near(&world, Ore::Kelp);
    beside(&mut world, &kelp);
    let (mut world, _) = played(world, "use:1 wait:2");
    assert_eq!(world.crew.get(1).pack[Ore::Kelp.index()], 1);

    // It grows again, kelp sooner than ore, where nobody is near.
    let laser = world.tuning.laser.clone();
    let back = |world: &World, eyes: &[Vec3], after: u32| {
        let mut mining = world.mining.clone();
        mining.regrow(world.played + after, eyes, &laser);
        mining.touched.len()
    };
    let far = [vec3(5800.0, 5800.0, -20.0)];
    assert_eq!(back(&world, &far, laser.kelp_back - 100), 2);
    assert_eq!(back(&world, &far, laser.kelp_back), 1);
    assert_eq!(back(&world, &[kelp.pos()], laser.kelp_back), 2);
    assert_eq!(back(&world, &far, laser.ore_back), 0);

    // A full pack takes nothing more.
    let more = near(&world, Ore::Scrap);
    beside(&mut world, &more);
    world.crew.get_mut(1).pack = ores(carry, 0);
    assert_eq!(world.prompt(1), None);
}

#[test]
fn a_save_brings_back_the_store_the_packs_the_craft_and_the_cut_ore() {
    let mut world = started("sub");
    world.tuning.laser.shard_steps = 20;
    let (mut world, _) = played(world, "#1 use:1 up:30 | #2 wait:31");
    world.store.credits = 77;
    world.crew.get_mut(2).pack = ores(1, 2);
    let node = cut_first(&world);
    world.mining.put(Node { left: 1, ..node });
    let save = world.save().expect("a save");
    let back = World::load(9, Tuning::default(), &save).expect("it loads");
    assert_eq!(back.save(), Some(save));
    assert_eq!(back.store, world.store);
    assert_eq!(back.crew.get(2).pack, ores(1, 2));
    assert_eq!(back.mining.at(node.spot).left, 1);
    assert_eq!(back.crafts.list.len(), 2);
    assert_eq!(back.crafts.home().pos, world.crafts.home().pos);
    assert_eq!(back.check_invariants(), Ok(()));
}

/// What a seat hears that goes on, by name, the loudest of each.
fn heard(world: &World, seat: u32, name: &str) -> f32 {
    engine::sound::sounding(world, seat)
        .iter()
        .filter(|voice| voice.name == name)
        .fold(0.0, |most, voice| voice.heard.level.max(most))
}

#[test]
fn the_waves_are_heard_on_deck_and_the_breath_under_water() {
    let (deck, _) = played(started("deck"), "wait:5");
    assert!(heard(&deck, 0, "waves") > 0.9);
    assert_eq!(heard(&deck, 0, "breath") + heard(&deck, 0, "shallows"), 0.0);
    let (dive, _) = played(started("dive"), "wait:5 | up:5");
    assert!(heard(&dive, 0, "breath") > 0.9 && heard(&dive, 0, "shallows") > 0.0);
    assert_eq!(heard(&dive, 0, "waves"), 0.0);
    assert_eq!(heard(&dive, 0, "cutter"), 0.0);
    let (cuts, _) = played(started("dive"), "mine:30");
    assert!(heard(&cuts, 0, "cutter") > 0.9);
}

#[test]
fn an_engine_is_heard_while_it_turns() {
    let (still, _) = played(started("ore"), "wait:2");
    let (under_way, _) = played(started("ore"), "up:90");
    assert!(heard(&still, 0, "sub_motor") < heard(&under_way, 0, "sub_motor"));
    assert_eq!(heard(&under_way, 0, "boat_engine"), 0.0);
}

/// What the crew is asked to do now.
fn asked(world: &World) -> Option<&'static str> {
    world.lessons.now(abyss::lessons::LESSONS).map(|now| now.step.name)
}

#[test]
fn a_new_crew_is_shown_to_dive_to_cut_and_to_stow() {
    assert_eq!(engine::lessons::check_lessons(abyss::lessons::LESSONS), Ok(()));
    let (deck, _) = played(started("deck"), "wait:5");
    assert_eq!(asked(&deck), Some("first_dive"));
    let (mut wet, _) = played(started("dive"), "wait:5");
    assert_eq!(asked(&wet), Some("first_cut"));
    let mut d = DrawList::new();
    wet.draw(&mut d);
    let tagged = d.commands().iter().filter(|c| c.tag.as_ref().is_some_and(|t| t.kind == "lesson"));
    assert!(tagged.count() >= 3, "the line and the mark show");
    wet.mined = 1;
    let (cut, _) = played(wet, "wait:1");
    assert_eq!(asked(&cut), Some("first_stow"));
    // A friend who comes in late is shown the same, and a save keeps it.
    let (two, _) = played(cut, "wait:2 | up:2");
    assert_eq!(asked(&two), Some("first_stow"));
    let save = two.save().expect("a save");
    let again = World::load(3, Tuning::default(), &save).expect("it loads");
    assert_eq!(asked(&again), Some("first_stow"));
}

#[test]
fn a_crew_that_has_cut_ore_is_shown_nothing() {
    let mut world = started("deck");
    world.mined = 4;
    let (world, _) = played(world, "wait:5");
    assert_eq!(asked(&world), None);
}

#[test]
fn the_reef_does_not_hide_a_diver_from_their_own_player() {
    let script = "wait:20 ~105,0:10 up:100 up~0,5:30 up:160 ~40,0:20 up:80 a:150 up~-6,-2:60 up:120";
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(started("boat"), 0, script);
    let mut runner = run.runner();
    let mut left_out = 0;
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        let diver = world.crew.get(1);
        if diver.at != At::Water || !runner.frame().is_multiple_of(5) {
            continue;
        }
        let (eye, _) = world.view(0);
        assert!(eye.z > 0.0 || !seabed::solid(eye, 1.0), "the eye is in rock at frame {}", runner.frame());
        left_out += seabed::spots_near(eye.ground(), 60.0)
            .filter(|(_, spot)| seabed::growth_between(spot.pos(), eye, diver.pos))
            .count();
    }
    assert!(left_out > 0, "some of the reef stands in the way on this swim");
}
