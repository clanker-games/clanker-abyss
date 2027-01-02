//! The divers and the boat: coming aboard, walking, diving, swimming,
//! breathing, cutting by hand, the boat's stations and its helm, and friends
//! who come, go and help.

use crate::{pilot, sweep};

use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering};

use abyss::supply::drops::Drop;
use abyss::supply::gear::Slot;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::craft::{CraftKind, Does};
use abyss::crew::{At, Prompt, SWIM_TOP};
use abyss::life::Kind;
use abyss::mining::Node;
use abyss::seabed::{Ore, Stands, solid};
use abyss::{Event, Tuning, World, boat, seabed};
use engine::prelude::*;

/// The first node of the sea that is cut.
fn cut_first(world: &World) -> Node {
    (0..200)
        .map(|spot| world.mining.at(spot))
        .find(Node::is_cut)
        .expect("a node among the first spots")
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
fn what_lies_under_the_ladder_is_picked_up_before_the_ladder_is_climbed() {
    let mut world = started("dive");
    let boat = world.crafts.home().pos.ground();
    let scrap = (world.mining.near(boat, 3000.0))
        .find(|node| node.ore() == Ore::Scrap && (-34.0..-20.0).contains(&node.heart().z))
        .expect("scrap in the shallows");
    // The boat with its side ladder right over it.
    let home = &mut world.crafts.list[0];
    (home.heading, home.vel) = (0.0, Vec3::ZERO);
    home.pos = (scrap.heart().ground() - vec2(-20.0, 29.0)).at_height(home.pos.z);
    let home = home.id;
    let diver = world.crew.get_mut(1);
    diver.pos = scrap.heart() + vec3(-6.0, 0.0, 6.0);
    (diver.heading, diver.tilt) = (0.0, 0.7);
    assert_eq!(world.prompt(1), Some(Prompt::Take { spot: scrap.spot, ore: Ore::Scrap }));
    // With no room for it, and with the back turned to it, the ladder.
    let mut full = world.clone();
    let room = full.room(1);
    full.crew.get_mut(1).kit.pack.add(Good::Copper, room);
    assert_eq!(full.prompt(1), Some(Prompt::Climb { craft: home }));
    let diver = world.crew.get_mut(1);
    diver.pos = scrap.heart() + vec3(-11.0, 0.0, 8.0);
    (diver.heading, diver.tilt) = (PI, 0.0);
    assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: home }));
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
    let full = world.crew.get(1).gear(&world.tuning).air;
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
    world.crew.get_mut(1).kit.pack = Stock::of(&[(Good::Copper, 2)]);
    let fell = world.crew.get(1).pos;
    let (after, events) = played(world, "wait:600");
    assert!(events.iter().any(|e| matches!(e, Event::BlackedOut { member: 1, ore: 2, .. })), "{events:?}");
    // What they carried waits near where they were lost.
    let loot = &after.supply.hands.loot[0];
    assert!((loot.at - fell).ground().length() < 30.0);
    assert_eq!(loot.goods, Stock::of(&[(Good::Copper, 2)]));
    assert!(events.contains(&Event::Woke { member: 1 }));
    let diver = after.crew.get(1);
    assert_eq!(diver.at, At::Deck { craft: after.crafts.home().id });
    assert_eq!((diver.health, diver.carried()), (after.tuning.diver.health, 0));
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
fn a_diver_cuts_ore_by_hand_and_it_goes_in_the_stores_as_they_come_aboard() {
    let mut world = started("dive");
    world.tuning.laser.shard_steps = 20;
    let (cut, events) = played(world, "mine:90");
    assert_eq!(cut.crew.get(1).kit.pack, Stock::of(&[(Good::Copper, 2)]), "{events:?}");
    let mut aboard = cut;
    let home = aboard.crafts.home().id;
    let diver = aboard.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Deck { craft: home }, vec3(-34.0, 12.0, boat::DECK), Vec3::ZERO);
    assert_eq!(aboard.prompt(1), Some(Prompt::Store));
    let (stowed, _) = played(aboard, "wait use wait:2");
    assert_eq!(stowed.supply.stores, Stock::of(&[(Good::Copper, 2)]));
    assert_eq!(stowed.crew.get(1).carried(), 0);
    // The locker is a page of what is in the stores.
    assert!(stowed.crew.get(1).kit.screen.is_open());
}

