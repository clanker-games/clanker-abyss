//! The davit of the boat, and the PIKE that hangs from it: taken by its pilot or
//! from the deck, drawn up clear of the hull, let down with who boards it, served
//! while it hangs, and kept. `src/craft/dock.rs` and `src/vessels/davit.rs` have the
//! rules, `examples/afloat.rs` pictures.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::boat::{BLOCKS, STATIONS};
use abyss::craft::dock::{self, Host};
use abyss::craft::{Craft, CraftKind, Does};
use abyss::crew::{At, Prompt};
use abyss::seabed::{self, EAST, MARGIN, Ore, SOUTH, floor_height};
use abyss::supply::goods::Good;
use abyss::sub::{self, AFLOAT};
use abyss::surface::swell;
use abyss::vessels::VesselEvent;
use abyss::ways::{heading_tilt, wrapped};
use abyss::{Event, FIRE, MINE, Tuning, USE, World, water};
use engine::prelude::*;

mod pilot;

/// Deep water with nothing in it, far from any shore.
const OPEN: Vec2 = vec2(3072.0, 2300.0);

fn started(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn pike(world: &World) -> &Craft {
    world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Pike).expect("a PIKE")
}

fn pike_mut(world: &mut World) -> &mut Craft {
    world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Pike).expect("a PIKE")
}

fn boat_mut(world: &mut World) -> &mut Craft {
    world.crafts.list.iter_mut().find(|craft| craft.kind == CraftKind::Tender).expect("the boat")
}

fn station(does: Does) -> Vec3 {
    STATIONS.iter().find(|station| station.does == does).expect("a station").to
}

/// Where the PIKE is in the boat's frame, as she lies on the waves.
fn by_boat(world: &World) -> Vec3 {
    world.crafts.home().pose(world.tick).to_local(pike(world).pos)
}

/// The place under the davit, and where a PIKE hangs from it.
fn berth(world: &World) -> dock::Berth {
    dock::crane_berth(world.crafts.home(), &dock::PIKE, world.tick)
}

/// The boat in the open sea with a PIKE at a place in her frame, turned by `to` from
/// her heading. Member 1 is in the PIKE, or on the deck by the davit.
fn beside(off: Vec3, to: f32, tilt: f32, flies: bool) -> World {
    let mut world = started("deck");
    let boat = boat_mut(&mut world);
    (boat.pos, boat.heading) = (OPEN.at_height(0.0), 0.4);
    let (frame, craft) = (boat.frame(), boat.id);
    let id = world.add_craft(CraftKind::Pike, frame.to_world(off), wrapped(0.4 + to));
    pike_mut(&mut world).tilt = tilt;
    let diver = world.crew.get_mut(1);
    if flies {
        (diver.at, diver.pos) = (At::Helm { craft: id }, Vec3::ZERO);
    } else {
        (diver.at, diver.pos, diver.heading) = (At::Deck { craft }, station(Does::Davit), FRAC_PI_2);
    }
    world
}

/// A step, checked, with nothing alive to bite. Its events.
fn step(world: &mut World, input: &Input) -> Vec<Event> {
    world.life.creatures.clear();
    let mut events = Vec::new();
    world.step(input, &mut events);
    world.check_invariants().expect("a sound world");
    events
}

fn steps(world: &mut World, count: u32) -> Vec<Event> {
    (0..count).flat_map(|_| step(world, &Input::NONE)).collect()
}

fn uses(world: &mut World) -> Vec<Event> {
    let mut events = step(world, &Input::NONE.holding(USE));
    events.extend(step(world, &Input::NONE));
    events
}

fn vessel(events: &[Event], what: impl Fn(&VesselEvent) -> bool) -> usize {
    events.iter().filter(|event| matches!(event, Event::Vessel(event) if what(event))).count()
}

fn is_docked(event: &VesselEvent) -> bool {
    matches!(event, VesselEvent::Docked { .. })
}

fn is_undocked(event: &VesselEvent) -> bool {
    matches!(event, VesselEvent::Undocked { .. })
}

