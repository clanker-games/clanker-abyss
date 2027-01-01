//! A ladder in the rooms of the GRAMPUS or a base: one press of `use` takes a
//! diver the whole way to the other floor.

use abyss::base::parts::Part;
use abyss::base::plan;
use abyss::craft::hull::Breach;
use abyss::craft::{deck, grampus};
use abyss::crew::{At, Prompt};
use abyss::hud::hints;
use abyss::{Tuning, USE, World};
use engine::prelude::*;

fn world(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    world
}

fn pressed() -> Input {
    Input::NONE.holding(USE)
}

fn step(world: &mut World, inputs: [Input; 2]) {
    world.step_players(&[inputs[0], inputs[1], Input::AWAY, Input::AWAY], &mut Vec::new());
    if let Err(problem) = world.check_invariants() {
        panic!("{problem}");
    }
}

/// Member 1 in the GRAMPUS, so far from a ladder on one of its floors.
fn by_ladder(index: usize, up: bool, off: Vec2) -> World {
    let mut world = world("grampus");
    let ladder = grampus::LADDERS[index];
    let room = if up { ladder.rooms.0 } else { ladder.rooms.1 };
    let diver = world.crew.get_mut(1);
    let craft = diver.aboard().expect("aboard");
    diver.at = At::Deck { craft };
    diver.pos = (ladder.at + off).at_height(grampus::ROOMS[room].floor);
    world
}

fn floor(world: &World, member: u8) -> f32 {
    world.crew.get(member).pos.z
}

#[test]
fn one_press_goes_all_the_way() {
    for index in 0..grampus::LADDERS.len() {
        for up in [true, false] {
            for off in [vec2(0.0, 0.0), vec2(-4.0, 3.0), vec2(2.0, 5.0)] {
                let ladder = grampus::LADDERS[index];
                let from = if up { grampus::LOWER } else { grampus::UPPER };
                if !grampus::WITH_BAY.stands((ladder.at + off).at_height(from), deck::DIVER_RADIUS, 0) {
                    continue;
                }
                for heading in [0.0, 1.5, 3.0, -1.5] {
                    let mut world = by_ladder(index, up, off);
                    world.crew.get_mut(1).heading = heading;
                    let to = if up { grampus::UPPER } else { grampus::LOWER };
                    let Some(prompt) = world.prompt(1) else { panic!("ladder {index}: nothing at {off:?}") };
                    assert_eq!(prompt.words(), if up { "climb up" } else { "climb down" }, "ladder {index} at {off:?}");
                    step(&mut world, [pressed(), Input::AWAY]);
                    let steps = (0..150).position(|_| {
                        step(&mut world, [Input::NONE, Input::AWAY]);
                        floor(&world, 1) == to
                    });
                    assert!(steps.is_some_and(|steps| steps < 80), "ladder {index} at {off:?}: {steps:?} steps");
                    // And there they stand, and may go on, or back.
                    for _ in 0..20 {
                        step(&mut world, [Input::NONE, Input::AWAY]);
                    }
                    assert_eq!((floor(&world, 1), world.crew.get(1).climbs), (to, 0));
                    assert_eq!(world.prompt(1).map(Prompt::words), Some(if up { "climb down" } else { "climb up" }));
                }
            }
        }
    }
}

/// The line under the middle has the one key, and what it does. The bar does not say it
/// again.
#[test]
fn the_line_under_the_middle_says_up_or_down() {
    for up in [true, false] {
        let world = by_ladder(1, up, Vec2::ZERO);
        let mut list = DrawList::new();
        world.draw_lines(0, &mut list);
        let said: Vec<String> = (list.commands().iter())
            .filter_map(|command| match &command.op {
                engine::Op::Text { text, .. } | engine::Op::Button { text, .. } => Some(text.trim().to_string()),
                _ => None,
            })
            .collect();
        let climbs: Vec<&String> = said.iter().filter(|line| line.contains("climb")).collect();
        assert_eq!(climbs, [if up { "climb up" } else { "climb down" }], "{said:?}");
        assert_eq!(said.iter().filter(|line| line.contains("{use}")).count(), 1, "{said:?}");
        assert!(!hints(&world, 1).iter().any(|hint| hint.key.is_some()));
    }
}

/// Another press on the way takes them back, the keys that climb by hand still do,
/// and the way they push does not stop it.
#[test]
fn on_the_way_they_may_turn_back() {
    let mut world = by_ladder(1, true, Vec2::ZERO);
    step(&mut world, [pressed(), Input::AWAY]);
    for _ in 0..20 {
        step(&mut world, [Input { down: true, ..Input::NONE }, Input::AWAY]);
    }
    let half = floor(&world, 1);
    assert!(half > grampus::LOWER + 5.0 && half < grampus::UPPER - 5.0, "half way at {half}");
    step(&mut world, [pressed(), Input::AWAY]);
    for _ in 0..60 {
        step(&mut world, [Input::NONE, Input::AWAY]);
    }
    assert_eq!(floor(&world, 1), grampus::LOWER);
    step(&mut world, [Input::NONE, Input::AWAY]);
    step(&mut world, [pressed(), Input::AWAY]);
    for _ in 0..20 {
        step(&mut world, [Input::NONE, Input::AWAY]);
    }
    let up = floor(&world, 1);
    step(&mut world, [Input { b: true, ..Input::NONE }, Input::AWAY]);
    step(&mut world, [Input::NONE, Input::AWAY]);
    assert!(floor(&world, 1) < up, "down by hand");
    let held = floor(&world, 1);
    step(&mut world, [Input::NONE, Input::AWAY]);
    assert_eq!(floor(&world, 1), held, "and there they hang");
}

