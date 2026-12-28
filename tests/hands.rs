//! What the divers' hands are at: a torch on a breach, wheels, consoles, a
//! page, the cutter; and the doors between rooms, which open for those who come.
//! All of it is only drawn.

use std::f32::consts::{FRAC_PI_2, PI};

use abyss::base::parts::Part;
use abyss::craft::hull::Breach;
use abyss::craft::station::Post;
use abyss::craft::{CraftKind, Does, Pose, grampus};
use abyss::crew::At;
use abyss::figure::{self, Tool};
use abyss::supply::goods::Good;
use abyss::supply::screens;
use abyss::vessels::hands::{Open, Page};
use abyss::{MINE, Tuning, USE, World, boat, rig, work};
use engine::assets::Assets;
use engine::prelude::*;

const AHEAD: Input = Input { up: true, ..Input::NONE };

fn started(start: &str) -> (World, u32) {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    let hull = world.crew.get(1).aboard().unwrap_or(0);
    (world, hull)
}

fn step(world: &mut World, input: Input) {
    world.step_players(&[input, Input::AWAY, Input::AWAY, Input::AWAY], &mut Vec::new());
}

fn pose(world: &World, hull: u32) -> Pose {
    world.crafts.aboard(hull).expect("it is there").pose(world.tick)
}

/// Member 1 on a deck, standing.
fn stand(world: &mut World, craft: u32, at: Vec3, heading: f32) {
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.vel) = (At::Deck { craft }, at, Vec3::ZERO);
    (diver.heading, diver.tilt) = (heading, 0.0);
}

/// Where the hands are seen, the right one's first, in a hull's frame.
fn hands(world: &World, hull: u32) -> [Vec3; 2] {
    let (at, turn, stance) = world.figure(1);
    figure::hands(at, turn, &stance).map(|hand| pose(world, hull).to_local(hand))
}

/// Where what they hold ends, in the world.
fn tip(world: &World) -> Option<(Tool, Vec3)> {
    let (at, turn, stance) = world.figure(1);
    Some((stance.tool?, figure::tool_tip(at, turn, &stance)?))
}

/// How many commands of a frame have a tag of a kind.
fn drawn(world: &World, kind: &str) -> usize {
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    list.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == kind)).count()
}

fn solid(world: &World, wanted: &str) -> Option<Vec3> {
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    list.commands().iter().find_map(|command| match &command.op {
        Op::Solid { name, pos, .. } if *name == wanted => Some(*pos),
        _ => None,
    })
}

/// The breach a hull has, with so much of it welded.
fn holed(world: &mut World, hull: u32, room: u8, at: Vec3, welded: u32) {
    let hull = world.crafts.hull_mut(hull).expect("a hull");
    hull.breaches = vec![Breach { id: 5, room, at, welded }];
}

/// In the command room, wherever one stands who can reach a hole of any height:
/// the torch comes to it, stays on it, and goes again, and nothing leaps. By the
/// ladder it has to be faced: with their back to it, `use` climbs.
#[test]
fn a_torch_is_on_the_breach_it_welds() {
    for wall in [26.0, -26.0] {
        for high in [4.0, 9.0, 14.0] {
            for (x, off, looks) in [(100.0, 7.0, 0.0), (96.0, 8.0, 0.8), (95.0, 6.0, PI), (100.0, 19.0, -1.0)] {
                let (mut world, hull) = started("grampus");
                let hole = vec3(100.0, wall, grampus::UPPER + high);
                let feet = vec3(x, wall - f32::signum(wall) * off, grampus::UPPER);
                stand(&mut world, hull, feet, f32::signum(wall) * FRAC_PI_2 + looks);
                for _ in 0..50 {
                    step(&mut world, Input::NONE);
                }
                holed(&mut world, hull, 1, hole, 0);
                let name = format!("a hole {high} up in {wall}, from {feet:?}, looking {looks} aside");
                let mut was = hands(&world, hull);
                let (mut on, mut nearest) = (0, f32::MAX);
                let mut fastest: f32 = 0.0;
                for part in 0..110 {
                    // Not yet through, however long it is held.
                    holed(&mut world, hull, 1, hole, part.min(80));
                    step(&mut world, if part < 70 { Input::NONE.holding(USE) } else { Input::NONE });
                    let now = hands(&world, hull);
                    let far = (now[0] - was[0]).length().max((now[1] - was[1]).length());
                    fastest = fastest.max(far);
                    was = now;
                    if (35..70).contains(&part) {
                        let (tool, tip) = tip(&world).expect("a torch");
                        assert_eq!(tool, Tool::Welder, "{name}");
                        let tip = pose(&world, hull).to_local(tip);
                        nearest = nearest.min((tip - hole).length());
                        if off < 10.0 && high > 4.0 {
                            assert!((tip - hole).length() < 3.6, "{name}: the torch is at {tip:?}");
                        }
                        // The other hand is on it too.
                        assert!((now[0] - now[1]).length() < 4.5, "{name}: the hands are at {now:?}");
                        on += usize::from(drawn(&world, "weld") > 0 && drawn(&world, "spark") > 2);
                    }
                }
                assert!(fastest < 1.8, "{name}: a hand goes {fastest} in a step");
                assert_eq!(on, 35, "{name}: it burns as long as it is held");
                assert!(off > 10.0 || nearest < 3.6, "{name}: {nearest}");
                assert_eq!(drawn(&world, "weld") + drawn(&world, "diver"), 0, "{name}: and is put away");
            }
        }
    }
}

