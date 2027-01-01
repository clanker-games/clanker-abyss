//! The compass along the top: where on it things are, what it says of them, and
//! that nothing else is drawn over it or under it.

use std::f32::consts::{PI, TAU};

use abyss::base::Base;
use abyss::compass::{AHEAD, BASES, BOAT, CREW, HELD, MIDDLE, PINS, PLACE, ROUND, SHOWN, STRIP, TAG, WORDS, clear_of, over_or_under};
use abyss::craft::gear::{Found, Ping, draw_ping};
use abyss::crew::At;
use abyss::marks::{Mark, On};
use abyss::pins::{MOST, PinKind};
use abyss::supply::contracts::ContractId;
use abyss::supply::drops::Drop;
use abyss::supply::requests::{Open, REQUESTS};
use abyss::supply::stock::Stock;
use abyss::ways::unit;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::prelude::*;

const STARTS: [&str; 39] =
    ["platform", "boat", "deck", "dive", "dusk", "deep", "jetski", "sub", "davit", "lantern", "ore", "slope", "trench", "hunt", "afloat", "grampus", "base", "suits", "fitted", "fight", "ring", "marlin", "fishing", "giant", "ball", "launcher", "extract", "rig", "siege", "squid", "sharks", "walker", "tower", "uplink", "float", "shaft", "outpost", "gunner", "mender"];

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

fn played(world: World, script: &str) -> World {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

/// Member 1 in the open water of the flats, looking a way: well away from the boat.
fn swimming(heading: f32, tilt: f32) -> World {
    let mut world = started("dive");
    world.life.creatures.clear();
    turned(&mut world, heading, tilt);
    world.crew.get_mut(1).pos = vec3(3072.0, 4900.0, -50.0);
    world
}

fn turned(world: &mut World, heading: f32, tilt: f32) {
    let diver = world.crew.get_mut(1);
    (diver.at, diver.heading, diver.tilt, diver.vel) = (At::Water, heading, tilt, Vec3::ZERO);
}

fn seen(world: &World) -> DrawList {
    let mut d = DrawList::new();
    world.draw_lines(0, &mut d);
    d
}

/// The box of what a command draws in the plane of the picture.
fn bounds(op: &Op) -> Option<Rect> {
    let round = |points: &[Vec2]| {
        let (mut low, mut high) = (points[0], points[0]);
        for at in points {
            (low, high) = (vec2(low.x.min(at.x), low.y.min(at.y)), vec2(high.x.max(at.x), high.y.max(at.y)));
        }
        Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
    };
    Some(match op {
        Op::Rect { rect, .. } | Op::RectOutline { rect, .. } | Op::RoundRect { rect, .. } => *rect,
        Op::Text { pos, text, .. } => Rect::new(pos.x, pos.y, abyss::letters::width(text), 8.0),
        Op::Triangle { a, b, c, .. } => round(&[*a, *b, *c]),
        Op::Polygon { points, .. } | Op::Stroke { points, .. } => round(points),
        Op::Ellipse { center, radii, .. } => Rect::centered(*center, radii.x * 2.0, radii.y * 2.0),
        _ => return None,
    })
}

/// What the compass shows.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shown {
    /// The letters by the pixel they stand over.
    letters: Vec<(i32, String)>,
    /// The signs and the crew, by id: the pixel each is over.
    signs: Vec<(u32, i32)>,
    /// What it says at the left, in the middle and at the right.
    words: [Option<String>; 3],
}

impl Shown {
    fn at(&self, id: u32) -> Option<i32> {
        self.signs.iter().find(|sign| sign.0 == id).map(|sign| sign.1)
    }
}

fn shown(world: &World) -> Shown {
    let mut shown = Shown::default();
    for command in seen(world).tagged(TAG) {
        let id = command.tag.expect("a tag").id;
        match &command.op {
            Op::Text { pos, text, .. } if id < BOAT => shown.letters.push(((pos.x + abyss::letters::width(text) / 2.0).round() as i32, text.clone())),
            Op::Text { text, .. } => shown.words[(id - WORDS) as usize] = Some(text.clone()),
            Op::Triangle { .. } if (CREW..BASES).contains(&id) => {
                let at = bounds(&command.op).expect("a box").center();
                shown.signs.push((id, at.x.floor() as i32));
            }
            Op::RoundRect { rect, .. } if (BOAT..WORDS).contains(&id) => shown.signs.push((id, rect.center().x.floor() as i32)),
            _ => {}
        }
    }
    shown
}

