//! The crew's pins: how they are set and taken off, that they are kept, and what
//! is seen of them in the sea and over the scene.

use abyss::boat::DECK;
use abyss::crew::{At, COLORS, MEMBERS};
use abyss::pins::{MOST, Pin, PinKind};
use abyss::save::Kept;
use abyss::seabed::{CAY, EAST, SOUTH, floor_height};
use abyss::surface::swell;
use abyss::{Event, Tuning, World};
use engine::parts::check_gpu;
use engine::prelude::*;

const STARTS: [&str; 39] =
    ["platform", "boat", "deck", "dive", "dusk", "deep", "jetski", "sub", "davit", "lantern", "ore", "slope", "trench", "hunt", "afloat", "grampus", "base", "suits", "fitted", "fight", "ring", "marlin", "fishing", "giant", "ball", "launcher", "extract", "rig", "siege", "squid", "sharks", "walker", "tower", "uplink", "float", "shaft", "outpost", "gunner", "mender"];

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn played(world: World, script: &str) -> World {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    runner.into_state()
}

/// The whole crew in the boat.
fn four(start: &str) -> World {
    played(started(start), "#1 wait:2 | #2 wait:2 | #3 wait:2 | #4 wait:2")
}

fn set(world: &mut World, member: u8, at: Vec2, kind: PinKind) -> (Option<u32>, Vec<Event>) {
    let mut events = Vec::new();
    let id = world.set_pin(member, at, kind, &mut events);
    (id, events)
}

fn seen(world: &World, seat: u32) -> DrawList {
    let mut d = DrawList::new();
    world.draw_seat(seat, &mut d);
    d
}

/// The middles of the pins' signs over the scene, each with its pin.
fn signs(world: &World, seat: u32) -> Vec<(u32, Vec2)> {
    let d = seen(world, seat);
    let plates = d.tagged("pin").filter_map(|command| match &command.op {
        Op::RoundRect { rect, .. } => Some((command.tag.expect("a tag").id, rect.center())),
        _ => None,
    });
    plates.collect()
}

/// The blocks of a pin in the scene: its rope, which is high, and its float.
fn blocks(world: &World, id: u32) -> (Vec<(Vec3, Vec3)>, Vec<Vec3>) {
    let d = seen(world, 0);
    let (mut ropes, mut floats) = (Vec::new(), Vec::new());
    for command in d.tagged("pin_buoy").filter(|command| command.tag.expect("a tag").id == id) {
        if let Op::Block { center, size, .. } = &command.op {
            if size.x == 7.0 { floats.push(*center) } else { ropes.push((*center, *size)) }
        }
    }
    (ropes, floats)
}

/// Turns a member so that they look at a place, level or not.
fn look_at(world: &mut World, member: u8, at: Vec3) {
    let to = at - world.head(member);
    let craft = world.crew.get(member).aboard().and_then(|id| world.crafts.get(id)).map_or(0.0, |craft| craft.heading);
    let diver = world.crew.get_mut(member);
    diver.heading = trig::atan2(to.y, to.x) - craft;
    diver.tilt = trig::atan2(-to.z, to.ground().length());
}

/// Member 1 in the water at a place, who looks east.
fn swimming(at: Vec3) -> World {
    let mut world = started("dive");
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel, diver.heading, diver.tilt) = (At::Water, at, Vec3::ZERO, 0.0, 0.0);
    world
}