/// The corners of a PIKE's drawn hull with all that is fitted to it, from the mesh
/// file.
fn corners() -> Vec<Vec3> {
    let file = std::fs::read_to_string("assets/models.mesh").expect("the models");
    let (mut inside, mut corners) = (false, Vec::new());
    for line in file.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[..] {
            ["solid", name] => inside = ["sub", "sub_pods", "sub_paint_0", "sub_plate", "sub_hold"].contains(&name),
            ["corner", _, x, y, z] if inside => {
                let number = |word: &str| word.parse::<f32>().expect("a number");
                corners.push(vec3(number(x), number(y), number(z)));
            }
            _ => {}
        }
    }
    assert!(corners.len() > 200);
    corners
}

/// How deep a corner of the PIKE is in a block of the boat, as they are drawn.
fn in_the_boat(world: &World, corners: &[Vec3]) -> f32 {
    let (sub, boat) = (pike(world).pose(world.tick), world.crafts.home().pose(world.tick));
    let deep = corners.iter().flat_map(|corner| {
        let at = boat.to_local(sub.to_world(*corner));
        BLOCKS.iter().map(move |b| {
            let sides = [at.x - b.min.x, b.max.x - at.x, at.y - b.min.y, b.max.y - at.y, at.z - b.min.z, b.max.z - at.z];
            sides.into_iter().fold(f32::MAX, f32::min)
        })
    });
    deep.fold(0.0, f32::max)
}

#[test]
fn a_pilot_docks_and_stands_on_deck_and_boards_her_from_there() {
    // From under the water, nose down and askew.
    let mut world = beside(vec3(-60.0, 50.0, -20.0), 1.2, 0.5, true);
    let (id, boat) = (pike(&world).id, world.crafts.home().id);
    assert_eq!(world.prompt(1), Some(Prompt::Dock { craft: id }));
    let was = by_boat(&world);
    let events = uses(&mut world);
    assert_eq!(vessel(&events, is_docked), 1);
    assert_eq!(pike(&world).docked, Some(Host::Craft(boat)));
    let diver = world.crew.get(1);
    assert_eq!((diver.at, diver.pos.ground()), (At::Deck { craft: boat }, station(Does::Davit).ground()));
    assert!((by_boat(&world) - was).length() < 6.0, "she jumped to {:?} from {was:?}", by_boat(&world));

    // Up and level, and nothing of it jumps.
    let mut last = by_boat(&world);
    for _ in 0..240 {
        steps(&mut world, 1);
        let now = by_boat(&world);
        assert!((now - last).length() < 3.0, "from {last:?} to {now:?} in a step");
        last = now;
    }
    let hangs = berth(&world).hang;
    assert!((pike(&world).pos - hangs).length() < 0.1);
    assert!(pike(&world).tilt.abs() < 0.01 && wrapped(pike(&world).heading - world.crafts.home().heading).abs() < 0.01);

    // Down again with her pilot, and let go of on the water.
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: id }));
    let mut events = uses(&mut world);
    assert_eq!(world.crew.get(1).helm(), Some(id));
    assert!(pike(&world).docked.is_some(), "the crane lets her down, and drops nothing");
    let mut took = 0;
    while pike(&world).docked.is_some() {
        let was = pike(&world).pos.z;
        events.extend(steps(&mut world, 1));
        assert!((pike(&world).pos.z - was).abs() < 1.2);
        took += 1;
        assert!(took < 150, "she is at {:?} still", pike(&world).pos);
    }
    assert_eq!(vessel(&events, is_undocked), 1);
    steps(&mut world, 120);
    assert!((pike(&world).pos.z - AFLOAT).abs() < 0.5, "she floats at {}", pike(&world).pos.z);
    assert_eq!(world.crew.get(1).helm(), Some(id));
}