#[test]
fn bolts_kill_a_snapper() {
    let mut world = started("dive");
    let diver = world.crew.get(1);
    let ahead = diver.pos + abyss::ways::facing(diver.heading, 0.0) * 50.0;
    world.crew.get_mut(1).tilt = 0.0;
    world.crew.get_mut(1).kit.worn.wear(Good::BoltGun);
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
    // One wheel, one hand: the second is offered nothing there. It is to port of
    // the wheel, for the refit console is within reach to starboard.
    let mut second = under_way;
    let by_the_wheel = vec3(28.0, -6.0, boat::DECK);
    let near = second.crafts.home().station_near(by_the_wheel).expect("a station");
    assert_eq!(near.does, Does::Helm);
    second.crew.get_mut(2).pos = by_the_wheel;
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
    let things = Stock::of(&[(Good::Medgel, 2), (Good::Flare, 1)]);
    world.crew.get_mut(3).kit.pack = things.clone();
    let (after, events) = played(world, "away:5 #7 wait:5 | away:5 #3 wait:5");
    assert_eq!(after.crew.here(), [7, 3]);
    assert_eq!(after.crew.get(3).kit.pack, things);
    assert!(events.contains(&Event::Left { member: 5 }));
}

#[test]
fn a_diver_takes_what_lies_loose_by_hand_until_the_pack_is_full() {
    let mut world = started("dive");
    let carry = world.crew.get(1).gear(&world.tuning).carry;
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
    assert_eq!((took, world.crew.get(1).kit.pack.count(Good::Scrap), world.mined), (1, 2, 2), "two pieces to a grab");
    assert_eq!(world.mining.touched.len(), 1);
    assert_eq!(world.mining.noise, 0.0, "a hand makes no noise");
    let gone = world.mining.touched[0].spot;
    assert!(world.mining.near(boat, 2200.0).all(|node| node.spot != gone));

    let kelp = near(&world, Ore::Kelp);
    beside(&mut world, &kelp);
    let (mut world, _) = played(world, "use:1 wait:2");
    assert_eq!(world.crew.get(1).kit.pack.count(Good::Kelp), 1);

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
    // Near is as far as one sees, which is less for one who is deep.
    let aside = |far: f32, z: f32| [(kelp.pos().ground() + vec2(far, 0.0)).at_height(z)];
    assert_eq!(back(&world, &aside(950.0, -10.0), laser.kelp_back), 2, "in sight by the surface");
    assert_eq!(back(&world, &aside(1050.0, -10.0), laser.kelp_back), 1);
    assert_eq!(back(&world, &aside(700.0, -1000.0), laser.kelp_back), 1, "out of sight of the deep");

    // A full pack takes nothing more.
    let more = near(&world, Ore::Scrap);
    beside(&mut world, &more);
    world.crew.get_mut(1).kit.pack = Stock::of(&[(Good::Copper, carry)]);
    assert_eq!(world.prompt(1), None);
}

#[test]
fn a_save_brings_back_the_store_the_packs_the_craft_and_the_cut_ore() {
    let mut world = started("sub");
    world.tuning.laser.shard_steps = 20;
    let (mut world, _) = played(world, "#1 use:1 up:30 | #2 wait:31");
    world.supply.credits = 77;
    world.supply.stores = Stock::of(&[(Good::Scrap, 9)]);
    let things = Stock::of(&[(Good::Medgel, 1), (Good::AirFlask, 2)]);
    world.crew.get_mut(2).kit.pack = things.clone();
    world.crew.get_mut(2).kit.worn.wear(Good::TwinTank);
    // One pod on its way and one on the water.
    for (id, seen, lands) in [(900, 20, 25), (901, world.tick + 100, world.tick + 600)] {
        world.supply.drops.push(Drop {
            id,
            by: 2,
            at: vec2(700.0, 900.0),
            seen,
            lands,
            goods: Stock::of(&[(Good::Plate, 3)]),
            vessel: None,
            hauled: 0,
            line: false, cable: None
        });
    }
    let node = cut_first(&world);
    world.mining.put(Node { left: 1, ..node });
    let save = world.save().expect("a save");
    let back = World::load(9, Tuning::default(), &save).expect("it loads");
    assert_eq!(back.save(), Some(save));
    assert_eq!((back.supply.credits, &back.supply.stores), (77, &world.supply.stores));
    assert_eq!(back.crew.get(2).kit.pack, things);
    assert_eq!(back.crew.get(2).kit.worn.at(Slot::Tank), Some(Good::TwinTank));
    let drops: Vec<_> = back.supply.drops.iter().map(|drop| (drop.seen, drop.lands)).collect();
    assert_eq!(drops, [(0, 0), (100, 600)]);
    assert_eq!(back.mining.at(node.spot).left, 1);
    // The boat, the sub and the rig.
    assert_eq!(back.crafts.list.len(), 3);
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
    assert!(heard(&deck, 0, "waves") > 0.9 && heard(&deck, 0, "laps") > 0.5);
    assert_eq!(heard(&deck, 0, "vents") + heard(&deck, 0, "flare"), 0.0);
    assert_eq!(heard(&deck, 0, "breath") + heard(&deck, 0, "shallows"), 0.0);
    let (dive, _) = played(started("dive"), "wait:5 | up:5");
    assert!(heard(&dive, 0, "breath") > 0.9 && heard(&dive, 0, "shallows") > 0.0);
    assert_eq!(heard(&dive, 0, "waves") + heard(&dive, 0, "laps"), 0.0);
    assert_eq!(heard(&dive, 0, "cutter"), 0.0);
    let (cuts, _) = played(started("dive"), "mine:30");
    assert!(heard(&cuts, 0, "cutter") > 0.9);
}