fn pin(world: &mut World, at: Vec2, kind: PinKind) -> u32 {
    world.set_pin(1, at, kind, &mut Vec::new()).expect("it may be set there")
}

#[test]
fn north_is_over_the_middle_of_one_who_swims_north_however_they_tilt() {
    for tilt in [-1.4, -0.5, 0.0, 0.4, 1.4] {
        let shown = shown(&swimming(-PI / 2.0, tilt));
        assert_eq!(shown.letters, [(MIDDLE, "N".to_string())], "tilt {tilt}");
        let east = self::shown(&swimming(-PI / 4.0, tilt));
        let mut letters = east.letters.clone();
        letters.sort();
        assert_eq!(letters, [(MIDDLE - 60, "N".into()), (MIDDLE + 60, "E".into())], "tilt {tilt}");
    }
    for (heading, letter) in [(0.0, "E"), (PI / 2.0, "S"), (PI, "W"), (-PI, "W")] {
        assert_eq!(shown(&swimming(heading, 0.0)).letters, [(MIDDLE, letter.to_string())]);
    }
}

/// Aboard, a diver's heading is in the boat's own frame: the compass is the sea's.
#[test]
fn it_goes_by_the_sea_and_not_by_the_deck() {
    let mut world = started("deck");
    let boat = world.crafts.home().heading;
    world.crew.get_mut(1).heading = -PI / 2.0 - boat;
    assert_eq!(shown(&world).letters, [(MIDDLE, "N".to_string())]);
}

/// The camera stands to the diver's side, and what lies under their cross far off is
/// in the middle of the strip all the same.
#[test]
fn what_is_under_the_cross_is_in_the_middle() {
    // The rig lies the other way, and has what is behind it under its sign.
    let mut world = swimming(0.7, 0.0);
    let (eye, camera) = world.view(0);
    let ahead = unit(camera.at - eye);
    let id = pin(&mut world, (eye + ahead * 1600.0).ground(), PinKind::Ore);
    let x = shown(&world).at(PINS + id).expect("it is ahead");
    assert!((x - MIDDLE).abs() <= 8, "at {x}");
}

/// As one turns, all that is on the strip goes along with it by the same way, and
/// nothing comes or goes but at the ends.
#[test]
fn a_turn_moves_all_of_it_together() {
    let mut world = swimming(0.0, 0.0);
    let from = world.body(1).ground();
    for n in 0..MOST {
        let (way, far) = (n as f32 * 0.31, 200.0 + n as f32 * 37.0);
        let _ = world.set_pin(1, from + Vec2::from_angle(way) * far, PinKind::ALL[n % 5], &mut Vec::new());
    }
    assert!(world.pins.len() > 20);
    let near_the_end = |x: i32| (x - MIDDLE).abs() >= SHOWN - 2;
    let mut was: Option<Shown> = None;
    let mut most = 0;
    for step in 0..=629 {
        turned(&mut world, step as f32 * 0.01 - PI, 0.0);
        let now = shown(&world);
        most = most.max(now.signs.len());
        if let Some(was) = &was {
            let pins = |shown: &Shown| -> Vec<(u32, i32)> { shown.signs.iter().copied().filter(|sign| sign.0 >= PINS).collect() };
            let mut moved: Vec<i32> = Vec::new();
            for (id, x) in pins(&now) {
                match was.at(id) {
                    Some(old) => moved.push(old - x),
                    None => assert!(near_the_end(x), "step {step}: pin {id} comes at {x}"),
                }
            }
            for (id, x) in pins(was) {
                assert!(now.at(id).is_some() || near_the_end(x), "step {step}: pin {id} goes at {x}");
            }
            for (x, letter) in &now.letters {
                let old = was.letters.iter().find(|(old, had)| had == letter && (old - x).abs() < 30);
                moved.extend(old.map(|(old, _)| old - x));
            }
            assert!(moved.iter().all(|by| *by == moved[0] && (0..=2).contains(by)), "step {step}: {moved:?}");
        }
        was = Some(now);
    }
    assert!(most > 5, "{most} at once");
}

