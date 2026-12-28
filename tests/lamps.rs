//! The lamps that light what is near them (the engine's A196) and the dark they
//! show against, on the lists and the frames the game draws.

use std::collections::BTreeMap;

use abyss::arms::Blast;
use abyss::base::parts::Part;
use abyss::craft::dock::Host;
use abyss::craft::gear::Decoy;
use abyss::crew::{At, HEAD};
use abyss::lamps::{Lamp, PASSING, Sort};
use abyss::life::{Ember, Kind};
use abyss::mining::Beam;
use abyss::seabed::{self, Ore, Stands};
use abyss::sub::heading_tilt;
use abyss::supply::drops::Drop;
use abyss::supply::gear::Slot;
use abyss::supply::goods::Good;
use abyss::supply::hands::Flare;
use abyss::supply::stock::Stock;
use abyss::surface::DAY;
use abyss::water::{DarkTuning, LIGHT, Side};
use abyss::ways::{aside, facing};
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Haze;
use engine::assets::Assets;
use engine::prelude::*;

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

/// The last scene's camera and murk.
fn scene(d: &DrawList) -> (Camera3, Option<Haze>) {
    let mut scenes = d.commands().iter().filter_map(|command| match &command.op {
        Op::Scene { camera, mood, .. } => Some((*camera, mood.haze)),
        _ => None,
    });
    scenes.next_back().expect("a scene")
}

/// The lamps of what seat 0 sees from under the water.
fn lamps(world: &World) -> Vec<Lamp> {
    let (camera, haze) = scene(&seen(world));
    world.lamps(&camera, None, haze.map_or(0.0, |haze| haze.full), Some(1))
}

fn of<'a>(lamps: &'a [Lamp], kind: &'a str) -> impl Iterator<Item = &'a Lamp> {
    lamps.iter().filter(move |lamp| lamp.tag.0 == kind)
}

fn picture(d: &DrawList) -> Framebuffer {
    rasterize_at(d, assets(), CANVAS_SIZE, Overlay::Off)
}

fn apart(a: Color, b: Color) -> f32 {
    let off = [(a.r, b.r), (a.g, b.g), (a.b, b.b)].map(|(a, b)| (f32::from(a) - f32::from(b)).powi(2));
    off.iter().sum::<f32>().sqrt()
}

/// The game with no lamps, in the dark it had before there were any: that of rooms.
fn before(mut world: World) -> World {
    world.tuning.lamps.most = 0;
    world.tuning.water.dark = world.tuning.water.rooms.clone();
    world
}

/// By day near the surface no lamp shows, so nothing burns out and the frame costs
/// what it did; and none is in a scene with rooms, for light goes through walls.
#[test]
fn no_lamp_shows_by_day_on_the_reef_or_to_an_eye_in_rooms() {
    for start in ["platform", "boat", "deck", "shop", "dive", "jetski", "sub", "davit", "lantern", "ore", "hunt", "afloat", "grampus", "base", "fitted", "ring", "walker", "ball"] {
        // The start afloat is by the blue hole, whose jellies far down do light the
        // walls: one floats over the reef here.
        let mut world = staged(if start == "afloat" { "ore" } else { start });
        if start == "afloat" {
            let sub = world.crafts.list.iter_mut().find(|craft| !craft.kind.walked()).expect("a sub");
            sub.pos.z = abyss::sub::AFLOAT;
        }
        assert!(seen(&world) == seen(&before(world.clone())), "{start} is not as it was");
    }
    let deep = staged("deep");
    assert!(seen(&deep) != seen(&before(deep.clone())));
}

/// A lamp that is off, has no power, is not worn or is on one who is out cold or in
/// a dock lights nothing.
#[test]
fn what_is_out_lights_nothing() {
    let mut world = staged("deep");
    let reach = |world: &World| of(&lamps(world), "diver").map(|lamp| lamp.reach).fold(0.0, f32::max);
    assert_eq!(reach(&world), world.tuning.supply.gear.lamp[2]);
    world.crew.divers[0].kit.worn.wear(Good::HandLamp);
    assert_eq!(reach(&world), world.tuning.supply.gear.lamp[1]);
    world.crew.divers[0].lamp = false;
    assert_eq!(reach(&world), 0.0, "off");
    world.crew.divers[0].lamp = true;
    world.crew.divers[0].out = 60;
    assert_eq!(reach(&world), 0.0, "out cold");
    world.crew.divers[0].out = 0;
    world.crew.divers[0].kit.worn.take_off(Slot::Lamp);
    assert_eq!(reach(&world), 0.0, "none worn");

    let mut world = staged("trench");
    let subs = |world: &World| of(&lamps(world), "sub").count();
    assert_eq!(subs(&world), 1);
    let sub = world.crafts.list.iter().position(|craft| !craft.kind.walked()).expect("a sub");
    world.crafts.list[sub].lamps = false;
    assert_eq!(subs(&world), 0, "off");
    world.crafts.list[sub].lamps = true;
    world.crafts.list[sub].hull.out = true;
    assert_eq!(subs(&world), 0, "no power");
    world.crafts.list[sub].hull.out = false;
    assert_eq!(subs(&world), 1);
    world.crafts.list[sub].docked = Some(Host::Pool(1));
    assert_eq!(subs(&world), 0, "in a dock");
}

/// Each lumen node, crystal and lit plant near the eye has its lamp, at the thing.
#[test]
fn what_shines_near_the_eye_lights_what_is_round_it() {
    let world = staged("deep");
    let d = seen(&world);
    let (camera, _) = scene(&d);
    let lamps = lamps(&world);
    let mut found = 0;
    for command in d.commands() {
        let (Some(tag), Op::Solid { pos, dress, .. }) = (command.tag, &command.op) else { continue };
        let near = (*pos - camera.from).length() < 120.0 && camera.project(*pos, CANVAS_SIZE).is_some_and(|at| at.x > 0.0 && at.x < 640.0 && at.y > 0.0 && at.y < 360.0);
        if !near || dress.shine.unwrap_or(0.0) < 0.5 || ["diver", "fish", "smoke", "speck"].contains(&tag.kind) {
            continue;
        }
        let lamp = lamps.iter().find(|lamp| lamp.tag == (tag.kind, tag.id));
        let lamp = lamp.unwrap_or_else(|| panic!("{} {} shines and lights nothing", tag.kind, tag.id));
        assert!((lamp.at - *pos).length() < 40.0, "{} {}: its lamp is {:?} from it", tag.kind, tag.id, lamp.at - *pos);
        found += 1;
    }
    assert!(found >= 3, "{found} things that shine near the eye");
}

/// Whether any of a lamp's ball shows, but for its rim, by places all through it.
fn in_view(camera: &Camera3, lamp: &Lamp) -> bool {
    let shows = |at: Vec3| {
        camera.project(at, CANVAS_SIZE).is_some_and(|at| at.x > 0.0 && at.x < 640.0 && at.y > 0.0 && at.y < 360.0)
    };
    (0..=6).any(|ring| {
        (0..60).any(|n| {
            let z = 1.0 - (2 * n + 1) as f32 / 60.0;
            let (sin, cos) = trig::sin_cos(n as f32 * 2.4);
            let wide = (1.0 - z * z).sqrt();
            shows(lamp.at + vec3(cos * wide, sin * wide, z) * (lamp.reach * 0.15 * ring as f32))
        })
    })
}

