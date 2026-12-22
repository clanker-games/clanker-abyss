//! The water's surface, the day, and the water's look.

use abyss::seabed::{CAY, Zone};
use abyss::surface::{DAY, TILE, daylight, riding, sky_at, swell};
use abyss::water::{Hidden, Side, draw_scene, look, over_water};
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

const OVER: Vec3 = vec3(3072.0, 4380.0, 46.0);

fn drawn(eye: Vec3, tick: u32) -> DrawList {
    let mut d = DrawList::new();
    let camera = Camera3::look(eye, eye + vec3(0.0, -100.0, -30.0));
    draw_scene(&mut d, camera, eye, tick, &Tuning::default().water, Hidden::NOTHING, 0.0, &|_, _, _| {});
    d
}

#[test]
fn the_waves_are_low_repeat_across_a_tile_and_never_jump() {
    for n in 0..400 {
        let at = vec2(n as f32 * 13.7, n as f32 * 29.3);
        for tick in [0, 77, 5000, 192 * 60 - 1, 192 * 60] {
            let here = swell(at, tick);
            assert!(here.abs() < 3.1, "{here} at step {tick}");
            assert!((swell(at + vec2(TILE, -TILE), tick) - here).abs() < 0.02);
            // Where the drift starts over as anywhere else.
            assert!((swell(at, tick + 1) - here).abs() < 0.05, "a jump at step {tick}");
        }
    }
    let (lift, turn) = riding(OVER.ground(), 0.7, 150.0, 900);
    assert!(lift.abs() < 3.1);
    assert!(turn.apply(vec3(0.0, 0.0, 1.0)).z > 0.98, "a long boat lies near level");
}

#[test]
fn a_game_starts_in_daylight_and_the_night_is_a_fifth_of_a_day() {
    assert_eq!(daylight(0).0, 1.0);
    let dark = (0..DAY).step_by(60).filter(|&tick| daylight(tick).0 < 0.2).count();
    let share = dark as f32 / (DAY / 60) as f32;
    assert!((0.15..0.3).contains(&share), "{share} of the day is night");
    assert_eq!(daylight(DAY), daylight(0));
    assert!(sky_at(DAY * 8 / 10).top.b < sky_at(0).top.b);
}

#[test]
fn an_eye_over_the_water_sees_the_sky_the_reef_and_the_waves_in_three_scenes() {
    assert!(over_water(OVER, 60) && !over_water(vec3(3072.0, 4380.0, -4.0), 60));
    let list = drawn(OVER, 60);
    let scenes = (list.commands().iter()).filter(|c| c.op.name() == "scene").count();
    assert_eq!(scenes, 3);
    for tag in ["open_sea", "shore", "sea", "wave", "cloud"] {
        assert!(list.tagged(tag).count() > 0, "no {tag}");
    }
    // The cay is drawn over the water, where it stands out of it.
    let by_cay = drawn(CAY.at_height(40.0) + vec3(0.0, 160.0, 0.0), 60);
    assert!(by_cay.tagged("isle").count() > 0);
}

#[test]
fn an_eye_under_the_water_sees_one_scene_with_the_waves_over_it() {
    let list = drawn(vec3(3072.0, 4380.0, -30.0), 60);
    let scenes = (list.commands().iter()).filter(|c| c.op.name() == "scene").count();
    assert_eq!(scenes, 1);
    assert!(list.tagged("wave").count() > 0);
    // From deep down the surface is out of sight, and is not drawn.
    assert_eq!(drawn(vec3(3072.0, 1000.0, -900.0), 60).tagged("wave").count(), 0);
}

#[test]
fn the_water_darkens_with_depth_and_at_night_and_each_zone_has_its_color() {
    let tuning = Tuning::default().water;
    let bright = |c: Color| u32::from(c.r) + u32::from(c.g) + u32::from(c.b);
    let at = |x, y, z, tick| look(vec3(x, y, z), tick, &tuning);
    let reef = at(3072.0, 4300.0, -30.0, 0);
    let trench = at(3072.0, 800.0, -950.0, 0);
    assert!(bright(trench.far) * 3 < bright(reef.far));
    assert!(bright(at(3072.0, 4300.0, -30.0, DAY * 8 / 10).far) < bright(reef.far));
    let kelp = at(1330.0, 4130.0, -90.0, 0);
    assert_eq!(Zone::at(vec2(1330.0, 4130.0)), Zone::Kelp);
    assert!(kelp.far.g > kelp.far.b, "the forest's water is green: {:?}", kelp.far);
    let vents = at(1430.0, 1930.0, -520.0, 0);
    assert!(vents.far.r > vents.far.b, "the vents' water is red: {:?}", vents.far);
}

#[test]
fn every_picture_of_the_sea_takes_only_what_the_assets_have() {
    let assets = Assets::of::<World>().expect("the assets load");
    for eye in [OVER, vec3(4430.0, 2530.0, -330.0), vec3(2640.0, 4470.0, -200.0)] {
        let frame = rasterize_at(&drawn(eye, 60), assets, abyss::CANVAS_SIZE, Overlay::Off);
        assert!(frame.to_image().rgb().iter().any(|&v| v > 40));
    }
    let mut sides = Vec::new();
    let sides_seen = std::cell::RefCell::new(&mut sides);
    let mut d = DrawList::new();
    let camera = Camera3::look(OVER, OVER + vec3(1.0, 0.0, 0.0));
    draw_scene(&mut d, camera, OVER, 0, &Tuning::default().water, Hidden::NOTHING, 0.0, &|_, side, _| {
        sides_seen.borrow_mut().push(side);
    });
    assert_eq!(sides, [Side::Under, Side::Over]);
}

#[test]
fn the_reef_is_thick_with_fish_and_the_vents_smoke() {
    let reef = drawn(vec3(3130.0, 4290.0, -30.0), 60);
    assert!(reef.tagged("fish").count() > 20, "{} fish", reef.tagged("fish").count());
    let vents = drawn(vec3(1430.0, 1950.0, -480.0), 60);
    assert!(vents.tagged("smoke").count() > 10);
}

#[test]
fn the_light_of_the_waves_wanders_on_a_shallow_floor_by_day() {
    let strokes = |eye: Vec3, tick: u32| {
        let mut list = DrawList::new();
        list.scene(Camera3::look(eye, eye + vec3(50.0, 0.0, -20.0)));
        abyss::seabed::draw(&mut list, eye, 300.0, tick, Hidden::NOTHING);
        list.end_scene();
        let lit = list.commands().iter().filter(|c| c.tag.as_ref().is_some_and(|tag| tag.kind == "light"));
        lit.map(|command| format!("{:?}", command.op)).collect::<Vec<_>>()
    };
    let shallow = vec3(3100.0, 4290.0, -20.0);
    let (now, soon) = (strokes(shallow, 60), strokes(shallow, 180));
    assert!((60..400).contains(&now.len()), "{} strokes", now.len());
    assert_ne!(now, soon, "they wander");
    assert_eq!(now, strokes(shallow, 60), "and are the same for every seat");
    let night = (abyss::surface::DAY as f32 * 0.8) as u32;
    assert!(strokes(shallow, night).is_empty(), "none by night");
    assert!(strokes(shallow.ground().at_height(12.0), 60).is_empty(), "none for an eye over the water");
    assert!(strokes(vec3(3072.0, 1000.0, -960.0), 60).is_empty(), "none in the trench");
}
