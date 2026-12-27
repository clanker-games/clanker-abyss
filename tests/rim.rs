//! The land at the edge of the map: what stands on the rim, behind it and on its wall.

use std::collections::BTreeSet;

use abyss::rim::{Part, draw_rim, stream_feet};
use abyss::seabed::floor_height;
use abyss::surface::DAY;
use abyss::water::{Hidden, draw_scene};
use abyss::Tuning;
use engine::prelude::*;

fn sea(eye: Vec3, way: Vec3, tick: u32) -> DrawList {
    let mut d = DrawList::new();
    draw_scene(&mut d, Camera3::look(eye, eye + way * 100.0), eye, tick, &Tuning::default().water, Hidden { folds: true, ..Hidden::NOTHING }, 0.0, &|_, _, _| {});
    d.check_scenes().unwrap_or_else(|why| panic!("{why}"));
    d
}

fn places(d: &DrawList, kind: &str) -> Vec<(u32, Vec3, f32)> {
    (d.tagged(kind))
        .map(|command| match &command.op {
            Op::Solid { pos, scale, .. } => (command.tag.expect("a tag").id, *pos, *scale),
            _ => panic!("a {kind} is a solid"),
        })
        .collect()
}

/// Wherever a boat goes there is land with hills behind it all round, and none of it
/// is in the sea.
#[test]
fn hills_stand_behind_the_shore_all_round_and_never_in_the_sea() {
    let all_round = |eye: Vec3, kind: &str| -> Vec<(u32, Vec3, f32)> {
        (0..8).flat_map(|n| places(&sea(eye, Vec2::from_angle(n as f32 * 0.785).at_height(0.0), DAY / 4), kind)).collect()
    };
    let boat = vec3(3072.0, 4380.0, 46.0);
    let ranges = all_round(boat, "range");
    let mut seen = [false; 24];
    for (_, at, size) in &ranges {
        let off = at.ground() - boat.ground();
        seen[((off.angle() + std::f32::consts::PI) / std::f32::consts::TAU * 23.99) as usize] = true;
        assert!(*size > 1.0);
        // The floor's height past the edge of the sea is that of the edge.
        assert!(floor_height(at.x, at.y) > 0.0, "a hill in the sea at {at:?}");
    }
    assert!(seen.iter().filter(|seen| **seen).count() >= 22, "hills round the boat: {seen:?}");
}

/// The woods stand on the ground of the rim and out of the water, each tree is drawn
/// once, and none comes at its full size.
#[test]
fn trees_stand_on_the_land_and_grow_as_one_comes() {
    let south = vec3(0.0, 1.0, 0.0);
    let mut near = 0;
    let mut was: Option<Vec<(u32, Vec3, f32)>> = None;
    for step in 0..40 {
        let eye = vec3(3072.0, 3000.0 + step as f32 * 60.0, 46.0);
        let trees = places(&sea(eye, south, DAY / 4), "tree");
        let ids: BTreeSet<u32> = trees.iter().map(|tree| tree.0).collect();
        assert_eq!(ids.len(), trees.len(), "a tree is drawn twice from {eye:?}");
        for (id, at, size) in &trees {
            let ground = floor_height(at.x, at.y);
            assert!(ground > 5.0 && (-3.0..6.0).contains(&(at.z - ground)), "tree {id} at {at:?}, the ground {ground}");
            let far = (at.ground() - eye.ground()).length();
            near += u32::from(far < 600.0);
            // One not there 60 units back was at the end of sight, or out of view.
            if let Some(was) = &was
                && was.iter().all(|tree| tree.0 != *id)
                && far > 1700.0
            {
                assert!(*size < 0.3 || (at.x - eye.x).abs() > far * 0.5, "tree {id} came {size} large, {far} off");
            }
        }
        was = Some(trees);
    }
    assert!(near > 25, "{near} trees by the shore");
}

#[test]
fn streams_fall_to_the_sea_well_apart() {
    let feet: Vec<Vec2> = stream_feet().collect();
    println!("{feet:?}");
    assert!(feet.len() >= 4, "{} streams", feet.len());
    for (n, foot) in feet.iter().enumerate() {
        assert!((-20.0..1.0).contains(&floor_height(foot.x, foot.y)), "a stream ends at {}", floor_height(foot.x, foot.y));
        assert!(feet[..n].iter().all(|other| (*other - *foot).length() > 700.0));
    }
}

/// What grows on the rim's wall hangs on the wall, keeps under the water, and gives way
/// to an eye that swims by.
#[test]
fn the_wall_under_the_water_has_its_gardens() {
    let eye = vec3(5500.0, 4000.0, -60.0);
    let wall = places(&sea(eye, vec3(1.0, 0.0, 0.0), DAY / 4), "growth");
    assert!((15..400).contains(&wall.len()), "{} growths", wall.len());
    for (_, at, _) in &wall {
        assert!((floor_height(at.x, at.y) - at.z).abs() < 1.5 && at.z < -15.0, "{at:?}");
    }
    let (_, at, whole) = wall.iter().copied().find(|(_, at, _)| (*at - eye).length() > 60.0).expect("one a little way off");
    let by_it = places(&sea(at + vec3(-6.0, 0.0, 6.0), vec3(1.0, 0.0, 0.0), DAY / 4), "growth");
    let left = by_it.iter().find(|(_, there, _)| *there == at).map_or(0.0, |one| one.2);
    assert!(left < whole * 0.3, "it is {left} of {whole} large for an eye in it");
}

/// The near part and the far part of the rim never both have a thing.
#[test]
fn what_stands_on_the_rim_is_in_one_scene() {
    let eye = vec3(3072.0, 5300.0, 46.0);
    let camera = Camera3::look(eye, eye + vec3(0.0, 100.0, 0.0));
    let ids = |part: Part| {
        let mut d = DrawList::new();
        d.scene(camera);
        draw_rim(&mut d, eye, 60, part, &camera, &|at| (at - eye.ground()).length() < 800.0);
        d.end_scene();
        places(&d, "tree").into_iter().map(|tree| tree.0).collect::<BTreeSet<_>>()
    };
    let (near, far) = (ids(Part::Near), ids(Part::Far));
    assert!(near.len() > 20 && far.len() > 20 && near.is_disjoint(&far), "{} near and {} far", near.len(), far.len());
}

/// `start = "shore"` has the boat afloat under the land at the edge of the map, before
/// its woods, and a run from there keeps every rule of a step.
#[test]
fn a_try_can_start_by_the_shore() {
    let world = abyss::World::new(1, Tuning { start: "shore".into(), ..Tuning::default() });
    let mut runner = Run::from_state(world, 0, Script::parse_for::<abyss::World>("up:20 wait:40").expect("a script")).runner();
    for _ in 0..60 {
        runner.step();
        check_runner(&runner).unwrap_or_else(|why| panic!("frame {}: {why}", runner.frame()));
    }
    let mut d = DrawList::new();
    runner.into_state().draw_seat(0, &mut d);
    assert!(d.tagged("tree").count() > 40, "{} trees", d.tagged("tree").count());
}