/// A diver of the deep in its gear at a place over the floor, looking a little down.
fn diver_at(x: f32, y: f32, up: f32, heading: f32, tilt: f32) -> World {
    let mut world = staged("deep");
    let diver = &mut world.crew.divers[0];
    (diver.pos, diver.heading, diver.tilt) = (vec3(x, y, abyss::seabed::floor_height(x, y) + up), heading, tilt);
    world
}

/// A diver over the deep's open floor, which goes on to the murk's end.
fn open_deep() -> World {
    diver_at(1637.0, 900.0, 40.0, 4.71, 0.1)
}

/// The most that a lamp in view changes in a step of a swim, a missing one counted as
/// none, and the most lamps at once. A beam and what is soon over come whole and are left
/// out: it is what stands beside them that is not to change.
fn most_change(world: World, script: &str) -> (f32, String, usize) {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a script"));
    let mut runner = run.runner();
    let mut was: BTreeMap<(&str, u32), Lamp> = BTreeMap::new();
    let (mut worst, mut what, mut crowded) = (0.0, String::new(), 0);
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        let now = lamps(world);
        let most = world.tuning.lamps.most;
        assert!(now.iter().filter(|lamp| lamp.sort != Sort::Passing).count() <= most, "{} lamps", now.len());
        assert!(now.len() <= most + PASSING && now.len() <= engine::MAX_LAMPS, "{} lamps", now.len());
        crowded = crowded.max(now.len());
        let camera = world.view(0).1;
        let now: BTreeMap<_, _> = now.into_iter().filter(|lamp| lamp.sort < Sort::Works).map(|lamp| (lamp.tag, lamp)).collect();
        // The dens near where it starts wake in its first steps, in full view.
        if runner.frame() > 40 {
            for tag in now.keys().chain(was.keys()) {
                let (a, b) = (was.get(tag), now.get(tag));
                let change = (a.map_or(0.0, |lamp| lamp.strength) - b.map_or(0.0, |lamp| lamp.strength)).abs();
                if change > worst && a.or(b).is_some_and(|lamp| in_view(&camera, lamp)) {
                    (worst, what) = (change, format!("{tag:?} at step {}", runner.frame()));
                }
            }
        }
        was = now;
    }
    (worst, what, crowded)
}

/// No light in view comes, goes or jumps in a step, however many there are to choose
/// from: the most crowded place of the sea has more than a frame takes, and a frame
/// of ten is always short. There are never more than the tuning's most.
#[test]
fn lamps_are_few_and_come_and_go_at_nothing() {
    let crowd = || diver_at(2810.0, 1970.0, 24.0, 30.2, 0.25);
    let swims = [
        ("the crowded place", crowd(), "up:120 up~-9,0:120", 24),
        ("the deep", staged("deep"), "up:240 up~8,1:120 ~10,0:120", 16),
        ("the cliff", diver_at(2790.0, 1550.0, 40.0, 1.2, 0.25), "up:120 up~-9,0:120", 16),
        ("cutting", staged("deep"), "wait:45 mine:30 wait:30 mine:200 wait:20", 10),
    ];
    for (name, world, script, tries) in swims {
        let mut full = 0;
        for most in [28, 10] {
            let mut world = world.clone();
            world.tuning.lamps.most = most;
            let (worst, what, crowded) = most_change(world, script);
            println!("{name}, {most}: at most {crowded} lamps, {worst:.2} in a step, {what}");
            assert!(worst < 0.2, "{name}, {most} lamps: {what} changes by {worst:.2}");
            full = full.max(crowded);
        }
        assert!(full >= tries, "{name}: at most {full} lamps, which tries nothing");
    }
}

/// With more lights than a frame takes, those that are carried and the flares are in
/// it and whole, and the engine leaves none out.
#[test]
fn what_is_carried_is_never_left_out() {
    let mut world = diver_at(2810.0, 1970.0, 24.0, 30.2, 0.25);
    let mut four = World::new(4, world.tuning.clone());
    four.crew.divers[0] = world.crew.divers[0].clone();
    for (n, off) in [(1, vec3(-20.0, -50.0, 0.0)), (2, vec3(24.0, -60.0, 0.0)), (3, vec3(4.0, -90.0, 0.0))] {
        let mut friend = world.crew.divers[0].clone();
        (friend.member, friend.seat) = (n as u8 + 1, Some(n as u8));
        friend.pos = friend.pos + off;
        four.crew.divers[n] = friend;
    }
    world = four;
    world.tick = 1000;
    for (id, off) in [(900, vec3(-30.0, -90.0, 0.0)), (901, vec3(40.0, -100.0, 0.0))] {
        world.supply.hands.flares.push(Flare { id, at: world.body(1) + off, born: 500 });
    }
    let all = |world: &World, most: usize| {
        let mut world = world.clone();
        world.tuning.lamps.most = most;
        lamps(&world)
    };
    let whole = all(&world, 200);
    println!("{} lamps with no end to them", whole.len());
    assert!(whole.len() > 30, "{} lamps try nothing", whole.len());
    for most in [28, 10] {
        let lamps = all(&world, most);
        assert_eq!(of(&lamps, "diver").count(), 4, "{most}");
        assert_eq!(of(&lamps, "flare").count(), 2, "{most}");
        for lamp in lamps.iter().filter(|lamp| lamp.sort == Sort::Carried) {
            let was = whole.iter().find(|was| (was.tag, was.at) == (lamp.tag, lamp.at)).expect("it is there");
            assert!((lamp.strength - was.strength).abs() < 0.001, "{most}: {:?} is {:.2} of {:.2}", lamp.tag, lamp.strength, was.strength);
        }
        world.tuning.lamps.most = most;
        assert_eq!(engine::seen(&world).lamps_left_out, 0, "{most}");
    }
}

/// A blast, what a cinder spits, a cutter's beam and a decoy come in one step, and
/// nothing that stands pales for them.
#[test]
fn what_comes_at_once_dims_nothing_that_stands() {
    let mut quiet = staged("deep");
    let mut loud = quiet.clone();
    let at = loud.body(1) + facing(loud.view_of(1).0, 0.0) * 30.0;
    loud.arms.blasts.push(Blast { pos: at, reach: 80.0, born: loud.tick });
    for id in 0..5 {
        let pos = at + vec3(0.0, 0.0, 4.0 * id as f32);
        loud.life.embers.push(Ember { id: 500 + id, kind: Kind::Cinder, pos, vel: Vec3::ZERO, left: 100 });
    }
    let lit = lamps(&quiet).into_iter().filter(|lamp| lamp.tag.0 == "node").min_by(|a, b| (a.at - at).length().total_cmp(&(b.at - at).length()));
    let node = lit.expect("lumen").tag.1;
    loud.mining.beams.push(Beam { node, by: 1, from: loud.body(1) });
    loud.crafts.decoys.push(Decoy { id: 5, pos: loud.mining.at(node).heart() + vec3(4.0, 0.0, 0.0), left: 400, hp: 10 });
    for (most, allowed) in [(200, 0.001), (28, 0.2)] {
        (quiet.tuning.lamps.most, loud.tuning.lamps.most) = (most, most);
        let (quiet, loud) = (lamps(&quiet), lamps(&loud));
        assert!(of(&loud, "blast").count() == 1 && of(&loud, "ember").count() >= 2);
        assert!(of(&loud, "beam").count() == 1 && of(&loud, "decoy").count() == 1);
        assert!(quiet.len() >= 5);
        // The beam and the decoy take a place each of the most, and the farthest fade by it:
        // more where many stand, as here by the trench's field of ore.
        for was in &quiet {
            let is = loud.iter().find(|lamp| lamp.tag == was.tag).map_or(0.0, |lamp| lamp.strength);
            assert!((is - was.strength).abs() < allowed, "of {most}, {:?} goes from {:.2} to {is:.2}", was.tag, was.strength);
        }
    }
}

