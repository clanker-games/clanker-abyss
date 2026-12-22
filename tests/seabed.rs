//! The seabed: its zones and places, its rim, its tunnels, what stands on it
//! and what it stops.

use abyss::seabed::{
    BASE_LEVEL, BASE_SITE, BLUE_HOLE, CAY, CEILING, CELL, CELLS, LAND, LANE, MARGIN, Ore,
    START_BOAT, Stands, WRECK, Zone, all_spots, blocked, corner_height, floor_height, in_cave,
    in_rock, roof, solid, spots_near,
};
use abyss::wreck::in_hold;
use engine::prelude::*;

fn depth(at: Vec2) -> f32 {
    -floor_height(at.x, at.y)
}

#[test]
fn every_zone_has_a_fair_part_of_the_sea() {
    let mut squares = [0; Zone::ALL.len()];
    let side = 64;
    for y in 0..LAND as i32 / side {
        for x in 0..LAND as i32 / side {
            let at = vec2((x * side + 32) as f32, (y * side + 32) as f32);
            squares[Zone::at(at).index()] += 1;
        }
    }
    println!("squares of 64 a zone: {squares:?}");
    for zone in Zone::ALL {
        let least = if zone == Zone::BlueHole { 8 } else { 180 };
        assert!(squares[zone.index()] >= least, "{zone:?} has {}", squares[zone.index()]);
    }
}

#[test]
fn the_named_places_are_where_and_how_deep_they_say() {
    for (name, at, zone, from, to) in [
        ("the boat", START_BOAT.ground(), Zone::Reef, 40.0, 60.0),
        ("the base site", BASE_SITE.ground(), Zone::Flats, 111.0, 113.0),
        ("the blue hole", BLUE_HOLE, Zone::BlueHole, 290.0, 350.0),
        ("the wreck", WRECK, Zone::Graveyard, 240.0, 248.0),
        ("the hollows' door", vec2(4230.0, 3190.0), Zone::Hollows, 280.0, 360.0),
        ("the vents", vec2(1430.0, 1930.0), Zone::Vents, 450.0, 660.0),
        ("the trench", vec2(3072.0, 700.0), Zone::Trench, 900.0, 1100.0),
    ] {
        assert_eq!(Zone::at(at), zone, "{name}");
        let depth = depth(at);
        assert!((from..to).contains(&depth), "{name} is {depth} deep");
    }
    assert!(floor_height(CAY.x, CAY.y) > 3.0, "the cay stands out of the water");
}

#[test]
fn the_reef_round_the_boat_is_shallow_enough_to_free_dive_and_falls_off_in_sight() {
    let mut shallow = 0;
    let mut all = 0;
    let mut deepest: f32 = 0.0;
    for y in -12..=12 {
        for x in -12..=12 {
            let at = START_BOAT.ground() + vec2(x as f32 * 25.0, y as f32 * 25.0);
            all += 1;
            shallow += i32::from(depth(at) < 64.0);
        }
    }
    for way in 0..16 {
        let at = START_BOAT.ground() + Vec2::from_angle(way as f32 * (std::f32::consts::TAU / 16.0)) * 900.0;
        deepest = deepest.max(depth(at));
    }
    assert!(shallow * 100 >= all * 95, "{shallow} of {all} places within 300 units");
    assert!(deepest > 90.0, "the reef never falls off: {deepest}");
    // The water under the boat is clear of coral heads.
    for y in -8..=8 {
        for x in -8..=8 {
            let at = START_BOAT.ground() + vec2(x as f32 * 10.0, y as f32 * 10.0);
            assert!(depth(at) > 34.0, "{} deep at ({x}, {y})", depth(at));
        }
    }
}

#[test]
fn the_base_site_is_level() {
    for y in -20..=20 {
        for x in -20..=20 {
            let off = vec2(x as f32, y as f32) * (BASE_LEVEL / 20.0);
            if off.length() < BASE_LEVEL - CELL as f32 {
                let at = BASE_SITE.ground() + off;
                assert_eq!(floor_height(at.x, at.y), BASE_SITE.z, "at ({}, {})", at.x, at.y);
            }
        }
    }
}