#[test]
fn an_empty_one_is_lifted_from_the_deck_and_one_under_the_keel_is_not() {
    for (off, taken) in [
        (vec3(-67.0, 46.0, AFLOAT), true),
        // Against her side.
        (vec3(-60.0, 32.2, AFLOAT), true),
        (vec3(-67.0, 60.0, -14.0), true),
        (vec3(-67.0, 20.0, -26.0), false),
        (vec3(-67.0, 90.0, AFLOAT), false),
        (vec3(-20.0, 46.0, AFLOAT), false),
    ] {
        let mut world = beside(off, 0.0, 0.0, false);
        let id = pike(&world).id;
        let lift = Some(Prompt::Lift { craft: id });
        assert_eq!(world.prompt(1) == lift, taken, "a PIKE at {off:?}: {:?}", world.prompt(1));
        if taken {
            assert!(Prompt::Lift { craft: id }.words().contains("PIKE"));
            let events = uses(&mut world);
            assert_eq!(vessel(&events, is_docked), 1);
            steps(&mut world, 200);
            assert!((pike(&world).pos - berth(&world).hang).length() < 0.2, "{off:?}: {:?}", by_boat(&world));
            assert_eq!(world.crew.get(1).pos.ground(), station(Does::Davit).ground(), "they stay where they stand");
        }
    }
    // Nor one with somebody at its helm.
    let mut world = beside(vec3(-67.0, 46.0, AFLOAT), 0.0, 0.0, false);
    let (id, boat) = (pike(&world).id, world.crafts.home().id);
    world.step_players(&[1, 2].map(|member| Input { member, ..Input::NONE }), &mut Vec::new());
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos) = (At::Helm { craft: id }, Vec3::ZERO);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Deck { craft: boat }, station(Does::Davit));
    assert_eq!(world.prompt(1), None);
}

/// However she lies by the boat's side as she is taken, she is not drawn up through
/// the hull, the deck or the rail.
#[test]
fn she_is_never_drawn_up_through_the_boat() {
    let corners = corners();
    let mut taken = 0;
    for to in 0..8 {
        for out in 0..8 {
            for along in [-85.0, -67.0, -50.0] {
                let off = vec3(along, 32.3 + out as f32 * 4.0, AFLOAT);
                let mut world = beside(off, to as f32 * PI / 4.0, 0.0, false);
                // On the water as the boat's side has it.
                steps(&mut world, 1);
                if !matches!(world.prompt(1), Some(Prompt::Lift { .. })) {
                    continue;
                }
                taken += 1;
                let begins = in_the_boat(&world, &corners);
                uses(&mut world);
                for _ in 0..200 {
                    steps(&mut world, 1);
                    let deep = in_the_boat(&world, &corners);
                    assert!(deep <= begins + 0.5, "from {off:?}, turned {to}: {deep} in the boat at {:?}, {begins} at first", by_boat(&world));
                }
            }
        }
    }
    assert!(taken > 100, "{taken} were taken");
}

#[test]
fn she_hangs_clear_of_the_boat_and_over_the_waves() {
    let corners = corners();
    let mut world = started("davit");
    let mut rng = Rng::new(3);
    let mut lowest = f32::MAX;
    for _ in 0..2000 {
        world.tick = rng.range_f32(0.0, 60_000.0) as u32;
        let boat = boat_mut(&mut world);
        (boat.heading, boat.lean) = (rng.range_f32(-PI, PI), vec2(rng.range_f32(-0.06, 0.06), rng.range_f32(-0.06, 0.06)));
        let berth = berth(&world);
        let craft = pike_mut(&mut world);
        (craft.pos, craft.heading) = (berth.hang, berth.heading);
        assert!(in_the_boat(&world, &corners) == 0.0);
        let pose = pike(&world).pose(world.tick);
        for corner in &corners {
            let at = pose.to_world(*corner);
            lowest = lowest.min(at.z - swell(at.ground(), world.tick));
        }
    }
    println!("{lowest:.2} over the waves at the least");
    assert!(lowest > 0.0, "{lowest} over the waves");
}

#[test]
fn both_cranes_are_full_and_each_has_its_own() {
    let mut world = started("davit");
    let boat = world.crafts.home().id;
    let ski = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Jetski).expect("a jetski").id;
    let sub = pike(&world).id;
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: sub }));
    world.crew.get_mut(1).pos = station(Does::Crane);
    assert_eq!(world.prompt(1), Some(Prompt::Ride { craft: ski }));
    assert_eq!(world.crafts.docked_in(boat).map(|craft| craft.id), Some(sub));
    assert_eq!(world.crafts.hooked(boat).map(|craft| craft.id), Some(ski));
    let yard = world.yard(boat);
    assert!([boat, sub, ski].iter().all(|id| yard.contains(id)), "{yard:?}");
    // A second PIKE finds the davit taken.
    let at = berth(&world).drop;
    let second = world.add_craft(CraftKind::Pike, at, 0.0);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: second }, Vec3::ZERO);
    assert_eq!(world.prompt(1), Some(Prompt::LeaveHelm { craft: second }));

    let world = started("davit");
    let again = World::load(5, Tuning::default(), &world.save().expect("a save")).expect("its own save");
    let boat = again.crafts.home().id;
    assert!(again.crafts.docked_in(boat).is_some() && again.crafts.hooked(boat).is_some());
    // One saved on its way up hangs at the top.
    let mut world = beside(vec3(-60.0, 50.0, AFLOAT), 1.2, 0.0, false);
    uses(&mut world);
    steps(&mut world, 10);
    let mut again = World::load(5, Tuning::default(), &world.save().expect("a save")).expect("its own save");
    steps(&mut again, 3);
    assert!((pike(&again).pos - berth(&again).hang).length() < 0.1);
}