/// Two blasts at one place share what it takes, as all lights do: they are no brighter
/// together than one.
#[test]
fn blasts_at_one_place_are_no_brighter_than_one() {
    let sum = |blasts: usize| {
        let mut world = staged("deep");
        let at = world.body(1) + facing(world.view_of(1).0, 0.0) * 60.0;
        for _ in 0..blasts {
            world.arms.blasts.push(Blast { pos: at, reach: 80.0, born: world.tick });
        }
        of(&lamps(&world), "blast").map(|lamp| lamp.strength).sum::<f32>()
    };
    let (one, two) = (sum(1), sum(2));
    println!("one {one:.2}, two {two:.2}");
    assert!(one > 0.3 && two >= one && two <= Tuning::default().lamps.whole_at + 0.01, "one {one:.2}, two {two:.2}");
}

/// How far each pixel of the middle of a frame is, as a share of the way to the
/// murk's end, with its color and the water's: the haze is told from the same frame
/// with the water in another color.
fn hazed(world: &World) -> Vec<(f32, Color, Color)> {
    let drawn = |water: f32| {
        let mut world = world.clone();
        world.tuning.water.dark.water = water;
        let mut d = seen(&world);
        d.leave_out_finish();
        let haze = scene(&d).1.expect("murk");
        (picture(&d), haze)
    };
    let own = world.tuning.water.dark.water;
    let ((shot, haze), (black, dark)) = (drawn(own), drawn(1.0));
    let (from, full) = (haze.from, haze.full);
    let mut all = Vec::new();
    for y in 50..300 {
        for x in 60..580 {
            let (a, b) = (shot.pixel(x, y), black.pixel(x, y));
            let share = (f32::from(a.b) - f32::from(b.b)) / (f32::from(haze.color.b) - f32::from(dark.color.b));
            all.push(((from + (full - from) * share) / full, a, haze.color));
        }
    }
    all
}

/// The lamps gave back the dark, and the rock at the edge of sight must not sink in
/// it: it keeps most of what told it from the water before.
#[test]
fn rock_at_the_edge_of_sight_still_stands_out_from_the_water() {
    let mut off = open_deep();
    off.crew.divers[0].lamp = false;
    for (name, world) in [("deep", open_deep()), ("lamp off", off), ("trench", staged("trench")), ("wall", diver_at(3000.0, 3060.0, 60.0, -1.57, 0.1))] {
        let edge = |world: &World| {
            let mut off: Vec<f32> = (hazed(world).iter())
                .filter(|(share, ..)| (0.75..0.95).contains(share))
                .map(|(_, color, water)| apart(*color, *water))
                .collect();
            assert!(off.len() > 200, "{name}: {} pixels at the edge", off.len());
            off.sort_by(f32::total_cmp);
            off[off.len() / 2]
        };
        let (was, is) = (edge(&before(world.clone())), edge(&world));
        println!("{name}: {is:.0} apart where it was {was:.0}");
        assert!(is >= was * 0.8, "{name}: {is:.0} apart where it was {was:.0}");
    }
}

/// The middle of a frame, with no marks of the HUD in it.
fn middle() -> impl Iterator<Item = (u32, u32)> {
    (50..300).flat_map(|y| (60..580).map(move |x| (x, y)))
}

fn light(picture: &Framebuffer) -> Vec<f32> {
    let light = |c: Color| 0.3 * f32::from(c.r) + 0.59 * f32::from(c.g) + 0.11 * f32::from(c.b);
    middle().map(|(x, y)| light(picture.pixel(x, y))).collect()
}

fn mean_of(light: &[f32]) -> f32 {
    light.iter().sum::<f32>() / light.len() as f32
}

/// A diver of the deep `off` units before a node of an ore, looking at it.
fn at_ore(ore: Ore, off: f32) -> World {
    for spot in seabed::all_spots().iter().filter(|spot| spot.stands == Stands::Node(ore)) {
        for way in 0..12 {
            let to = facing(way as f32 * std::f32::consts::FRAC_PI_6, 0.0);
            let at = spot.pos() - to * off + vec3(0.0, 0.0, 14.0);
            let back = spot.pos() - to * (off + 36.0) + vec3(0.0, 0.0, 26.0);
            let open = !seabed::blocked(at, 4.0) && !seabed::blocked(back, 4.0);
            if open && !seabed::floor_between(back, spot.pos() + vec3(0.0, 0.0, 12.0)) {
                let mut world = staged("deep");
                let (heading, tilt) = heading_tilt(spot.pos() + vec3(0.0, 0.0, 7.0) - at);
                let diver = &mut world.crew.divers[0];
                (diver.pos, diver.heading, diver.tilt) = (at, heading, tilt);
                return world;
            }
        }
    }
    panic!("no {ore:?} to stand by");
}

/// The diver with three more, each at a place ahead of them, aside and over, and looking
/// at one there.
fn four(world: &World, places: [(Vec3, Vec3); 3]) -> World {
    let one = world.crew.divers[0].clone();
    let mut four = World::new(4, world.tuning.clone());
    four.tick = world.tick;
    four.crew.divers[0] = one.clone();
    for (n, (at, to)) in places.into_iter().enumerate() {
        let [at, to] = [at, to].map(|place| one.pos + turned(one.heading, place));
        let mut friend = one.clone();
        (friend.member, friend.seat) = (n as u8 + 2, Some(n as u8 + 1));
        friend.pos = at.ground().at_height(at.z.max(seabed::floor_height(at.x, at.y) + 12.0));
        (friend.heading, friend.tilt) = heading_tilt(to - friend.pos);
        four.crew.divers[n + 1] = friend;
    }
    four
}

fn turned(heading: f32, place: Vec3) -> Vec3 {
    facing(heading, 0.0) * place.x + aside(heading) * place.y + vec3(0.0, 0.0, place.z)
}

/// The number of the first creature let loose, and the beat its jaws and wings are at,
/// which would else go by how many things there are in the world.
const POSED: u32 = 46;
const BEATS: u32 = 62;

/// Creatures loose round the first diver, blasts among them, and two flares.
fn fought(mut world: World, creatures: &[(Kind, Vec3)]) -> World {
    world.tick = 1000;
    let (from, heading) = (world.body(1), world.view_of(1).0);
    let life = world.tuning.life.clone();
    for (n, (kind, at)) in creatures.iter().enumerate() {
        world.life.loose(&mut world.ids, &life, *kind, from + turned(heading, *at));
        let creature = world.life.creatures.last_mut().expect("it is loose");
        (creature.heading, creature.id) = (heading + 3.1, POSED + n as u32);
        creature.beat = (BEATS + n as u32).wrapping_mul(53);
    }
    for (off, born) in [(vec3(80.0, -40.0, 6.0), 997), (vec3(120.0, 30.0, 14.0), 990)] {
        world.arms.blasts.push(Blast { pos: from + turned(heading, off), reach: 80.0, born });
    }
    for (id, off) in [(900, vec3(95.0, 15.0, 0.0)), (901, vec3(60.0, -50.0, 0.0))] {
        let at = from + turned(heading, off);
        let at = at.ground().at_height(seabed::floor_height(at.x, at.y) + 14.0);
        world.supply.hands.flares.push(Flare { id, at, born: 500 });
    }
    world
}