#[test]
fn the_boat_is_always_told_of_and_stays_at_one_end_dead_astern() {
    let mut world = swimming(0.0, 0.0);
    let to = world.crafts.home().pos - world.body(1);
    let (way, metres) = (trig::atan2(to.y, to.x), (to.length() / 8.0) as i32);
    // The rig is told of beside her.
    let words = |shown: &Shown| shown.words.clone().map(|said| said.filter(|said| !said.starts_with("RIG ")).unwrap_or_default());
    let boat = format!("BOAT {metres}m");
    let ahead = { turned(&mut world, way, 0.0); shown(&world) };
    assert_eq!((ahead.at(BOAT), words(&ahead)), (Some(MIDDLE), ["".into(), boat.clone(), "".into()]));
    let left = { turned(&mut world, way + 0.8, 0.0); shown(&world) };
    assert_eq!(words(&left), [boat.clone(), "".into(), "".into()]);
    assert!(left.at(BOAT).expect("she is shown") < MIDDLE - 50);
    // Who swims straight away from her, swaying, has her at one end.
    for sway in -5..=5 {
        turned(&mut world, way + PI + (sway as f32).to_radians(), 0.0);
        let astern = shown(&world);
        assert_eq!((astern.at(BOAT), words(&astern)), (Some(MIDDLE + HELD), ["".into(), "".into(), boat.clone()]), "{sway} degrees");
    }
    // A pin astern is left out.
    let behind = world.body(1).ground() + Vec2::from_angle(way + 0.4) * 500.0;
    let id = pin(&mut world, behind, PinKind::Ore);
    assert_eq!(shown(&world).at(PINS + id), None);
    turned(&mut world, way, 0.0);
    assert!(shown(&world).at(PINS + id).is_some());
    // Aboard her she is not told of.
    assert_eq!(shown(&started("deck")).at(BOAT), None);
}

#[test]
fn what_is_ahead_is_named_and_what_is_here_is_not() {
    let mut world = swimming(-PI / 2.0, 0.0);
    let from = world.body(1).ground();
    let near = pin(&mut world, from + vec2(0.0, -50.0), PinKind::Camp);
    let id = pin(&mut world, from + vec2(4.0, -680.0), PinKind::Ore);
    world.crafts.list[0].pos = vec3(from.x + 800.0, from.y, 0.0);
    let now = shown(&world);
    assert_eq!(now.words[1].as_deref(), Some("ORE 85m"));
    assert_eq!((now.at(PINS + near), now.at(PINS + id)), (None, Some(MIDDLE)));
}