#[test]
fn a_diver_with_little_air_gasps() {
    let mut world = started("dive");
    let heard_with = |world: &mut World, share: f32| {
        let full = world.crew.get(1).gear(&world.tuning).air as f32;
        world.crew.get_mut(1).air = (full * share) as u32;
        (heard(world, 0, "breath"), heard(world, 0, "breath_short"))
    };
    let (calm, gasps) = heard_with(&mut world, 0.5);
    assert!(calm > 0.9 && gasps == 0.0);
    let (calm, gasps) = heard_with(&mut world, 0.02);
    assert!(calm == 0.0 && gasps > 0.9);
}

#[test]
fn the_trench_has_a_sound_of_its_own() {
    let mut world = started("dive");
    world.crew.get_mut(1).pos.z = -300.0;
    assert!(heard(&world, 0, "deep") > 0.9 && heard(&world, 0, "trench") == 0.0);
    world.crew.get_mut(1).pos.z = -700.0;
    assert!(heard(&world, 0, "deep") == 0.0 && heard(&world, 0, "trench") > 0.9);
}

#[test]
fn a_vent_and_a_flare_are_heard_by_who_is_near() {
    use abyss::seabed::{Stands, all_spots};
    let vent = all_spots().iter().find(|spot| spot.stands == Stands::Vent).expect("a vent");
    let mut world = started("dive");
    let from = world.head(1);
    world.supply.hands.light(&mut Ids::default(), from, world.tick);
    assert!(heard(&world, 0, "flare") > 0.9);
    assert_eq!(heard(&world, 0, "vents"), 0.0);
    world.crew.get_mut(1).pos = vent.pos() + vec3(0.0, 0.0, 60.0);
    assert!(heard(&world, 0, "vents") > 0.4);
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
fn a_new_crew_is_shown_to_dive_to_cut_and_to_fill_a_contract() {
    assert_eq!(engine::lessons::check_lessons(abyss::lessons::LESSONS), Ok(()));
    let (deck, _) = played(started("deck"), "wait:5");
    assert_eq!(asked(&deck), Some("first_dive"));
    let (mut wet, _) = played(started("dive"), "wait:5");
    assert_eq!(asked(&wet), Some("first_cut"));
    let mut d = DrawList::new();
    wet.draw(&mut d);
    let tagged = d.commands().iter().filter(|c| c.tag.as_ref().is_some_and(|t| t.kind == "lesson"));
    assert!(tagged.count() >= 3, "the line and the mark show");
    // The mark is at what the first contract wants, though garnet lies nearer.
    let boat = wet.crafts.home().pos.ground();
    let garnet = (seabed::all_spots().iter().filter(|spot| spot.stands == Stands::Node(Ore::Garnet)))
        .min_by(|a, b| (a.pos().ground() - boat).length().total_cmp(&(b.pos().ground() - boat).length()))
        .expect("garnet");
    wet.crew.get_mut(1).pos = garnet.pos() + vec3(0.0, 0.0, 20.0);
    let at = abyss::lessons::line(&wet, 1).and_then(|(_, at, _)| at).expect("a mark");
    let marked = wet.mining.near(at.ground(), 1.0).next().expect("a node there");
    assert!(matches!(marked.ore(), Ore::Copper | Ore::Scrap), "the first cut is of {:?}", marked.ore());
    wet.mined = 1;
    let (cut, _) = played(wet, "wait:1");
    assert_eq!(asked(&cut), Some("first_fill"));
    // A friend who comes in late is shown the same, and a save keeps it.
    let (two, _) = played(cut, "wait:2 | up:2");
    assert_eq!(asked(&two), Some("first_fill"));
    let save = two.save().expect("a save");
    let again = World::load(3, Tuning::default(), &save).expect("it loads");
    assert_eq!(asked(&again), Some("first_fill"));
}

#[test]
fn a_crew_that_has_cut_ore_is_shown_nothing() {
    let mut world = started("deck");
    world.mined = 4;
    let (world, _) = played(world, "wait:5");
    assert_eq!(asked(&world), None);
}

/// What was taken whole was once still drawn, so kelp stood as if untouched.
#[test]
fn what_a_hand_takes_is_gone_from_the_picture() {
    let world = started("dive");
    let boat = world.crafts.home().pos.ground();
    let shown = |world: &World, spot: u32| {
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        let name = seabed::all_spots()[spot as usize].name();
        list.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.id == spot && tag.kind == name)).count()
    };
    for ore in [Ore::Kelp, Ore::Scrap] {
        let mut world = world.clone();
        let node = (world.mining.near(boat, 2200.0))
            .filter(|node| !node.is_cut() && node.ore() == ore)
            .filter(|node| !solid(node.heart() + vec3(-12.0, 0.0, 6.0), 4.0))
            .min_by(|a, b| (a.pos().ground() - boat).length().total_cmp(&(b.pos().ground() - boat).length()))
            .expect("one to take");
        let diver = world.crew.get_mut(1);
        diver.pos = node.heart() + vec3(-12.0, 0.0, 6.0);
        (diver.heading, diver.tilt, diver.vel) = (0.0, 0.4, Vec3::ZERO);
        let (world, _) = played(world, "wait:2");
        assert!(shown(&world, node.spot) > 0, "{ore:?} is seen before it is taken");
        let (world, events) = played(world, "use:1 wait:2");
        assert!(events.iter().any(|event| matches!(event, Event::Took { member: 1, .. })), "{ore:?} is taken");
        assert_eq!(shown(&world, node.spot), 0, "{ore:?} is still drawn");
    }
    // Nor is the stone of ore whose last shard is cut.
    let mut world = world;
    let stone = |world: &World, spot: u32| {
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        list.commands().iter().any(|command| command.tag.is_some_and(|tag| tag.id == spot && tag.kind == "node"))
    };
    let at = world.body(1).ground();
    let nodes: Vec<Node> = world.mining.near(at, 300.0).filter(Node::is_cut).collect();
    let node = nodes.into_iter().find(|node| stone(&world, node.spot)).expect("a node in sight");
    world.mining.put(Node { left: 0, ..node });
    assert!(!stone(&world, node.spot), "a stone with nothing left is still drawn");
}