/// How much of a frame burns out, a channel at its top, that did not before there
/// were lamps, in hundredths of its middle: the dark's part in it and the lamps'.
/// The engine lays ever less of a lamp's light on what is bright and keeps its hue,
/// so what is left is what was all but white before: a maw's teeth right by the eye.
/// These are the worst places known, each with a little room. With light that is
/// added and cut at the top, 15 of the 21 are over, the ribs at 9. The two fights have
/// two blasts of 10 m, a flash and a ball of fire, 10 m from the eye: most is theirs.
#[test]
fn lamps_burn_out_no_more_than_was_seen() {
    let mut night = staged("dive");
    night.tick = DAY * 8 / 10;
    night.crew.divers[0].kit.worn.wear(Good::ArcLamp);
    let mut blast = staged("deep");
    let (heading, tilt) = blast.view_of(1);
    let at = blast.body(1) + facing(heading, tilt * 0.3) * 90.0;
    blast.arms.blasts.push(Blast { pos: at, reach: 80.0, born: blast.tick });
    let ahead = [(vec3(46.0, -26.0, 0.0), vec3(140.0, 40.0, -20.0)), (vec3(60.0, 24.0, 0.0), vec3(160.0, -40.0, -20.0)), (vec3(88.0, -4.0, 0.0), vec3(0.0, 40.0, -10.0))];
    let round = [(vec3(20.0, -30.0, 0.0), vec3(26.0, 0.0, -8.0)), (vec3(20.0, 30.0, 0.0), vec3(26.0, 0.0, -8.0)), (vec3(52.0, 16.0, 0.0), vec3(26.0, 0.0, -8.0))];
    let beside = [(vec3(0.0, -24.0, 0.0), vec3(40.0, 0.0, 0.0)), (vec3(0.0, 28.0, 0.0), vec3(40.0, 0.0, 0.0)), (vec3(-20.0, 8.0, 8.0), vec3(40.0, 0.0, 0.0))];
    let mob = [(Kind::Maw, vec3(110.0, 10.0, 20.0)), (Kind::Lancer, vec3(75.0, 30.0, 10.0)), (Kind::Maw, vec3(140.0, -50.0, 24.0)), (Kind::Cinder, vec3(75.0, -30.0, 6.0))];
    let worlds = [
        ("four at one lumen", four(&at_ore(Ore::Lumen, 26.0), round), 0.5),
        ("a fight", fought(four(&staged("deep"), ahead), &mob), 2.7),
        ("a fight in the crowded place", fought(four(&diver_at(2810.0, 1970.0, 24.0, 30.2, 0.25), ahead), &mob), 3.4),
        ("a maw that bites, in four lamps", fought(four(&staged("deep"), beside), &[(Kind::Maw, vec3(-6.0, 12.0, 8.0))]), 8.0),
        ("dusk", staged("dusk"), 0.5),
        ("deep", staged("deep"), 0.6),
        ("slope", staged("slope"), 0.5),
        ("trench", staged("trench"), 0.5),
        ("the reef at night", night, 0.5),
        ("a blast", blast, 0.6),
        ("a whale's ribs", diver_at(2810.0, 500.0, 24.0, 32.3, 0.25), 0.5),
        ("shells", diver_at(1970.0, 2390.0, 24.0, 19.7, 0.25), 0.5),
        ("the wall's growth", diver_at(3510.0, 2650.0, 24.0, 39.3, 0.25), 0.5),
        ("the wall's worst", diver_at(3400.0, 2820.0, 24.0, 38.2, 0.25), 0.5),
        ("the vents", diver_at(1080.0, 2240.0, 24.0, 10.8, 0.25), 0.5),
        ("scrap", at_ore(Ore::Scrap, 26.0), 0.5),
        ("silica", at_ore(Ore::Silica, 26.0), 0.5),
        ("copper", at_ore(Ore::Copper, 26.0), 0.5),
        ("garnet", at_ore(Ore::Garnet, 26.0), 0.5),
        ("jade", at_ore(Ore::Jade, 26.0), 0.5),
        ("cobalt", at_ore(Ore::Cobalt, 26.0), 0.5),
        ("sulfur", at_ore(Ore::Sulfur, 26.0), 0.5),
        ("lumen", at_ore(Ore::Lumen, 26.0), 0.5),
    ];
    let mut over = String::new();
    for (name, world, most) in worlds {
        let (lit, dim) = (picture(&seen(&world)), picture(&seen(&before(world))));
        let top = |c: Color| c.r.max(c.g).max(c.b) >= 254;
        let burnt = middle().filter(|&(x, y)| top(lit.pixel(x, y)) && !top(dim.pixel(x, y))).count();
        let share = burnt as f32 / 1300.0;
        println!("{name}: {share:.2}%");
        if share > most {
            over += &format!("{name}: {share:.2}% burned out, over {most}\n");
        }
    }
    assert!(over.is_empty(), "{over}");
}

const LAMPS: [Option<Good>; 3] = [None, Some(Good::HandLamp), Some(Good::ArcLamp)];

fn wearing(mut world: World, lamp: Option<Good>) -> World {
    world.crew.divers[0].kit.worn.take_off(Slot::Lamp);
    if let Some(lamp) = lamp {
        world.crew.divers[0].kit.worn.wear(lamp);
    }
    world
}

/// How far a diver sees, measured on the frame and not by where the murk ends: the
/// farthest that rock still stands out from the water. It grows with each lamp.
#[test]
fn a_better_lamp_shows_farther() {
    let sees = |world: &World| {
        let mut far = vec![Vec::new(); 60];
        let full = scene(&seen(world)).1.expect("murk").full;
        for (share, color, water) in hazed(world) {
            if share < 0.999 {
                far[((share * full / 20.0) as usize).min(59)].push(apart(color, water));
            }
        }
        let stands_out = |of: &mut Vec<f32>| {
            of.sort_by(f32::total_cmp);
            of.len() > 60 && of[of.len() / 2] >= 20.0
        };
        far.iter_mut().rposition(stands_out).map_or(0.0, |n| n as f32 * 20.0 + 20.0)
    };
    let is = LAMPS.map(|lamp| sees(&wearing(open_deep(), lamp)));
    let was = LAMPS.map(|lamp| sees(&before(wearing(open_deep(), lamp))));
    println!("sees {is:?}, before {was:?}");
    let [none, hand, arc] = is;
    assert!(none * 1.2 < hand && hand * 1.1 < arc, "{is:?}");
    for (is, was) in is.into_iter().zip(was) {
        assert!(is >= was * 0.9, "sees {is} where it was {was}");
    }
}

/// Each lamp that is bought is plainly better, at every tilt that people swim with:
/// it adds most of the light it added before the deep was dark. That is hardest on
/// the level, where a lamp only grazes the floor.
#[test]
fn a_better_lamp_lights_more_at_every_tilt() {
    let places = [(1210.0, 2430.0), (2430.0, 1210.0), (3040.0, 1210.0), (3040.0, 1820.0), (3650.0, 1210.0), (4260.0, 1210.0), (1820.0, 1820.0), (2430.0, 1820.0)];
    for tilt in [0.0, 0.25, 0.6] {
        let light = |of: &dyn Fn(World) -> World| {
            LAMPS.map(|lamp| {
                let all = places.iter().enumerate().map(|(n, &(x, y))| {
                    let world = of(wearing(diver_at(x, y, 24.0, n as f32 * 2.1, tilt), lamp));
                    mean_of(&light(&picture(&seen(&world))))
                });
                all.sum::<f32>() / places.len() as f32
            })
        };
        let (was, is) = (light(&before), light(&|world| world));
        let gain = |of: [f32; 3]| [of[1] - of[0], of[2] - of[0], of[2] - of[1]];
        println!("tilt {tilt}: was {was:.0?} is {is:.0?}, gains {:.1?} and {:.1?}", gain(was), gain(is));
        for (what, (was, is)) in ["hand over none", "arc over none", "arc over hand"].iter().zip(gain(was).into_iter().zip(gain(is))) {
            assert!(is >= was * 0.6 && is > 3.0, "tilt {tilt}, {what}: {is:.1} where it was {was:.1}");
        }
    }
}

