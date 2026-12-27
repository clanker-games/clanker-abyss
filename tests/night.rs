//! What makes dark water look like water: the moon and its light on the waves, the
//! blue of the shallows at night, and the sparks about what moves.

use std::collections::BTreeMap;

use abyss::crew::At;
use abyss::surface::DAY;
use abyss::water::{Hidden, draw_scene};
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

const NOON: u32 = DAY / 4;
const NIGHT: u32 = DAY * 8 / 10;
/// Over the reef, toward the moon.
const OVER: Vec3 = vec3(3072.0, 4380.0, 46.0);

fn sea(eye: Vec3, way: Vec3, tick: u32) -> DrawList {
    let mut d = DrawList::new();
    draw_scene(&mut d, Camera3::look(eye, eye + way * 100.0), eye, tick, &Tuning::default().water, Hidden::NOTHING, 0.0, &|_, _, _| {});
    d.check_scenes().unwrap_or_else(|why| panic!("{why}"));
    d
}

/// Each thing of a kind, by its number: where it is and how strongly it shines.
fn those(d: &DrawList, kind: &str) -> BTreeMap<u32, (Vec3, f32)> {
    (d.tagged(kind))
        .map(|command| match &command.op {
            Op::Solid { pos, dress, .. } => (command.tag.expect("a tag").id, (*pos, dress.shine.unwrap_or(0.0))),
            _ => panic!("a {kind} is a solid"),
        })
        .collect()
}

#[test]
fn the_moon_and_its_light_are_there_at_night_alone() {
    let west = vec3(-0.8, -0.6, -0.1);
    let under = vec3(3072.0, 4300.0, -40.0);
    for (eye, kind) in [(OVER, "moon"), (OVER, "glint"), (under, "glint")] {
        assert_eq!(those(&sea(eye, west, NOON), kind).len(), 0, "{kind} by day");
        assert!(!those(&sea(eye, west, NIGHT), kind).is_empty(), "no {kind} at night");
    }
    let path = those(&sea(OVER, west, NIGHT), "glint");
    assert!((40..500).contains(&path.len()), "{} glints", path.len());
    for (at, _) in path.values() {
        let off = at.ground() - OVER.ground();
        assert!(off.dot(vec2(-0.8, -0.6)) > off.length() * 0.6, "a glint at {off:?}, away from the moon");
        assert!(at.z.abs() < 8.0, "a glint {} up", at.z);
    }
    // None so deep that the waves are out of sight.
    assert_eq!(those(&sea(vec3(3072.0, 1000.0, -900.0), west, NIGHT), "glint").len(), 0);
}

/// A glint stays where it is as the eye goes by, and comes and goes little by little.
#[test]
fn the_glints_stay_in_place_and_never_flash() {
    let west = vec3(-0.8, -0.6, -0.1);
    let mut kept = 0;
    let mut was = those(&sea(OVER, west, NIGHT), "glint");
    for step in 1..60 {
        let is = those(&sea(OVER + vec3(0.6, 0.2, 0.0) * step as f32, west, NIGHT + step), "glint");
        for (id, (at, shine)) in &is {
            let (from, before) = was.get(id).copied().unwrap_or((*at, 0.0));
            assert!((*at - from).ground().length() < 0.01, "a glint went from {from:?} to {at:?}");
            assert!((shine - before).abs() < 0.32, "a glint went from {before} to {shine} in a step");
            kept += 1;
        }
        was = is;
    }
    assert!(kept > 2000, "{kept}");
}

fn mean(world: &World) -> [f32; 3] {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    let picture = rasterize_at(&d, Assets::of::<World>().expect("the assets load"), CANVAS_SIZE, Overlay::Off);
    let mut sum = [0.0; 3];
    for y in 200..340 {
        for x in 300..470 {
            let color = picture.pixel(x, y);
            for (sum, part) in sum.iter_mut().zip([color.r, color.g, color.b]) {
                *sum += f32::from(part) / (140.0 * 170.0);
            }
        }
    }
    sum
}

/// The sand of the reef was brown at night, as dry land is.
#[test]
fn the_floor_is_blue_and_dark_by_the_moon() {
    let mut world = World::new(1, Tuning { start: "dive".into(), ..Tuning::default() });
    world.tick = NOON;
    let day = mean(&world);
    world.tick = NIGHT;
    let night = mean(&world);
    println!("day {day:.0?}, night {night:.0?}");
    assert!(day[0] > day[2], "by day the sand is sand: {day:?}");
    assert!(night[2] > night[0] + 15.0, "by night it is under water: {night:?}");
    assert!(night[1] < day[1] * 0.65, "and dark: {night:?}");
}

/// A diver who swims in the dark leaves sparks behind that stay where they are; one
/// who holds still, or swims by day, has none.
#[test]
fn what_moves_in_dark_water_wakes_sparks() {
    let at = |vel: Vec3, tick: u32| {
        let mut world = World::new(1, Tuning { start: "dive".into(), ..Tuning::default() });
        world.tick = tick;
        assert_eq!(world.crew.divers[0].at, At::Water);
        world.crew.divers[0].vel = vel;
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        (world.crew.divers[0].pos, those(&d, "spark"))
    };
    let swims = vec3(0.0, -30.0, 6.0);
    assert!(at(swims, NOON).1.is_empty(), "by day");
    assert!(at(Vec3::ZERO, NIGHT).1.is_empty(), "about one who is still");
    let (pos, sparks) = at(swims, NIGHT);
    println!("{} sparks", sparks.len());
    assert!((6..=220).contains(&sparks.len()), "{} sparks", sparks.len());
    for (spark, _) in sparks.values() {
        assert!((*spark - pos).length() < 40.0);
    }
}