/// Swims through the reef, and what `look` makes of every step under water:
/// the world, and where its eye is.
fn through_the_reef(mut look: impl FnMut(&World, Vec3)) {
    let script = "wait:20 ~125,0:10 up:134 up~0,5:30 up:220 up~0,-4:30 up:60 ~40,0:20 up:80 a:150 up~-6,-2:60 up:120";
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(started("boat"), 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        let (eye, _) = world.view(0);
        if world.crew.get(1).at == At::Water && eye.z < 0.0 {
            look(world, eye);
        }
    }
}

/// What stood by the diver was once left out of the picture, and the owner
/// found it annoying to swim with things going and coming back.
#[test]
fn nothing_of_the_reef_comes_or_goes_at_once_round_a_swimmer() {
    use std::collections::BTreeMap;
    let mut last: Option<(Vec3, BTreeMap<u32, f32>)> = None;
    let (mut swum, mut folded) = (0, 0);
    through_the_reef(|world, eye| {
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        // How large each growth is drawn, of its whole size, 0 for not at all.
        let mut drawn = BTreeMap::new();
        for command in list.commands() {
            if let (Some(tag), Op::Solid { name, scale, .. }) = (command.tag, &command.op) {
                let spot = seabed::all_spots().get(tag.id as usize);
                if let Some(spot) = spot.filter(|spot| spot.name() == tag.kind && name.starts_with(tag.kind)) {
                    // A stand of kelp is three stalks, the first the largest.
                    let size: &mut f32 = drawn.entry(tag.id).or_default();
                    *size = size.max(scale / spot.scale());
                }
            }
        }
        let near: BTreeMap<u32, f32> = (seabed::spots_near(eye.ground(), 60.0))
            .filter(|(_, spot)| spot.stands.drum().is_none())
            // What is gathered is drawn with what is left of it.
            .filter(|(_, spot)| !matches!(spot.stands, Stands::Node(_) | Stands::Loose(_)))
            .map(|(id, _)| (id, drawn.get(&id).copied().unwrap_or(0.0)))
            .collect();
        folded += near.values().filter(|&&size| size < 0.5).count();
        // Only what is soft folds, and none of it but right by the eye: the
        // widest coral reaches 20, and the diver is 35 or so away.
        for (&id, &size) in &near {
            let spot = &seabed::all_spots()[id as usize];
            let off = (spot.pos() - eye).ground().length();
            if !spot.stands.folds() || off > 38.0 {
                assert!(size > 0.99, "{} is {size} of its size, {off} from the eye", spot.name());
            }
        }
        if let Some((was, before)) = &last {
            // An eye that rock brings nearer jumps, and what it sees with it.
            if (eye - *was).length() < 2.0 {
                swum += 1;
                for (id, size) in &near {
                    let change = before.get(id).map_or(0.0, |before| (size - before).abs());
                    assert!(change < 0.2, "{id} goes from {:?} to {size} in a step", before.get(id));
                }
            }
        }
        last = Some((eye, near));
    });
    assert!(swum > 300, "{swum} steps");
    assert!(folded > 0, "the eye goes through some of the reef on this swim");
}