/// And at night on the reef and the flats, where a crew has its first lamp: there the
/// sand is pale and lamps are weak, so that it is the dark they lift.
#[test]
fn a_better_lamp_lights_more_at_night_in_the_shallows() {
    for (name, places) in [("the reef", [(3130.0, 4290.0), (2900.0, 4100.0), (3300.0, 4000.0), (2780.0, 3900.0)]), ("the flats", [(3900.0, 4300.0), (4100.0, 4100.0), (4250.0, 4350.0), (4000.0, 4550.0)])] {
        let light = |of: &dyn Fn(World) -> World| {
            LAMPS.map(|lamp| {
                let all = places.iter().enumerate().map(|(n, &(x, y))| {
                    let mut world = diver_at(x, y, 22.0, n as f32 * 2.1, 0.25);
                    world.tick = DAY * 8 / 10;
                    assert!(world.crew.divers[0].pos.z < -8.0, "{name}: {x}, {y} is no place to swim");
                    mean_of(&light(&picture(&seen(&of(wearing(world, lamp))))))
                });
                all.sum::<f32>() / places.len() as f32
            })
        };
        let (was, is) = (light(&before), light(&|world| world));
        println!("{name}: was {was:.0?} is {is:.0?}");
        for (a, b) in [(0, 1), (1, 2)] {
            let (was, is) = (was[b] - was[a], is[b] - is[a]);
            assert!(is >= was * 0.7 && is > 3.0, "{name}, lamp {b} over {a}: {is:.1} where it was {was:.1}");
        }
    }
}

/// How much of the frame's middle the diver's own lamp makes brighter by over 40 of 255.
fn pool(world: &World) -> f32 {
    let mut off = world.clone();
    off.crew.divers[0].lamp = false;
    let (on, off) = (light(&picture(&seen(world))), light(&picture(&seen(&off))));
    on.iter().zip(&off).filter(|(on, off)| *on - *off > 40.0).count() as f32 / 1300.0
}

/// In the deep the diver's lamp has a pool that is plain to see, over the floor and
/// before a face of rock however near it is.
#[test]
fn a_lamp_has_a_pool_on_the_floor_and_on_rock_that_is_near() {
    let mut all = vec![("the deep".to_string(), staged("deep"))];
    for up in [8.0, 24.0, 60.0] {
        all.push((format!("{up} over the floor"), diver_at(3040.0, 1210.0, up, 2.0, 0.25)));
    }
    let deep = staged("deep").crew.divers[0].pos;
    let from = vec3(deep.x, deep.y, seabed::floor_height(deep.x, deep.y) + 30.0);
    let rock = |heading: f32| (1..600).map(|n| n as f32).find(|n| seabed::solid(from + facing(heading, 0.0) * *n, 0.5));
    let nearest = (0..72).map(|n| n as f32 * 0.0873).filter_map(|heading| Some((rock(heading).filter(|far| *far > 65.0)?, heading)));
    let (far, heading) = nearest.min_by(|a, b| a.0.total_cmp(&b.0)).expect("rock");
    for off in [5.0, 15.0, 25.0] {
        let mut world = staged("deep");
        let diver = &mut world.crew.divers[0];
        (diver.pos, diver.heading, diver.tilt) = (from + facing(heading, 0.0) * (far - off), heading, 0.0);
        all.push((format!("{off} from rock"), world));
    }
    for (name, world) in all {
        let share = pool(&world);
        println!("{name}: {share:.0}%");
        assert!(share > 8.0, "{name}: the lamp lights {share:.1}% of the frame");
    }
}

/// The lamps are light and no effect: with a player's effects off they burn all the same.
#[test]
fn lamps_burn_with_the_effects_off() {
    let of = |lamp: bool| {
        let mut world = staged("deep");
        world.crew.divers[0].lamp = lamp;
        let mut d = seen(&world);
        d.leave_out_effects();
        light(&picture(&d))
    };
    let (on, off) = (of(true), of(false));
    let share = on.iter().zip(&off).filter(|(on, off)| *on - *off > 40.0).count() as f32 / 1300.0;
    println!("{share:.0}%");
    assert!(share > 8.0, "{share:.1}%");
}

/// What the engine says a lamp lights is what a player is to see: the ore a diver
/// looks at in their lamp, and the floor by it in the ore's own light.
#[test]
fn the_ore_and_the_floor_are_lit_by_what_should_light_them() {
    let seen = engine::seen(&at_ore(Ore::Lumen, 26.0));
    let ore = seen.kind("node").map(|row| row.lit_by("diver:1")).max().expect("a node");
    let floor: u32 = seen.rows.iter().filter(|row| row.tag.is_none_or(|tag| tag.kind != "node")).map(|row| row.lit_by("node")).sum();
    println!("the ore {ore} pixels, what is round it {floor}");
    assert!(ore > 200 && floor > 2000, "{ore} {floor}");
}

/// One who swims in under a base in the deep sees no step in the light: under it is
/// the sea, and only rooms have a dark of their own.
#[test]
fn the_light_does_not_jump_under_a_base() {
    let mut world = staged("deep");
    let deep = world.crew.divers[0].pos;
    let mut base = staged("base").crafts.bases.remove(0);
    base.frame.pos = vec3(deep.x, deep.y, seabed::floor_height(deep.x, deep.y) + 62.0);
    let frame = base.frame;
    world.crafts.bases.push(base);
    let diver = &mut world.crew.divers[0];
    (diver.pos, diver.heading, diver.tilt) = (frame.to_world(vec3(130.0, 0.0, -26.0)), frame.heading + std::f32::consts::PI, 0.1);
    let run = Run::from_state(world, 0, Script::parse_for::<World>("up:70").expect("a script"));
    let mut runner = run.runner();
    let (mut was, mut worst, mut under) = (None, 0.0_f32, false);
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        under |= world.crafts.hides(world.view(0).0);
        let now = mean_of(&light(&picture(&seen(world))));
        worst = worst.max(was.map_or(0.0, |was: f32| (now - was).abs()));
        was = Some(now);
    }
    println!("{worst:.1} in a step");
    assert!(under, "it never comes under the base");
    assert!(worst < 4.0, "the frame's light jumps by {worst:.1} in a step");
}

