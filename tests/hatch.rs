//! How a diver is seen to go through a hatch, a base's and the GRAMPUS's, by
//! themself and by their friends: the game does it in a step.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::craft::{CraftKind, Pose, grampus};
use abyss::crew::At;
use abyss::figure;
use abyss::surface::swell;
use abyss::ways::wrapped;
use abyss::{Tuning, USE, World};
use engine::prelude::*;

const AHEAD: Input = Input { up: true, ..Input::NONE };

/// The fewest and the most steps to the wall: of one who comes in, and of one
/// who goes out.
const IN: (u32, u32) = (14, 26);
const OUT: (u32, u32) = (12, 18);
/// And of one who climbs to the hatch in her back.
const OUT_ON_TOP: (u32, u32) = (20, 26);

struct Stage {
    world: World,
    hull: u32,
    base: bool,
}

impl Stage {
    fn new(start: &str) -> Stage {
        let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
        world.life.creatures.clear();
        world.tuning.life.upkeep_every = u32::MAX;
        let hull = world.crew.get(1).aboard().expect("aboard");
        Stage { world, hull, base: start == "base" }
    }

    fn pose(&self) -> Pose {
        self.world.crafts.aboard(self.hull).expect("it is there").pose(self.world.tick)
    }

    fn floor(&self) -> f32 {
        if self.base { self.world.crafts.bases[0].frame.to_local(self.pose().pos).z + 26.0 } else { grampus::LOWER }
    }

    fn step(&mut self, input: Input) {
        self.steps([input, Input::AWAY]);
    }

    fn steps(&mut self, [one, two]: [Input; 2]) {
        self.world.step_players(&[one, two, Input::AWAY, Input::AWAY], &mut Vec::new());
    }

    /// Member 1 in the water, at a place in the hull's frame, for a while.
    fn swims_at(&mut self, at: Vec3, look: f32) {
        let (pos, heading) = (self.pose().to_world(at), self.world.crafts.aboard(self.hull).unwrap().heading());
        for _ in 0..70 {
            let diver = self.world.crew.get_mut(1);
            (diver.at, diver.pos, diver.vel) = (At::Water, pos, Vec3::ZERO);
            (diver.heading, diver.tilt) = (wrapped(heading + look), 0.0);
            self.step(Input::NONE);
        }
    }

    /// Member 1 in the rooms before the hatch, for a while.
    fn stands_by_it(&mut self) {
        let z = self.floor();
        let (at, look) = if self.base { (vec3(-12.0, 1.0, z), PI) } else { (vec3(84.0, 1.0, z), FRAC_PI_2) };
        for _ in 0..70 {
            let diver = self.world.crew.get_mut(1);
            (diver.at, diver.pos, diver.vel) = (At::Deck { craft: self.hull }, at, Vec3::ZERO);
            (diver.heading, diver.tilt) = (look, 0.0);
            self.step(Input::NONE);
        }
    }

    /// Member 1 at the foot of the ladder to the hatch in her back, or by it, for a while.
    fn stands_by_the_top(&mut self, off: Vec3, look: f32) {
        for _ in 0..70 {
            let diver = self.world.crew.get_mut(1);
            (diver.at, diver.vel) = (At::Deck { craft: self.hull }, Vec3::ZERO);
            diver.pos = grampus::TOP_HATCH.at_height(grampus::UPPER) + off;
            (diver.heading, diver.tilt) = (wrapped(look), 0.0);
            self.step(Input::NONE);
        }
    }

    /// Her middle that deep, with nothing else moved.
    fn lies_at(&mut self, deep: f32) {
        let id = self.hull;
        self.world.crafts.get_mut(id).expect("she is there").pos.z = -deep;
    }

    fn wet(&self) -> bool {
        self.world.crew.get(1).at == At::Water
    }

