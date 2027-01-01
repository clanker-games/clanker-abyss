//! What gives light and the grade over it (the engine's A194): every lit solid
//! says how strongly it shines and goes out before the murk's end, and the
//! grade keeps apart the colors a player tells apart, with the effects or
//! without, for a player may turn them off.

use abyss::arms::Blast;
use abyss::crew::At;
use abyss::giants;
use abyss::life::Kind;
use abyss::pieces;
use abyss::pins::PinKind;
use abyss::seabed::{DEEPEST, Ore};
use abyss::supply::drops::Drop;
use abyss::supply::goods::Good;
use abyss::supply::stock::Stock;
use abyss::surface::DAY;
use abyss::water::{LIGHT, LIT, Round, SHADE, finish, glow, grade, look, shine};
use abyss::{Tuning, World};
use engine::Haze;
use engine::assets::Assets;
use engine::prelude::*;

const STARTS: [&str; 39] =
    ["platform", "boat", "deck", "dive", "dusk", "deep", "jetski", "sub", "davit", "lantern", "ore", "slope", "trench", "hunt", "afloat", "grampus", "base", "suits", "fitted", "fight", "ring", "marlin", "fishing", "giant", "ball", "launcher", "extract", "rig", "siege", "squid", "sharks", "walker", "tower", "uplink", "float", "shaft", "outpost", "gunner", "mender"];

fn assets() -> &'static Assets {
    Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"))
}

fn staged(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

/// A world after a script.
fn played(world: World, script: &str) -> World {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
    }
    runner.into_state()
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
    const MARKS: [&str; 5] = ["glint", "find_lamp", "ping", "mark", "pin"];
    let mut found = [false; 5];
    let mut worlds: Vec<_> = STARTS.into_iter().map(|start| (start, staged(start))).collect();
    // Sonar from the helm, with something ahead for it to find.
    let mut world = staged("grampus");
    let World { life, ids, tuning, crafts, .. } = &mut world;
    let sub = crafts.list.iter().find(|craft| craft.kind.walked()).expect("a large sub");
    for off in [vec3(190.0, 40.0, 30.0), vec3(240.0, -50.0, 10.0)] {
        life.loose(ids, &tuning.life, Kind::Lancer, sub.pos + off);
    }
    worlds.push(("a ping", played(world, "ping:1 wait:90")));
    worlds.push(("a mark", played(staged("deep"), "mark:2 wait:20")));
    worlds.push(("a pin", pinned()));
    for (start, world) in worlds {
        let d = seen(&world);
        d.check_finish().unwrap_or_else(|why| panic!("{start}: {why}"));
        let at = d.commands().iter().position(|command| matches!(command.op, Op::Finish { .. }));
        let at = at.unwrap_or_else(|| panic!("{start} has no finish"));
        for (index, command) in d.commands().iter().enumerate() {
            let mark = MARKS.iter().position(|mark| command.tag.is_some_and(|tag| tag.kind == *mark));
            if let Some(mark) = mark {
                assert!(index > at, "{start}: {:?} is graded", command.tag);
                found[mark] = true;
            }
        }
    }
    assert_eq!(found, [true; 5], "a scene for each of {MARKS:?}");
}

/// The table the game goes by is what the mesh files hold, no solid for rooms
/// without power has a light, and a light far off is not lost with its twin.
#[test]
fn the_table_of_lights_is_what_the_mesh_files_hold() {
    let lit: Vec<&str> = pieces::LIT.iter().map(|(name, _)| *name).collect();
    let mut held: Vec<&str> = assets().meshes().filter(|mesh| mesh.shines()).map(|mesh| mesh.name()).collect();
    held.sort_unstable();
    assert_eq!(lit, held, "run python scripts/pieces.py");
    for name in held {
        assert!(!name.ends_with("_dark"), "{name} is for rooms with no power");
        assert_eq!(pieces::light(pieces::far(name)).is_some(), pieces::light(name).is_some(), "{name} far off");
    }
}