/// Nor do the lamps go out as one turns beside a base's wall, their back to it: the
/// eye behind them is in the sea still.
#[test]
fn the_lamps_stay_as_one_turns_beside_a_base() {
    let mut world = staged("deep");
    world.crew.divers[0].kit.worn.wear(Good::ArcLamp);
    let deep = world.crew.divers[0].pos;
    let mut base = staged("base").crafts.bases.remove(0);
    base.frame.pos = vec3(deep.x, deep.y, seabed::floor_height(deep.x, deep.y) + 62.0);
    let frame = base.frame;
    world.crafts.bases.push(base);
    let mut near = 0;
    for turn in 0..48 {
        for at in [vec3(32.0, -48.0, 20.0), vec3(-32.0, -48.0, 20.0), vec3(32.0, 48.0, 20.0), vec3(-32.0, 48.0, 20.0)] {
            let mut world = world.clone();
            let diver = &mut world.crew.divers[0];
            (diver.pos, diver.heading, diver.tilt) = (frame.to_world(at), turn as f32 * std::f32::consts::TAU / 48.0, 0.0);
            let eye = world.view(0).0;
            near += u32::from((eye - frame.pos).ground().length() < 50.0);
            assert!(world.crafts.within(eye).is_none(), "at {at:?}, turned {turn} of 48, the eye is in the base");
            assert!(of(&lamps(&world), "diver").next().is_some(), "at {at:?}, turned {turn} of 48, their lamp is out");
        }
    }
    println!("{near} of 192 eyes near it");
    assert!(near > 40, "{near} eyes are near the base");
}

/// How dark it is made for one who goes through a wall, of 255.
fn dark(d: &DrawList) -> u8 {
    let dark = d.commands().iter().find(|command| command.tag.is_some_and(|tag| tag.kind == "dark"));
    dark.map_or(0, |command| match &command.op {
        Op::Rect { color, .. } => color.a,
        _ => 0,
    })
}

/// The game has one who takes a hatch in the rooms at once, and they are seen to swim
/// in: their lamp goes with them, and out in the dark of the wall. So does a friend's.
#[test]
fn a_lamp_goes_in_by_a_hatch_with_its_diver() {
    let mut world = World::new(2, Tuning { start: "deep".into(), ..Tuning::default() });
    let deep = world.crew.divers[0].pos;
    let mut base = staged("base").crafts.bases.remove(0);
    base.frame.pos = vec3(deep.x, deep.y, seabed::floor_height(deep.x, deep.y) + 62.0);
    let hatch = base.pieces.iter().find(|piece| piece.part == Part::Hatch).expect("a hatch");
    let (sin, cos) = trig::sin_cos(f32::from(hatch.side) * std::f32::consts::FRAC_PI_2);
    let middle = abyss::base::plan::middle(Part::Hatch, hatch.cell);
    let off = |far: f32| base.frame.to_world(middle + vec3(cos * far, sin * far, 14.0));
    let (from, to) = (off(44.0), off(10.0));
    let (heading, tilt) = heading_tilt(to - from);
    world.crafts.bases.push(base);
    let diver = &mut world.crew.divers[0];
    (diver.pos, diver.heading, diver.tilt) = (from, heading, tilt);
    let mut friend = diver.clone();
    (friend.member, friend.seat) = (2, Some(1));
    friend.pos = from - facing(heading, 0.0) * 70.0 + aside(heading) * 12.0;
    world.crew.divers[1] = friend;
    let script = Script::parse_for::<World>("up:20 use:1 wait:40 | wait:61").expect("a script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    let lamp = |world: &World, seat: u32| {
        let camera = world.view(seat).1;
        let all = world.lamps(&camera, None, 460.0, Some(seat as u8 + 1));
        of(&all, "diver").find(|lamp| lamp.tag.1 == 1).map_or((0.0, Vec3::ZERO), |lamp| (lamp.strength, lamp.at))
    };
    let (mut inside, mut was) = (0, [(0.0, Vec3::ZERO); 2]);
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        let now = [lamp(world, 0), lamp(world, 1)];
        let aboard = world.crew.divers[0].at != At::Water;
        // Their own goes when the screen is dark, and a friend's little by little.
        if aboard && dark(&seen(world)) == 0 && inside < 10 {
            assert!(now[0].0 > 0.5, "{inside} steps after: their own lamp is at {:.2}", now[0].0);
        }
        if runner.frame() > 1 {
            assert!((now[1].0 - was[1].0).abs() < 0.3, "a friend sees it go from {:.2} to {:.2}", was[1].0, now[1].0);
            let moved = (now[1].1 - was[1].1).length();
            assert!(now[1].0 == 0.0 || was[1].0 == 0.0 || moved < 6.0, "a friend sees it jump by {moved:.1}");
        }
        inside += u32::from(aboard);
        was = now;
    }
    assert!(inside > 30, "they never go in");
    assert!(was[1].0 == 0.0, "it burns in the rooms");
}

/// Nor does it go out at once as its diver climbs from the water to the boat's deck.
#[test]
fn a_lamp_goes_out_as_its_diver_climbs_aboard() {
    let mut world = staged("deck");
    world.tick = DAY * 8 / 10;
    world.tuning.lamps.night = 1.0;
    let boat = world.crafts.home();
    let (at, heading) = (boat.pose(world.tick).to_world(vec3(0.0, 42.0, -5.0)), boat.heading);
    let diver = &mut world.crew.divers[0];
    (diver.at, diver.pos, diver.lamp) = (At::Water, at, true);
    diver.heading = heading - std::f32::consts::FRAC_PI_2;
    diver.kit.worn.wear(Good::ArcLamp);
    let run = Run::from_state(world, 0, Script::parse_for::<World>("wait:8 use:1 wait:90").expect("a script"));
    let mut runner = run.runner();
    let camera = Camera3::look(at + vec3(0.0, 300.0, -60.0), at);
    let (mut was, mut climbs) = (None, 0);
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        let now = of(&world.lamps(&camera, Some(Side::Under), 2000.0, Some(1)), "diver").map(|lamp| lamp.strength).sum::<f32>();
        assert!(was.is_none_or(|was: f32| (now - was).abs() < 0.2), "step {}: from {was:?} to {now:.2}", runner.frame());
        climbs += u32::from(world.crew.divers[0].at != At::Water && now > 0.0);
        was = Some(now);
    }
    assert!(runner.state().crew.divers[0].at != At::Water, "they are in the water still");
    assert!(climbs > 5 && was == Some(0.0), "{climbs} steps, and then {was:?}");
}

/// Nor as one wades out of the sea and back in: over the water their lamp lights the sand
/// little by little as they stand up, and under it it stays.
#[test]
fn a_lamp_comes_ashore_with_its_diver() {
    let mut world = staged("deck");
    world.tick = DAY * 8 / 10;
    world.tuning.lamps.night = 1.0;
    world.life.creatures.clear();
    let cay = abyss::heights::CAY;
    let diver = &mut world.crew.divers[0];
    (diver.at, diver.pos, diver.heading, diver.lamp) = (At::Water, (cay + vec2(-118.0, 20.0)).at_height(-3.0), 0.0, true);
    diver.kit.worn.wear(Good::ArcLamp);
    let run = Run::from_state(world, 0, Script::parse_for::<World>("up:180 down:180").expect("a script"));
    let mut runner = run.runner();
    let camera = Camera3::look(cay.at_height(80.0) + vec3(-90.0, 200.0, 0.0), cay.at_height(0.0) + vec3(-90.0, 0.0, 0.0));
    let (mut was, mut ashore): ([Option<(f32, Vec3)>; 2], _) = ([None; 2], 0);
    while runner.frame() < run.end() {
        runner.step();
        let world = runner.state();
        ashore += u32::from(world.crew.divers[0].at == At::Ashore);
        for (index, side) in [Side::Under, Side::Over].into_iter().enumerate() {
            let now = of(&world.lamps(&camera, Some(side), 2000.0, Some(1)), "diver").map(|lamp| (lamp.strength, lamp.at)).next();
            let (a, b) = (was[index].map_or(0.0, |was| was.0), now.map_or(0.0, |now| now.0));
            assert!(runner.frame() < 3 || (a - b).abs() < 0.2, "step {}, {index}: from {a:.2} to {b:.2}", runner.frame());
            if let (Some((_, from)), Some((_, to))) = (was[index], now) {
                assert!((from - to).length() < 6.0, "step {}, {index}: it jumps {:.1}", runner.frame(), (from - to).length());
            }
            if runner.frame() == 180 {
                assert!(b > 0.5, "{index}: {b:.2} ashore");
            }
            was[index] = now;
        }
    }
    assert!(ashore > 100 && runner.state().crew.divers[0].at == At::Water, "{ashore} steps ashore");
    assert!(was[1].is_none_or(|(strength, _)| strength < 0.05), "it lights the air from under the water");
}