#[test]
fn she_goes_where_the_boat_goes_and_keeps_her_speed_when_let_go() {
    let mut world = beside(vec3(-67.0, 46.0, AFLOAT), 0.0, 0.0, false);
    uses(&mut world);
    steps(&mut world, 240);
    let boat = world.crafts.home().id;
    world.step_players(&[1, 2].map(|member| Input { member, ..Input::NONE }), &mut Vec::new());
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos) = (At::Helm { craft: boat }, station(Does::Helm));
    let hung = vec3(-67.0, 46.0, 20.0);
    let from = world.crafts.home().pos;
    let both = |world: &mut World, one: Input, mate: Input| {
        world.life.creatures.clear();
        world.step_players(&[Input { member: 1, ..one }, Input { member: 2, ..mate }], &mut Vec::new());
        world.check_invariants().expect("a sound world");
    };
    for part in 0..600 {
        let turns = Input { up: true, left: part % 300 > 220, right: part % 200 < 40, ..Input::NONE };
        both(&mut world, Input::NONE, turns);
        let off = by_boat(&world);
        assert!((off - hung).length() < 8.0, "she hangs at {off:?}");
    }
    assert!((world.crafts.home().pos - from).length() > 200.0);
    // Boarded and let go of under way.
    let ahead = Input { up: true, ..Input::NONE };
    let stands = station(Does::Davit);
    world.crew.get_mut(1).pos = stands;
    both(&mut world, Input::NONE.holding(USE), ahead);
    assert!(world.crew.get(1).helm().is_some());
    let mut took = 0;
    while pike(&world).docked.is_some() {
        both(&mut world, Input::NONE, ahead);
        took += 1;
        assert!(took < 200, "never let go");
    }
    let (sub, boat) = (pike(&world).vel.ground(), world.crafts.home().vel.ground());
    assert!(boat.length() > 20.0 && (sub - boat).length() < 3.0, "{sub:?} by {boat:?}");
}

#[test]
fn she_is_mended_charged_loaded_and_emptied_while_she_hangs() {
    let mut world = started("davit");
    let craft = pike_mut(&mut world);
    (craft.hull.points, craft.torpedoes) = (20, 0);
    craft.hull.power = 5.0;
    craft.hold.add(Good::of_ore(Ore::Copper), 4);
    world.supply.stores.add(Good::Torpedo, 6);
    let had = world.supply.stores.count(Good::of_ore(Ore::Copper));
    steps(&mut world, 900);
    let craft = pike(&world);
    assert!(craft.hull.points > 40 && craft.torpedoes > 0 && craft.hull.power > 20.0, "{} {} {}", craft.hull.points, craft.torpedoes, craft.hull.power);
    assert_eq!(craft.hold.bulk(), 0);
    assert_eq!(world.supply.stores.count(Good::of_ore(Ore::Copper)), had + 4);
}

#[test]
fn a_pilot_who_gets_out_or_leaves_half_way_down_has_her_drawn_up_again() {
    // By their own key.
    let mut world = started("davit");
    let (id, boat) = (pike(&world).id, world.crafts.home().id);
    uses(&mut world);
    steps(&mut world, 25);
    let low = pike(&world).pos.z;
    assert!(low < berth(&world).hang.z - 4.0);
    assert_eq!(world.prompt(1), Some(Prompt::LeaveHelm { craft: id }));
    uses(&mut world);
    let diver = world.crew.get(1);
    assert_eq!((diver.at, diver.pos.ground()), (At::Deck { craft: boat }, station(Does::Davit).ground()));
    steps(&mut world, 240);
    assert!((pike(&world).pos - berth(&world).hang).length() < 0.2);

    // By leaving the match, and they are on the boat when they come back.
    let two = |one: bool| [if one { Input { member: 1, ..Input::NONE } } else { Input::AWAY }, Input { member: 2, ..Input::NONE }];
    let mut world = started("davit");
    world.step_players(&two(true), &mut Vec::new());
    world.step_players(&[Input { member: 1, ..Input::NONE.holding(USE) }, two(true)[1]], &mut Vec::new());
    assert_eq!(world.crew.get(1).helm(), Some(id));
    for _ in 0..25 {
        world.step_players(&two(true), &mut Vec::new());
    }
    for _ in 0..240 {
        world.step_players(&two(false), &mut Vec::new());
        world.check_invariants().expect("a sound world");
    }
    assert!((pike(&world).pos - berth(&world).hang).length() < 0.2);
    for _ in 0..3 {
        world.step_players(&two(true), &mut Vec::new());
    }
    assert_eq!(world.crew.get(1).at, At::Deck { craft: boat });
    world.check_invariants().expect("a sound world");
}