/// One who swam up against a stone and swam on had their eye put in their own face,
/// since their head was in it, and saw nothing but their suit from within.
#[test]
fn the_eye_stays_behind_one_who_swims_up_against_a_stone() {
    let stone = |spot: &&seabed::Spot| matches!(spot.stands, Stands::RockA | Stands::RockB | Stands::RockC) && spot.size > 80;
    let mut met = 0;
    for spot in seabed::all_spots().iter().filter(stone).step_by(29) {
        let mut world = started("deep");
        world.tuning.life.most = 0;
        let from = spot.pos() + vec3(-50.0, 0.0, 8.0);
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, from, 0.0, 0.0);
        if from.z > -20.0 || seabed::solid(from, 8.0) || seabed::rock_between(from, spot.pos() + vec3(-24.0, 0.0, 8.0)) {
            continue;
        }
        let script = Script::parse_for::<World>("up:150").expect("a valid script");
        let run = Run::from_state(world, 0, script);
        let mut runner = run.runner();
        while runner.frame() < run.end() {
            runner.step();
            let world = runner.state();
            let off = (world.view(0).0 - world.body(1)).length();
            // Between a stone and a cliff it is a little nearer than behind a stone alone.
            assert!(off > 12.0, "{off} from them at step {} by {} at {:?}", runner.frame(), spot.name(), spot.pos());
        }
        met += i32::from((runner.state().body(1) - from).length() < 60.0);
    }
    assert!(met > 5, "{met} were stopped by a stone");
}

#[test]
fn only_what_is_soft_folds_out_of_an_eyes_way() {
    let mut soft = 0;
    for spot in seabed::all_spots() {
        let by_it = spot.pos() + vec3(0.0, 0.0, 4.0);
        let hard = matches!(spot.stands, Stands::Plate | Stands::Crate | Stands::Barrel | Stands::Pipe | Stands::Crystal | Stands::Lit);
        let sought = matches!(spot.stands, Stands::Kelp | Stands::Node(_) | Stands::Loose(_));
        if hard || sought || spot.stands.drum().is_some() {
            assert_eq!(seabed::unfolded(spot, by_it), 1.0, "{}", spot.name());
        } else if spot.stands == Stands::Table {
            soft += 1;
            assert_eq!(seabed::unfolded(spot, by_it), 0.0, "{}", spot.name());
        }
        assert_eq!(seabed::unfolded(spot, spot.pos() + vec3(60.0, 0.0, 4.0)), 1.0, "{}", spot.name());
    }
    assert!(soft > 20, "{soft} table corals");
}

#[test]
fn the_reef_neither_fills_a_swimmers_picture_nor_loses_them() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let (mut step, mut pictures, mut lost) = (0, 0, 0);
    through_the_reef(|world, eye| {
        assert!(!seabed::solid(eye, 1.0), "the eye is in rock at {eye:?}");
        step += 1;
        // Often enough that one stroke of an arm behind a coral decides nothing.
        if step % 4 != 0 {
            return;
        }
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        let seen = engine::eyes::seen_at(&list, assets, World::CANVAS_SIZE);
        for row in &seen.rows {
            let Some(tag) = row.tag.filter(|tag| seabed::all_spots().get(tag.id as usize).is_some_and(|spot| spot.name() == tag.kind)) else {
                continue;
            };
            let share = row.seen as f32 / (World::CANVAS_SIZE.0 * World::CANVAS_SIZE.1) as f32;
            assert!(share < 0.4, "{}:{} fills {share} of the picture", tag.kind, tag.id);
        }
        pictures += 1;
        // Left out of their own picture where a rock forces the eye up to their head.
        let Some(diver) = seen.tag("diver", 1) else {
            lost += 1;
            return;
        };
        lost += i32::from(diver.seen == 0 || diver.seen * 5 < diver.seen + diver.hidden);
    });
    assert!(pictures > 90 && lost * 20 <= pictures, "lost in {lost} of {pictures} pictures");
}