/// The hole gets smaller the more of it is welded, and its seam grows.
#[test]
fn a_breach_closes_as_it_is_welded() {
    let (mut world, hull) = started("grampus");
    stand(&mut world, hull, vec3(100.0, 0.0, grampus::UPPER), FRAC_PI_2);
    step(&mut world, Input::NONE);
    let weld = world.tuning.vessels.hull.weld;
    let mut last = (f32::MAX, 0);
    for done in [0, weld / 4, weld / 2, weld - 1] {
        holed(&mut world, hull, 1, vec3(100.0, 26.0, grampus::UPPER + 9.0), done);
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        let blocks: Vec<f32> = (list.commands().iter())
            .filter(|command| command.tag.is_some_and(|tag| tag.kind == "breach"))
            .filter_map(|command| match &command.op {
                Op::Block { size, color, .. } if *color == Color::hex(0x10_14_1c) => Some(size.x),
                _ => None,
            })
            .collect();
        assert_eq!(blocks.len(), 1, "one hole");
        let beads = drawn(&world, "breach");
        assert!(blocks[0] < last.0, "{done} of {weld}: {blocks:?} after {last:?}");
        last = (blocks[0], beads);
    }
}

/// A wreck is patched from the water by the same torch, on her hull.
#[test]
fn a_wreck_is_patched_on_her_hull() {
    let (mut world, hull) = started("grampus");
    let craft = world.crafts.get_mut(hull).expect("the large sub");
    (craft.dead, craft.hull.points) = (true, 1);
    let place = vec3(20.0, 44.0, 6.0);
    let at = world.crafts.get(hull).unwrap().frame().to_world(place);
    for part in 0..60 {
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.vel) = (At::Water, at, Vec3::ZERO);
        diver.heading = -FRAC_PI_2;
        step(&mut world, if part > 5 { Input::NONE.holding(USE) } else { Input::NONE });
    }
    let (tool, tip) = tip(&world).expect("a torch");
    assert_eq!(tool, Tool::Welder);
    let off = grampus::out_of(world.crafts.get(hull).unwrap().frame().to_local(tip));
    assert!(off.abs() < 3.0, "the torch is {off} off her hull");
    assert!(drawn(&world, "weld") > 0);
}

/// Both hands stay on the boat's wheel as it is turned, to the right by the
/// right hand going down.
#[test]
fn hands_go_round_with_the_boats_wheel() {
    let (mut world, _) = started("deck");
    let boat = world.crafts.home().id;
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Helm { craft: boat }, vec3(31.0, 0.0, boat::DECK), 0.0);
    let mut turned = Vec::new();
    for part in 0..160 {
        let input = Input { right: (40..90).contains(&part), left: part >= 90, ..Input::NONE };
        step(&mut world, input);
        if part < 30 {
            continue;
        }
        let hands = hands(&world, boat).map(|hand| hand - boat::WHEEL);
        for hand in hands {
            let round = vec2(hand.y, hand.z).length();
            assert!((round - 2.6).abs() < 0.35 && hand.x.abs() < 0.8, "at {part}: {hand:?} from the hub");
        }
        turned.push(hands[0].z - hands[1].z);
    }
    let [ahead, right, left] = [5, 55, 125].map(|at| turned[at]);
    assert!(ahead.abs() < 0.3 && right < -2.0 && left > 2.0, "{ahead} {right} {left}");
}