    /// The hips, the hands and the feet as drawn, in the hull's frame, and
    /// whether the figure is a swimmer's.
    fn body(&self) -> ([Vec3; 5], bool) {
        let (at, turn, stance) = self.world.figure(1);
        let hips = if stance.wet { at } else { at + vec3(0.0, 0.0, 6.95) };
        let [right, left] = figure::hands(at, turn, &stance);
        let [foot, other] = figure::soles(at, turn, &stance).map(|[heel, _]| heel);
        ([hips, right, left, foot, other].map(|at| self.pose().to_local(at)), stance.wet)
    }

    fn eye(&self) -> (Vec3, bool) {
        let eye = self.world.view(0).0;
        (self.pose().to_local(eye), self.world.crafts.within(eye) == Some(self.hull))
    }

    /// How far the figure is from the diver, as seen now and where they are.
    fn behind(&self) -> f32 {
        let diver = self.world.crew.get(1);
        let place = if self.wet() { diver.pos } else { self.pose().to_world(diver.pos) };
        (self.world.figure(1).0 - place).length()
    }
}

/// Where one may take hold of the hatches, in the hull's frame.
fn places(base: bool, floor: f32) -> Vec<(Vec3, f32)> {
    if base {
        [(-36.0, 0.0, 3.0), (-44.0, 10.0, 6.0), (-40.0, -16.0, 10.0), (-52.0, 4.0, 14.0), (-30.0, 12.0, 8.0)]
            .map(|(x, y, z)| (vec3(x, y, floor + z), 0.0))
            .to_vec()
    } else {
        [(84.0, 14.0, -46.0), (100.0, 24.0, -52.0), (70.0, 8.0, -58.0), (84.0, 50.0, -6.0), (90.0, -52.0, -10.0), (84.0, 0.0, 50.0)]
            .map(|(x, y, z)| (vec3(x, y, z), -FRAC_PI_2))
            .to_vec()
    }
}

/// One goes through: only at the wall does the figure or the eye go anywhere
/// at once, and there it is dark; each is on the side it should be.
fn goes_through(stage: &mut Stage, name: &str, (least, most): (u32, u32), after: Input) {
    let leaves = !stage.wet();
    let (mut was, mut wet) = stage.body();
    let mut eye = stage.eye().0;
    assert_eq!(wet, !leaves, "{name}");
    stage.step(Input::NONE.holding(USE));
    assert_eq!(stage.wet(), leaves, "{name}: at once, for the game");
    let (mut wall, mut darks) = (None, Vec::new());
    for step in 0..90 {
        let (now, is_wet) = stage.body();
        if is_wet != wet {
            assert_eq!(wall, None, "{name}: through the wall once");
            wall = Some(step);
        }
        let (sees, within) = stage.eye();
        assert_eq!(within, !is_wet, "{name}: the eye is with the figure at {step}: {sees:?}");
        let mut list = DrawList::new();
        stage.world.draw_seat(0, &mut list);
        let dark = list.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == "dark"));
        if dark {
            darks.push(step);
        }
        if wall != Some(step) {
            for (index, (now, was)) in now.into_iter().zip(was).enumerate() {
                let far = (now - was).length();
                let most = if index == 0 { 3.2 } else { 4.8 };
                assert!(far < most, "{name}: {index} goes {far} at {step}");
            }
            // An eye that comes up through the waves is at once on their other side.
            let sea = |eye: Vec3| {
                let eye = stage.pose().to_world(eye);
                eye.z > swell(eye.ground(), stage.world.tick)
            };
            let most = if sea(sees) == sea(eye) { 3.5 } else { 6.0 };
            let far = (sees - eye).length();
            assert!(far < most, "{name}: the eye goes {far} at {step}, {eye:?} to {sees:?}");
        }
        (was, wet, eye) = (now, is_wet, sees);
        stage.step(after);
    }
    let wall = wall.expect("through the wall");
    assert!((least..=most).contains(&wall), "{name}: {wall} steps to the wall");
    assert_eq!(darks, (wall - 6..=wall + 6).collect::<Vec<_>>(), "{name}: dark about the wall");
    assert!(stage.behind() < 0.01, "{name}: {} behind", stage.behind());
    assert!(stage.world.doors().is_empty(), "{name}: the doors are shut");
}

