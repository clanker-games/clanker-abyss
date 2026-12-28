//! What an eye in rooms sees: whatever a straight line reaches through the
//! windows, the open doors and the pools is drawn, and most of the rest is
//! left out.

use std::f32::consts::PI;

use abyss::base::draw::with_rooms;
use abyss::craft::deck::{DIVER_EYE, DOOR_HIGH, DOOR_WIDE, Through, is_shut};
use abyss::craft::interior::{HERE, Inside, Side, Skin, WELL, What};
use abyss::craft::sight::Cone;
use abyss::craft::{CraftKind, grampus};
use abyss::{Tuning, World};
use engine::prelude::*;

fn started(start: &str) -> World {
    World::new(1, Tuning { start: start.into(), ..Tuning::default() })
}

/// Where a line from an eye comes to: into the sea, or to a wall in a room.
enum Ends {
    Sea,
    Wall,
}

/// Follow a line from an eye in the rooms, a quarter unit at a time, by the
/// holes there are in the walls. It knows nothing of [`Cone`].
fn follow(inside: &Inside, eye: Vec3, way: Vec3) -> Ends {
    let deck = inside.deck;
    let mut last = eye;
    for step in 1..2000 {
        let at = eye + way * (step as f32 * 0.25);
        if deck.rooms.iter().any(|room| room.holds(at)) {
            last = at;
            continue;
        }
        let mut in_door = false;
        for (index, door) in deck.doors.iter().enumerate() {
            let off = at.ground() - door.at;
            let (through, aside) = match door.through {
                Through::X => (off.x, off.y),
                Through::Y => (off.y, off.x),
            };
            let up = at.z - deck.rooms[door.rooms.0].floor;
            if through.abs() > door.thick || !(0.0..=DOOR_HIGH).contains(&up) {
                continue;
            }
            if is_shut(inside.shut, index) && through.abs() < 0.8 {
                return Ends::Wall;
            }
            if aside.abs() <= DOOR_WIDE / 2.0 {
                in_door = true;
            } else if door.thick > 3.0 && through.abs() < door.thick - 2.0 && (7.0..=15.0).contains(&up) && aside.abs() < DOOR_WIDE / 2.0 + 1.0 {
                return Ends::Sea;
            }
        }
        if in_door {
            last = at;
            continue;
        }
        // By the well of a ladder, whose grating one sees through.
        let in_well = deck.ladders.iter().any(|ladder| {
            let (foot, head) = (&deck.rooms[ladder.rooms.0], &deck.rooms[ladder.rooms.1]);
            let (off, ((x0, x1), (y0, y1))) = (at.ground() - ladder.at, WELL);
            at.z > foot.floor && at.z < head.floor + 1.0 && off.x > x0 && off.x < x1 && off.y > y0 && off.y < y1
        });
        if in_well {
            continue;
        }
        // Out of the room it was in last: through a window, or not.
        let Some(room) = deck.room_at(last) else { return Ends::Wall };
        let window = inside.windows.iter().any(|window| {
            let walls = &deck.rooms[room];
            let (out, along) = match window.side {
                Side::Fore => (at.x > walls.x.1, at.y),
                Side::Aft => (at.x < walls.x.0, at.y),
                Side::Left => (at.y < walls.y.0, at.x),
                Side::Right => (at.y > walls.y.1, at.x),
            };
            window.room == room && out && along > window.along.0 && along < window.along.1 && at.z > window.z.0 && at.z < window.z.1
        });
        let pool = deck.stands.iter().zip(inside.whats).any(|(stand, what)| {
            let floor = deck.rooms[room].floor;
            // Where the line meets the floor: a room's air goes a little under.
            let on = eye + way * ((floor - eye.z) / way.z);
            *what == What::Pool && stand.room == room && at.z < floor
                && on.x > stand.x.0 && on.x < stand.x.1 && on.y > stand.y.0 && on.y < stand.y.1
        });
        return if window || pool { Ends::Sea } else { Ends::Wall };
    }
    Ends::Wall
}