/// What a base stands over is not drawn, and gives no light either.
#[test]
fn what_a_base_hides_gives_no_light() {
    let mut world = staged("deep");
    let open = lamps(&world);
    let (camera, _) = scene(&seen(&world));
    let hidden = open.iter().filter(|lamp| lamp.sort == Sort::Stands).min_by(|a, b| (a.at - camera.from).length().total_cmp(&(b.at - camera.from).length()));
    let hidden = *hidden.expect("a light that stands");
    let mut base = staged("base").crafts.bases.remove(0);
    base.frame.pos = vec3(0.0, 0.0, 0.0);
    // Its first room right over the thing.
    let room = base.frame.to_world(abyss::base::cell_at(base.pieces[0].cell));
    base.frame.pos = hidden.at + vec3(0.0, 0.0, 30.0) - room;
    world.crafts.bases.push(base);
    assert!(world.crafts.hides(hidden.at), "the base does not stand over it");
    let is = world.lamps(&camera, None, scene(&seen(&world)).1.expect("murk").full, Some(1));
    assert!(is.iter().all(|lamp| lamp.tag != hidden.tag), "{:?} shines from under a base", hidden.tag);
}

/// A friend's lamp follows their look a little late and never in a jump, since a late
/// match puts their look right at once; one's own points where they look at once.
#[test]
fn a_friends_lamp_eases_to_where_they_look() {
    let mut world = World::new(2, Tuning { start: "deep".into(), ..Tuning::default() });
    let mut friend = world.crew.divers[0].clone();
    (friend.member, friend.seat) = (2, Some(1));
    friend.pos = friend.pos + vec3(-30.0, -50.0, 0.0);
    world.crew.divers[1] = friend;
    // The friend turns by a pull of the mouse, all of it in one step.
    let script = Script::parse_for::<World>("wait:81 | wait:30 ~300,0:1 wait:50").expect("a script");
    let run = Run::from_state(world, 0, script);
    let mut runner = run.runner();
    let way = |world: &World, own: u8| {
        let (camera, haze) = scene(&seen(world));
        let lamps = world.lamps(&camera, None, haze.expect("murk").full, Some(own));
        let lamp = lamps.iter().find(|lamp| lamp.tag == ("diver", 2)).expect("the friend's lamp");
        lamp.cone.expect("a cone").0
    };
    let mut was: Option<[Vec3; 2]> = None;
    let mut most = [0.0_f32; 2];
    while runner.frame() < run.end() {
        runner.step();
        let now = [way(runner.state(), 1), way(runner.state(), 2)];
        for (most, (was, now)) in most.iter_mut().zip(was.unwrap_or(now).into_iter().zip(now)) {
            *most = most.max((now - was).length());
        }
        was = Some(now);
    }
    let [friends, own] = most;
    let [last, looks] = was.expect("a step");
    println!("{own:.2} in a step for the one who looks, {friends:.2} for a friend");
    assert!(own > 0.3, "it is a turn of {own:.2}, which tries nothing");
    assert!(friends < own * 0.3, "{friends:.2} in a step of {own:.2}");
    assert!((last - looks).length() < 0.02, "it does not get there");
}

/// The cradle that lets a vessel go burns as it climbs, less and less, and a pod's
/// fire goes out as its chute opens: neither at once.
#[test]
fn what_falls_from_orbit_goes_out_slowly() {
    for vessel in [None, Some(Good::Pike)] {
        let mut world = staged("boat");
        world.tick = DAY * 8 / 10;
        // As strong as in the deep, or a jump would be too small to tell.
        world.tuning.lamps.night = 1.0;
        // From far off, so that all of its way is in view.
        let at = world.crafts.home().pos.ground();
        let camera = Camera3::look(at.at_height(0.0) + vec3(4000.0, 0.0, 900.0), at.at_height(900.0));
        let steps = world.tuning.supply.drop.fall;
        let (seen, lands) = (world.tick, world.tick + steps);
        world.supply.drops = vec![Drop { id: 7, by: 1, at, seen, lands, goods: Stock::default(), vessel, hauled: 0, line: false, cable: None }];
        let (mut was, mut lit) = (0.0_f32, 0);
        for step in 1..steps + 300 {
            world.tick += 1;
            let now = world.lamps(&camera, Some(Side::Over), 20_000.0, Some(1));
            let of = |kind| now.iter().filter(|lamp| lamp.tag.0 == kind).map(|lamp| lamp.strength).fold(0.0, f32::max);
            let now = of("drop").max(of("pod"));
            lit += u32::from(now > 0.0);
            // It is seen all at once when it falls in, high over the sea.
            assert!(step < 5 || (now - was).abs() < 0.2, "{vessel:?} at step {step} of {steps}: {was:.2} to {now:.2}");
            was = now;
        }
        assert!(lit > steps / 2, "{vessel:?}: lit for {lit} steps");
    }
}

/// Every hunter stands out from what is behind it as it did before, or nearly: its own
/// light must not light the floor and leave it dark. It is taken over a whole stroke,
/// since a ray seen edge on and one seen from above are not the same to the eye.
#[test]
fn hunters_stand_out_in_the_light_of_the_lamps() {
    for (n, kind) in Kind::ALL.into_iter().enumerate().filter(|(_, kind)| kind.hunts()) {
        for far in [60.0, 120.0] {
            let empty = { let mut world = staged("deep"); world.tick = 100; world };
            let mut world = empty.clone();
            let heading = world.view_of(1).0;
            let at = world.body(1) + facing(heading, 0.0) * far + aside(heading) * 12.0 + vec3(0.0, 0.0, 10.0);
            let life = world.tuning.life.clone();
            world.life.loose(&mut world.ids, &life, kind, at);
            let creature = world.life.creatures.last_mut().expect("it is loose");
            (creature.heading, creature.id) = (heading + 1.9, POSED);
            let bare = |world: &World| {
                let mut d = seen(world);
                d.leave_out_finish();
                picture(&d)
            };
            let nobody = (bare(&before(empty.clone())), bare(&empty));
            let (mut was, mut is) = (0.0, 0.0);
            for beat in [0, 64, 128, 192] {
                world.life.creatures.last_mut().expect("it is loose").beat = beat;
                let then = (bare(&before(world.clone())), &nobody.0);
                let now = (bare(&world), &nobody.1);
                let own: Vec<_> = middle().filter(|&(x, y)| {
                    let (a, b) = (then.0.pixel(x, y), then.1.pixel(x, y));
                    a.r.abs_diff(b.r).max(a.g.abs_diff(b.g)).max(a.b.abs_diff(b.b)) > 6
                }).collect();
                let off = |(with, without): &(Framebuffer, &Framebuffer)| {
                    let mut all: Vec<f32> = own.iter().map(|&(x, y)| apart(with.pixel(x, y), without.pixel(x, y))).collect();
                    all.sort_by(f32::total_cmp);
                    all[all.len() / 2]
                };
                assert!(own.len() > 40, "{kind:?} at {far}: {} pixels", own.len());
                let (then, now) = (off(&then), off(&now));
                // Not even its worst is lost on what is behind it.
                assert!(now >= 20.0, "{kind:?} at {far}, {beat} in its stroke: {now:.0} apart where it was {then:.0}");
                (was, is) = (was + then / 4.0, is + now / 4.0);
            }
            println!("{n} {kind:?} at {far}: {is:.0} apart where it was {was:.0}");
            assert!(is >= was * 0.7, "{kind:?} at {far}: {is:.0} apart where it was {was:.0}");
        }
    }
}