/// The large sub's yoke is drawn where the hands are, and turns with them.
#[test]
fn hands_go_round_with_the_large_subs_yoke() {
    for (input, side) in [
        (Input::NONE, 0.0),
        (Input { right: true, ..Input::NONE }, -1.0),
        (Input { left: true, a: true, ..Input::NONE }, 1.0),
        (Input { b: true, ..Input::NONE }, 0.0),
    ] {
        let (mut world, hull) = started("grampus");
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos) = (At::Helm { craft: hull }, vec3(145.0, 0.0, grampus::UPPER));
        (diver.heading, diver.tilt) = (0.0, 0.3);
        for _ in 0..60 {
            step(&mut world, input);
        }
        let yoke = solid(&world, "in_yoke").expect("it is drawn");
        let yoke = pose(&world, hull).to_local(yoke);
        let [right, left] = hands(&world, hull);
        assert!((yoke - (right + left) * 0.5).length() < 0.6, "the yoke is at {yoke:?}, the hands at {right:?} and {left:?}");
        assert!(((right - left).length() - 4.6).abs() < 0.3, "each at its end: {right:?} {left:?}");
        assert!(right.y > left.y, "the right one at the right");
        assert!((right.z - left.z) * side >= 0.0 && ((right.z - left.z).abs() > 1.5) == (side != 0.0), "{side}: {right:?} {left:?}");
        assert!(drawn(&world, "diver") > 0, "one at the helm sees their hands");
        // Seen from outside, there are none.
        world.crew.get_mut(1).outside = true;
        assert_eq!(drawn(&world, "diver"), 0);
    }
}

/// A wheel that is let go comes back, and no hands are left at it.
#[test]
fn a_wheel_let_go_comes_back() {
    let (mut world, hull) = started("grampus");
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos) = (At::Helm { craft: hull }, vec3(145.0, 0.0, grampus::UPPER));
    for _ in 0..50 {
        step(&mut world, Input { right: true, ..Input::NONE });
    }
    stand(&mut world, hull, vec3(140.0, 0.0, grampus::UPPER), 0.0);
    for _ in 0..80 {
        step(&mut world, Input::NONE);
    }
    let [right, left] = hands(&world, hull);
    assert!(right.z < grampus::UPPER + 8.0 && left.z < grampus::UPPER + 8.0, "they hang: {right:?} {left:?}");
    let still = work::yoke(grampus::HELM_DESK, PI, Vec2::ZERO).0;
    let yoke = pose(&world, hull).to_local(solid(&world, "in_yoke").expect("it is drawn"));
    assert!((yoke - still).length() < 0.1);
}

/// Hands are on the consoles they work, and move over the keys.
#[test]
fn hands_are_at_the_consoles() {
    for (page, feet, faces) in [
        (Page::Damage, vec3(-29.0, 16.0, grampus::UPPER), 1.0),
        (Page::Refit, vec3(66.0, -16.0, grampus::UPPER), -1.0),
    ] {
        let (mut world, hull) = started("grampus");
        stand(&mut world, hull, feet, faces * FRAC_PI_2);
        step(&mut world, Input::NONE);
        world.crew.get_mut(1).panel = Some(Open { page, at: hull, on: hull, panel: Default::default() });
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for part in 0..120 {
            step(&mut world, Input::NONE);
            if part < 40 {
                continue;
            }
            for hand in hands(&world, hull) {
                // The desk is 6 deep before the wall, 12 long.
                let (over, along) = (hand.z - grampus::UPPER, hand.x - feet.x);
                assert!((6.6..10.0).contains(&over), "{page:?}: {over} over the floor");
                assert!((19.6..24.0).contains(&(hand.y * faces)) && along.abs() < 4.5, "{page:?}: off it, {hand:?}");
                (low, high) = (low.min(along), high.max(along));
            }
        }
        assert!(high - low > 4.0, "{page:?}: they go from key to key");
    }
    let (mut world, hull) = started("grampus");
    let diver = world.crew.get_mut(1);
    (diver.at, diver.pos, diver.heading) = (At::Guns { craft: hull }, vec3(66.0, 16.0, grampus::UPPER), 0.0);
    for _ in 0..40 {
        step(&mut world, Input::NONE);
    }
    for hand in hands(&world, hull) {
        assert!((19.6..24.0).contains(&hand.y), "one at the guns faces their console: {hand:?}");
    }
}