#[test]
fn a_ball_the_size_of_the_large_sub_s_beam_goes_down_the_lane_to_the_trench() {
    for pair in LANE.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|(x, y, depth)| vec3(x, y, 55.0 - depth));
        let steps = ((b - a).length() / 20.0) as i32;
        for step in 0..=steps {
            let at = a + (b - a) * (step as f32 / steps as f32);
            // Not deeper than it must be, and clear of rocks each side.
            for aside in [-90.0, 0.0, 90.0] {
                let at = at + vec3(aside, 0.0, 0.0);
                let floor = floor_height(at.x, at.y);
                assert!(at.z - floor >= 40.0, "{} over the floor at ({}, {})", at.z - floor, at.x, at.y);
                assert!(!in_rock(at, 40.0), "a rock at ({}, {})", at.x, at.y);
                assert!(roof(at.x, at.y).is_none(), "a roof at ({}, {})", at.x, at.y);
            }
        }
    }
}

#[test]
fn the_floor_under_a_place_is_the_corners_heights_at_the_corners() {
    for (i, j) in [(30, 30), (192, 272), (165, 280), (280, 160), (90, 120), (380, 9)] {
        let height = floor_height((i * CELL) as f32, (j * CELL) as f32);
        assert_eq!(height, corner_height(i, j) as f32, "corner {i},{j}");
    }
}

#[test]
fn the_rim_rises_past_the_surface_all_round_so_nothing_swims_out() {
    for k in 0..=CELLS {
        for (i, j) in [(0, k), (CELLS, k), (k, 0), (k, CELLS)] {
            assert!(corner_height(i, j) > 0, "the edge at {i},{j}");
        }
    }
    for k in 1..CELLS {
        let along = (k * CELL) as f32;
        for at in [
            vec3(MARGIN - 1.0, along, CEILING - 1.0),
            vec3(LAND - MARGIN + 1.0, along, CEILING - 1.0),
            vec3(along, MARGIN - 1.0, CEILING - 1.0),
            vec3(along, LAND - MARGIN + 1.0, CEILING - 1.0),
        ] {
            assert!(blocked(at, 8.0), "open water at ({}, {}) past the margin", at.x, at.y);
        }
    }
}

/// The hollows from their south door through the great hall to the west door,
/// and the throat from the blue hole to the wall: (x, y).
const WALKS: [&[(f32, f32)]; 2] = [
    &[
        (4230.0, 3190.0),
        (4290.0, 2960.0),
        (4400.0, 2760.0),
        (4430.0, 2530.0),
        (4200.0, 2440.0),
        (4010.0, 2470.0),
        (3800.0, 2400.0),
        (3600.0, 2380.0),
    ],
    &[
        (2640.0, 4470.0),
        (2600.0, 4290.0),
        (2470.0, 4060.0),
        (2520.0, 3800.0),
        (2430.0, 3560.0),
        (2400.0, 3300.0),
        (2380.0, 3050.0),
    ],
];

#[test]
fn the_tunnels_are_open_from_end_to_end_and_roofed_between() {
    for walk in WALKS {
        let mut roofed = 0;
        for pair in walk.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, y)| vec2(x, y));
            for step in 0..=20 {
                let at = a + (b - a) * (step as f32 / 20.0);
                let at = at.at_height(floor_height(at.x, at.y) + 20.0);
                let fits = floor_height(at.x, at.y) + 14.0 < at.z
                    && roof(at.x, at.y).is_none_or(|(under, _)| at.z + 14.0 < under);
                assert!(fits, "no room at ({}, {})", at.x, at.y);
                roofed += i32::from(in_cave(at));
            }
        }
        assert!(roofed > 40, "{roofed} places under a roof");
    }
}

#[test]
fn a_tunnel_s_roof_stops_a_ball_from_below_and_from_above() {
    let at = vec2(4430.0, 2530.0);
    let (under, top) = roof(at.x, at.y).expect("the great hall has a roof");
    assert!(!solid(at.at_height(under - 12.0), 8.0));
    assert!(solid(at.at_height(under - 6.0), 8.0));
    assert!(solid(at.at_height(top + 6.0), 8.0));
    assert!(!solid(at.at_height(top + 12.0), 8.0) || in_rock(at.at_height(top + 12.0), 8.0));
}

#[test]
fn the_surface_stops_a_sub_and_not_a_diver() {
    let at = START_BOAT + vec3(0.0, 0.0, -1.0);
    assert!(blocked(at, 3.0));
    assert!(!solid(at, 3.0));
}