#[test]
fn a_pin_is_set_moved_and_taken_off_by_anyone() {
    let mut world = four("boat");
    let at = vec2(3300.4, 4600.6);
    let (id, events) = set(&mut world, 2, at, PinKind::Ore);
    assert_eq!(id, Some(1));
    assert_eq!(world.pins, [Pin { id: 1, member: 2, at: vec2(3300.0, 4601.0), kind: PinKind::Ore }]);
    let foot = [3300.0, 4601.0, floor_height(3300.0, 4601.0)];
    assert_eq!(events, [Event::Pinned { member: 2, kind: PinKind::Ore, at: foot }]);
    // The others are told, and who set it knows.
    let told = |world: &World, member: u8| world.crew.get(member).kit.notes.iter().any(|note| note.text == "New pin: ORE");
    assert_eq!([1, 2, 3, 4].map(|member| told(&world, member)), [true, false, true, true]);

    assert_eq!(set(&mut world, 1, vec2(3700.0, 4600.0), PinKind::Camp).0, Some(2));
    // Within 5 m it is the same pin, by another hand.
    let (id, events) = set(&mut world, 3, at + vec2(30.0, 20.0), PinKind::Danger);
    assert_eq!((id, events.len(), world.pins.len()), (Some(1), 1, 2));
    assert_eq!(world.pins[0], Pin { id: 1, member: 3, at: vec2(3330.0, 4621.0), kind: PinKind::Danger });
    assert_eq!(world.pin_near(at, 60.0).map(|pin| pin.id), Some(1));
    assert_eq!(world.pin_near(at, 20.0), None);

    // Anyone takes off anyone's, and its number is used again.
    let mut events = Vec::new();
    assert!(world.drop_pin(4, 1, &mut events));
    assert!(matches!(events[..], [Event::Unpinned { member: 4, .. }]), "{events:?}");
    let told = |member: u8| world.crew.get(member).kit.notes.iter().any(|note| note.text == "Pin taken off: DANGER");
    assert_eq!([1, 2, 3, 4].map(told), [true, true, true, false]);
    assert!(!world.drop_pin(4, 1, &mut events));
    assert_eq!((events.len(), world.pins.len()), (1, 1));
    assert_eq!(set(&mut world, 1, vec2(2700.0, 5000.0), PinKind::Place).0, Some(1));
}

/// 24 pins well apart, by eight members in turn.
fn many(world: &mut World, by: Vec2) {
    for n in 0..MOST {
        let at = by + vec2((n % 6) as f32 * 110.0 - 275.0, (n / 6) as f32 * 110.0 - 165.0);
        let kind = PinKind::ALL[n % PinKind::ALL.len()];
        assert_eq!(set(world, (n % MEMBERS) as u8 + 1, at, kind).0, Some(n as u32 + 1));
    }
}

#[test]
fn there_are_no_more_than_there_may_be_and_none_nowhere() {
    let mut world = started("boat");
    many(&mut world, vec2(3000.0, 4900.0));
    let before = world.clone();
    assert_eq!(set(&mut world, 1, vec2(5000.0, 5000.0), PinKind::Place), (None, Vec::new()));
    assert_eq!(world, before);
    // One that is there already may still be moved.
    let eighth = world.pins[7].at;
    assert_eq!(set(&mut world, 1, eighth, PinKind::Camp).0, Some(8));
    world.check_invariants().expect("a full list is a good one");

    let mut world = started("boat");
    for at in [vec2(f32::NAN, 4000.0), vec2(4000.0, f32::INFINITY)] {
        assert_eq!(set(&mut world, 1, at, PinKind::Place), (None, Vec::new()));
    }
    // Past the edge it is kept in the sea, or is refused where that is land.
    if let (Some(_), _) = set(&mut world, 1, vec2(-900.0, 9e9), PinKind::Place) {
        assert_eq!(world.pins[0].at, vec2(32.0, SOUTH - 32.0));
    }
    world.check_invariants().expect("in the sea");
}