/// Whoever reads the chart in the boat's wheelhouse has their hands on it, on the swell
/// too, and so has one at the drydock's console and at the large sub's chart.
#[test]
fn hands_are_at_the_chart_and_the_drydocks_console() {
    let (deck, _) = started("deck");
    // The console has something to work on.
    let mut docked = deck.clone();
    (docked.crafts.list[0].pos, docked.crafts.list[0].heading) = (rig::AT + rig::DOCK, -FRAC_PI_2);
    let (sub, hull) = started("grampus");
    let boat_at = |does: Does| boat::STATIONS.iter().find(|station| station.does == does).expect("it").to;
    let post = grampus::STATIONS.iter().find(|station| station.post == Post::Chart).expect("a chart");
    let (home, rig) = (deck.crafts.home().id, deck.crafts.rig().id);
    let console = rig::STATIONS.iter().find(|station| station.does == Does::Refit).expect("the drydock's console").to;
    for (mut world, on, page, feet, faces, floor) in [
        (deck, home, Page::Chart, boat_at(Does::Chart), -FRAC_PI_2, boat::DECK),
        (docked, rig, Page::Refit, console, 0.0, rig::DECK),
        (sub, hull, Page::Chart, post.feet, post.facing, grampus::UPPER),
    ] {
        stand(&mut world, on, feet, faces);
        step(&mut world, Input::NONE);
        let works_on = if page == Page::Refit { home } else { on };
        world.crew.get_mut(1).panel = Some(Open { page, at: on, on: works_on, panel: Default::default() });
        for part in 0..120 {
            step(&mut world, Input::NONE);
            if part < 40 {
                continue;
            }
            for hand in hands(&world, on) {
                let (way, off) = (Vec2::from_angle(faces), (hand - feet).ground());
                let (over, ahead) = (hand.z - floor, off.dot(way));
                assert!((6.6..10.0).contains(&over), "{page:?} at {feet:?}: {over} over the floor");
                assert!((3.6..8.0).contains(&ahead), "{page:?} at {feet:?}: {ahead} ahead");
                assert!((off - way * ahead).length() < 4.5, "{page:?} at {feet:?}: off it, {hand:?}");
            }
        }
    }
}

/// Whoever reads a page holds it, on deck and in the water, and has nothing
/// else in hand.
#[test]
fn a_page_is_read_from_a_tablet() {
    for start in ["deck", "dive", "grampus"] {
        let (mut world, hull) = started(start);
        if start == "grampus" {
            stand(&mut world, hull, vec3(100.0, 0.0, grampus::UPPER), 1.0);
        }
        for part in 0..60 {
            if part == 5 {
                world.crew.get_mut(1).kit.screen.page = Some(screens::Page::Pack);
            }
            step(&mut world, Input::NONE);
        }
        let (at, turn, stance) = world.figure(1);
        assert!(stance.tablet && stance.tool.is_none(), "{start}: {stance:?}");
        let [right, left] = figure::hands(at, turn, &stance);
        let neck = figure::neck(at, turn, &stance);
        assert!((right - left).length() < 2.6, "{start}: one taps what the other holds");
        assert!((left - neck).length() < 5.5 && left.z < neck.z, "{start}: before their chest");
        world.crew.get_mut(1).kit.screen.page = None;
        for _ in 0..40 {
            step(&mut world, Input::NONE);
        }
        assert!(!world.figure(1).2.tablet, "{start}");
    }
}

/// The cutter is held in both hands, and its beam comes from its nose.
#[test]
fn a_beam_comes_from_the_cutter() {
    for swims in [false, true] {
        let (mut world, _) = started("dive");
        let mut seen = 0;
        for part in 0..70 {
            step(&mut world, Input { up: swims, ..Input::NONE.holding(MINE) });
            if part < 40 {
                continue;
            }
            let (tool, tip) = tip(&world).expect("a cutter");
            assert_eq!(tool, Tool::Cutter);
            let mut list = DrawList::new();
            world.draw_seat(0, &mut list);
            for command in list.commands().iter().filter(|c| c.tag.is_some_and(|tag| tag.kind == "beam")) {
                let Op::Block { center, size, orient, .. } = &command.op else { continue };
                let end = *center - orient.unwrap_or(Turn3::NONE).apply(vec3(size.x / 2.0, 0.0, 0.0));
                assert!((end - tip).length() < 0.2, "swims {swims}: the beam from {end:?}, the nose at {tip:?}");
                seen += 1;
            }
            let (at, turn, stance) = world.figure(1);
            let [right, left] = figure::hands(at, turn, &stance);
            assert!((right - left).length() < 3.2, "swims {swims}: both hands on it, {} apart", (right - left).length());
        }
        assert!(swims || seen > 20, "{seen} beams");
    }
}