/// Once the boat's sign hid whatever lay on the way to her, and it was named nowhere.
#[test]
fn what_is_on_the_way_to_the_boat_is_told_of_beside_her() {
    let mut world = swimming(-PI / 2.0, 0.0);
    let from = world.body(1).ground();
    world.crafts.list[0].pos = vec3(from.x, from.y - 748.0, 0.0);
    let id = pin(&mut world, from + vec2(20.0, -300.0), PinKind::Ore);
    let beyond = pin(&mut world, from + vec2(20.0, -1500.0), PinKind::Camp);
    let words = |world: &World| shown(world).words.map(|said| said.unwrap_or_default());
    // As one sways on the way there, no words go from side to side.
    for sway in -6..=6 {
        turned(&mut world, -PI / 2.0 + (sway as f32 * 0.5).to_radians(), 0.0);
        let now = shown(&world);
        assert!(now.at(PINS + id).is_some() && now.at(BOAT).is_some(), "{sway}");
        assert_eq!(now.at(PINS + beyond), None, "what is behind her has no sign on hers");
        let (pin, boat) = (now.at(PINS + id).expect("it"), now.at(BOAT).expect("she"));
        assert_eq!(pin - boat, 10, "{sway}: she is at {boat} and it at {pin}");
        let [left, middle, right] = words(&world);
        assert!(left.is_empty() && middle == "ORE 37m" && right.starts_with("BOAT "), "{sway}: {left}, {middle}, {right}");
    }
    // Nor does her sign, with a pin right on the way.
    for off in [-8.0, -3.0, 0.0, 3.0, 8.0] {
        world.pins.clear();
        let id = pin(&mut world, from + vec2(off, -300.0), PinKind::Ore);
        let now = shown(&world);
        assert_eq!(now.at(BOAT).expect("she") - now.at(PINS + id).expect("it"), 10, "{off} to a side");
    }
    // At the helm of the large sub, where no sign stands over the scene.
    let mut world = started("grampus");
    let to = world.crafts.home().pos;
    let craft = world.crafts.list.iter_mut().find(|craft| craft.kind == abyss::craft::CraftKind::Grampus).expect("she");
    craft.heading = (to - craft.pos).ground().angle();
    let half = (craft.pos.ground() + to.ground()) * 0.5;
    let id = pin(&mut world, half, PinKind::Danger);
    assert!(shown(&world).at(PINS + id).is_some() && words(&world)[1].starts_with("DANGER "), "{:?}", words(&world));
}

/// The four of them in the water far apart: 2 and 3 in one line, 4 behind.
fn crew() -> World {
    let mut world = played(started("dive"), "#1 wait:2 | #2 wait:2 | #3 wait:2 | #4 wait:2");
    world.life.creatures.clear();
    let at = vec3(3072.0, 4900.0, -50.0);
    for (member, by) in [(1, Vec2::ZERO), (2, vec2(0.0, -320.0)), (3, vec2(1.0, -480.0)), (4, vec2(-2.0, -700.0))] {
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos, diver.vel) = (At::Water, at + by.at_height(0.0), Vec3::ZERO);
    }
    world.crafts.list[0].pos = vec3(3900.0, 4900.0, 0.0);
    turned(&mut world, -PI / 2.0, 0.0);
    world
}

#[test]
fn the_crew_is_never_lost_nor_one_on_another() {
    let mut world = crew();
    assert_eq!(shown(&world).words[1].as_deref(), Some("DIVER 2 40m"));
    for turn in 0..64 {
        turned(&mut world, turn as f32 * TAU / 64.0, 0.0);
        let now = shown(&world);
        let mut at: Vec<i32> = (2..=4).map(|member| now.at(CREW + member).expect("each is shown")).collect();
        at.sort_unstable();
        assert!(at.windows(2).all(|two| two[1] - two[0] >= 8), "turn {turn}: {at:?}");
        assert!(at.iter().all(|x| (x - MIDDLE).abs() <= HELD), "turn {turn}: {at:?}");
    }
    // One out cold is told by name, and blinks.
    turned(&mut world, -PI / 2.0, 0.0);
    world.crew.get_mut(2).out = 300;
    let colors = |world: &World| -> Vec<Color> {
        let d = seen(world);
        let of = d.tagged(TAG).filter(|command| command.tag.expect("a tag").id == CREW + 2);
        of.filter_map(|command| if let Op::Triangle { color, .. } = command.op { Some(color) } else { None }).collect()
    };
    world.tick = 600;
    assert_eq!(shown(&world).words[1].as_deref(), Some("HELP 40m"));
    let on = colors(&world);
    world.tick = 625;
    assert_ne!(on, colors(&world));
    // And one who is out cold has the compass themself.
    world.crew.get_mut(1).out = 300;
    assert!(!shown(&world).letters.is_empty());
}

/// Bases of the scenario's shape at places.
fn based(world: &mut World, places: &[Vec2]) {
    let made = started("base").crafts.bases[0].clone();
    for at in places {
        let id = world.ids.next_id();
        let mut frame = made.frame;
        frame.pos = at.at_height(-100.0);
        world.crafts.bases.push(Base { id, frame, ..made.clone() });
    }
}