/// Nobody goes on the land of the crater's rim; the cay and the stacks of the open
/// sea are reached.
#[test]
fn the_rim_s_land_takes_no_pin_and_the_cay_does() {
    let mut world = started("boat");
    let mut rim = 0;
    for step in (200..5900).step_by(50) {
        let at = vec2(40.0, step as f32);
        if floor_height(at.x, at.y) >= 0.0 {
            rim += 1;
            assert_eq!(set(&mut world, 1, at, PinKind::Place), (None, Vec::new()), "{at:?}");
        }
    }
    assert!(rim > 20, "{rim} places on the rim");
    assert!(set(&mut world, 1, CAY, PinKind::Camp).0.is_some());
    // A stack: land far in from the shore and from the cay.
    let inner = (1200..4900).step_by(20).flat_map(|x| (1200..4900).step_by(20).map(move |y| vec2(x as f32, y as f32)));
    let stack = inner.into_iter().find(|at| floor_height(at.x, at.y) > 2.0 && (*at - CAY).length() > 500.0);
    let stack = stack.expect("a stack stands in the open sea");
    assert!(set(&mut world, 1, stack, PinKind::Danger).0.is_some(), "{stack:?}");
}

#[test]
fn pins_stay_when_their_member_leaves() {
    let mut world = four("boat");
    set(&mut world, 4, vec2(3300.0, 4600.0), PinKind::Ore);
    let world = played(world, "#1 wait:4 | #2 wait:4 | #3 wait:4 | #4 wait:1 away:3");
    assert!(!world.crew.get(4).here());
    assert_eq!(world.pins.len(), 1);
}

#[test]
fn pins_are_kept_and_bad_ones_are_dropped() {
    assert!(World::saves(&Event::Pinned { member: 1, kind: PinKind::Ore, at: [0.0; 3] }));
    assert!(World::saves(&Event::Unpinned { member: 1, at: [0.0; 3] }));
    let mut world = started("boat");
    many(&mut world, vec2(3000.0, 4900.0));
    world.drop_pin(1, 5, &mut Vec::new());
    let save = world.save().expect("a save");
    let again = World::load(3, Tuning::default(), &save).expect("it opens");
    assert_eq!(again.pins, world.pins);
    assert_eq!(again.save().expect("a save").json(), save.json());

    let mut kept: Kept = save.read().expect("what is kept");
    let good = kept.pins.clone();
    let bad = |change: fn(&mut Pin)| {
        let mut pin = Pin { id: 5, member: 1, at: vec2(3000.0, 3000.0), kind: PinKind::Ore };
        change(&mut pin);
        pin
    };
    let all_bad = [
        bad(|pin| pin.member = 0),
        bad(|pin| pin.member = 9),
        bad(|pin| pin.id = 0),
        bad(|pin| pin.id = 25),
        bad(|pin| pin.id = 6),
        bad(|pin| pin.at.x = 10.0),
        bad(|pin| pin.at.y = SOUTH),
        bad(|pin| pin.at.x = f32::NAN),
    ];
    for pin in &all_bad {
        let mut world = started("boat");
        world.pins = good.iter().chain([pin]).cloned().collect();
        assert!(world.check_invariants().is_err(), "{pin:?} passes");
    }
    kept.pins.extend(all_bad);
    let mended = World::from_kept(3, Tuning::default(), kept.clone()).expect("it opens");
    assert_eq!(mended.pins, good);
    mended.check_invariants().expect("what is left is good");
    // And what is past the most, though each is good.
    kept.pins = (0..40).map(|n| Pin { id: n % 24 + 1, member: 1, at: vec2(3000.0, 3000.0), kind: PinKind::Ore }).collect();
    assert_eq!(World::from_kept(3, Tuning::default(), kept).expect("it opens").pins.len(), MOST);
}

#[test]
fn the_saves_of_old_releases_open_with_no_pins() {
    for tag in ["v0.1", "v0.4"] {
        let text = std::fs::read_to_string(format!("tests/saves/{tag}.json")).expect("its save");
        let save: Save = serde_json::from_str(&text).expect("a save");
        assert!(World::load(3, Tuning::default(), &save).expect("it opens").pins.is_empty());
    }
}