#[test]
fn the_boat_lies_in_open_water() {
    for (x, y) in [(0.0, 0.0), (90.0, 0.0), (-90.0, 0.0), (0.0, 90.0), (0.0, -90.0)] {
        let at = START_BOAT + vec3(x, y, -20.0);
        assert!(!blocked(at, 8.0), "the water at ({}, {}) is not open", at.x, at.y);
    }
}

#[test]
fn every_spot_stands_on_the_ground_under_the_water_with_the_ore_of_its_zone() {
    let mut nodes = [0; Ore::ALL.len()];
    for spot in all_spots() {
        let pos = spot.pos();
        assert!(pos.z < -10.0, "a {:?} at ({}, {}) stands at {}", spot.stands, spot.x, spot.y, pos.z);
        let floor = floor_height(pos.x, pos.y);
        let top = roof(pos.x, pos.y).map(|(_, top)| top);
        let held = in_hold(pos + vec3(0.0, 0.0, 2.0));
        assert!(pos.z == floor || Some(pos.z) == top || held, "a {:?} hangs", spot.stands);
        if let Some(ore) = spot.stands.gives() {
            nodes[ore.index()] += 1;
        }
    }
    println!("{} spots, nodes {nodes:?}", all_spots().len());
    assert!(nodes.iter().all(|&count| count >= 40), "nodes of each ore: {nodes:?}");
}

#[test]
fn the_spots_near_a_place_are_those_of_all_within_its_reach() {
    for at in [vec2(3072.0, 4352.0), vec2(100.0, 90.0), vec2(6000.0, 3000.0)] {
        let mut near: Vec<u32> = spots_near(at, 200.0).map(|(id, _)| id).collect();
        near.sort_unstable();
        let all: Vec<u32> = (all_spots().iter().enumerate())
            .filter(|(_, s)| (s.x as f32 - at.x).abs() <= 200.0 && (s.y as f32 - at.y).abs() <= 200.0)
            .map(|(id, _)| id as u32)
            .collect();
        assert_eq!(near, all);
    }
}

#[test]
fn a_rock_stops_a_ball_and_kelp_does_not() {
    let rock = (all_spots().iter())
        .find(|spot| spot.stands == Stands::RockA)
        .expect("a rock");
    assert!(blocked(rock.pos() + vec3(0.0, 0.0, 9.0), 8.0));
    let kelp = (all_spots().iter())
        .find(|spot| spot.stands == Stands::Kelp && !in_rock(spot.pos() + vec3(0.0, 0.0, 12.0), 8.0))
        .expect("kelp");
    assert!(!blocked(kelp.pos() + vec3(0.0, 0.0, 12.0), 8.0));
}

#[test]
fn the_layers_and_the_cut_corners_lie_on_the_floor() {
    let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
    let mut seen = 0;
    for mesh in assets.meshes() {
        // Its cells a side.
        let (name, size) = match mesh.name().split_once('_') {
            Some(("trim", rest)) => (rest, 6),
            Some(("layer", rest)) => (rest, 6),
            _ => continue,
        };
        let (column, row) = name.split_once('_').expect("a column and a row");
        let [x, y] = [column, row].map(|n| n.parse::<i32>().expect("a number") * size * CELL);
        let origin = vec2(x as f32, y as f32).at_height(floor_height(x as f32, y as f32));
        for facet in mesh.triangles() {
            // The middle of each: a corner may reach over the edge of a cell.
            let middle = facet.corners.iter().fold(origin, |sum, &index| {
                let corner = &mesh.corners()[index];
                sum + vec3(corner.x, corner.y, corner.height) * (1.0 / 3.0)
            });
            let floor = floor_height(middle.x, middle.y);
            // Square to the ground there, since a cliff falls far in a little.
            let falls = vec2(
                floor_height(middle.x + 0.1, middle.y) - floor,
                floor_height(middle.x, middle.y + 0.1) - floor,
            ) * 10.0;
            let over = (middle.z - floor) / (1.0 + falls.dot(falls)).sqrt();
            assert!(over > 0.0 && over < 1.0, "{}: {middle:?} is {over} over the floor", mesh.name());
            seen += 1;
        }
    }
    println!("{seen} triangles");
    assert!(seen > 20_000);
}