#[test]
fn a_base_is_named_with_its_number_when_there_are_more() {
    let mut world = swimming(-PI / 2.0, 0.0);
    let from = world.body(1).ground();
    world.crafts.list[0].pos = vec3(from.x + 800.0, from.y, 0.0);
    based(&mut world, &[from + vec2(0.0, -400.0)]);
    let said = |world: &World| shown(world).words[1].clone().unwrap_or_default();
    assert!(said(&world).starts_with("BASE 5"), "{}", said(&world));
    based(&mut world, &[from + vec2(-400.0, -400.0)]);
    assert!(said(&world).starts_with("BASE 1 "), "{}", said(&world));
    turned(&mut world, -PI * 0.75, 0.0);
    assert!(said(&world).starts_with("BASE 2 "), "{}", said(&world));
}

/// The whole crew in a line, three bases and all the pins there may be: every plate
/// of words is in its own place at every way one turns, and in the compass's.
#[test]
fn no_words_lie_on_others() {
    let mut world = crew();
    let from = world.body(1).ground();
    based(&mut world, &[from + vec2(500.0, 0.0), from + vec2(-700.0, 200.0), from + vec2(30.0, 900.0)]);
    for n in 0..MOST {
        let at = from + Vec2::from_angle(n as f32 * TAU / MOST as f32) * (400.0 + (n % 4) as f32 * 160.0);
        pin(&mut world, at, PinKind::ALL[n % 5]);
    }
    // As far as the sea goes.
    for boat in [vec3(3300.0, 4700.0, 0.0), vec3(5900.0, 200.0, 0.0)] {
        world.crafts.list[0].pos = boat;
        for turn in 0..160 {
            turned(&mut world, turn as f32 * TAU / 160.0, 0.0);
            let d = seen(&world);
            let mut plates: Vec<Rect> = Vec::new();
            for command in d.tagged(TAG) {
                let bounds = bounds(&command.op).expect("a flat thing");
                assert!(PLACE.contains_rect(bounds), "{:?} at {bounds:?}", command.tag);
                match command.op {
                    Op::RoundRect { rect, .. } if command.tag.expect("a tag").id >= WORDS => plates.push(rect),
                    _ => {}
                }
            }
            assert!(!plates.is_empty() && plates.len() <= 3);
            for (at, plate) in plates.iter().enumerate() {
                assert!(plates[..at].iter().all(|other| !other.overlaps(*plate)), "turn {turn}: {plates:?}");
                assert!(!plate.overlaps(STRIP), "{plate:?} is on the strip");
            }
            // No two signs lie on one another.
            let mut at: Vec<i32> = shown(&world).signs.iter().filter(|sign| sign.0 == BOAT || sign.0 >= BASES).map(|sign| sign.1).collect();
            at.sort_unstable();
            assert!(at.windows(2).all(|two| two[1] - two[0] >= 10), "turn {turn}: {at:?}");
        }
    }
}

/// Nothing over the scene has its words where the compass is, whatever the crew has to
/// do: neither what is drawn before it, nor over it.
fn check_clear(what: &str, world: &World) {
    let d = seen(world);
    let first = d.commands().iter().position(|command| command.tag.is_some_and(|tag| tag.kind == TAG));
    let first = first.unwrap_or_else(|| panic!("{what}: no compass"));
    for (n, command) in d.commands().iter().enumerate() {
        let Some(tag) = command.tag.filter(|tag| tag.kind != TAG) else { continue };
        let Some(bounds) = bounds(&command.op) else { continue };
        let words = matches!(command.op, Op::Text { .. } | Op::RoundRect { .. }) && ["mark", "mate", "pin"].contains(&tag.kind);
        if n > first || words {
            assert!(!bounds.overlaps(PLACE), "{what}: {tag:?} at {bounds:?} is on the compass");
        }
    }
}