/// The mean color of what a solid shows, lit by a lamp at its viewer's shoulder in
/// the deep's dark, or by no lamp in the day's light.
fn mean(name: &'static str, lamp: Option<(f32, f32)>) -> Color {
    let dark = Tuning::default().water.dark;
    let draw = |solid: bool| {
        let mut d = DrawList::new();
        d.clear(Color::BLACK);
        let DarkTuning { most, color: [r, g, b], lit, shade, .. } = dark;
        let sunk = |by_day: Color, strong: f32| {
            let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * most) as u8;
            Color::rgba(mix(by_day.r, r), mix(by_day.g, g), mix(by_day.b, b), mix(by_day.a, strong as u8))
        };
        let (day, night) = ((abyss::water::LIT, abyss::water::SHADE), (sunk(abyss::water::LIT, lit), sunk(abyss::water::SHADE, shade)));
        let (lit, shade) = if lamp.is_some() { night } else { day };
        d.scene(Camera3::look(vec3(30.0, 9.0, 18.0), vec3(0.0, 0.0, 5.0))).light(LIGHT).soft().tint(lit, shade);
        if solid {
            abyss::pieces::solid(&mut d, name, Vec3::ZERO, 1.0);
        }
        if let Some((far, strength)) = lamp {
            let at = abyss::ways::unit(vec3(30.0, 4.0, 12.0)) * far;
            let [r, g, b] = Tuning::default().lamps.warm;
            d.lamp(at, 320.0, Color::rgb(r, g, b)).strength(strength).tag("diver", 1);
        }
        d.end_scene();
        rasterize_at(&d, assets(), (96, 96), Overlay::Off)
    };
    let (with, without) = (draw(true), draw(false));
    let (mut sum, mut count) = ([0.0; 3], 0.0);
    for y in 0..96 {
        for x in 0..96 {
            let color = with.pixel(x, y);
            if color != without.pixel(x, y) {
                for (sum, v) in sum.iter_mut().zip([color.r, color.g, color.b]) {
                    *sum += f32::from(v);
                }
                count += 1.0;
            }
        }
    }
    let [r, g, b] = sum.map(|sum| (sum / count) as u8);
    Color::rgb(r, g, b)
}

/// Every two of these stay apart under a diver's lamp, near and far, nearly as they
/// are by day.
fn stay_apart(names: &[&'static str], least: f32, share: f32) {
    let strength = Tuning::default().lamps.arc_lamp.strength;
    let day: Vec<_> = names.iter().map(|name| mean(name, None)).collect();
    for far in [15.0, 30.0, 60.0] {
        let lit: Vec<_> = names.iter().map(|name| mean(name, Some((far, strength)))).collect();
        let mut nearest = (f32::MAX, String::new());
        for a in 0..names.len() {
            for b in 0..a {
                let (day, lit) = (apart(day[a], day[b]), apart(lit[a], lit[b]));
                let what = format!("{} and {} at {far}: {day:.0} apart by day, {lit:.0} under the lamp", names[a], names[b]);
                if lit < nearest.0 {
                    nearest = (lit, what.clone());
                }
                assert!(lit >= least && lit >= day * share, "{what}");
            }
        }
        println!("nearest: {}", nearest.1);
    }
}

/// The ores a diver tells apart by their color stay apart under their lamp.
#[test]
fn the_ores_stay_apart_under_a_lamp() {
    let shards: Vec<_> = Ore::ALL.into_iter().filter(|&ore| ore != Ore::Kelp).map(Ore::shard).collect();
    stay_apart(&shards, 20.0, 0.6);
}

/// And so do the paints that tell who a friend is.
#[test]
fn the_players_paints_stay_apart_under_a_lamp() {
    let bands = [
        "diver_band_0", "diver_band_1", "diver_band_2", "diver_band_3", "diver_band_4", "diver_band_5", "diver_band_6",
        "diver_band_7",
    ];
    stay_apart(&bands, 30.0, 0.5);
}

/// The paint of a friend who swims ahead with their lamp lit is what tells who they are:
/// their own lamp does not light their back, and one's own leaves it its color.
#[test]
fn a_friends_paint_keeps_its_color_in_the_lamps() {
    let depth = |c: Color| {
        let (high, low) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b));
        f32::from(high - low) / f32::from(high.max(1))
    };
    for member in 1..4 {
        let (mut all, mut lost) = (0, 0);
        for far in [35.0, 60.0, 90.0] {
            let shot = |now: bool, who: usize| {
                let away = vec3(600.0, 0.0, 0.0);
                let at = |n: usize| if n == who { vec3(far, 6.0, 4.0) } else { vec3(-200.0, 60.0 * n as f32, 0.0) };
                let world = four(&staged("deep"), [1, 2, 3].map(|n| (at(n), at(n) + away)));
                let mut d = seen(&if now { world } else { before(world) });
                d.leave_out_finish();
                picture(&d)
            };
            // Their paint is what another friend has in another color in the same place:
            // the dark of the suit, which has the water's blue, is the same on all.
            let (was, other, is) = (shot(false, member), shot(false, member % 3 + 1), shot(true, member));
            for (x, y) in middle() {
                let (was, other, is) = (was.pixel(x, y), other.pixel(x, y), is.pixel(x, y));
                if apart(was, other) > 30.0 && depth(was) > 0.35 {
                    all += 1;
                    lost += u32::from(depth(is) < depth(was) * 0.6);
                }
            }
        }
        println!("member {}: {lost} of {all} painted pixels", member + 1);
        assert!(all > 120 && lost * 16 < all, "member {}: {lost} of {all} painted pixels lose their color", member + 1);
    }
}

/// An eye in a room with a window sees the room as it did: no lamp of the sea comes
/// in through its walls.
#[test]
fn a_room_with_a_window_is_as_light_in_the_deep_as_it_was() {
    let mut world = staged("base");
    let deep = staged("deep").crew.divers[0].pos;
    world.crafts.bases[0].frame.pos = deep + vec3(-60.0, 40.0, 30.0);
    let window = world.crafts.bases[0].pieces.iter().find(|piece| piece.part == Part::Window);
    let diver = &mut world.crew.divers[0];
    diver.at = At::Deck { craft: world.crafts.bases[0].id };
    diver.pos = abyss::base::cell_at(window.expect("a window").cell);
    assert!(diver.pos.z + HEAD > 0.0);
    assert!(scene(&seen(&world)).1.is_some(), "it sees the sea");
    assert!(seen(&world) == seen(&before(world.clone())));
}