/// The builder is in the hand of one who builds, in rooms and in the water.
#[test]
fn a_builder_holds_the_builder() {
    for start in ["base", "dive"] {
        let (mut world, _) = started(start);
        for part in 0..30 {
            if part == 3 {
                world.crew.get_mut(1).build = Some(Part::Foundation);
            }
            step(&mut world, Input::NONE);
        }
        assert_eq!(world.figure(1).2.tool, Some(Tool::Builder), "{start}");
    }
}

/// A hand goes out for what is taken.
#[test]
fn a_hand_goes_out_for_what_is_taken() {
    let (mut world, _) = started("dive");
    for _ in 0..20 {
        step(&mut world, Input::NONE);
    }
    assert_eq!(world.figure(1).2.reach, 0.0);
    world.crew.get_mut(1).kit.pack.add(Good::Scrap, 1);
    let mut most: f32 = 0.0;
    for part in 0..70 {
        step(&mut world, if part < 3 { Input::NONE.holding(USE) } else { Input::NONE });
        most = most.max(world.figure(1).2.reach);
    }
    assert!(most > 0.8, "{most}");
    assert_eq!(world.figure(1).2.reach, 0.0);
}

/// A door slides open before one who walks to it, is open where they are, and
/// shuts behind them; and on the way the room behind it comes into sight.
#[test]
fn doors_open_for_those_who_come() {
    let (mut world, hull) = started("grampus");
    let deck = grampus::deck(true);
    let index = deck.doors.iter().position(|door| door.at.x == 114.0).expect("the door to the helm");
    let door = deck.doors[index].at;
    stand(&mut world, hull, vec3(84.0, 12.0, grampus::UPPER), 0.0);
    for _ in 0..60 {
        step(&mut world, Input::NONE);
    }
    assert_eq!(world.room_doors(hull)[index], 0.0, "shut while no one is near");
    stand(&mut world, hull, vec3(95.0, 0.0, grampus::UPPER), 0.0);
    let mut was = 0.0;
    let mut through = false;
    for part in 0..120 {
        step(&mut world, AHEAD);
        let open = world.room_doors(hull)[index];
        assert!((open - was).abs() < 0.1, "it slides: {was} to {open} at {part}");
        was = open;
        let off = world.crew.get(1).pos.x - door.x;
        if off.abs() < 4.0 {
            assert_eq!(open, 1.0, "open where they go through");
            through = true;
        }
    }
    assert!(through, "they went through");
    stand(&mut world, hull, vec3(door.x + 26.0, 0.0, grampus::UPPER), 0.0);
    for _ in 0..40 {
        step(&mut world, Input::NONE);
    }
    assert_eq!(world.room_doors(hull)[index], 0.0, "and shut behind them");
}

/// Never shut where that would be a lie, and never open where the console
/// has shut it.
#[test]
fn doors_tell_the_truth() {
    let all = |world: &mut World, hull: u32, is: f32, name: &str| {
        for _ in 0..40 {
            step(world, Input::NONE);
        }
        let doors = world.room_doors(hull);
        assert!(!doors.is_empty() && doors.iter().all(|open| *open == is), "{name}: {doors:?}");
    };
    let away = vec3(84.0, 14.0, grampus::UPPER);
    let (mut world, hull) = started("grampus");
    stand(&mut world, hull, away, 0.0);
    all(&mut world, hull, 0.0, "whole");
    world.crafts.get_mut(hull).unwrap().hull.out = true;
    world.crafts.get_mut(hull).unwrap().hull.power = 0.0;
    all(&mut world, hull, 1.0, "with no power");
    let (mut world, hull) = started("grampus");
    stand(&mut world, hull, away, 0.0);
    let doors = grampus::deck(true).doors.len();
    world.crafts.get_mut(hull).unwrap().hull.shut = (0..doors).map(|index| 1 << index).sum();
    all(&mut world, hull, 0.0, "all shut at the console");
    // By water in either room.
    let (mut world, hull) = started("grampus");
    stand(&mut world, hull, away, 0.0);
    for _ in 0..30 {
        world.crafts.get_mut(hull).unwrap().hull.water[1] = 0.2;
        step(&mut world, Input::NONE);
    }
    let doors = world.room_doors(hull);
    for (index, door) in grampus::deck(true).doors.iter().enumerate() {
        let by = door.rooms.0 == 1 || door.rooms.1 == 1;
        assert!(!by || doors[index] == 1.0, "a door by water stands open: {doors:?}");
    }
    assert!(world.crafts.list.iter().any(|craft| craft.kind == CraftKind::Grampus));
}