#[test]
fn a_swimmer_goes_along_a_shore_they_swim_against() {
    // Up to the cay from its south-west, aslant, and on.
    let mut world = started("dive");
    let cay = vec2(3460.0, 4040.0);
    let from = cay + Vec2::from_angle(2.2) * 150.0;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Water, from.at_height(-4.0), Vec3::ZERO);
    (diver.heading, diver.tilt) = (2.2 - PI + 0.35, 0.0);
    let (world, _) = played(world, "up:300");
    let there = world.crew.get(1).pos;
    let (after, _) = played(world, "up:180");
    let went = (after.crew.get(1).pos - there).ground().length();
    assert!((there.ground() - from).length() > 40.0, "they came to {there:?}");
    assert!(went > 20.0, "the shore holds them at {there:?}: {went} in 3 seconds");
}

#[test]
fn the_stern_steps_are_climbed_from_wherever_a_walk_begins() {
    use abyss::boat::{BLOCKS, DECK, PLATFORM};
    use abyss::craft::walk;
    use abyss::crew::FIGURE;
    let stride = Tuning::default().diver.walk / 60.0;
    for start in 0..60 {
        let mut at = vec3(-104.0 + start as f32 * 0.05, 0.0, PLATFORM);
        for _ in 0..60 {
            at = walk(BLOCKS, FIGURE, at, vec2(stride, 0.0), 0.0).at;
        }
        assert!(at.x > -84.0 && at.z == DECK, "from {start}: held at {at:?}");
    }
}

/// Run against the shores and the corals at every heading, the boat always
/// comes away again: she is the crew's only way to orbit.
#[test]
fn no_shore_holds_the_boat_for_good() {
    let mut rng = Rng::new(5);
    let mut starts = Vec::new();
    while starts.len() < 80 {
        let mut world = World::new(1, Tuning { start: "boat".into(), ..Tuning::default() });
        let edge = abyss::seabed::MARGIN + 60.0;
        let at = vec2(rng.range_f32(edge, abyss::seabed::EAST - edge), rng.range_f32(edge, abyss::seabed::SOUTH - edge));
        // Near land or thin water, and with room to float.
        let thin = (0..16).any(|way| {
            let out = at + Vec2::from_angle(way as f32 * 0.4) * 150.0;
            abyss::seabed::floor_height(out.x, out.y) > -9.0
        });
        let boat = &mut world.crafts.list[0];
        (boat.pos, boat.heading) = (at.at_height(0.0), rng.range_f32(-3.0, 3.0));
        if !thin || world.boat_aground() {
            continue;
        }
        starts.push((starts.len() + 1, world));
    }
    let held = AtomicU32::new(0);
    sweep::each(&starts, |(tried, world)| {
        let mut world = world.clone();
        world.step(&Input::NONE, &mut Vec::new());
        let id = world.crafts.home().id;
        world.crew.get_mut(1).at = At::Helm { craft: id };
        // Hard at it, with the wheel over one way or the other.
        let over = tried % 3;
        for step in 0..900 {
            let wheel = step % 300 > 200;
            let input = Input { up: true, left: over == 1 && wheel, right: over == 2 && wheel, ..Input::NONE };
            world.step(&input, &mut Vec::new());
        }
        let from = world.crafts.home().pos.ground();
        let Some(to) = pilot::open_near(from) else { return };
        let there = (0..60 * 120).any(|_| {
            let input = pilot::steer(&world, to);
            world.step(&input, &mut Vec::new());
            (world.crafts.home().pos.ground() - to).length() < 70.0
        });
        assert_eq!(world.crew.get(1).at, At::Helm { craft: id });
        if !there {
            held.fetch_add(1, Ordering::Relaxed);
            let boat = world.crafts.home();
            println!("held at {:?}, heading {:.2}, on the way to {to:?} from {from:?}", boat.pos, boat.heading);
        }
    });
    assert_eq!(held.into_inner(), 0, "of {}", starts.len());
}