#[test]
fn her_pilot_neither_shoots_nor_cuts_while_the_crane_has_her() {
    let mut world = started("davit");
    uses(&mut world);
    let had = pike(&world).torpedoes;
    let mut hung = 0;
    loop {
        let events = step(&mut world, &Input::NONE.holding(FIRE).holding(MINE));
        if pike(&world).docked.is_none() {
            break;
        }
        hung += 1;
        assert!(!events.iter().any(|event| matches!(event, Event::Fired { .. } | Event::Dry { .. })));
        assert!(world.cutter(1).is_none() && world.arms.torpedoes.is_empty());
        assert_eq!(pike(&world).torpedoes, had);
    }
    assert!(hung > 30, "{hung}");
}

/// Where the ground is too near under the crane she is not let down on it, and where
/// it comes under her on the way she goes up again.
#[test]
fn she_is_not_let_down_on_a_shoal() {
    let mut rng = Rng::new(9);
    let edge = MARGIN + 60.0;
    let (mut shoals, mut tried) = (0, 0);
    while shoals < 12 {
        tried += 1;
        assert!(tried < 200_000, "{shoals} shoals");
        let at = vec2(rng.range_f32(edge, EAST - edge), rng.range_f32(edge, SOUTH - edge));
        // Only the likely ones: the world is not made for each.
        if (0..8).all(|way| floor_height(at.x + trig::cos(way as f32) * 70.0, at.y + trig::sin(way as f32) * 70.0) < -9.0) {
            continue;
        }
        let mut world = started("davit");
        let boat = boat_mut(&mut world);
        (boat.pos, boat.heading) = (at.at_height(0.0), rng.range_f32(-PI, PI));
        let radius = world.tuning.sub.radius;
        let (berth, clear) = (berth(&world), |at: Vec3| !sub::stopped(at, radius));
        if world.boat_aground() || clear(berth.drop) || seabed::solid(berth.hang, 14.0) {
            continue;
        }
        shoals += 1;
        let ski = world.crafts.list.iter().position(|craft| craft.kind == CraftKind::Jetski).expect("a jetski");
        world.crafts.list.remove(ski);
        let craft = pike_mut(&mut world);
        (craft.pos, craft.heading) = (berth.hang, berth.heading);
        assert_eq!(world.prompt(1), None, "at {at:?}");
        // One on deck is told why, by the davit and nowhere else.
        let told = |world: &World| {
            let mut list = DrawList::new();
            world.draw_seat(0, &mut list);
            list.commands().iter().any(|command| matches!(&command.op, Op::Text { text, .. } if text.contains("NO WATER UNDER HER")))
        };
        assert!(told(&world), "nothing says why at {at:?}");
        let mut away = world.clone();
        away.crew.get_mut(1).pos = station(Does::Store);
        assert!(!told(&away));
        // With a pilot in her all the same, she stays up and nothing is in the ground.
        let id = pike(&world).id;
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Helm { craft: id }, Vec3::ZERO);
        pike_mut(&mut world).swing.0.z = -10.0;
        steps(&mut world, 240);
        assert!(pike(&world).docked.is_some());
        assert!((pike(&world).pos.z - self::berth(&world).hang.z).abs() < 0.3, "{:?}", by_boat(&world));
        // And they get out on the deck again.
        assert_eq!(world.prompt(1), Some(Prompt::LeaveHelm { craft: id }));
        uses(&mut world);
        assert!(matches!(world.crew.get(1).at, At::Deck { .. }));
    }
}