/// The hands in the frame of the figure itself, its middle and its way.
fn own_hands(world: &World) -> [Vec3; 2] {
    let (at, turn, stance) = world.figure(1);
    figure::hands(at, turn, &stance).map(|hand| turn.inverse().apply(hand - at))
}

/// The furthest a hand goes in a step, by the figure's own frame, over a while.
fn fastest(world: &mut World, steps: u32, input: impl Fn(u32) -> Input) -> f32 {
    let (mut was, mut most) = (own_hands(world), 0.0f32);
    for part in 0..steps {
        step(world, input(part));
        let now = own_hands(world);
        most = most.max((now[0] - was[0]).length()).max((now[1] - was[1]).length());
        was = now;
    }
    most
}

/// Whichever way one looks as they take a helm, no arm goes through the body.
#[test]
fn a_helm_is_taken_from_any_side() {
    for (start, feet) in [("deck", vec3(28.0, 0.0, boat::DECK)), ("grampus", vec3(143.0, 0.0, grampus::UPPER))] {
        for way in -8..8 {
            let (mut world, _) = started(start);
            let craft = if start == "deck" { world.crafts.home().id } else { world.crew.get(1).aboard().unwrap() };
            stand(&mut world, craft, feet, way as f32 * PI / 8.0);
            for _ in 0..40 {
                step(&mut world, Input::NONE);
            }
            let far = fastest(&mut world, 60, |part| if part == 0 { Input::NONE.holding(USE) } else { Input::NONE });
            assert!(matches!(world.crew.get(1).at, At::Helm { .. }), "{start} {way}");
            assert!(far < 1.8, "{start}, looking {way} eighths off: {far}");
        }
    }
}

/// The cutter goes out of the hands of one who swims without a jerk.
#[test]
fn a_cutter_is_let_go_while_swimming() {
    for weapon in [None, Some(Good::BoltGun), Some(Good::ShockLance), Some(Good::RailSpear)] {
        let (mut world, _) = started("dive");
        if let Some(weapon) = weapon {
            world.crew.get_mut(1).kit.worn.wear(weapon);
        }
        world.crew.get_mut(1).pos.z = -14.0;
        world.crew.get_mut(1).tilt = 0.0;
        let ahead = Input { up: true, ..Input::NONE };
        let far = fastest(&mut world, 110, |part| if (30..70).contains(&part) { ahead.holding(MINE) } else { ahead });
        assert!(far < 3.0, "{weapon:?}: {far}");
    }
}

/// From a hole that is shut the hands go to the next as from anything else.
#[test]
fn the_torch_goes_from_one_breach_to_the_next() {
    let (mut world, hull) = started("grampus");
    stand(&mut world, hull, vec3(100.0, 19.0, grampus::UPPER), FRAC_PI_2);
    let weld = world.tuning.vessels.hull.weld;
    let first = Breach { id: 5, room: 1, at: vec3(97.0, 26.0, grampus::UPPER + 5.0), welded: weld - 40 };
    let next = Breach { id: 6, room: 1, at: vec3(104.0, 26.0, grampus::UPPER + 13.0), welded: 0 };
    for _ in 0..40 {
        step(&mut world, Input::NONE);
    }
    world.crafts.hull_mut(hull).unwrap().breaches = vec![first, next.clone()];
    let far = fastest(&mut world, 95, |_| Input::NONE.holding(USE));
    assert!(far < 1.8, "{far}");
    assert_eq!(world.crafts.hull_mut(hull).unwrap().breaches.len(), 1, "the first is shut");
    let tip = pose(&world, hull).to_local(tip(&world).expect("a torch").1);
    assert!((tip - next.at).length() < 3.6, "and it is at the next: {tip:?}");
}