/// How many commands of a seat's picture draw a member's figure.
fn drawn_of(world: &World, seat: u32, member: u8) -> usize {
    let mut list = DrawList::new();
    world.draw_seat(seat, &mut list);
    list.commands().iter().filter(|command| command.tag.is_some_and(|tag| (tag.kind, tag.id) == ("diver", u32::from(member)))).count()
}

/// Two on the TENDER's deck, the first at a place of her frame, looking a way in it.
fn two_aboard(at: Vec3, heading: f32) -> World {
    let mut world = started("deck");
    world.step_players(&[1, 2, 0, 0].map(|member| Input { member, away: member == 0, ..Input::NONE }), &mut Vec::new());
    let craft = world.crafts.home().id;
    for (member, at, heading) in [(1, at, heading), (2, vec3(-14.0, 4.0, boat::DECK), 0.0)] {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos, diver.heading, diver.tilt, diver.vel) = (At::Deck { craft }, at, heading, 0.0, Vec3::ZERO);
    }
    world
}

fn both(world: &mut World, first: Input) {
    let second = Input { member: 2, ..Input::NONE };
    let away = Input { away: true, ..Input::NONE };
    world.step_players(&[Input { member: 1, ..first }, second, away, away], &mut Vec::new());
}

/// Their own head once filled half the picture in the wheelhouse, where the chart and
/// the console are.
#[test]
fn nobody_stands_in_their_own_way_in_the_wheelhouse() {
    let mut seen = 0;
    for x in [6.0, 9.5, 14.0, 22.0, 29.0] {
        for y in [-5.5, 0.0, 6.0] {
            // The wall by the door.
            if x < 9.0 && y != 0.0 {
                continue;
            }
            for turn in 0..12 {
                let mut world = two_aboard(vec3(x, y, boat::DECK), turn as f32 * TAU / 12.0);
                for _ in 0..12 {
                    both(&mut world, Input::NONE);
                }
                assert_eq!(drawn_of(&world, 0, 1), 0, "at {x}, {y} turned {turn} they see themself");
                let boat = world.crafts.home();
                let eye = boat.pose(world.tick).to_local(world.view(0).0);
                assert!(eye.z < 31.0 && eye.y.abs() < 14.8 && eye.x < 40.8, "the eye is at {eye:?} in the boat");
                if turn == 0 && x > 9.0 {
                    // From out on the deck a friend sees all of them.
                    let whole = drawn_of(&two_aboard(vec3(-60.0, 0.0, boat::DECK), 0.0), 1, 1);
                    let friend = drawn_of(&world, 1, 1);
                    assert!(friend > 10 && friend + 2 >= whole, "a friend sees {friend} parts of {whole}");
                    seen += 1;
                }
            }
        }
    }
    assert!(seen > 8);
    // Before the chart the way in and the hint are told as ever.
    let to = boat::STATIONS.iter().find(|station| station.does == Does::Chart).expect("a station").to;
    let mut world = two_aboard(to, -1.5);
    both(&mut world, Input::NONE);
    let mut list = DrawList::new();
    world.draw_lines(0, &mut list);
    let told = list.commands().iter().any(|command| matches!(&command.op, Op::Text { text, .. } if text.contains("read the chart")));
    assert!(told, "nothing says how to read it");
}