/// Where she is let go of there is water under her, and there is some where she comes
/// down: once she could hang in the air over a rise by the boat, with no way to steer.
#[test]
fn she_is_never_left_in_the_air_by_a_shore() {
    let mut rng = Rng::new(21);
    let edge = MARGIN + 60.0;
    let (mut tried, mut down) = (0, 0);
    let made = started("davit");
    let radius = made.tuning.sub.radius;
    while tried < 360 {
        let at = vec2(rng.range_f32(edge, EAST - edge), rng.range_f32(edge, SOUTH - edge));
        let heading = rng.range_f32(-PI, PI);
        let tip = at + Turn3::about_z(heading).apply(dock::PIKE.tip).ground();
        // The likely ones: room right under the crane, and none a little way off.
        let wet = |at: Vec2| !sub::stopped(at.at_height(AFLOAT), radius);
        let near = |far: f32| (0..8).any(|way| !wet(tip + Vec2::from_angle(way as f32 * PI / 4.0) * far));
        let sails = tried % 2 == 1;
        if !wet(tip) || !near(if sails { 25.0 } else { 4.0 }) {
            continue;
        }
        let mut world = made.clone();
        let boat = boat_mut(&mut world);
        (boat.pos, boat.heading) = (at.at_height(0.0), heading);
        world.tick = rng.range_f32(0.0, 60_000.0) as u32;
        if world.boat_aground() {
            continue;
        }
        let berth = berth(&world);
        let craft = pike_mut(&mut world);
        (craft.pos, craft.heading) = (berth.hang, berth.heading);
        let id = pike(&world).id;
        if world.prompt(1) != Some(Prompt::Board { craft: id }) {
            continue;
        }
        tried += 1;
        let boat = world.crafts.home().id;
        world.step_players(&[1, 2].map(|member| Input { member, ..Input::NONE }), &mut Vec::new());
        let mate = world.crew.get_mut(2);
        (mate.at, mate.pos) = (At::Helm { craft: boat }, station(Does::Helm));
        for part in 0..500 {
            world.life.creatures.clear();
            let one = Input { member: 1, ..if part == 0 { Input::NONE.holding(USE) } else { Input::NONE } };
            let two = Input { member: 2, up: sails, ..Input::NONE };
            world.step_players(&[one, two], &mut Vec::new());
        }
        world.check_invariants().expect("a sound world");
        let craft = pike(&world);
        if craft.docked.is_none() {
            down += 1;
            assert_eq!(craft.pos.z.max(AFLOAT), AFLOAT, "by {at:?}, {heading}, under way {sails}: she hangs in the air at {:?}", craft.pos);
        }
    }
    assert!(down > 150, "{down} of {tried} were let down");
}

/// Two on deck who both press to lift her have her lifted, and neither is in her.
#[test]
fn two_who_lift_her_at_once_have_her_lifted() {
    for late in [0, 1, 5, 20] {
        let mut world = beside(vec3(-67.0, 46.0, AFLOAT), 0.0, 0.0, false);
        let (id, boat) = (pike(&world).id, world.crafts.home().id);
        let both = |world: &mut World, one: Input, two: Input| {
            world.life.creatures.clear();
            world.step_players(&[Input { member: 1, ..one }, Input { member: 2, ..two }], &mut Vec::new());
            world.check_invariants().expect("a sound world");
        };
        both(&mut world, Input::NONE, Input::NONE);
        for (member, x) in [(1, 0.0), (2, 1.0)] {
            let diver = world.crew.get_mut(member);
            (diver.at, diver.pos, diver.heading) = (At::Deck { craft: boat }, station(Does::Davit) + vec3(x, 0.0, 0.0), FRAC_PI_2);
        }
        assert_eq!([1, 2].map(|member| world.prompt(member)), [Some(Prompt::Lift { craft: id }); 2]);
        for part in 0..240 {
            let press = |at: u32| if part == at { Input::NONE.holding(USE) } else { Input::NONE };
            both(&mut world, press(0), press(late));
        }
        assert_eq!([1, 2].map(|member| world.crew.get(member).helm()), [None, None], "{late} steps later");
        assert!((pike(&world).pos - berth(&world).hang).length() < 0.2);
        assert_eq!(world.prompt(2), Some(Prompt::Board { craft: id }));
    }
}