#[test]
fn all_four_see_the_sign_of_a_pin_and_none_with_a_page_open() {
    let mut world = four("boat");
    let at = vec2(3700.0, 4700.0);
    set(&mut world, 3, at, PinKind::Danger);
    for member in 1..=4 {
        let eye = world.head(member);
        look_at(&mut world, member, at.at_height(eye.z));
    }
    for seat in 0..4 {
        let shown = signs(&world, seat);
        assert_eq!(shown.len(), 1, "seat {seat}");
        assert!((shown[0].1.x - 320.0).abs() < 40.0, "seat {seat}: {shown:?}");
        let d = seen(&world, seat);
        let color = COLORS[2];
        assert!(d.tagged("pin").any(|c| matches!(c.op, Op::Polygon { color: own, .. } if own == color)), "in its member's color");
    }
    let open = played(world.clone(), "#1 tablet:1 wait:2");
    assert!(open.crew.get(1).kit.screen.is_open());
    assert_eq!(signs(&open, 0), []);
    // One who stands by it needs none.
    let foot = floor_height(at.x, at.y);
    let near = world.crew.get_mut(1);
    (near.at, near.pos, near.heading, near.tilt) = (At::Water, at.at_height(foot + 20.0) - vec3(30.0, 0.0, 0.0), 0.0, 0.0);
    assert_eq!(signs(&world, 0), []);
}

/// The sign is on the rope at the height of the eye, over the cross by its own
/// height, and is seen through rock and murk from the other end of the sea.
#[test]
fn the_sign_is_seen_from_any_distance_and_stands_clear_of_the_cross() {
    for far in [100.0, 600.0, 2200.0] {
        let mut world = swimming(vec3(3072.0, 4500.0, -40.0));
        set(&mut world, 1, vec2(3072.0 + far, 4500.0), PinKind::Place);
        let shown = signs(&world, 0);
        let [(1, at)] = shown[..] else { panic!("{far}: {shown:?}") };
        assert!((at.x - 320.0).abs() < 12.0 && at.y < 165.0 && at.y > 110.0, "{far}: {at:?}");
    }
}

/// An eye in rooms sees no sign, and no rope of a pin that the rooms lie over.
#[test]
fn nothing_of_a_pin_stands_in_a_room() {
    for start in ["grampus", "base"] {
        let mut world = started(start);
        let (eye, camera) = world.view(0);
        let ahead = (camera.at - eye).ground().normalized();
        for (n, far) in [0.0, 60.0, 400.0].into_iter().enumerate() {
            assert_eq!(set(&mut world, 1, eye.ground() + ahead * far, PinKind::Ore).0, Some(n as u32 + 1));
        }
        assert!(world.crafts.within(eye).is_some(), "{start}");
        assert_eq!(signs(&world, 0), [], "{start}");
        for id in 1..=3 {
            assert_eq!(blocks(&world, id), (vec![], vec![]), "{start}, pin {id}");
        }
    }
}

#[test]
fn a_rope_goes_from_the_floor_to_the_float_and_stops_under_the_boat() {
    let at = vec2(3150.0, 4500.0);
    let mut world = swimming(vec3(3072.0, 4500.0, -40.0));
    set(&mut world, 1, at, PinKind::Place);
    let (ropes, floats) = blocks(&world, 1);
    let ([(middle, size)], [float]) = (&ropes[..], &floats[..]) else { panic!("{ropes:?} {floats:?}") };
    let (low, high) = (middle.z - size.z / 2.0, middle.z + size.z / 2.0);
    assert!((low - floor_height(at.x, at.y)).abs() < 0.1 && (high - swell(at, world.tick)).abs() < 0.1, "{low} to {high}");
    assert_eq!(float.z, swell(at, world.tick));

    // Under the boat there is no float, and the rope ends below her keel.
    let mut world = started("deck");
    let boat = world.crafts.home().pos;
    world.crew.get_mut(1).pos = vec3(-28.0, -10.0, DECK);
    // The last by her stern, wherever that is turned to.
    let stern = Turn3::about_z(world.crafts.home().heading).apply(vec3(-88.0, 8.0, 0.0)).ground();
    for (n, off) in [vec2(0.0, 0.0), vec2(20.0, 45.0), vec2(-15.0, -60.0), stern].into_iter().enumerate() {
        assert_eq!(set(&mut world, 1, boat.ground() + off, PinKind::Place).0, Some(n as u32 + 1));
        let diver = swam_to(&world, boat + off.at_height(-60.0) - vec3(50.0, 0.0, 0.0));
        for world in [&world, &diver] {
            let (ropes, floats) = blocks(world, n as u32 + 1);
            assert_eq!(floats, [], "{off:?}");
            assert!(ropes.iter().all(|(at, size)| at.z + size.z / 2.0 < -14.0), "{ropes:?}");
        }
        assert_eq!(blocks(&diver, n as u32 + 1).0.len(), 1);
    }
}