#[test]
fn one_is_seen_to_go_in_and_out_by_a_hatch() {
    std::thread::scope(|scope| {
        for start in ["base", "grampus"] {
            for (on, after) in [("rests", Input::NONE), ("ahead", AHEAD), ("back", Input { down: true, ..Input::NONE })] {
                scope.spawn(move || {
                    let floor = Stage::new(start).floor();
                    for (at, look) in places(start == "base", floor) {
                        let mut stage = Stage::new(start);
                        stage.swims_at(at, look);
                        goes_through(&mut stage, &format!("{start} in from {at:.0?}, {on}"), IN, after);
                    }
                    let mut stage = Stage::new(start);
                    stage.stands_by_it();
                    goes_through(&mut stage, &format!("{start} out, {on}"), OUT, after);
                });
            }
        }
    });
}

/// The door one goes to is open as they come to it, and the other as they come
/// out, for whoever looks on.
#[test]
fn the_doors_open_before_a_diver_and_shut_behind_them() {
    for leaves in [false, true] {
        let mut stage = Stage::new("base");
        if leaves {
            stage.stands_by_it();
        } else {
            let floor = stage.floor();
            stage.swims_at(vec3(-40.0, 4.0, floor + 6.0), 0.0);
        }
        let wall = if leaves { OUT.0 } else { IN.0 };
        assert!(stage.world.doors().is_empty(), "shut");
        stage.step(Input::NONE.holding(USE));
        let mut was = (0.0, 0.0);
        for step in 0..50 {
            let doors = stage.world.doors();
            let now = doors.first().map_or((0.0, 0.0), |(_, outer, inner)| (*outer, *inner));
            let (near, far) = if leaves { (now.1, now.0) } else { now };
            assert!((now.0 - was.0).abs() < 0.25 && (now.1 - was.1).abs() < 0.25, "no door is thrown: {was:?} {now:?}");
            if step + 4 >= wall && step <= wall {
                assert!(near > 0.9, "leaves {leaves}: the first is open at {step}: {near}");
            }
            if (wall + 1..wall + 9).contains(&step) {
                assert!(far > 0.9, "leaves {leaves}: the second is open at {step}: {far}");
            }
            if step > wall + 20 {
                assert_eq!(now, (0.0, 0.0), "both are shut at {step}");
            }
            was = now;
            stage.step(Input::NONE);
        }
    }
}

/// One who turns back at any step, or is out cold, is where they are again
/// soon, and is thrown nowhere.
#[test]
fn one_who_turns_back_in_a_hatch_is_seen_to() {
    for start in ["base", "grampus"] {
        for leaves in [false, true] {
            for again in 1..40 {
                let mut stage = Stage::new(start);
                if leaves {
                    stage.stands_by_it();
                } else {
                    let (at, look) = places(stage.base, stage.floor())[0];
                    stage.swims_at(at, look);
                }
                stage.step(Input::NONE.holding(USE));
                let (mut was, mut wet) = stage.body();
                for step in 0..110 {
                    if step == again {
                        // Turned to the hatch again, to go out.
                        let look = if stage.base { PI } else { FRAC_PI_2 };
                        if !stage.wet() {
                            stage.world.crew.get_mut(1).heading = look;
                        }
                    }
                    stage.step(if step == again { Input::NONE.holding(USE) } else { Input::NONE });
                    let (now, is_wet) = stage.body();
                    if wet == is_wet {
                        for (index, (now, was)) in now.into_iter().zip(was).enumerate() {
                            let far = (now - was).length();
                            let most = if index == 0 { 3.2 } else { 8.0 };
                            assert!(far < most, "{start}, leaves {leaves}, again at {again}: {index} goes {far} at {step}");
                        }
                    }
                    (was, wet) = (now, is_wet);
                }
                assert_eq!(stage.wet(), !leaves, "{start}: back again");
                assert!(stage.behind() < 0.3, "{start}, leaves {leaves}, again at {again}: {} behind", stage.behind());
            }
        }
    }
}