/// One who is let down, turns from the boat and sinks sees the sea and not the inside
/// of her hull, and one who floats by the crane not the inside of the sub that hangs.
#[test]
fn no_hull_by_the_davit_holds_a_pilot_s_eye() {
    for script in ["wait:10 use wait:120 ~20,0:26 wait:20 b:90 wait:20", "wait:10 use wait:120 ~20,0:26 wait:20 b:22 wait:120", "wait:10 use wait:120 ~20,0:26 ~0,20:20 up:60"] {
        let script = Script::parse_for::<World>(script).expect("a script");
        let run = Run::from_state(started("davit"), 0, script);
        let mut runner = run.runner();
        let (mut under, mut near) = (0, 0);
        while runner.frame() < run.end() {
            runner.step();
            let world = runner.state();
            let eye = world.view(0).0;
            if world.crew.get(1).helm().is_none() {
                continue;
            }
            assert!(!world.crafts.home().holds(eye, 0.0, world.tick), "step {}: the eye is in the boat at {eye:?}", runner.frame());
            if !water::over_water(eye, world.tick) {
                under += 1;
                near += u32::from((eye - pike(world).pos).length() < 40.0);
            }
        }
        assert!(under > 15 && near > 5, "{under} under the water, {near} of them with the boat behind");
    }
    let mut seen = 0;
    for (off, to) in [(vec3(-12.0, 52.0, AFLOAT), 0.0), (vec3(-120.0, 46.0, AFLOAT), PI), (vec3(-67.0, 90.0, AFLOAT), FRAC_PI_2)] {
        let mut world = started("davit");
        let hung = pike(&world).id;
        let boat = world.crafts.home();
        let (at, heading) = (boat.frame().to_world(off), wrapped(boat.heading + to));
        let id = world.add_craft(CraftKind::Pike, at, heading);
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Helm { craft: id }, Vec3::ZERO);
        for part in 0..300 {
            step(&mut world, &if part < 60 { Input::NONE } else { Input { look: (4, 0), ..Input::NONE } });
            let eye = world.view(0).0;
            let craft = world.crafts.get(hung).expect("it hangs");
            let to = craft.pose(world.tick).to_local(eye);
            assert!(!(to.x.abs() < 19.0 && to.y.abs() < 11.7 && to.z.abs() < 9.9), "from {off:?}, step {part}: the eye is in the hung sub at {to:?}");
            seen += u32::from((eye - world.crafts.get(id).expect("mine").pos).ground().length() < 40.0);
        }
    }
    assert!(seen > 60, "it was in the way in {seen} steps");
}

/// Run against the shores with both cranes full, the boat always comes away again.
#[test]
fn no_shore_holds_the_boat_with_both_cranes_full() {
    let mut rng = Rng::new(5);
    let (mut held, mut tried) = (0, 0);
    while tried < 40 {
        let mut world = started("davit");
        let edge = MARGIN + 60.0;
        let at = vec2(rng.range_f32(edge, EAST - edge), rng.range_f32(edge, SOUTH - edge));
        let thin = (0..16).any(|way| {
            let out = at + Vec2::from_angle(way as f32 * 0.4) * 150.0;
            floor_height(out.x, out.y) > -9.0
        });
        let boat = boat_mut(&mut world);
        (boat.pos, boat.heading) = (at.at_height(0.0), rng.range_f32(-3.0, 3.0));
        if !thin || world.boat_aground() {
            continue;
        }
        tried += 1;
        world.step(&Input::NONE, &mut Vec::new());
        let id = world.crafts.home().id;
        world.crew.get_mut(1).at = At::Helm { craft: id };
        let over = tried % 3;
        for step in 0..900 {
            let wheel = step % 300 > 200;
            let input = Input { up: true, left: over == 1 && wheel, right: over == 2 && wheel, ..Input::NONE };
            world.step(&input, &mut Vec::new());
        }
        let from = world.crafts.home().pos.ground();
        let Some(to) = pilot::open_near(from) else { continue };
        let there = (0..60 * 120).any(|_| {
            let input = pilot::steer(&world, to);
            world.step(&input, &mut Vec::new());
            (world.crafts.home().pos.ground() - to).length() < 70.0
        });
        if !there {
            held += 1;
            println!("held at {:?} on the way to {to:?} from {from:?}", world.crafts.home().pos);
        }
        assert!(world.crafts.docked_in(id).is_some() && world.crafts.hooked(id).is_some());
    }
    assert_eq!(held, 0, "of {tried}");
}