/// `world` with the eye of its one diver at `at`, in the water.
fn swimming(mut world: World, at: Vec3) -> World {
    world.crew.divers[0].at = At::Water;
    world.crew.divers[0].pos = at;
    world
}

/// The light of the waves on the reef's floor and in its water (the engine's
/// A199) is there by day for an eye in the open sea near the surface, and fainter by the
/// moon, moves with the game's steps, and is nowhere else.
#[test]
fn the_waves_throw_the_suns_light_and_the_moons_near_the_surface() {
    let waves = |world: &World| {
        let d = seen(world);
        d.check_scenes().unwrap_or_else(|why| panic!("{why}"));
        let mut all = d.commands().iter().filter_map(|command| match &command.op {
            Op::Scene { mood, .. } => mood.waves,
            _ => None,
        });
        all.next_back()
    };
    let strong = |waves: Option<Waves>| waves.map_or([0, 0], |waves| [waves.net, waves.rays].map(|part| part.unwrap().color.a));
    let at = |place: Vec3, tick: u32| {
        let mut world = swimming(staged("deep"), place);
        world.tick = tick;
        waves(&world)
    };
    let reef = vec3(3050.0, 4330.0, -30.0);
    let (noon, dusk, night) = (DAY / 4, DAY * 66 / 100, DAY * 8 / 10);
    let day = at(reef, noon);
    assert_eq!(strong(day), [128, 133]);
    assert_eq!(day.unwrap().tick, noon);
    let less = strong(at(reef, dusk));
    let moon = strong(at(reef, night));
    for n in 0..2 {
        assert!(moon[n] > 40 && moon[n] < less[n] && less[n] < strong(day)[n], "by day, dusk and night: {day:?} {less:?} {moon:?}");
    }
    assert_eq!(at(vec3(3072.0, 1000.0, -900.0), noon), None, "none in the trench");
    assert_eq!(waves(&staged("boat")), None, "none seen from the deck");
    assert_eq!(waves(&staged("base")), None, "none in a room");
}

/// A diver on the reef with a pin ahead of them.
fn pinned() -> World {
    let mut world = swimming(staged("dive"), vec3(3072.0, 4500.0, -40.0));
    (world.crew.divers[0].heading, world.crew.divers[0].tilt) = (0.0, 0.0);
    world.set_pin(1, vec2(3172.0, 4510.0), PinKind::Ore, &mut Vec::new()).expect("a pin");
    world
}

/// Every start, and what no start shows: a blast, pods and a cradle on their
/// way down and on the water, a cutter's beam, and the vents.
fn scenes() -> Vec<(&'static str, World)> {
    let mut all: Vec<_> = STARTS.into_iter().map(|start| (start, staged(start))).collect();
    let mut blast = staged("trench");
    blast.tick = 100;
    for (far, born) in [(60.0, 96), (150.0, 90), (260.0, 92)] {
        let pos = blast.crafts.list[1].pos + vec3(far, 0.0, 10.0);
        blast.arms.blasts.push(Blast { pos, reach: 80.0, born });
    }
    all.push(("blast", blast));
    let mut drops = staged("boat");
    drops.tick = 1000;
    let boat = drops.crafts.list[0].pos.ground();
    for (id, off, lands, vessel) in
        [(1, 90.0, 800, None), (2, 400.0, 1100, None), (3, 1500.0, 1050, None), (4, 300.0, 1060, Some(Good::Pike))]
    {
        drops.supply.drops.push(Drop {
            id,
            by: 0,
            at: boat + vec2(off, 60.0),
            seen: lands - 600,
            lands,
            goods: Stock::new(),
            vessel,
            hauled: 0,
            line: false, cable: None
        });
    }
    all.push(("drops", drops));
    all.push(("vents", swimming(staged("deep"), vec3(1500.0, 2350.0, -500.0))));
    all.push(("beam", played(staged("deep"), "mine:40")));
    all.push(("pin", pinned()));
    all
}