/// A friend who is with them in the water, or in the rooms, sees them on that
/// side alone, and never the one who has gone on.
#[test]
fn friends_see_one_who_goes_through_on_their_side_of_the_wall() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let two = Input { member: 2, ..Input::NONE };
    for leaves in [false, true] {
        for inside in [false, true] {
            let mut stage = Stage::new("base");
            let floor = stage.floor();
            if leaves {
                stage.stands_by_it();
            } else {
                stage.swims_at(vec3(-40.0, 4.0, floor + 6.0), 0.0);
            }
            stage.steps([Input::NONE, two]);
            let (hull, pose) = (stage.hull, stage.pose());
            let heading = stage.world.crafts.aboard(hull).unwrap().heading();
            let friend = stage.world.crew.get_mut(2);
            friend.vel = Vec3::ZERO;
            if inside {
                (friend.at, friend.pos) = (At::Deck { craft: hull }, vec3(10.0, -8.0, floor));
                (friend.heading, friend.tilt) = (PI - 0.35, -0.2);
            } else {
                (friend.at, friend.pos) = (At::Water, pose.to_world(vec3(-60.0, -30.0, floor + 12.0)));
                (friend.heading, friend.tilt) = (wrapped(heading + 0.8), -0.1);
            }
            stage.steps([Input::NONE, two]);
            stage.steps([Input::NONE.holding(USE), two]);
            let wall = if leaves { OUT.0 } else { IN.0 };
            for step in 0..40 {
                if step % 3 == 0 {
                    let mut list = DrawList::new();
                    stage.world.draw_seat(1, &mut list);
                    let seen = engine::eyes::seen_at(&list, assets, World::CANVAS_SIZE).tag("diver", 1).map_or(0, |d| d.seen);
                    // Whether the figure is on the friend's side.
                    let here = (step < wall) == (leaves == inside);
                    if inside && here && step.abs_diff(wall) > 1 {
                        assert!(seen > 300, "leaves {leaves}: seen from inside at {step}: {seen}");
                    }
                    if !inside && here && step.abs_diff(wall) > 5 {
                        assert!(seen > 60, "leaves {leaves}: seen from the water at {step}: {seen}");
                    }
                    if !inside && !here {
                        assert_eq!(seen, 0, "leaves {leaves}: from the water at {step}, in the rooms");
                    }
                    if inside && !here && step.abs_diff(wall) < 6 {
                        assert_eq!(seen, 0, "leaves {leaves}: through the door at {step}");
                    }
                }
                stage.steps([Input::NONE, two]);
            }
        }
    }
}

/// One who is brought to a base or wakes there goes through no hatch, and one
/// who is out cold on the way in is where they are at once.
#[test]
fn only_one_who_goes_through_a_hatch_is_seen_to() {
    for start in ["base", "grampus"] {
        let mut stage = Stage::new(start);
        let (at, look) = places(stage.base, stage.floor())[0];
        stage.swims_at(at, look);
        let out = stage.world.tuning.diver.out;
        stage.world.crew.get_mut(1).out = out / 2;
        stage.step(Input::NONE);
        let z = stage.floor();
        let diver = stage.world.crew.get_mut(1);
        (diver.at, diver.out, diver.vel) = (At::Deck { craft: stage.hull }, 0, Vec3::ZERO);
        diver.pos = if stage.base { vec3(-15.0, 0.0, z) } else { vec3(84.0, 1.0, z) };
        stage.step(Input::NONE);
        assert!(stage.behind() < 0.01, "{start}: woke there");
        assert!(stage.world.doors().is_empty());
    }
}