/// Along the whole of her side a swimmer has a way up, and beside it a PIKE they face
/// is what they board.
#[test]
fn a_swimmer_by_the_davit_has_a_ladder_and_the_sub_they_face() {
    let mut world = started("deck");
    let boat = boat_mut(&mut world);
    (boat.pos, boat.heading) = (OPEN.at_height(0.0), 0.4);
    let (frame, id) = (boat.frame(), boat.id);
    let puts = |world: &mut World, off: Vec3, looks: Vec3| {
        let at = frame.to_world(off);
        let (heading, tilt) = heading_tilt(frame.to_world(looks) - at);
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, at, heading, tilt);
    };
    for x in -112..=30 {
        for y in [-32.0, 32.0] {
            let off = vec3(x as f32, y, -4.0);
            puts(&mut world, off, off - vec3(0.0, y, 0.0));
            assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: id }), "at {off:?}");
        }
    }
    let sub = world.add_craft(CraftKind::Pike, frame.to_world(vec3(-67.0, 46.0, AFLOAT)), 0.4);
    let off = vec3(-40.0, 42.0, -4.0);
    puts(&mut world, off, vec3(-67.0, 46.0, -4.0));
    assert_eq!(world.prompt(1), Some(Prompt::Board { craft: sub }));
    puts(&mut world, off, vec3(-22.0, 24.0, -4.0));
    assert_eq!(world.prompt(1), Some(Prompt::Climb { craft: id }));
    // She is not boarded from the water while she hangs.
    let mut world = started("davit");
    let under = berth(&world).drop - vec3(0.0, 0.0, 5.0);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, under);
    assert!(!matches!(world.prompt(1), Some(Prompt::Board { .. })));
}

/// As she goes down by night, her lamp and her pilot's eye come to the water little
/// by little.
#[test]
fn nothing_jumps_for_the_pilot_as_she_is_let_down() {
    let mut world = started("davit");
    // The boat over dark water, where a sub's lamp shows.
    let boat = boat_mut(&mut world);
    (boat.pos, boat.heading) = (OPEN.at_height(0.0), 0.4);
    world.tick = abyss::surface::DAY * 3 / 4;
    let berth = berth(&world);
    let craft = pike_mut(&mut world);
    (craft.pos, craft.heading, craft.lamps) = (berth.hang, berth.heading, true);
    steps(&mut world, 60);
    uses(&mut world);
    let strength = |world: &World| {
        let lamps = world.lamps(&world.view(0).1, None, 400.0, Some(1));
        lamps.iter().filter(|lamp| lamp.tag.0 == "sub").map(|lamp| lamp.strength).fold(0.0, f32::max)
    };
    let eye = |world: &World| world.view(0).0 - world.crafts.home().pos;
    let (mut was, mut lit) = (eye(&world), strength(&world));
    let first = lit;
    for part in 0..150 {
        steps(&mut world, 1);
        let (now, light) = (eye(&world), strength(&world));
        assert!((now - was).length() < 3.5, "step {part}: the eye went {:?}", now - was);
        assert!((light - lit).abs() < 0.12, "step {part}: the lamp went from {lit} to {light}");
        assert!(water::over_water(world.view(0).0, world.tick), "step {part}: the eye went under");
        (was, lit) = (now, light);
    }
    assert!(first == 0.0 && lit > 0.0, "the lamp went from {first} to {lit}");
    assert!(pike(&world).docked.is_none());
}

#[test]
fn she_starts_afloat_with_every_station_in_reach() {
    let mut world = started("davit");
    assert!(!world.boat_aground());
    for (does, wants) in [
        (Does::Chart, "chart"),
        (Does::Refit, "refit"),
        (Does::Davit, "board"),
        (Does::Helm, "helm"),
    ] {
        world.crew.get_mut(1).pos = station(does);
        let prompt = world.prompt(1).unwrap_or_else(|| panic!("nothing at the {wants}"));
        assert!(prompt.words().to_lowercase().contains(wants), "at the {wants}: {}", prompt.words());
    }
    // The floor by the pod's ring is clear of the longer boat.
    assert!(world.tuning.supply.drop.near >= world.crafts.home().kind.bound() + 15.0);
}
