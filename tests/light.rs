//! What gives light and the grade over it (the engine's A194): every lit solid
//! says how strongly it shines and goes out before the murk's end, and the
//! grade keeps apart the colors a player tells apart, with the effects or
//! without, for a player may turn them off.

use abyss::seabed::{DEEPEST, Ore};
use abyss::water::{LIGHT, LIT, SHADE, finish, glow, grade, look, shine};
use abyss::{Tuning, World};
use engine::Haze;
use engine::assets::Assets;
use engine::prelude::*;

const STARTS: [&str; 12] =
    ["boat", "deck", "dive", "dusk", "deep", "sub", "ore", "slope", "trench", "hunt", "grampus", "base"];

fn assets() -> &'static Assets {
    Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"))
}

fn staged(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn seen(world: &World) -> DrawList {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    d
}

/// The murk of a list's last scene, and where its eye is.
fn murk(d: &DrawList) -> (Option<Haze>, Vec3) {
    let mut scenes = d.commands().iter().filter_map(|command| match &command.op {
        Op::Scene { camera, mood, .. } => Some((mood.haze, camera.from)),
        _ => None,
    });
    scenes.next_back().expect("a scene")
}

#[test]
fn each_frame_is_finished_once_after_its_scenes_and_before_its_glints() {
    for start in STARTS {
        let d = seen(&staged(start));
        d.check_finish().unwrap_or_else(|why| panic!("{start}: {why}"));
        let at = d.commands().iter().position(|command| matches!(command.op, Op::Finish { .. }));
        let at = at.unwrap_or_else(|| panic!("{start} has no finish"));
        let marks = ["glint", "find_lamp", "ping"];
        for (index, command) in d.commands().iter().enumerate() {
            if command.tag.as_ref().is_some_and(|tag| marks.contains(&tag.kind)) {
                assert!(index > at, "{start}: {:?} is graded", command.tag);
            }
        }
    }
}

/// A solid with lit triangles shines whole unless told, which is right in a
/// room and wrong in the murk, that hides only half of a light.
#[test]
fn every_lit_solid_is_told_how_strongly_and_nothing_shines_past_the_murk() {
    let mut lit = 0;
    for start in STARTS {
        let d = seen(&staged(start));
        let (haze, eye) = murk(&d);
        let full = haze.map_or(f32::MAX, |haze| haze.full);
        for command in d.commands() {
            let tag = command.tag.as_ref();
            if tag.is_some_and(|tag| tag.kind == "inside") {
                continue;
            }
            let (at, dress) = match &command.op {
                Op::Solid { name, pos, dress, .. } => {
                    let marked = assets().mesh(name).expect("a known solid").shines();
                    assert_eq!(marked, dress.shine.is_some(), "{start}: {name} of {tag:?}: {:?}", dress.shine);
                    (*pos, dress)
                }
                Op::Block { center, dress, .. } => (*center, dress),
                _ => continue,
            };
            let strong = dress.shine.unwrap_or(0.0);
            if strong > 0.0 {
                lit += 1;
                // A part may be a little nearer or farther than its whole.
                let most = shine(at, eye, full) + 0.35;
                assert!(strong <= most, "{start}: {tag:?} shines {strong} at {} of {full}", (at - eye).length());
            }
        }
    }
    assert!(lit > 100, "only {lit} lights");
}

#[test]
fn a_light_goes_out_before_the_reach_without_a_jump() {
    let (eye, reach) = (vec3(10.0, 20.0, -300.0), 300.0);
    let at = |off: f32| shine(eye + vec3(off, 0.0, 0.0), eye, reach);
    assert_eq!(at(0.0), 1.0);
    assert_eq!(at(150.0), 1.0);
    assert_eq!(at(300.0), 0.0);
    assert_eq!(at(900.0), 0.0);
    for off in 0..300 {
        let (near, next) = (at(off as f32), at(off as f32 + 1.0));
        assert!(next <= near && near - next < 0.01, "{off}: {near} then {next}");
    }
}

#[test]
fn a_lamp_that_is_off_or_has_no_power_gives_no_light() {
    let strongest = |world: &World, kind: &str| {
        let d = seen(world);
        let shines = d.tagged(kind).filter_map(|command| match &command.op {
            Op::Solid { dress, .. } => dress.shine,
            _ => None,
        });
        shines.fold(0.0, f32::max)
    };
    let mut world = staged("trench");
    assert!(strongest(&world, "sub") > 0.9);
    let id = world.crafts.list.iter().position(|craft| craft.lamps && !craft.kind.walked()).expect("a sub");
    world.crafts.list[id].lamps = false;
    assert_eq!(strongest(&world, "sub"), 0.0);
    // A diver's lamp, by the lens alone: the rest of what they wear stays lit.
    let mut world = staged("deep");
    let lens = |world: &World| {
        let d = seen(world);
        let found = d.tagged("diver").find_map(|command| match &command.op {
            Op::Solid { name, dress, .. } if name.starts_with("diver_lamp") => dress.shine,
            _ => None,
        });
        found.expect("a lamp on the shoulder")
    };
    world.crew.divers[0].lamp = true;
    assert!(lens(&world) > 0.9);
    world.crew.divers[0].lamp = false;
    assert_eq!(lens(&world), 0.0);
}

/// The depths the grade is tried at, from the deck to the trench's floor.
fn depths() -> impl Iterator<Item = f32> {
    (0..=6).map(|part| DEEPEST * part as f32 / 6.0)
}

/// The mean color of a solid's picture in the sea's light, seen from its front
/// above at `depth`, with the effects or as a player who turned them off sees it.
fn mean(name: &'static str, depth: f32, effects: bool) -> [f32; 3] {
    const SIDE: u32 = 72;
    let draw = |solid: bool, effects: bool| {
        let mesh = assets().mesh(name).expect("a known solid");
        let mut d = DrawList::new();
        d.clear(Color::rgb(6, 18, 40));
        let far = mesh.reach() * 2.6;
        d.scene(Camera3::look(vec3(far, far * 0.3, far * 0.5), vec3(0.0, 0.0, mesh.reach() * 0.35)))
            .light(LIGHT)
            .soft()
            .tint(LIT, SHADE);
        if solid {
            abyss::pieces::solid(&mut d, name, Vec3::ZERO, 1.0);
        }
        d.end_scene();
        finish(&mut d, vec3(0.0, 0.0, -depth), 0, false);
        if !effects {
            d.leave_out_finish();
        }
        rasterize_at(&d, assets(), (SIDE, SIDE), Overlay::Off)
    };
    // Its own pixels, not its halo's.
    let (bare, empty) = (draw(true, false), draw(false, false));
    let picture = draw(true, effects);
    let (mut sum, mut count) = ([0.0; 3], 0.0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            if bare.pixel(x, y) != empty.pixel(x, y) {
                let color = picture.pixel(x, y);
                for (sum, v) in sum.iter_mut().zip([color.r, color.g, color.b]) {
                    *sum += f32::from(v);
                }
                count += 1.0;
            }
        }
    }
    assert!(count > 200.0, "{name} is {count} pixels");
    sum.map(|sum| sum / count)
}

fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum::<f32>().sqrt()
}

/// Every two of these stay as far apart as `least`, of 441 for black and white,
/// with the effects off and with them on at every depth, and no two come much
/// nearer to each other by the effects than they are without.
fn stay_apart(names: &[&'static str], least: f32) {
    let plain: Vec<_> = names.iter().map(|name| mean(name, 0.0, false)).collect();
    let mut nearest = (f32::MAX, String::new());
    for depth in depths() {
        let shown: Vec<_> = names.iter().map(|name| mean(name, depth, true)).collect();
        for a in 0..names.len() {
            for b in 0..a {
                let (before, after) = (apart(plain[a], plain[b]), apart(shown[a], shown[b]));
                let what = format!("{} and {} at {depth}: {before:.0} apart, {after:.0} with the effects", names[a], names[b]);
                assert!(before >= least && after >= least && after >= before * 0.85, "{what}");
                if after < nearest.0 {
                    nearest = (after, what);
                }
            }
        }
    }
    println!("nearest: {}", nearest.1);
}

#[test]
fn the_ores_stay_as_far_apart_as_they_are_without_the_effects() {
    let shards: Vec<_> = Ore::ALL.into_iter().filter(|&ore| ore != Ore::Kelp).map(Ore::shard).collect();
    // Copper and scrap are the nearest, 20 apart with no effects either.
    stay_apart(&shards, 20.0);
}

#[test]
fn the_players_paints_stay_as_far_apart_as_they_are_without_the_effects() {
    let bands = [
        "diver_band_0", "diver_band_1", "diver_band_2", "diver_band_3", "diver_band_4", "diver_band_5", "diver_band_6",
        "diver_band_7",
    ];
    stay_apart(&bands, 40.0);
}

/// A contrast sinks what is dark, and in the deep the rock at the edge of sight
/// is little lighter than the water behind it.
#[test]
fn rock_at_the_edge_of_sight_stays_as_clear_of_the_water_as_it_was() {
    let of = |grade: &Grade, color: Color| {
        let color = grade.of(color);
        [color.r, color.g, color.b].map(f32::from)
    };
    for depth in depths() {
        let eye = vec3(3072.0, 1000.0, -depth.max(1.0));
        let (water, grade) = (look(eye, 0, &Tuning::default().water).far, grade(eye));
        let rock = Color::rgb(water.r + 12, water.g + 12, water.b + 12);
        let (before, after) = (12.0 * 3.0_f32.sqrt(), apart(of(&grade, water), of(&grade, rock)));
        assert!(after >= before * 0.7, "at {depth}: {after:.1} apart of {before:.1}");
    }
}

#[test]
fn the_deeper_or_the_darker_the_stronger_the_halo_and_the_grade_never_jumps() {
    let at = |depth: f32| vec3(3000.0, 4000.0, -depth);
    let noon = 0;
    assert!(glow(at(0.0), noon, false) < glow(at(150.0), noon, false));
    assert!(glow(at(150.0), noon, false) < glow(at(DEEPEST), noon, false));
    assert!(glow(at(DEEPEST), noon, true) < glow(at(0.0), noon, false), "less in a room");
    assert_eq!(grade(at(-40.0)), grade(at(0.0)), "on the deck as at the surface");
    let gray = Color::rgb(90, 100, 110);
    let mut last = grade(at(0.0)).of(gray);
    for depth in 1..=DEEPEST as i32 {
        let now = grade(at(depth as f32)).of(gray);
        let step = [(now.r, last.r), (now.g, last.g), (now.b, last.b)].map(|(a, b)| a.abs_diff(b));
        assert!(step.into_iter().all(|step| step <= 1), "at {depth}: {last:?} then {now:?}");
        last = now;
    }
}