/// Whichever way they look, in or out by any hatch: their eye goes nowhere at
/// once but in the dark, and never into a door or a hull.
#[test]
fn no_eye_is_thrown_by_a_hatch() {
    std::thread::scope(|scope| {
        for (start, leaves) in [("base", false), ("base", true), ("grampus", false), ("grampus", true)] {
            scope.spawn(move || {
                let first = Stage::new(start);
                let mut ways = places(first.base, first.floor());
                if leaves {
                    ways.truncate(2);
                }
                for (at, look) in ways {
                    for turn in 0..8 {
                        for tilt in [-0.6, 0.0, 0.5] {
                            let mut stage = Stage::new(start);
                            if leaves {
                                stage.stands_by_it();
                            } else {
                                stage.swims_at(at, look + turn as f32 * PI / 4.0);
                            }
                            let diver = stage.world.crew.get_mut(1);
                            diver.tilt = tilt;
                            if leaves {
                                diver.heading = wrapped(diver.heading + (turn as f32 - 3.5) * 0.15);
                            }
                            stage.step(Input::NONE);
                            stage.step(Input::NONE.holding(USE));
                            assert_eq!(stage.wet(), leaves);
                            let mut was = stage.eye();
                            for step in 0..60 {
                                stage.step(Input::NONE);
                                let now = stage.eye();
                                let far = (now.0 - was.0).length();
                                let name = format!("{start} {at:.0?}, leaves {leaves}, turned {turn}, tilt {tilt}, step {step}");
                                assert!(far < 3.5 || now.1 != was.1, "{name}: the eye goes {far}");
                                was = now;
                            }
                        }
                    }
                }
            });
        }
    });
}

/// Out again before they are in, by another way than they were coming in by:
/// no one swims through the hull.
#[test]
fn no_one_who_turns_back_swims_through_the_hull() {
    for at in [vec3(84.0, 0.0, 50.0), vec3(90.0, -52.0, -10.0), vec3(84.0, 50.0, -6.0)] {
        for again in [2, 6, 12] {
            let mut stage = Stage::new("grampus");
            stage.swims_at(at, 0.0);
            stage.step(Input::NONE.holding(USE));
            for _ in 0..again {
                stage.step(Input::NONE);
            }
            stage.step(Input::NONE.holding(USE));
            assert!(stage.wet(), "out again");
            for step in 0..120 {
                let hips = stage.body().0[0];
                let deep = -grampus::out_of(hips);
                assert!(deep < 4.0, "{at:?} again at {again}: {deep} in the hull at {step}, {hips:?}");
                stage.step(Input::NONE);
            }
            assert!(stage.behind() < 0.01);
        }
    }
}

/// The large sub lying by a base's hatch does not take it for hers.
#[test]
fn a_hatch_is_gone_through_with_another_hull_near() {
    for off in [27.0, 34.0, 40.0] {
        let mut stage = Stage::new("base");
        let floor = stage.floor();
        stage.swims_at(vec3(-36.0, 0.0, floor + 4.0), 0.0);
        let by = stage.pose().to_world(vec3(-36.0 - off, 0.0, floor + 4.0));
        let mut large = Stage::new("grampus").world.crafts.list.into_iter().find(|craft| craft.id > 0 && craft.kind == CraftKind::Grampus);
        let craft = large.as_mut().expect("a large sub");
        (craft.id, craft.heading) = (900, 0.0);
        craft.pos = by - grampus::HATCH_OUT;
        stage.world.crafts.list.push(large.expect("a large sub"));
        stage.step(Input::NONE.holding(USE));
        assert!(!stage.wet(), "in the base");
        assert!(stage.behind() > 10.0, "seen to swim in, {off} off");
        for _ in 0..60 {
            stage.step(Input::NONE);
        }
        assert!(stage.behind() < 0.01);
    }
}