/// One goes up as another comes down, in the same steps.
#[test]
fn two_pass_on_one_ladder() {
    let mut world = by_ladder(1, true, Vec2::ZERO);
    step(&mut world, [Input::NONE, pressed()]);
    let (at, down) = (world.crew.get(1).at, grampus::LADDERS[1].at.at_height(grampus::UPPER));
    let mate = world.crew.get_mut(2);
    (mate.at, mate.pos) = (at, down);
    step(&mut world, [Input::NONE, Input::NONE]);
    step(&mut world, [pressed(), pressed()]);
    for _ in 0..90 {
        step(&mut world, [Input::NONE, Input::NONE]);
    }
    assert_eq!((floor(&world, 1), floor(&world, 2)), (grampus::UPPER, grampus::LOWER));
}

/// Out of a flooded room one climbs, whatever leaks in it, but for who looks at the
/// leak: they weld it.
#[test]
fn a_flooded_room_is_climbed_out_of() {
    let mut world = by_ladder(1, true, Vec2::ZERO);
    let id = world.crew.get(1).aboard().expect("aboard");
    let ladder = grampus::LADDERS[1];
    let breach = Breach { id: 9000, room: grampus::BAY as u8, at: vec3(ladder.at.x - 6.0, -26.0, grampus::LOWER + 8.0), welded: 0 };
    let hull = &mut world.crafts.get_mut(id).expect("her").hull;
    hull.breaches.push(breach);
    hull.water[grampus::BAY] = 0.95;
    world.crew.get_mut(1).heading = -std::f32::consts::FRAC_PI_2;
    assert!(matches!(world.prompt(1), Some(Prompt::Weld { .. })), "{:?}", world.prompt(1));
    world.crew.get_mut(1).heading = 1.0;
    assert_eq!(world.prompt(1).map(Prompt::words), Some("climb up"));
    step(&mut world, [pressed(), Input::AWAY]);
    for _ in 0..80 {
        step(&mut world, [Input::NONE, Input::AWAY]);
    }
    assert_eq!(floor(&world, 1), grampus::UPPER);
}

/// Three floors of shafts: from the middle one, one who looks down goes down and any
/// other up, a floor at a time.
#[test]
fn a_base_of_three_floors_is_climbed_floor_by_floor() {
    let mut world = world("base");
    let id = world.crew.get(1).aboard().expect("in the base");
    let base = world.crafts.base_mut(id).expect("the base");
    let shaft = base.pieces.iter().find(|piece| piece.part == Part::Shaft).cloned();
    let cell = shaft.map_or([-2, 0, 0], |piece| piece.cell);
    base.pieces.retain(|piece| piece.cell[0] != cell[0] || piece.cell[1] != cell[1]);
    for up in 0..3 {
        base.pieces.push(abyss::base::Piece { id: 8000 + up as u32, part: Part::Shaft, cell: [cell[0], cell[1], up], side: 0, alone: None });
    }
    let rooms = base.airy().count();
    base.hull.water.resize(rooms, 0.0);
    let inside = plan::inside(base);
    let ends: Vec<f32> = (0..3).map(|up| plan::middle(Part::Shaft, [cell[0], cell[1], up]).z).collect();
    let foot = plan::middle(Part::Shaft, [cell[0], cell[1], 0]);
    assert_eq!(inside.ladders.len(), 2);
    let deck = inside.deck();
    let middle = foot.ground().at_height(ends[1]);
    assert!(deck.climb(middle, 1.0).is_some_and(|at| at.z > ends[1]), "up from the middle");
    assert!(deck.climb(middle, -1.0).is_some_and(|at| at.z < ends[1]), "and down");
    assert!(deck.stands(foot, deck::DIVER_RADIUS, 0));
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.tilt) = (At::Deck { craft: id }, foot, 0.0);
    let press = |world: &mut World, tilt: f32| {
        world.crew.get_mut(1).tilt = tilt;
        world.step_players(&[Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY], &mut Vec::new());
        world.step_players(&[pressed(), Input::AWAY, Input::AWAY, Input::AWAY], &mut Vec::new());
        for _ in 0..90 {
            world.step_players(&[Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY], &mut Vec::new());
        }
        floor(world, 1)
    };
    assert_eq!(press(&mut world, 0.0), ends[1], "one floor up");
    assert_eq!(press(&mut world, 0.0), ends[2], "and one more");
    assert_eq!(press(&mut world, 0.0), ends[1], "down from the top, however they look");
    assert_eq!(press(&mut world, 0.8), ends[0], "and down, looking down");
}

/// A rollback makes the same climb again.
#[test]
fn a_climb_made_again_is_the_same() {
    let mut world = by_ladder(2, true, vec2(3.0, 3.0));
    step(&mut world, [pressed(), Input::AWAY]);
    for _ in 0..12 {
        step(&mut world, [Input::NONE, Input::AWAY]);
    }
    let text = serde_json::to_string(&world).expect("it is data");
    let mut again: World = serde_json::from_str(&text).expect("and back");
    for _ in 0..40 {
        step(&mut world, [Input::NONE, Input::AWAY]);
        step(&mut again, [Input::NONE, Input::AWAY]);
    }
    assert_eq!(world.crew, again.crew);
}