#[test]
fn no_panel_of_any_start_or_contract_meets_it() {
    for start in STARTS.into_iter().filter(|start| !matches!(*start, "boat" | "platform")) {
        check_clear(start, &played(started(start), "wait:3"));
    }
    let contracts = ContractId::all().map(|id| (Some(id), None));
    let requests = REQUESTS.iter().map(|request| (None, Some(request.id)));
    for (contract, request) in contracts.chain(requests).chain([(None, None)]) {
        let mut world = swimming(0.3, 0.1);
        world.supply.contracts.met = ContractId::all().filter(|id| Some(*id) != contract).collect();
        world.supply.requests.open = request.into_iter().map(|id| Open { id, slain: 0 }).collect();
        world.supply.credits = 99_999;
        check_clear(&format!("{contract:?} {request:?}"), &world);
    }
}

/// The places ahead of the eye that are drawn from the picture's top to under the
/// strip, a few pixels apart.
fn under_the_strip(camera: &Camera3, eye: Vec3, far: f32) -> Vec<Vec3> {
    let ahead = (camera.at - eye).ground().normalized();
    let aside = vec2(-ahead.y, ahead.x);
    let mut found = Vec::new();
    for x in -6..=6 {
        for up in -120..=120 {
            let at = eye + (ahead * far + aside * (x as f32 * far * 0.045)).at_height(up as f32 * far * 0.01);
            let on = camera.project(at, CANVAS_SIZE);
            if on.is_some_and(|on| on.y > 0.0 && on.y < 80.0 && on.x > 150.0 && on.x < 490.0) {
                found.push(at);
            }
        }
    }
    found
}

#[test]
fn what_is_marked_in_the_sea_keeps_its_words_off_it() {
    // Deep enough that all of it is water, and level.
    let mut world = played(started("trench"), "#1 wait:2 | #2 wait:2");
    world.crafts.list.retain(|craft| matches!(craft.kind, abyss::craft::CraftKind::Tender | abyss::craft::CraftKind::Rig));
    world.life.creatures.clear();
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Water, vec3(3072.0, 1000.0, -600.0));
    turned(&mut world, -PI / 2.0, 0.0);
    let (eye, camera) = world.view(0);
    let places = under_the_strip(&camera, eye, 300.0);
    assert!(places.len() > 40, "{}", places.len());
    for at in places {
        let mut marked = world.clone();
        marked.marks.push(Mark { member: 2, at, on: On::Ground, left: 100 });
        assert!(seen(&marked).tagged("mark").count() > 0 || camera.project(at, CANVAS_SIZE).unwrap().y < 25.0);
        check_clear("a mark", &marked);
        let mut mate = world.clone();
        let other = mate.crew.get_mut(2);
        (other.at, other.pos, other.vel) = (At::Water, at - vec3(0.0, 0.0, 14.0), Vec3::ZERO);
        assert!(seen(&mate).tagged("mate").count() > 0);
        check_clear("a mate", &mate);
    }
    // What the sonar finds is drawn over the HUD, so there it is left out.
    let ping = Ping { at: eye, reach: 900.0, born: 0 };
    let (mut kept, mut left) = (0, 0);
    for at in under_the_strip(&camera, eye, 300.0) {
        let mut d = DrawList::new();
        let found = [Found { id: 1, at, color: Color::WHITE, size: 12.0 }];
        draw_ping(&mut d, &ping, (&camera, CANVAS_SIZE), &found, 60, &world.tuning.vessels.gear);
        for command in d.commands() {
            assert!(!bounds(&command.op).expect("a box").overlaps(PLACE), "{:?}", command.op);
        }
        if d.is_empty() { left += 1 } else { kept += 1 }
    }
    assert!(kept > 5 && left > 20, "{kept} shown, {left} left out");
}