/// What hangs from the boat's crane is over the water and no keel on it.
#[test]
fn a_float_is_seen_under_a_sub_that_hangs_from_the_crane() {
    for off in [abyss::craft::dock::PIKE.tip, abyss::craft::dock::JETSKI.tip] {
        let mut world = started("davit");
        let frame = world.crafts.home().frame();
        let at = frame.to_world(off + vec3(0.0, off.y.signum() * 4.0, 0.0)).ground();
        let id = set(&mut world, 1, at, PinKind::Ore).0.expect("a pin");
        let from = frame.to_world(vec3(off.x, off.y.signum() * 130.0, 0.0)).ground();
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (abyss::crew::At::Water, from.at_height(-3.0));
        look_at(&mut world, 1, at.at_height(2.0));
        let (ropes, floats) = blocks(&world, id);
        assert_eq!((ropes.len(), floats.len()), (1, 1), "by {off:?}: {ropes:?}, {floats:?}");
    }
}

fn swam_to(world: &World, at: Vec3) -> World {
    let mut world = world.clone();
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, at, 0.0, 0.0);
    world
}

/// The rope of a pin in the trench is a thousand units high: what is drawn is what
/// is in sight, and it is no thinner than a pixel far off.
#[test]
fn a_long_rope_is_cut_to_what_is_seen_of_it() {
    let floor = floor_height(3072.0, 1000.0);
    assert!(floor < -800.0);
    let mut world = started("deep");
    set(&mut world, 1, vec2(3072.0, 1000.0), PinKind::Danger);
    let mut wide = Vec::new();
    for far in [60.0, 320.0] {
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, vec3(3072.0 - far, 1000.0, floor + 200.0), 0.0, 0.0);
        let (eye, _) = world.view(0);
        let murk = seen(&world, 0).commands().iter().find_map(|command| match &command.op {
            Op::Scene { mood, .. } => mood.haze,
            _ => None,
        });
        let reach = murk.expect("murk").full;
        let (ropes, floats) = blocks(&world, 1);
        let [(at, size)] = &ropes[..] else { panic!("{ropes:?}") };
        assert!((at.z + size.z / 2.0 - (eye.z + reach)).abs() < 0.1, "{at:?} {size:?}, the eye at {} sees {reach}", eye.z);
        assert!((at.z - size.z / 2.0 - floor.max(eye.z - reach)).abs() < 0.1, "{at:?} {size:?}");
        assert_eq!(floats, []);
        wide.push(size.x);
    }
    assert!(wide[0] >= 0.8 && wide[1] > wide[0] && wide[1] <= 3.0, "{wide:?}");
}