/// A walk by its name: from where on her deck, looking which way, and what is held for
/// how many steps.
type Walk = (&'static str, Vec3, f32, Vec<(Input, u32)>);

/// Their figure goes and comes back once as one walks in and out, and as they turn on
/// a deck with things about their eye it does not flicker, nor does the eye leap back.
#[test]
fn one_s_own_figure_does_not_flicker() {
    let going = |up: bool, down: bool, look: i16| Input { up, down, look: (look, 0), ..Input::NONE };
    let walks: [Walk; 5] = [
        ("in and out", vec3(-14.0, 0.0, boat::DECK), 0.0, vec![(going(true, false, 0), 60), (going(false, true, 0), 80)]),
        ("out ahead", vec3(20.0, 0.0, boat::DECK), PI, vec![(going(true, false, 0), 90)]),
        ("turning at the door", vec3(3.0, 0.0, boat::DECK), 0.0, vec![(going(false, false, 12), 180)]),
        ("turning by the bench", vec3(-14.0, 11.0, boat::DECK), 0.0, vec![(going(false, false, 12), 180)]),
        ("turning by the store", vec3(-34.0, 12.0, boat::DECK), 0.0, vec![(going(false, false, 12), 180)]),
    ];
    let mut changes = 0;
    for (name, at, heading, script) in walks {
        let mut world = two_aboard(at, heading);
        let (mut was, mut last, mut far): (Option<bool>, u32, Option<f32>) = (None, 0, None);
        let mut steps = 0;
        for (input, long) in script {
            for _ in 0..long {
                both(&mut world, input);
                steps += 1;
                let off = (world.view(0).0 - world.head(1)).length();
                if let Some(far) = far.replace(off) {
                    assert!(off - far < 4.5, "{name}: the eye leaps back {} at {steps}", off - far);
                }
                let shows = drawn_of(&world, 0, 1) > 0;
                assert!(!shows || off > 10.5, "{name}: they are in their own eye at {steps}, {off} off");
                assert!(shows || off < 14.5, "{name}: they are not seen at {steps}, {off} off");
                if was.replace(shows).is_some_and(|was| was != shows) {
                    assert!(changes == 0 || steps < last || steps - last > 6, "{name}: it flickers at {last} and {steps}");
                    (changes, last) = (changes + 1, steps);
                }
            }
        }
    }
    assert!(changes >= 3, "{changes} changes: it came and went");
}

/// The same in the water, with a stone behind them.
#[test]
fn a_swimmer_with_their_back_to_a_stone_sees_past_themself() {
    let stone = |spot: &&seabed::Spot| matches!(spot.stands, Stands::RockC | Stands::Boulder) && spot.size > 80;
    let (mut hidden, mut shown) = (0, 0);
    for spot in seabed::all_spots().iter().filter(stone).step_by(41) {
        let (wide, _) = spot.stands.drum().expect("a stone stops one");
        let from = spot.pos() + vec3(wide * spot.size as f32 / 100.0 + 6.0, 0.0, 8.0);
        if from.z > -20.0 || solid(from, 4.0) {
            continue;
        }
        let mut world = two_aboard(vec3(-14.0, 0.0, boat::DECK), 0.0);
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.heading) = (At::Water, from, 0.0);
        let (mut was, mut last) = (None, 0);
        for step in 1..150 {
            // It is too deep for them there.
            (world.crew.get_mut(1).health, world.crew.get_mut(1).air) = (100, 900);
            both(&mut world, Input { look: (14, 0), ..Input::NONE });
            let off = (world.view(0).0 - world.head(1)).length();
            let shows = drawn_of(&world, 0, 1) > 0;
            assert!(!shows || off > 10.5, "they are in their own eye by {:?} at {step}, {off} off", spot.pos());
            assert!(shows || off < 14.5, "they are not seen by {:?} at {step}, {off} off", spot.pos());
            if was.replace(shows).is_some_and(|was| was != shows) {
                assert!(step - last > 4, "it flickers by {:?} at {last} and {step}", spot.pos());
                last = step;
            }
            *(if shows { &mut shown } else { &mut hidden }) += 1;
        }
    }
    println!("{hidden} steps hidden, {shown} shown");
    assert!(hidden > 20 && shown > 200, "{hidden} steps hidden and {shown} shown");
}

/// The arches of the first reef went down with it after v0.12: a PIKE that an older save
/// has under one is in its rock now, and is put beside it. One that floats stays.
#[test]
fn a_pike_saved_under_an_arch_of_the_higher_reef_is_free() {
    let wide = Tuning::default().sub.radius;
    for (at, moves) in [
        (vec3(3080.0, 4584.0, -49.0), true),
        (vec3(2776.0, 4344.0, -50.0), true),
        (vec3(3428.0, 4240.0, -48.0), true),
        (vec3(3130.0, 4290.0, 0.0), false),
    ] {
        assert_eq!(seabed::solid(at, wide), moves, "{at:?}");
        let mut world = World::new(1, Tuning { start: "sub".into(), ..Tuning::default() });
        let pike = world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Pike).expect("a PIKE");
        pike.pos = at;
        let mut back = World::from_kept(1, Tuning::default(), world.kept()).expect("it opens");
        let pike = back.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).expect("a PIKE");
        let (id, lies) = (pike.id, pike.pos);
        assert!(!seabed::solid(lies, wide), "saved at {at:?} it lies in rock at {lies:?}");
        assert_eq!(lies != at, moves, "from {at:?} to {lies:?}");
        assert!((lies - at).length() < 120.0, "from {at:?} to {lies:?}");
        // And it drives off.
        back.crew.get_mut(1).at = At::Helm { craft: id };
        let went = (0..120).map(|tick| {
            back.step_players(&[Input { up: tick < 60, down: tick >= 60, ..Input::NONE }], &mut Vec::new());
            (back.crafts.get(id).expect("the PIKE").pos - lies).length()
        });
        let most = went.fold(0.0, f32::max);
        assert!(most > 5.0, "it is held at {lies:?}");
    }
}