/// A solid with lit triangles shines whole unless told, which is right in a
/// room and wrong in the murk, that hides only half of a light.
#[test]
fn every_lit_solid_is_told_how_strongly_and_nothing_shines_past_the_murk() {
    let (mut lit, mut kinds) = (0, Vec::new());
    for (scene, world) in scenes() {
        let d = seen(&world);
        let (haze, eye) = murk(&d);
        let full = haze.map_or(f32::MAX, |haze| haze.full);
        for command in d.commands() {
            let tag = command.tag.as_ref();
            // Nor the lighthouse, which stands in the air and is there to be seen from afar.
            if tag.is_some_and(|tag| matches!(tag.kind, "inside" | "lighthouse")) {
                continue;
            }
            let (places, dress) = match &command.op {
                Op::Solid { name, pos, orient, scale, dress, .. } => {
                    let light = pieces::light(name);
                    // A blast is all light, with nothing marked.
                    let gives = light.is_some() || name.starts_with("blast");
                    assert_eq!(gives, dress.shine.is_some(), "{scene}: {name} of {tag:?}: {:?}", dress.shine);
                    if light.is_some() {
                        kinds.push(*name);
                    }
                    let light = light.map_or(*pos, |light| *pos + orient.unwrap_or(Turn3::NONE).apply(light * *scale));
                    ([*pos, light], dress)
                }
                Op::Block { center, dress, .. } => ([*center; 2], dress),
                _ => continue,
            };
            let strong = dress.shine.unwrap_or(0.0);
            if strong > 0.0 {
                lit += 1;
                kinds.extend(tag.map(|tag| tag.kind));
                // By where the thing is or where its light is, and a part of a
                // creature or a flame by the whole of it, a little way off.
                // A tall tree's lights go by how far off the tree is.
                let shine = if tag.is_some_and(|tag| tag.kind == "giant") { giants::shine } else { shine };
                let most = places.map(|at| shine(at, eye, full)).into_iter().fold(0.0, f32::max) + SLACK;
                assert!(strong <= most, "{scene}: {tag:?} shines {strong}, not {most}, at {} of {full}", (places[1] - eye).length());
            }
        }
    }
    assert!(lit > 100, "only {lit} lights");
    for kind in ["blast", "drop", "pod", "cradle", "beam", "vent", "beacon"] {
        assert!(kinds.iter().any(|seen| seen.starts_with(kind)), "no {kind} was lit in any scene");
    }
}

/// How much more than by its own distance a part may shine.
const SLACK: f32 = 0.08;