/// On the cay and behind the rim the floor is over the water, where a rope or a
/// sign held between the two the wrong way round would stop the game.
#[test]
fn pins_on_land_and_in_the_sea_s_corner_are_drawn_from_every_start() {
    for start in STARTS {
        let mut world = started(start);
        assert!(set(&mut world, 1, CAY, PinKind::Camp).0.is_some());
        for (id, at) in [(20, vec2(32.0, 32.0)), (21, vec2(EAST - 32.0, SOUTH - 32.0))] {
            world.pins.push(Pin { id, member: 8, at, kind: PinKind::Place });
        }
        world.check_invariants().expect("they may stand");
        for turn in 0..8 {
            if let Some(diver) = world.crew.divers.iter_mut().find(|diver| diver.here()) {
                diver.heading = turn as f32 * std::f32::consts::PI / 4.0;
            }
            seen(&world, 0);
        }
    }
    // The cay's is a flag alone, seen by one who stands there.
    let mut world = swimming(CAY.at_height(floor_height(CAY.x, CAY.y)) - vec3(60.0, 0.0, 0.0));
    let feet = CAY - vec2(60.0, 0.0);
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Ashore, feet.at_height(floor_height(feet.x, feet.y)));
    assert!(set(&mut world, 1, CAY, PinKind::Camp).0.is_some());
    assert_eq!(blocks(&world, 1), (vec![], vec![]));
    assert_eq!(seen(&world, 0).tagged("pin_buoy").count(), 1);
}

/// A sign goes with the height of the eye, so it does not jump on the picture where
/// that goes from the one side of the water to the other. The picture itself does by
/// some 7 pixels, since an eye is never in the skin of the water: the sign is measured
/// from what lies level with the eye far off.
#[test]
fn a_sign_does_not_jump_as_the_eye_comes_out_of_the_water() {
    let mut world = swimming(vec3(3072.0, 4500.0, -34.0));
    set(&mut world, 1, vec2(3500.0, 4520.0), PinKind::Ore);
    let (mut was, mut wet, mut dry): (Option<Vec2>, u32, u32) = (None, 0, 0);
    let up = Script::parse_for::<World>("a:1").expect("a script").input_at(0);
    for step in 0..150 {
        world.step(&up, &mut Vec::new());
        let (eye, camera) = world.view(0);
        let level = camera.project(eye + vec3(6000.0, 0.0, 0.0), World::CANVAS_SIZE).expect("ahead");
        if eye.z > swell(eye.ground(), world.tick) { dry += 1 } else { wet += 1 }
        let shown = signs(&world, 0);
        let [(_, at)] = shown[..] else { panic!("step {step}: {shown:?}") };
        let at = at - level;
        if let Some(was) = was {
            assert!((at - was).length() < 3.0, "step {step}: from {was:?} to {at:?}");
        }
        was = Some(at);
    }
    assert!(wet > 10 && dry > 10, "{wet} under the water, {dry} over it");
}

#[test]
fn a_sea_full_of_pins_is_drawn_on_the_gpu() {
    let mut deck = started("deck");
    let boat = deck.crafts.home().pos.ground();
    many(&mut deck, boat);
    let mut under = swimming(vec3(3072.0, 4600.0, -40.0));
    many(&mut under, vec2(3300.0, 4600.0));
    let mut ashore = swimming(Vec3::ZERO);
    let feet = CAY - vec2(60.0, 0.0);
    let diver = ashore.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Ashore, feet.at_height(floor_height(feet.x, feet.y)));
    many(&mut ashore, CAY);
    for (name, world) in [("deck", deck), ("under", under), ("ashore", ashore)] {
        let d = seen(&world, 0);
        assert!(d.tagged("pin_buoy").count() > 12, "{name}: {}", d.tagged("pin_buoy").count());
        d.check_scenes().unwrap_or_else(|why| panic!("{name}: {why}"));
        check_gpu::<World>(&d).unwrap_or_else(|why| panic!("{name}: {why}"));
    }
}

#[test]
fn a_kind_s_name_is_short_enough_for_the_compass() {
    for kind in PinKind::ALL {
        assert!(kind.title().len() <= 7, "{}", kind.title());
    }
}