/// Where the keys are out of reach a panel is read from a tablet.
#[test]
fn a_console_out_of_reach_is_a_tablet() {
    for (feet, heading) in [(vec3(-25.0, 12.0, 2.0), 0.0), (vec3(-35.0, 14.0, 2.0), PI), (vec3(-29.0, 9.0, 2.0), -FRAC_PI_2)] {
        let (mut world, hull) = started("grampus");
        stand(&mut world, hull, feet, heading);
        step(&mut world, Input::NONE);
        world.crew.get_mut(1).panel = Some(Open { page: Page::Damage, at: hull, on: hull, panel: Default::default() });
        for _ in 0..50 {
            step(&mut world, Input::NONE);
        }
        assert!(world.figure(1).2.tablet, "{feet:?}");
    }
}

/// Member 1 in the water by a dead sub, patching her.
fn patching(off: f32, look: f32, weapon: Option<Good>, steps: u32) -> World {
    let (mut world, hull) = started("grampus");
    let craft = world.crafts.get_mut(hull).unwrap();
    (craft.dead, craft.hull.points) = (true, 1);
    if let Some(weapon) = weapon {
        world.crew.get_mut(1).kit.worn.wear(weapon);
    }
    let frame = world.crafts.get(hull).unwrap().frame();
    for part in 0..steps {
        let diver = world.crew.get_mut(1);
        (diver.at, diver.pos, diver.vel) = (At::Water, frame.to_world(vec3(20.0, off, 0.0)), Vec3::ZERO);
        (diver.heading, diver.tilt) = (frame.heading - FRAC_PI_2 + look, 0.0);
        step(&mut world, if part > 5 { Input::NONE.holding(USE) } else { Input::NONE });
    }
    world
}

/// One who patches looks at the torch and not at their fins; with their back to
/// the hull they do not reach behind them; and the torch is let go gently
/// whatever else they carry.
#[test]
fn a_patch_is_worked_ahead() {
    let world = patching(44.0, 0.0, None, 60);
    let stance = world.figure(1).2;
    assert!(stance.nod < 0.7 && stance.bends < 0.36, "{} {}", stance.nod, stance.bends);
    assert!(drawn(&world, "weld") > 0);
    for look in [PI, 1.6, -1.6] {
        let world = patching(44.0, look, None, 60);
        let share = world.figure(1).2.grips[0].share;
        assert!(share < 0.01 && drawn(&world, "weld") == 0, "looking {look} aside: {share}");
    }
    for weapon in [None, Some(Good::BoltGun), Some(Good::ShockLance), Some(Good::RailSpear)] {
        let mut world = patching(44.0, 0.0, weapon, 60);
        let far = fastest(&mut world, 40, |_| Input::NONE);
        assert!(far < 2.6, "{weapon:?}: {far}");
        let mut world = patching(44.0, 0.0, weapon, 60);
        world.crew.get_mut(1).out = 600;
        let far = fastest(&mut world, 6, |_| Input::NONE);
        assert!(far < 3.4, "{weapon:?}, out cold, the arms fall: {far}");
    }
}

/// How many commands a seat's frame has of a member's figure.
fn of_member(world: &World, seat: u32, member: u32) -> usize {
    let mut list = DrawList::new();
    world.draw_seat(seat, &mut list);
    let own = |command: &&Command| command.tag.is_some_and(|tag| tag.kind == "diver" && tag.id == member);
    list.commands().iter().filter(own).count()
}

/// Two who stand in one place: each sees their own hands and not the other's.
#[test]
fn a_friends_hands_are_not_ones_own() {
    let (mut world, hull) = started("grampus");
    let two = Input { member: 2, ..Input::NONE };
    for part in 0..50 {
        world.step_players(&[Input::NONE, two, Input::AWAY, Input::AWAY], &mut Vec::new());
        for member in [1, 2] {
            let diver = world.crew.get_mut(member);
            (diver.at, diver.pos, diver.vel) = (At::Deck { craft: hull }, vec3(100.0, 0.0, grampus::UPPER), Vec3::ZERO);
        }
        if part == 5 {
            world.crew.get_mut(1).kit.screen.page = Some(screens::Page::Pack);
        }
    }
    assert!(of_member(&world, 0, 1) > 0, "the one who reads sees their hands");
    assert_eq!((of_member(&world, 0, 2), of_member(&world, 1, 1), of_member(&world, 1, 2)), (0, 0, 0));
}