/// In rooms with power the lamps shine, and with none only the red ones do.
#[test]
fn the_lamps_of_a_room_go_out_with_its_power() {
    let lights = |world: &World| {
        let d = seen(world);
        let mut found = (0, 0);
        for command in d.tagged("inside") {
            match &command.op {
                Op::Solid { name, .. } if pieces::light(name).is_some() => found.0 += 1,
                Op::Block { dress, color, .. } if dress.shine == Some(1.0) && color.g > 120 => found.1 += 1,
                _ => {}
            }
        }
        found
    };
    let mut world = staged("grampus");
    let (screens, lamps) = lights(&world);
    assert!(screens > 0 && lamps > 0, "{screens} screens and {lamps} lamps");
    for craft in &mut world.crafts.list {
        craft.hull.out = true;
    }
    assert_eq!(lights(&world), (0, 0));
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
    world.crafts.list[id].lamps = true;
    world.crafts.list[id].hull.out = true;
    assert_eq!(strongest(&world, "sub"), 0.0, "on, with no power");
    // The boat's screens stay on without her lamps, and go out with her power.
    let mut world = staged("deck");
    world.crafts.list[0].lamps = false;
    assert!(strongest(&world, "boat") > 0.9);
    world.crafts.list[0].hull.out = true;
    assert_eq!(strongest(&world, "boat"), 0.0);
    // A base from outside.
    let world = staged("base");
    let at = world.crafts.bases[0].frame.to_world(vec3(0.0, -160.0, 20.0));
    let mut world = swimming(world, at);
    let panes = |world: &World| {
        let d = seen(world);
        let shines = d.tagged("base").filter_map(|command| match &command.op {
            Op::Block { dress, .. } => dress.shine,
            _ => None,
        });
        shines.fold(0.0, f32::max)
    };
    assert!(panes(&world) > 0.4);
    world.crafts.bases[0].hull.out = true;
    assert_eq!(panes(&world), 0.0);
    // A diver's lamp, and those of the deep suit's helmet: the rest of what
    // they wear stays lit.
    let mut world = staged("deep");
    let lens = |world: &World| {
        let d = seen(world);
        let of = |start: &str| {
            let found = d.tagged("diver").find_map(|command| match &command.op {
                Op::Solid { name, dress, .. } if name.starts_with(start) => dress.shine,
                _ => None,
            });
            found.unwrap_or_else(|| panic!("no light of {start}"))
        };
        (of("diver_lamp"), of("diver_head_4"))
    };
    world.crew.divers[0].lamp = true;
    assert!(lens(&world).0 > 0.9 && lens(&world).1 > 0.9);
    world.crew.divers[0].lamp = false;
    assert_eq!(lens(&world), (0.0, 0.0));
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
        finish(&mut d, vec3(0.0, 0.0, -depth), 0, Round::Open);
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

/// The light is the surface's at every depth here, and only the grade goes with
/// the depth: it is the grade that is tried, not how far a lamp shows an ore.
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

/// A contrast sinks what is dark, and so does a dark wash, and in the deep the
/// rock at the edge of sight is little lighter than the water behind it: most of
/// that little is left.
#[test]
fn rock_at_the_edge_of_sight_keeps_most_of_what_tells_it_from_the_water() {
    let of = |grade: &Grade, color: Color| {
        let color = grade.of(color);
        [color.r, color.g, color.b].map(f32::from)
    };
    for depth in depths() {
        let eye = vec3(3072.0, 1000.0, -depth.max(1.0));
        let (water, grade) = (look(eye, 0, &Tuning::default().water).far, grade(eye, Round::Open));
        let rock = Color::rgb(water.r + 12, water.g + 12, water.b + 12);
        let (before, after) = (12.0 * 3.0_f32.sqrt(), apart(of(&grade, water), of(&grade, rock)));
        println!("at {depth}: {after:.1} apart of {before:.1}");
        assert!(after >= before * 0.8, "at {depth}: {after:.1} apart of {before:.1}");
    }
    // The arch over the trench's floor and the water beside it, as drawn.
    let grade = grade(vec3(3072.0, 1000.0, -980.0), Round::Open);
    for (arch, water) in [((15, 24, 42), (4, 14, 31)), ((13, 22, 39), (5, 14, 30))] {
        let [arch, water] = [arch, water].map(|(r, g, b)| Color::rgb(r, g, b));
        let before = apart([arch.r, arch.g, arch.b].map(f32::from), [water.r, water.g, water.b].map(f32::from));
        let after = apart(of(&grade, arch), of(&grade, water));
        println!("the arch: {after:.1} apart of {before:.1}");
        assert!(after >= before * 0.75, "the arch: {after:.1} apart of {before:.1}");
    }
}

#[test]
fn the_deeper_or_the_darker_the_stronger_the_halo_and_the_grade_never_jumps() {
    let at = |depth: f32| vec3(3000.0, 4000.0, -depth);
    let (noon, night, open) = (0, DAY * 8 / 10, Round::Open);
    assert!(glow(at(0.0), noon, open) < glow(at(150.0), noon, open));
    assert!(glow(at(150.0), noon, open) < glow(at(DEEPEST), noon, open));
    assert!(glow(at(0.0), noon, open) < glow(at(0.0), night, open));
    assert_eq!(glow(at(DEEPEST), noon, open), glow(at(DEEPEST), night, open), "no day down there");
    for tick in [noon, night] {
        assert!(glow(at(DEEPEST), tick, Round::Walls) < glow(at(DEEPEST), tick, Round::Windows), "less in a room");
        assert!(glow(at(DEEPEST), tick, Round::Windows) < glow(at(0.0), tick, open));
    }
    let grade = |at: Vec3| grade(at, open);
    assert_eq!(grade(at(-40.0)), grade(at(0.0)), "on the deck as at the surface");
    assert_eq!(grade(at(0.0)).light.a, 0, "white paint stays white in the air");
    let gray = Color::rgb(90, 100, 110);
    let mut last = grade(at(0.0)).of(gray);
    for depth in 1..=DEEPEST as i32 {
        let now = grade(at(depth as f32)).of(gray);
        let step = [(now.r, last.r), (now.g, last.g), (now.b, last.b)].map(|(a, b)| a.abs_diff(b));
        assert!(step.into_iter().all(|step| step <= 1), "at {depth}: {last:?} then {now:?}");
        last = now;
    }
}

/// The corners' color and reach, and the shadows' spread, of a scene.
type Soft = (Option<(Color, f32)>, Option<f32>);

/// Those of each scene of a list.
fn soft(d: &DrawList) -> Vec<Soft> {
    let scenes = d.commands().iter().filter_map(|command| match &command.op {
        Op::Scene { mood, shadows, .. } => Some((mood.corners.map(|corners| (corners.color, corners.reach)), shadows.as_ref().map(|shadows| shadows.spread))),
        _ => None,
    });
    scenes.collect()
}

/// A corner is the darker place, however dark it is round it: by day, at night, in the
/// deep, over the water and in rooms, no pixel is lighter for it. What is
/// thrown in the sea is light, and is left out here; what walls throw in rooms is not.
#[test]
fn a_corner_lightens_nothing_in_the_dark() {
    for start in ["dive", "dive night", "dusk", "deep", "trench", "deck", "deck night", "base", "grampus", "float", "suits"] {
        let mut world = played(staged(start), "wait:20");
        world.tuning.water.soft.bounce = 0.0;
        let with = rasterize_at(&seen(&world), assets(), World::CANVAS_SIZE, Overlay::Off);
        assert!(soft(&seen(&world)).iter().any(|(corners, _)| corners.is_some()), "{start}");
        let soft = &mut world.tuning.water.soft;
        (soft.corner, soft.corner_over, soft.corner_rooms, soft.bounce_rooms) = (0, 0, 0, 0.0);
        let without = rasterize_at(&seen(&world), assets(), World::CANVAS_SIZE, Overlay::Off);
        let light = |color: Color| 2 * i32::from(color.r) + 5 * i32::from(color.g) + i32::from(color.b);
        let (mut darker, mut most) = (0, 0);
        for (x, y) in (0..World::CANVAS_SIZE.0).flat_map(|x| (0..World::CANVAS_SIZE.1).map(move |y| (x, y))) {
            let more = light(with.pixel(x, y)) - light(without.pixel(x, y));
            darker += i32::from(more < -16);
            most = most.max(more);
        }
        assert!(darker > 300, "{start}: {darker} pixels have a corner's dark");
        assert!(most <= 8, "{start}: a pixel is {most} eighths of a level lighter");
    }
}

/// With all of its numbers at 0 a scene has no word of soft light, and in rooms it is
/// the rooms' own.
#[test]
fn soft_light_is_its_numbers_and_the_rooms_have_their_own() {
    let mut world = staged("base");
    let own = world.tuning.water.soft.clone();
    assert!(soft(&seen(&world)).iter().flat_map(|(corners, _)| corners).all(|(color, reach)| (color.a, *reach) == (own.corner_rooms, own.reach_rooms)));
    let sea = soft(&seen(&staged("dive night")));
    assert!(sea.iter().flat_map(|(corners, _)| corners).all(|(_, reach)| *reach == own.reach));
    world = staged("walker");
    assert_eq!(soft(&seen(&world)).last().map(|(_, spread)| *spread), Some(Some(own.spread)));
    let soft = &mut world.tuning.water.soft;
    (soft.spread, soft.corner, soft.corner_over, soft.corner_rooms) = (0.0, 0, 0, 0);
    (soft.bounce, soft.bounce_rooms) = (0.0, 0.0);
    assert!(self::soft(&seen(&world)).iter().all(|(corners, spread)| corners.is_none() && spread.is_none_or(|spread| spread == 0.0)));
}