/// Look every way from many places in the rooms. Gives how many looks came to
/// the sea, and of a hundred far places how many are drawn.
fn look_about(inside: &Inside, seed: u64) -> (u32, u32) {
    let mut rng = Rng::new(seed);
    let mut between = |low: f32, high: f32| rng.range_f32(low, high);
    let (mut out, mut drawn, mut of) = (0, 0, 0);
    for room in inside.deck.rooms {
        for _ in 0..12 {
            let feet = vec3(between(room.x.0 + 3.0, room.x.1 - 3.0), between(room.y.0 + 3.0, room.y.1 - 3.0), room.floor);
            let eye = feet + vec3(0.0, 0.0, DIVER_EYE);
            let sight = inside.sight(eye);
            for _ in 0..200 {
                let (sin, cos) = trig::sin_cos(between(-PI, PI));
                let rise = between(-0.9, 0.9);
                let way = vec3(cos, sin, rise) * (1.0 / (1.0 + rise * rise).sqrt());
                let far = eye + way * 400.0;
                of += 1;
                drawn += u32::from(sight.sees(far, 0.0));
                if let Ends::Sea = follow(inside, eye, way) {
                    out += 1;
                    assert!(sight.sees(far, 0.0), "from {eye:?} to {far:?} in {}", room.title);
                    assert!(inside.sees_out(eye));
                }
            }
        }
    }
    (out, drawn * 100 / of)
}

#[test]
fn all_that_the_large_subs_windows_show_is_drawn() {
    let deck = grampus::deck(true);
    let world = started("grampus");
    let craft = (world.crafts.list.iter()).find(|craft| craft.kind == CraftKind::Grampus).expect("a large sub");
    let water = vec![0.0; deck.rooms.len()];
    let grey = Color::rgb(90, 90, 90);
    let skin = Skin { wall: grey, floor: grey, steel: grey, dark: grey, trim: grey, lamp: grey, screen: grey };
    for shut in [0, 1 << 1 | 1 << 4] {
        let inside = Inside {
            frame: craft.frame(),
            deck: &deck,
            windows: &grampus::WINDOWS,
            whats: grampus::whats(&craft.fits),
            water: &water,
            shut,
            doors: &[],
            lids: &[],
            wheel: Vec2::ZERO,
            lit: true,
            skin,
            tag: 1,
            tick: 0,
            ways: HERE,
        };
        let (out, drawn) = look_about(&inside, 7);
        println!("{out} looks to the sea, {drawn} of 100 drawn");
        assert!(out > 500, "{out}");
        assert!(drawn < 40, "{drawn} of 100");
    }
}

#[test]
fn all_that_a_bases_windows_and_passages_show_is_drawn() {
    // In one with a shaft, out of the windows of the floors over and under it too.
    for start in ["base", "shaft"] {
        let world = started(start);
        let (out, drawn) = with_rooms(&world.crafts.bases[0], 0, &[], |inside| look_about(inside, 8));
        println!("{start}: {out} looks to the sea, {drawn} of 100 drawn");
        assert!(out > 500, "{out}");
        assert!(drawn < 60, "{drawn} of 100");
    }
}

#[test]
fn a_cone_is_what_lies_behind_its_opening() {
    // A window 10 wide and 6 high, 20 ahead.
    let cone = Cone::new(Vec3::ZERO, vec3(20.0, 0.0, 0.0), (vec3(0.0, 5.0, 0.0), vec3(0.0, 0.0, 3.0)));
    assert!(cone.sees(vec3(200.0, 45.0, 0.0), 0.0));
    assert!(!cone.sees(vec3(200.0, 70.0, 0.0), 0.0));
    assert!(cone.sees(vec3(200.0, 70.0, 0.0), 30.0));
    assert!(!cone.sees(vec3(200.0, 0.0, 50.0), 0.0));
    assert!(!cone.sees(vec3(-200.0, 0.0, 0.0), 1.0), "behind the eye");
    assert!(cone.sees_box(vec3(100.0, 0.0, -90.0), vec3(110.0, 2.0, 90.0)));
    assert!(!cone.sees_box(vec3(100.0, 60.0, -90.0), vec3(110.0, 62.0, 90.0)));
    // Right in it, all behind it may show.
    let near = Cone::new(vec3(19.0, 0.0, 0.0), vec3(20.0, 0.0, 0.0), (vec3(0.0, 5.0, 0.0), vec3(0.0, 0.0, 3.0)));
    assert!(near.sees(vec3(40.0, 400.0, 0.0), 0.0));
}