/// One who climbs a ladder at once after they came in is seen to run to it, and
/// to climb where it is.
#[test]
fn a_late_figure_climbs_only_on_a_ladder() {
    let mut stage = Stage::new("grampus");
    stage.swims_at(vec3(84.0, 14.0, -46.0), -FRAC_PI_2);
    stage.step(Input::NONE.holding(USE));
    let ladder = grampus::deck(true).ladders.iter().map(|ladder| ladder.at).find(|at| (*at - vec2(104.0, -18.0)).length() < 6.0);
    let ladder = ladder.expect("the dive room's ladder");
    let mut climbed = 0;
    for step in 0..160 {
        let feet = stage.world.crew.get(1).pos;
        let to = ladder - feet.ground();
        stage.world.crew.get_mut(1).heading = trig::atan2(to.y, to.x);
        let input = if to.length() > 1.5 { AHEAD } else { Input { a: true, ..Input::NONE } };
        stage.step(input);
        let (at, _, stance) = stage.world.figure(1);
        let off = (stage.pose().to_local(at).ground() - ladder).length();
        if stance.share(figure::Pose::Climb) > 0.5 {
            assert!(off < 5.0, "climbs {off} from the ladder at {step}");
            climbed += 1;
        }
    }
    assert!(climbed > 10, "and is seen to: {climbed}");
}

/// Whichever way one looks as they go in, the view turns to the hatch little by
/// little, though they swim round behind their own eye.
#[test]
fn no_view_whips_round_by_a_hatch() {
    std::thread::scope(|scope| {
        for start in ["base", "grampus"] {
            for turn in 0..16 {
                scope.spawn(move || {
                    let floor = Stage::new(start).floor();
                    let near = match start {
                        "base" => vec![vec3(-38.0, 0.0, floor + 5.0), vec3(-44.0, 10.0, floor + 9.0), vec3(-50.0, -6.0, floor + 4.0)],
                        _ => vec![vec3(100.0, 16.0, -34.0), vec3(84.0, 0.0, -44.0), vec3(76.0, -12.0, -48.0), vec3(92.0, 6.0, -40.0)],
                    };
                    for at in near {
                        for tilt in [-0.5, 0.0, 0.5] {
                            let mut stage = Stage::new(start);
                            stage.swims_at(at, turn as f32 * PI / 8.0);
                            stage.world.crew.get_mut(1).tilt = tilt;
                            stage.step(Input::NONE);
                            stage.step(Input::NONE.holding(USE));
                            if stage.wet() {
                                continue;
                            }
                            let way = |stage: &Stage| {
                                let camera = stage.world.view(0).1;
                                (camera.at - camera.from) * (1.0 / (camera.at - camera.from).length())
                            };
                            let mut was = way(&stage);
                            for step in 0..30 {
                                stage.step(Input::NONE);
                                if !stage.body().1 {
                                    break;
                                }
                                let now = way(&stage);
                                assert!(now.dot(was) > 0.87, "{start} from {at:?}, turned {turn}, tilt {tilt}, at {step}: {was:?} to {now:?}");
                                was = now;
                            }
                        }
                    }
                });
            }
        }
    });
}

/// From the upper deck, up the ladder: over her back in deep water, and down in the water
/// beside her where her back is out of it, whatever way they look or go on.
#[test]
fn one_goes_out_by_the_top_and_in_again() {
    std::thread::scope(|scope| {
        for deep in [20.0, 34.0, 50.0, 90.0] {
            for (on, after) in [("rests", Input::NONE), ("ahead", AHEAD), ("back", Input { down: true, ..Input::NONE })] {
                scope.spawn(move || {
                    for (off, look) in [(Vec3::ZERO, -FRAC_PI_2), (vec3(4.0, 2.0, 0.0), PI), (vec3(3.0, 6.0, 0.0), 0.4)] {
                        let mut stage = Stage::new("grampus");
                        stage.lies_at(deep);
                        stage.stands_by_the_top(off, look);
                        let name = format!("{deep} deep, from {off:?}, {on}");
                        goes_through(&mut stage, &name, OUT_ON_TOP, after);
                        let at = stage.pose().to_local(stage.world.crew.get(1).pos);
                        assert!(grampus::out_of(at) > 0.0 && at.z > 0.0, "{name}: over her: {at:?}");
                    }
                });
            }
        }
    });
}