/// Whether the edge between two cells side by side, `level` or upright, runs
/// straight on past both its ends, on ground no cliff and away from the rim.
fn ruled(land: &engine::assets::Land, i: i32, j: i32, level: bool) -> bool {
    let two = |n: i32| {
        let cells = if level { [(i + n, j - 1), (i + n, j)] } else { [(i - 1, j + n), (i, j + n)] };
        cells.map(|(i, j)| land.key(i as u32, j as u32))
    };
    let here = two(0);
    let flat = |(i, j): (i32, i32)| {
        let heights = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| floor_height(((i + a) * CELL) as f32, ((j + b) * CELL) as f32));
        let (low, high) = heights.iter().fold((f32::MAX, f32::MIN), |(low, high), &z| (low.min(z), high.max(z)));
        high - low <= 15.0
    };
    let sides = if level { [(i, j - 1), (i, j)] } else { [(i - 1, j), (i, j)] };
    here[0] != here[1] && (-3..=3).all(|n| two(n) == here) && sides.into_iter().all(flat)
}

#[test]
fn a_long_edge_of_a_patch_winds_and_is_not_ruled_along_the_grid() {
    let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
    let land = assets.land("sea").expect("the floor");
    // The cells with a color laid on a part of them.
    let mut laid = std::collections::BTreeSet::new();
    for mesh in assets.meshes() {
        let Some((column, row)) = mesh.name().strip_prefix("trim_").and_then(|rest| rest.split_once('_')) else {
            continue;
        };
        let [x, y] = [column, row].map(|n| (n.parse::<i32>().expect("a number") * 6 * CELL) as f32);
        for facet in mesh.triangles() {
            let middle = (facet.corners.iter()).fold(vec2(x, y), |sum, &index| {
                let corner = &mesh.corners()[index];
                sum + vec2(corner.x, corner.y) * (1.0 / 3.0)
            });
            laid.insert(((middle.x / CELL as f32) as i32, (middle.y / CELL as f32) as i32));
        }
    }
    let (mut long, mut wound) = (0, 0);
    let rim = (MARGIN / CELL as f32) as i32 + 30;
    for (i, j) in (rim..CELLS - rim).flat_map(|j| (rim..CELLS - rim).map(move |i| (i, j))) {
        for level in [true, false] {
            if ruled(land, i, j, level) {
                long += 1;
                let beyond = if level { (i, j - 1) } else { (i - 1, j) };
                wound += i32::from(laid.contains(&(i, j)) || laid.contains(&beyond));
            }
        }
    }
    println!("{wound} of {long} wind");
    assert!(long > 100 && wound * 10 >= long * 7, "{wound} of {long} wind");
}

#[test]
fn the_edges_of_patches_are_cut_as_far_as_they_can_be_told_from_the_murk() {
    for start in ["ore", "slope", "trench", "deep"] {
        let world = abyss::World::new(1, abyss::Tuning { start: start.into(), ..abyss::Tuning::default() });
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        let (eye, haze) = (list.commands().iter())
            .find_map(|command| match &command.op {
                Op::Scene { camera, mood, .. } => Some((camera.from, mood.haze.expect("a murk"))),
                _ => None,
            })
            .expect("a scene");
        let reach = haze.full.min(480.0) * 0.8;
        let drawn: Vec<&str> = (list.tagged("trim"))
            .filter_map(|command| match command.op {
                Op::Solid { name, .. } => Some(name),
                _ => None,
            })
            .collect();
        let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
        let side = (6 * CELL) as f32;
        for mesh in assets.meshes() {
            let Some((column, row)) = mesh.name().strip_prefix("trim_").and_then(|rest| rest.split_once('_')) else {
                continue;
            };
            let [x, y] = [column, row].map(|n| (n.parse::<i32>().expect("a number") as f32 + 0.5) * side);
            let near = (vec2(x, y) - eye.ground()).length() < reach;
            assert!(!near || drawn.contains(&mesh.name()), "{start}: {} is left out", mesh.name());
        }
    }
}

#[test]
fn a_speck_is_never_more_than_a_mote() {
    let world = abyss::World::new(1, abyss::Tuning { start: "trench".into(), ..abyss::Tuning::default() });
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let eye = (list.commands().iter())
        .find_map(|command| match &command.op {
            Op::Scene { camera, .. } => Some(camera.from),
            _ => None,
        })
        .expect("a scene");
    let mut specks = 0;
    for command in list.tagged("speck") {
        let Op::Solid { pos, scale, .. } = command.op else {
            panic!("a speck is a solid");
        };
        // Its half width as the eye sees it: a hundredth is ten pixels of 1,080.
        assert!(scale / (pos - eye).length() < 0.01);
        specks += 1;
    }
    assert!(specks > 20, "{specks} specks show the sub moving");
}