/// Coming up in the pool, one never sees their own body.
#[test]
fn no_own_body_in_the_pool() {
    let (mut world, hull) = started("grampus");
    for at in [vec3(84.0, 14.0, -46.0), vec3(70.0, 8.0, -58.0), vec3(84.0, 0.0, 50.0)] {
        for _ in 0..70 {
            let pos = pose(&world, hull).to_world(at);
            let diver = world.crew.get_mut(1);
            (diver.at, diver.pos, diver.vel) = (At::Water, pos, Vec3::ZERO);
            step(&mut world, Input::NONE);
        }
        step(&mut world, Input::NONE.holding(USE));
        let mut within = 0;
        for part in 0..60 {
            step(&mut world, Input::NONE);
            if world.crafts.within(world.view(0).0) == Some(hull) {
                within += 1;
                assert_eq!(of_member(&world, 0, 1), 0, "from {at:?}, at {part}");
            }
        }
        assert!(within > 20, "they came in");
    }
}

/// A torch in a room behind a shut door does not show through the windows.
#[test]
fn a_torch_in_another_room_is_not_seen() {
    let two = Input { member: 2, ..Input::NONE }.holding(USE);
    for (viewer, seen) in [(vec3(146.0, 14.5, 2.0), false), (vec3(80.0, 14.0, 2.0), true)] {
        let (mut world, hull) = started("grampus");
        for _ in 0..60 {
            world.step_players(&[Input::NONE, two, Input::AWAY, Input::AWAY], &mut Vec::new());
            holed(&mut world, hull, 1, vec3(104.0, 26.0, grampus::UPPER + 9.0), 0);
            for (member, at, heading) in [(1, viewer, PI), (2, vec3(100.0, 20.0, 2.0), FRAC_PI_2)] {
                let diver = world.crew.get_mut(member);
                (diver.at, diver.pos, diver.vel, diver.heading) = (At::Deck { craft: hull }, at, Vec3::ZERO, heading);
            }
        }
        assert_eq!(world.figure(2).2.tool, Some(Tool::Welder));
        assert_eq!(drawn(&world, "weld") > 0, seen, "from {viewer:?}");
    }
}

/// A door that opens changes nothing in the light of a room that has no window:
/// one looks away from it, at night, as a friend walks to it.
#[test]
fn a_door_does_not_change_the_light() {
    use abyss::base::build;
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    let (mut world, hull) = started("base");
    let base = world.crafts.bases[0].clone();
    let ghost = build::Ghost { base: Some(base.id), part: Part::Room, cell: [0, -1, 1], side: 0, frame: base.frame, alone: None, ok: Ok(()) };
    let (mut ids, mut bases) = (world.ids.clone(), world.crafts.bases.clone());
    build::place(&mut bases, &ghost, &mut ids, &world.tuning.base);
    (world.crafts.bases, world.ids) = (bases, ids);
    world.tick = (abyss::surface::DAY as f32 * 0.8) as u32;
    let z = world.crew.get(1).pos.z;
    let two = Input { member: 2, ..Input::NONE };
    let mut lights = Vec::new();
    let mut open = Vec::new();
    for part in 0..70 {
        let friend = vec3(0.0, if part < 50 { 14.0 } else { -14.0 }, z);
        world.step_players(&[Input::NONE, two, Input::AWAY, Input::AWAY], &mut Vec::new());
        for (member, at, look) in [(1, vec3(4.0, -56.0, z), -FRAC_PI_2 - 0.3), (2, friend, -FRAC_PI_2)] {
            let diver = world.crew.get_mut(member);
            (diver.at, diver.pos, diver.vel) = (At::Deck { craft: hull }, at, Vec3::ZERO);
            (diver.heading, diver.tilt) = (base.frame.heading + look, -0.05);
        }
        if part < 44 {
            continue;
        }
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        let frame = rasterize_at(&list, &assets, World::CANVAS_SIZE, Overlay::Off);
        let mut sum = 0.0;
        for (x, y) in (60..260).step_by(4).flat_map(|y| (200..440).step_by(4).map(move |x| (x, y))) {
            let color = frame.pixel(x, y);
            sum += f32::from(color.r) + f32::from(color.g) + f32::from(color.b);
        }
        lights.push(sum / 9000.0);
        open.push(world.room_doors(hull));
    }
    let opens = open[0].iter().zip(&open[open.len() - 1]).any(|(was, now)| *was == 0.0 && *now > 0.9);
    assert!(opens, "the door opens: {open:?}");
    for pair in lights.windows(2) {
        assert!((pair[0] - pair[1]).abs() < 2.0, "{lights:?}");
    }
}