/// Nobody is seen to go through her plates as they leave by the top and drop beside her.
#[test]
fn who_jumps_off_her_back_goes_over_her_shoulder() {
    for deep in [20.0, 30.0, 45.0, 60.0] {
        let mut stage = Stage::new("grampus");
        stage.lies_at(deep);
        stage.stands_by_the_top(Vec3::ZERO, -FRAC_PI_2);
        stage.step(Input::NONE.holding(USE));
        assert!(stage.wet());
        for step in 0..90 {
            let (body, wet) = stage.body();
            let inside = -grampus::out_of(body[0]);
            assert!(!wet || inside < 2.5, "{deep} deep: {inside} in her plates at {step}: {:?}", body[0]);
            stage.step(Input::NONE);
        }
    }
}

/// Who comes in by the hatch in her back stands on the upper deck, and by any other in the
/// dive room; and from there they go out by the pool again.
#[test]
fn each_way_in_has_its_own_deck() {
    for (at, floor) in [
        (vec3(84.0, 0.0, 50.0), grampus::UPPER),
        (vec3(100.0, 8.0, 44.0), grampus::UPPER),
        (vec3(84.0, 14.0, -46.0), grampus::LOWER),
        (vec3(84.0, 50.0, -6.0), grampus::LOWER),
        (vec3(84.0, -50.0, -6.0), grampus::LOWER),
    ] {
        let mut stage = Stage::new("grampus");
        stage.swims_at(at, 0.0);
        stage.step(Input::NONE.holding(USE));
        assert!(!stage.wet(), "in from {at:?}");
        assert_eq!(stage.world.crew.get(1).pos.z, floor, "from {at:?}");
        stage.step(Input::NONE);
        stage.step(Input::NONE.holding(USE));
        assert!(stage.wet(), "and out again");
        let out = stage.pose().to_local(stage.world.crew.get(1).pos);
        assert_eq!(out.z > 0.0, floor == grampus::UPPER, "by the same: {out:?}");
    }
}

/// Every way out of the top hatch stands before those of the other, and all of them are
/// there for when it is shut by a rock.
#[test]
fn a_shut_hatch_has_other_ways() {
    let top = grampus::ways_from(vec3(96.0, 0.0, grampus::UPPER), 200.0);
    assert!(grampus::is_top(top[0]) && top.len() == grampus::WAYS_OUT.len() + 3, "{top:?}");
    assert_eq!(grampus::ways_from(vec3(84.0, 1.0, grampus::LOWER), 200.0), grampus::WAYS_OUT.to_vec());
    // The plates of her back are all drawn, the hatch and the gunner's glass among them.
    let text = std::fs::read_to_string("assets/vessels.mesh").expect("the file");
    let mut d = DrawList::new();
    let world = Stage::new("grampus").world;
    let craft = world.crafts.list.iter().find(|craft| craft.kind == CraftKind::Grampus).expect("a large sub");
    world.draw_from(&mut d, (craft.pos + vec3(300.0, 200.0, 40.0), craft.pos));
    let drawn: Vec<String> = d.commands().iter().filter_map(|c| match &c.op {
        engine::Op::Solid { name, .. } => Some(name.to_string()),
        _ => None,
    }).collect();
    for name in text.lines().filter_map(|line| line.strip_prefix("solid grampus")).filter(|rest| rest.is_empty() || rest[1..].parse::<u32>().is_ok()) {
        let name = format!("grampus{name}");
        assert!(drawn.iter().any(|solid| *solid == name || solid.starts_with(&format!("{name}__"))), "{name} is not drawn");
    }
}