/// The marks of a pod in the sky and on the water, of the ways into a large sub and of
/// her breaches, for one who looks up and down at them.
#[test]
fn the_marks_over_the_hud_stay_under_it() {
    let mut world = started("grampus");
    world.supply.drops.push(Drop {
        id: 9,
        by: 0,
        at: world.crafts.home().pos.ground() + vec2(300.0, 40.0),
        seen: 0,
        lands: 900,
        goods: Stock::new(),
        vessel: None,
        hauled: 0,
        line: false, cable: None
    });
    let sub = world.crafts.list.iter().find(|craft| craft.kind == abyss::craft::CraftKind::Grampus).expect("her").clone();
    let mut ways = 0;
    for (pos, tick) in [(vec3(60.0, 150.0, -70.0), 700), (vec3(-260.0, 20.0, -60.0), 1000)] {
        world.tick = tick;
        let pos = sub.pos + pos;
        world.crew.get_mut(1).pos = pos;
        for look in 0..16 {
            for tilt in -8..=8 {
                turned(&mut world, look as f32 * TAU / 16.0, tilt as f32 * 0.15);
                ways += seen(&world).tagged("way").count();
                check_clear("a way in", &world);
            }
        }
    }
    assert!(ways > 10, "{ways} ways in");
    // From in her, each breach through the walls.
    let mut world = started("grampus");
    for (id, along) in (1..).zip([-120.0, -40.0, 60.0, 120.0]) {
        let her = world.crafts.get_mut(sub.id).expect("she");
        her.hull.breaches.push(abyss::craft::hull::Breach { id, room: 0, at: vec3(along, 10.0, 24.0), welded: 0 });
    }
    let mut leaks = 0;
    for look in 0..16 {
        for tilt in -6..=6 {
            let diver = world.crew.get_mut(1);
            (diver.heading, diver.tilt) = (look as f32 * TAU / 16.0, tilt as f32 * 0.15);
            leaks += seen(&world).tagged("leak").count();
            check_clear("a breach", &world);
        }
    }
    assert!(leaks > 10, "{leaks} breaches");
}

#[test]
fn an_open_page_hides_it() {
    let tablet = played(started("dive"), "tablet:1 wait:2");
    assert!(tablet.crew.get(1).kit.screen.is_open());
    assert_eq!(shown(&tablet), Shown::default());
}

#[test]
fn a_plate_in_its_way_goes_under_it() {
    let far = Rect::new(300.0, 100.0, 60.0, 13.0);
    assert_eq!((clear_of(far), over_or_under(far, 0.0)), (far, far));
    let aside = Rect::new(20.0, 10.0, 60.0, 13.0);
    assert_eq!(clear_of(aside), aside);
    let on = Rect::new(300.0, 40.0, 60.0, 13.0);
    assert_eq!(clear_of(on), Rect::new(300.0, 47.0, 60.0, 13.0));
    assert_eq!(over_or_under(on, 60.0), Rect::new(300.0, 60.0, 60.0, 13.0));
    assert_eq!(ROUND, 4 * SHOWN);
}

/// The mark of the way ahead stands in the middle whichever way one looks, and hides
/// neither a letter nor a sign that goes by it.
#[test]
fn the_middle_is_marked_and_the_mark_hides_nothing() {
    let mut world = crew();
    let body = world.body(1).ground();
    for (n, way) in [0.4, 1.3, 2.9, 4.4].into_iter().enumerate() {
        pin(&mut world, body + Vec2::from_angle(way) * 300.0, PinKind::ALL[n]);
    }
    let mut met = 0;
    for turn in 0..ROUND {
        turned(&mut world, turn as f32 * TAU / ROUND as f32, 0.2);
        let d = seen(&world);
        let boxes = |ahead: bool| -> Vec<Rect> {
            (d.tagged(TAG))
                .filter(|command| {
                    let id = command.tag.expect("a tag").id;
                    // Not the strip they all lie on, nor its ticks.
                    (id == AHEAD) == ahead && id != 0
                })
                .filter_map(|command| bounds(&command.op))
                .collect()
        };
        let mark = boxes(true);
        let all = mark.iter().map(|part| (part.x, part.right())).fold((f32::MAX, f32::MIN), |all, part| (all.0.min(part.0), all.1.max(part.1)));
        assert_eq!((all.0 + all.1) / 2.0, MIDDLE as f32 + 0.5, "the mark is off the middle");
        assert!(mark.iter().all(|part| PLACE.contains_rect(*part)));
        for other in boxes(false) {
            met += u32::from(other.x < all.1 && other.right() > all.0);
            assert!(!mark.iter().any(|part| part.overlaps(other)), "turn {turn}: the mark lies on {other:?}");
        }
    }
    assert!(met > 100, "{met} things in the middle");
}
