//! The parts of the game together, from the shop to the sea: what a crew
//! orders from orbit comes down, and is what they board, fit and build with.

use abyss::base::parts::Part;
use abyss::craft::CraftKind;
use abyss::crew::{At, Prompt};
use abyss::seabed::{BASE_SITE, floor_height};
use abyss::supply::contracts::ContractId;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Command, Place, Refusal};
use abyss::{Tuning, World};
use engine::prelude::*;

/// A crew of two on the boat over the flats where a base goes, with every
/// contract met and the credits for anything.
fn rich() -> World {
    let mut world = World::new(4, Tuning { start: "boat".into(), ..Tuning::default() });
    world.crafts.list[0].pos = BASE_SITE.ground().at_height(0.0);
    let mut world = played(world, "wait:2 | up:1 wait:1");
    world.supply.credits = 100_000;
    for id in ContractId::all() {
        for &(good, count) in id.contract().wants {
            world.supply.stores.add(good, count);
        }
        assert_eq!(asks(&mut world, Command::Send(id)), Ok(()), "{id:?}");
    }
    world.supply.stores = Stock::default();
    world
}

/// `world` after `script`, every step checked, a save of it among them.
fn played(world: World, script: &str) -> World {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    runner.into_state()
}

/// Member 1 at the boat's console.
fn asks(world: &mut World, command: Command) -> Result<(), Refusal> {
    let boat = world.crafts.home().pos.ground();
    let place = Place { stores: true, uplink: true, workshop: true, suits: false, base: false, boat, ..Place::NOWHERE };
    let mut asked = Asked {
        tick: world.tick,
        rng: &mut world.rng,
        ids: &mut world.ids,
        tuning: &world.tuning.supply,
        events: &mut Vec::new(),
    };
    let kit = &mut world.crew.divers[0].kit;
    world.supply.act(1, &command, kit, &place, &mut asked, &|at, _| floor_height(at.x, at.y) < -90.0)
}

/// Put a diver in the water somewhere, looking some way.
fn swims(world: &mut World, member: u8, at: Vec3, heading: f32, tilt: f32) {
    let diver = world.crew.get_mut(member);
    diver.at = At::Water;
    (diver.pos, diver.vel) = (at, Vec3::ZERO);
    (diver.heading, diver.tilt) = (heading, tilt);
}

#[test]
fn a_large_sub_is_ordered_comes_down_and_two_board_her() {
    let mut world = rich();
    assert_eq!(asks(&mut world, Command::Order(Stock::of(&[(Good::Grampus, 1)]))), Ok(()));
    let mut world = played(world, "wait:3000");
    let sub = (world.crafts.list.iter()).find(|craft| craft.kind == CraftKind::Grampus);
    let sub = sub.expect("she came down").clone();
    // Each swims round under her till they find the way in.
    for member in [1, 2] {
        let found = (-20..=20).flat_map(|x| (-6..=6).map(move |y| (x, y))).find(|&(x, y)| {
            let at = sub.pose(world.tick).to_world(vec3(x as f32 * 8.0, y as f32 * 6.0, -46.0));
            swims(&mut world, member, at, 0.0, 0.0);
            world.prompt(member) == Some(Prompt::Climb { craft: sub.id })
        });
        assert!(found.is_some(), "no way in");
    }
    let world = played(world, "use:1 wait:3 | use:1 wait:3");
    for member in [1, 2] {
        assert_eq!(world.crew.get(member).at, At::Deck { craft: sub.id });
    }
}

#[test]
fn a_first_base_is_ordered_hauled_in_and_founded_by_a_swimmer() {
    let mut world = rich();
    let parts = Stock::of(&[(Good::Foundation, 1), (Good::Room, 1), (Good::Hatch, 1)]);
    assert_eq!(asks(&mut world, Command::Order(parts)), Ok(()));
    let world = played(world, "wait:1");
    let drop = world.supply.drops[0].clone();
    let mut world = played(world, "wait:2400");
    // The boat lies beside the pod, which is too heavy for a diver.
    world.crafts.list[0].pos = (drop.at + vec2(50.0, 0.0)).at_height(0.0);
    let mut world = played(world, "wait:200");
    assert_eq!(world.supply.stores.count(Good::Foundation), 1);
    assert!(world.crafts.bases.is_empty());
    let over = BASE_SITE + vec3(0.0, 0.0, 40.0);
    swims(&mut world, 1, over, 0.0, 0.7);
    let world = played(world, "build:1 wait:2");
    assert_eq!(world.crew.get(1).build, Some(Part::Foundation));
    assert!(world.ghost(1).is_some_and(|ghost| ghost.ok.is_ok()), "{:?}", world.ghost(1));
    let world = played(world, "wait:1 fire:1 wait:2");
    assert_eq!(world.crafts.bases.len(), 1);
    assert_eq!(world.supply.stores.count(Good::Foundation), 0);
    // And the room on it, looking down at the foundation.
    let world = played(world, "wait:3");
    assert_eq!(world.crew.get(1).build, Some(Part::Room), "{:?}", world.kits());
    assert!(world.ghost(1).is_some_and(|ghost| ghost.ok.is_ok()), "{:?}", world.ghost(1));
    let world = played(world, "fire:1 wait:2");
    assert_eq!(world.crafts.bases[0].pieces.len(), 2);
}
