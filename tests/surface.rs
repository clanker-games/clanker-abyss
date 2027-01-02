//! The water's surface, the day, and the water's look.

use abyss::seabed::{CAY, CELL, Zone};
use abyss::surface::{DAY, ISLE_CELLS, TILE, daylight, riding, sky_at, swell};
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

/// Near tiles of the waves are cut finer than far ones: where two of different kinds
/// met, the dark of the night showed between their edges.
#[test]
fn seen_from_below_the_fine_waves_and_the_coarse_ones_meet_with_no_gap() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let edges = |name: &str| {
        let mesh = assets.mesh(name).expect("a solid of the waves");
        let mut sides: Vec<Vec<[i32; 3]>> = vec![Vec::new(); 4];
        for facet in mesh.triangles() {
            for n in 0..3 {
                let [a, b] = [n, (n + 1) % 3].map(|n| {
                    let at = &mesh.corners()[facet.corners[n]];
                    [at.x, at.y, at.height].map(|v| (v * 100.0).round() as i32)
                });
                // Which side of the tile it lies along, with a nudge of a corner in
                // or out of it: a side of one triangle only, more or less so.
                for (side, (axis, at)) in [(0, 0.0), (0, TILE), (1, 0.0), (1, TILE)].into_iter().enumerate() {
                    let near = |v: [i32; 3]| (v[axis] as f32 / 100.0 - at).abs() < 6.0;
                    if near(a) && near(b) {
                        sides[side].extend([a, b]);
                    }
                }
            }
        }
        for side in &mut sides {
            side.sort_unstable();
            side.dedup();
        }
        sides
    };
    let (fine, coarse) = (edges("swell_under"), edges("swell_under_far"));
    for (fine, coarse) in fine.iter().zip(&coarse) {
        assert_eq!(fine.len(), 13, "a tile is 12 cells wide");
        assert_eq!(fine, coarse, "a corner of one is none of the other");
    }
}

/// A tile of the waves goes from mesh to mesh as the eye comes near it, many times a
/// minute on a jetski: no more than so much of it may come or go at once.
#[test]
fn the_waves_ahead_of_a_fast_craft_thin_out_little_by_little() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let shares: Vec<f32> = (0..)
        .map_while(|n| assets.mesh(&format!("swell_{n}")))
        .map(|mesh| {
            let areas = mesh.triangles().iter().map(|facet| {
                let [a, b, c] = facet.corners.map(|n| vec2(mesh.corners()[n].x, mesh.corners()[n].y));
                ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() * 0.5
            });
            areas.sum::<f32>() / (TILE * TILE)
        })
        .collect();
    assert!(shares[0] < 0.05 && shares[shares.len() - 1] > 0.95, "{shares:?}");
    for two in shares.windows(2) {
        assert!(two[0] < two[1] && two[1] - two[0] < 0.2, "a jump of {two:?}");
    }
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

/// The floor comes out of the dark of the water, in one color, where it was cut off by
/// its square pieces against a pale sea; and what of the crater's rim is hidden by the
/// water's haze is under the land that is drawn over the water, or it stood blue
/// against the hills.
#[test]
fn from_over_the_water_the_floor_has_no_edge_and_the_hills_are_not_blue() {
    let assets = Assets::of::<World>().expect("the assets load");
    for eye in [vec3(3072.0, 1000.0, 14.0), vec3(3072.0, 850.0, 40.0), vec3(3072.0, 2500.0, 2.5)] {
        let frame = rasterize_at(&drawn(eye, 60), assets, abyss::CANVAS_SIZE, Overlay::Off).to_image();
        let water = sky_at(60).water;
        let low = (240..360).flat_map(|y| (0..640).map(move |x| (x, y)));
        // The rest is glints of the waves.
        let dark = low.filter(|&(x, y)| frame.pixel(x, y) == water).count();
        assert!(dark * 10 > 640 * 120 * 8, "{dark} pixels of dark water from {eye:?}");
    }
    let (piece, isle) = (15.0 * CELL as f32, (ISLE_CELLS * CELL) as f32);
    let mut met = 0;
    for (x, y) in [(3072.0, 1000.0), (3072.0, 700.0), (3072.0, 5400.0), (700.0, 4300.0), (900.0, 900.0), (5300.0, 3000.0)] {
        let list = drawn(vec3(x, y, 20.0), 60);
        let corners = |tag: &'static str| {
            list.tagged(tag).filter_map(|command| match command.op {
                Op::Solid { name, pos, .. } => Some((name, pos)),
                _ => None,
            })
        };
        let isles: Vec<&str> = corners("isle").map(|(name, _)| name).collect();
        for mesh in assets.meshes() {
            let Some((column, row)) = mesh.name().strip_prefix("isle_").and_then(|rest| rest.split_once('_')) else { continue };
            let [left, top] = [column, row].map(|n| n.parse::<f32>().expect("a number") * isle);
            let on = |(_, at): (&str, Vec3)| at.x < left + isle && left < at.x + piece && at.y < top + isle && top < at.y + piece;
            if corners("sea").any(on) {
                met += 1;
                assert!(isles.contains(&mesh.name()), "{} is blue from {x}, {y}", mesh.name());
            }
        }
    }
    assert!(met > 40, "{met} pieces of land");
}

/// What stands on a deck has shadows as fine as before the murk was pushed back: the
/// picture they are read from is of one size however far it reaches.
#[test]
fn shadows_over_the_water_are_cast_no_farther_than_they_need() {
    let reaches = |eye: Vec3| -> Vec<f32> {
        let list = drawn(eye, 60);
        list.commands().iter().filter_map(|c| match &c.op {
            Op::Scene { shadows, .. } => shadows.as_ref().map(|shadows| shadows.reach),
            _ => None,
        }).collect()
    };
    assert_eq!(reaches(OVER), [280.0]);
    assert_eq!(reaches(vec3(3072.0, 4380.0, -30.0)), [Tuning::default().water.shadow_reach]);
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
    let shallow = vec3(3100.0, 4290.0, -52.0);
    let (now, soon) = (strokes(shallow, 60), strokes(shallow, 180));
    assert!((60..400).contains(&now.len()), "{} strokes", now.len());
    assert_ne!(now, soon, "they wander");
    assert_eq!(now, strokes(shallow, 60), "and are the same for every seat");
    let night = (abyss::surface::DAY as f32 * 0.8) as u32;
    assert!(strokes(shallow, night).is_empty(), "none by night");
    assert!(strokes(shallow.ground().at_height(12.0), 60).is_empty(), "none for an eye over the water");
    assert!(strokes(vec3(3072.0, 1000.0, -960.0), 60).is_empty(), "none in the trench");
}
