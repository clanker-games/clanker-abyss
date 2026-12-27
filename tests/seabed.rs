//! The seabed: its zones and places, its rim, its tunnels, what stands on it
//! and what it stops.

use abyss::crew::At;
use abyss::dens::dens;
use abyss::seabed::{
    BARGES, BASE_LEVEL, BASE_SITE, BLUE_HOLE, CAY, CEILING, CELL, COLUMNS, EAST, EAST_SITE, ATOLL, LIGHT_ISLE, ROWS, SOUTH, LANE, MARGIN, Ore,
    LANE_HALF, START_BOAT, Stands, WRECK, Zone, all_spots, blocked, corner_height, floor_height, floor_under,
    from_lane, in_cave, in_rock, roof, solid, spots_near,
};
use abyss::water::{Cone, Hidden};
use abyss::wreck::in_hold;
use abyss::{CANVAS_SIZE, Tuning, World, pieces};
use engine::prelude::*;

fn depth(at: Vec2) -> f32 {
    -floor_height(at.x, at.y)
}

#[test]
fn every_zone_has_a_fair_part_of_the_sea() {
    let mut squares = [0; Zone::ALL.len()];
    let side = 64;
    for y in 0..SOUTH as i32 / side {
        for x in 0..EAST as i32 / side {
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
        ("the atoll's lagoon", ATOLL, Zone::Lantern, 34.0, 60.0),
        ("the east's base site", EAST_SITE.ground(), Zone::Flats, 119.0, 121.0),
        ("the barges", BARGES, Zone::Graveyard, 225.0, 245.0),
        ("the galleries' door", vec2(7830.0, 2660.0), Zone::Hollows, 280.0, 360.0),
    ] {
        assert_eq!(Zone::at(at), zone, "{name}");
        let depth = depth(at);
        assert!((from..to).contains(&depth), "{name} is {depth} deep");
    }
    for (name, isle) in [("the cay", CAY), ("the light's isle", LIGHT_ISLE)] {
        assert!(floor_height(isle.x, isle.y) > 3.0, "{name} stands out of the water");
    }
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
fn the_base_sites_are_level() {
    for (site, y) in [BASE_SITE, EAST_SITE].into_iter().flat_map(|site| (-20..=20).map(move |y| (site, y))) {
        for x in -20..=20 {
            let off = vec2(x as f32, y as f32) * (BASE_LEVEL / 20.0);
            if off.length() < BASE_LEVEL - CELL as f32 {
                let at = site.ground() + off;
                assert_eq!(floor_height(at.x, at.y), site.z, "at ({}, {})", at.x, at.y);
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
    let down = (0..=ROWS).flat_map(|k| [(0, k), (COLUMNS, k)]);
    for (i, j) in down.chain((0..=COLUMNS).flat_map(|k| [(k, 0), (k, ROWS)])) {
        assert!(corner_height(i, j) > 0, "the edge at {i},{j}");
    }
    for k in 1..COLUMNS {
        let along = (k * CELL) as f32;
        for at in [
            vec3(MARGIN - 1.0, along.min(SOUTH), CEILING - 1.0),
            vec3(EAST - MARGIN + 1.0, along.min(SOUTH), CEILING - 1.0),
            vec3(along, MARGIN - 1.0, CEILING - 1.0),
            vec3(along, SOUTH - MARGIN + 1.0, CEILING - 1.0),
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
        let held = match spot.stands {
            // On the top of a rock, which is right under it.
            Stands::FeatherStar => in_rock(pos - vec3(0.0, 0.0, 3.0), 2.0),
            // From the roof of a cave, with room under it to the floor.
            Stands::Droop => roof(pos.x, pos.y).is_some_and(|(under, _)| under == pos.z) && pos.z - 24.0 * spot.scale() > floor + 20.0,
            _ => in_hold(pos + vec3(0.0, 0.0, 2.0)),
        };
        assert!(pos.z == floor || Some(pos.z) == top || held, "a {:?} hangs", spot.stands);
        if let Some(ore) = spot.stands.gives() {
            nodes[ore.index()] += 1;
        }
    }
    println!("{} spots, nodes {nodes:?}", all_spots().len());
    assert!(nodes.iter().all(|&count| count >= 40), "nodes of each ore: {nodes:?}");
}

#[test]
fn the_spots_and_the_dens_of_v0_8_keep_their_places_in_their_lists() {
    // The sea grew after v0.8: what it had then lies first, each where it lay, though
    // the ground under a few has sunk where the old rim was opened.
    let sum_of = |lines: &mut dyn Iterator<Item = String>| {
        lines.flat_map(|line| line.into_bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |sum, byte| (sum ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3))
    };
    let mut spots = all_spots()[..11_664].iter().map(|spot| format!("{} {} {:?} {}\n", spot.x, spot.y, spot.stands, spot.turn));
    assert_eq!(sum_of(&mut spots), 0xbfa8_369d_5d1d_7774, "a new spot goes at the end, src/seabed.rs");
    let mut dens = dens()[..396].iter().map(|den| format!("{:?} {:.1} {:.1} {:.1} {}\n", den.kind, den.home.x, den.home.y, den.home.z, den.count));
    assert_eq!(sum_of(&mut dens), 0x7eb6_1adc_e16d_96a3, "a new den goes at the end, src/dens.rs");
}

#[test]
fn the_new_ores_lie_in_their_own_depths_and_scrap_in_the_deep() {
    let near = |ore: Ore, low: f32, high: f32| {
        let depths: Vec<f32> = (all_spots().iter())
            .filter(|spot| spot.stands == Stands::Node(ore))
            .map(|spot| -spot.z)
            .collect();
        assert!(depths.iter().all(|depth| (low..high).contains(depth)), "{ore:?} at {depths:?}");
        depths.len()
    };
    // In units, 8 to a metre: garnet for a crew with no suit or the first, jade
    // where cobalt is.
    assert!(near(Ore::Garnet, 10.0, 200.0) >= 100);
    assert!(near(Ore::Jade, 160.0, 660.0) >= 100);
    let hulks: Vec<_> = all_spots().iter().filter(|spot| spot.stands == Stands::Hulk).collect();
    for zone in [Zone::Wall, Zone::Vents, Zone::Trench] {
        let count = hulks.iter().filter(|spot| Zone::at(spot.pos().ground()) == zone).count();
        assert!(count >= 8, "{count} hulks in {zone:?}");
    }
    assert!(hulks.iter().all(|spot| spot.z < -290.0));
}

#[test]
fn the_blue_hole_has_jade_and_growth_on_its_floor_and_up_its_walls() {
    let there: Vec<_> = (all_spots()[6669..].iter()).filter(|spot| Zone::at(spot.pos().ground()) == Zone::BlueHole).collect();
    assert!(there.iter().any(|spot| spot.stands == Stands::Node(Ore::Jade)));
    let deep = there.iter().filter(|spot| spot.stands.folds() && spot.z < -290.0).count();
    let walls = there.iter().filter(|spot| spot.stands == Stands::Gorgon && (-280.0..-60.0).contains(&spot.z)).count();
    assert!(deep >= 12 && walls >= 12, "{deep} on the floor and {walls} up the walls");
}

#[test]
fn the_gardens_keep_out_of_the_lane_and_stop_nobody() {
    let grown = &all_spots()[6669..];
    let mut kinds = std::collections::BTreeMap::new();
    for spot in grown {
        let at = spot.pos().ground();
        // A star sits on a rock that was there before.
        if spot.stands != Stands::FeatherStar {
            assert!(from_lane(at) >= LANE_HALF, "a {:?} at ({}, {}) in the lane", spot.stands, spot.x, spot.y);
        }
        assert!(spot.stands.drum().is_none() || !spot.stands.folds());
        *kinds.entry(format!("{:?}", spot.stands)).or_insert(0) += 1;
    }
    println!("{kinds:?}");
    for kind in ["SeaPen", "Gorgon", "GlassSponge", "BlackCoral", "TubeAnemone", "FeatherStar"] {
        assert!(kinds[kind] >= 200, "{} of {kind}", kinds[kind]);
    }
    assert!(kinds["Droop"] >= 50 && kinds["Net"] >= 10);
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

/// The column and the row of the piece of the trim a solid is of: what does not
/// go into one, of 256 corners, is in `trim2_COLUMN_ROW` and so on.
fn trim_piece(name: &str) -> Option<(&str, &str)> {
    let (kind, rest) = name.split_once('_')?;
    kind.starts_with("trim").then(|| rest.split_once('_'))?
}

#[test]
fn the_layers_and_the_cut_corners_lie_on_the_floor() {
    let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
    let mut seen = 0;
    for mesh in assets.meshes() {
        // Its cells a side.
        let (name, size) = match mesh.name().split_once('_') {
            Some((kind, rest)) if kind.starts_with("trim") || kind.starts_with("layer") => (rest, 6),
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

/// What is laid on the open floor must end at its triangle's edges and share all
/// its corners with what is laid beside it. A corner a little way over the edge
/// is off the ground there, and is seen from close by as a second line along
/// it; one that is not shared leaves a crack with other ground in it.
#[test]
fn what_is_laid_on_the_floor_keeps_to_its_triangle_and_shares_its_corners() {
    let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
    let ground = abyss::ground::Ground::new();
    // In tenths of a unit, as they are written, so all of it is exact.
    let side = CELL * 10;
    type Place = [i32; 2];
    let mut faces: Vec<[Place; 3]> = Vec::new();
    for mesh in assets.meshes() {
        let Some((column, row)) = trim_piece(mesh.name()) else {
            continue;
        };
        let [x, y] = [column, row].map(|n| n.parse::<i32>().expect("a number") * 6 * side);
        faces.extend(mesh.triangles().iter().map(|facet| {
            facet.corners.map(|index| {
                let corner = &mesh.corners()[index];
                [x + (corner.x * 10.0).round() as i32, y + (corner.y * 10.0).round() as i32]
            })
        }));
    }
    let cell_of = |face: &[Place; 3]| {
        [0, 1].map(|n| (face.iter().map(|at| at[n]).sum::<i32>()).div_euclid(3 * side))
    };
    // Where a tunnel or the shore cuts the land, corners are cut the old way.
    faces.retain(|face| {
        let [i, j] = cell_of(face);
        !ground.apart(i, j)
    });
    let mut on_edge: std::collections::BTreeMap<(Place, Place), std::collections::BTreeSet<Place>> = Default::default();
    let mut sides: Vec<((Place, Place), Place, Place)> = Vec::new();
    for face in &faces {
        let [i, j] = cell_of(face);
        let local = face.map(|[x, y]| [x - i * side, y - j * side]);
        let within = local.iter().all(|&[x, y]| (0..=side).contains(&x) && (0..=side).contains(&y));
        let one_half = local.iter().all(|[x, y]| x >= y) || local.iter().all(|[x, y]| x <= y);
        assert!(within && one_half, "a face in cell {i},{j} reaches out of its triangle: {local:?} tenths");
        let [low, high] = [[i * side, j * side], [(i + 1) * side, (j + 1) * side]];
        let edges = [
            (low, [high[0], low[1]]),
            ([low[0], high[1]], high),
            (low, [low[0], high[1]]),
            ([high[0], low[1]], high),
            (low, high),
        ];
        for edge in edges {
            let on = |at: Place| {
                let to = |p: Place| [p[0] - edge.0[0], p[1] - edge.0[1]];
                let ([ax, ay], [bx, by]) = (to(edge.1), to(at));
                ax * by == ay * bx
            };
            for n in 0..3 {
                let (a, b) = (face[n], face[(n + 1) % 3]);
                if on(a) && on(b) {
                    on_edge.entry(edge).or_default().extend([a, b]);
                    sides.push((edge, a.min(b), a.max(b)));
                }
            }
        }
    }
    // Not on a side under a unit long, where a face of no width is left out.
    let long = |a: Place, b: Place| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) >= 10;
    let torn: Vec<_> = (sides.iter())
        .filter(|(_, a, b)| long(*a, *b))
        .filter_map(|(edge, a, b)| on_edge[edge].iter().find(|&at| a < at && at < b).map(|at| (at, a, b)))
        .collect();
    assert!(torn.is_empty(), "{} corners are on one side only, in tenths: {:?}", torn.len(), &torn[..torn.len().min(5)]);
    println!("{} faces, {} sides on the land's edges", faces.len(), sides.len());
    assert!(faces.len() > 100_000 && sides.len() > 50_000);
}

/// Where a sheet ends on a triangle's edge with nothing laid beyond it, it lies on
/// the land: a hair over it, its dark underside was a line along every ridge.
/// And a line two sheets share is over the land, or the land shows along it.
#[test]
fn a_sheet_lies_on_the_land_where_it_ends_and_nowhere_else() {
    let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
    let ground = abyss::ground::Ground::new();
    let side = CELL * 10;
    // Each side of a face, how far over the land its two ends are, and how many
    // faces have it.
    let mut sides: std::collections::BTreeMap<[[i32; 2]; 2], ([f32; 2], u32)> = Default::default();
    for mesh in assets.meshes() {
        let Some((column, row)) = trim_piece(mesh.name()) else {
            continue;
        };
        let [i, j] = [column, row].map(|n| n.parse::<i32>().expect("a number") * 6);
        let base = ground.corner(i, j).0 as f32;
        for facet in mesh.triangles() {
            let at = facet.corners.map(|index| {
                let corner = &mesh.corners()[index];
                let place = [i * side + (corner.x * 10.0).round() as i32, j * side + (corner.y * 10.0).round() as i32];
                (place, base + corner.height - floor_height(place[0] as f32 * 0.1, place[1] as f32 * 0.1))
            });
            let [ci, cj] = [0, 1].map(|n| at.iter().map(|(place, _)| place[n]).sum::<i32>().div_euclid(3 * side));
            if ground.apart(ci, cj) {
                continue;
            }
            for n in 0..3 {
                let (a, b) = (at[n], at[(n + 1) % 3]);
                let (one, two) = if a.0 < b.0 { (a, b) } else { (b, a) };
                sides.entry([one.0, two.0]).or_insert(([one.1, two.1], 0)).1 += 1;
            }
        }
    }
    // Not of a side under two units long: what is thinner is left out or lies a
    // hair over the land whole.
    let long = |[a, b]: &[[i32; 2]; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) >= 20;
    // By a tunnel the land is cut the old way, with corners over its edges.
    let old = |[a, b]: &[[i32; 2]; 2]| {
        let [i, j] = [0, 1].map(|n| (a[n] + b[n]).div_euclid(2 * side));
        (-1..=1).any(|y| (-1..=1).any(|x| ground.apart((i + x).clamp(0, 383), (j + y).clamp(0, 383))))
    };
    let (mut ends, mut over, mut lines, mut low) = (0, 0, 0, 0);
    for (at, (lifts, count)) in sides.iter().filter(|(at, _)| long(at) && !old(at)) {
        // Within a triangle a sheet may end over the land: that is flat, so
        // nobody sees under it.
        let edge = |[a, b]: &[[i32; 2]; 2]| {
            let [[ax, ay], [bx, by]] = [a, b].map(|at| at.map(|v| v.rem_euclid(side)));
            (a[0] == b[0] && ax == 0) || (a[1] == b[1] && ay == 0) || (ax == ay && bx == by && a[0] - b[0] == a[1] - b[1])
        };
        if *count == 1 && edge(at) {
            ends += 1;
            over += u32::from(lifts.iter().any(|&lift| lift > 0.06));
        } else if *count > 1 {
            lines += 1;
            low += u32::from(lifts.iter().all(|&lift| lift < 0.02));
        }
    }
    println!("{over} of {ends} ends are over the land, {low} of {lines} lines are on it");
    assert!(ends > 10_000 && lines > 100_000);
    assert!(over * 200 < ends, "{over} of {ends} ends are over the land");
    assert!(low * 1000 < lines, "{low} of {lines} lines are on the land");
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
        let Some((column, row)) = trim_piece(mesh.name()) else {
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
    for (i, j) in (rim..ROWS - rim).flat_map(|j| (rim..COLUMNS - rim).map(move |i| (i, j))) {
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
        let (camera, haze) = (list.commands().iter())
            .find_map(|command| match &command.op {
                Op::Scene { camera, mood, .. } => Some((*camera, mood.haze.expect("a murk"))),
                _ => None,
            })
            .expect("a scene");
        let (eye, cone) = (camera.from, Cone::of(&camera).expect("a camera with perspective"));
        let reach = haze.full * 0.9;
        let drawn: Vec<&str> = (list.tagged("trim"))
            .filter_map(|command| match command.op {
                Op::Solid { name, .. } => Some(name),
                _ => None,
            })
            .collect();
        let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
        let side = (6 * CELL) as f32;
        for mesh in assets.meshes() {
            let Some((column, row)) = trim_piece(mesh.name()) else {
                continue;
            };
            let [x, y] = [column, row].map(|n| (n.parse::<i32>().expect("a number") as f32 + 0.5) * side);
            let near = (vec2(x, y) - eye.ground()).length() < reach;
            // What is laid of it, and not all of its square, is before the eye or not.
            let ([a, b, c], [k, l, m]) = mesh.bounds();
            let corner = floor_under(vec2(x, y) - vec2(side, side) * 0.5);
            let near = near && !cone.past(corner + vec3(a + k, b + l, c + m) * 0.5, 0.0);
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

/// What stands on the floor comes out of the murk and not out of clear water: all
/// of it that is nearer than the murk's end is drawn, the reef's small things too.
/// Some once went at a distance of their own, and stood there all at once, more
/// than half as clear as they get, as a diver swam up.
#[test]
fn all_that_stands_on_the_floor_is_drawn_to_the_end_of_the_murk() {
    let mut met = std::collections::BTreeSet::new();
    let mut zones = std::collections::BTreeSet::new();
    let mut far = 0;
    let mut fish: f32 = 0.0;
    // Each place looks another way, since only what is before the eye is drawn.
    for (i, j) in (0..12).flat_map(|j| (0..12).map(move |i| (i, j))) {
        let ground = vec2(450.0 + i as f32 * 476.0, 450.0 + j as f32 * 476.0);
        let eye = vec3(ground.x, ground.y, floor_height(ground.x, ground.y) + 24.0);
        if eye.z > -12.0 || blocked(eye, 6.0) {
            continue;
        }
        let mut world = World::new(1, Tuning { start: "deep".into(), ..Tuning::default() });
        let diver = &mut world.crew.divers[0];
        (diver.at, diver.pos) = (At::Water, eye);
        diver.heading = (i * 5 + j * 3) as f32 * 0.785;
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        let mut murk = d.commands().iter().filter_map(|command| match &command.op {
            Op::Scene { camera, mood, .. } => Some((*camera, mood.haze.expect("murk").full)),
            _ => None,
        });
        let (camera, full) = murk.next_back().expect("a scene");
        let eye = camera.from;
        // An eye in the air sees the floor through the waves, to an end of its own.
        if eye.z > -8.0 {
            continue;
        }
        let drawn: std::collections::BTreeSet<_> = d.commands().iter().filter_map(|command| command.tag).map(|tag| (tag.kind, tag.id)).collect();
        for (id, spot) in spots_near(eye.ground(), full) {
            let off = (spot.pos() - eye).length();
            // What is right by the eye folds out of its way.
            if off > full - 4.0 || off < 90.0 {
                continue;
            }
            let on = |at: Vec2| (0.0..=CANVAS_SIZE.0 as f32).contains(&at.x) && (0.0..=CANVAS_SIZE.1 as f32).contains(&at.y);
            if !camera.project(spot.pos(), CANVAS_SIZE).is_some_and(on) {
                continue;
            }
            // By its own name, its plainer twin's far off, or as ore that is cut.
            let there = [spot.name(), pieces::far(spot.name()), "node"].iter().any(|name| drawn.contains(&(*name, id)));
            assert!(there, "{:?} at {off:.0} units of {full:.0} is not drawn, in {:?}", spot.stands, Zone::at(ground));
            met.insert(spot.name());
            far += u32::from(off > 300.0);
        }
        // The shoals too, as far as there are any.
        for command in d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == "fish")) {
            if let Op::Solid { pos, .. } = &command.op {
                fish = fish.max((*pos - eye).length() / full);
            }
        }
        zones.insert(Zone::at(ground).index());
    }
    assert!(fish > 0.9, "the farthest fish is at {fish:.2} of the murk's end");
    println!("{} solids in {} zones, {far} things past 300 units", met.len(), zones.len());
    assert!(met.len() >= 40 && zones.len() >= 7 && far > 2000, "{} solids, {} zones, {far} far", met.len(), zones.len());
}

/// What is out of view is not in the list, which is most of the sea round an eye; but
/// none of what is left out would have shown, nor its shadow.
#[test]
fn what_is_left_out_for_being_out_of_view_is_out_of_view() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let on = |at: Vec2| (0.0..=CANVAS_SIZE.0 as f32).contains(&at.x) && (0.0..=CANVAS_SIZE.1 as f32).contains(&at.y);
    let (mut left_out, mut all) = (0, 0);
    let places = [(2300.0, 3500.0, 40.0), (3900.0, 4300.0, 30.0), (1400.0, 4100.0, 60.0), (3000.0, 3060.0, 60.0), (1500.0, 2350.0, 40.0), (4500.0, 2500.0, 40.0), (3750.0, 4447.0, 30.0)];
    for (n, (x, y, up)) in places.into_iter().enumerate() {
        for (tilt, turn) in [(0.0, 0.0), (1.1, 1.0), (-0.9, 2.0), (0.05, 3.0), (0.3, 4.0), (-0.2, 5.0)] {
            let mut world = World::new(1, Tuning { start: "deep".into(), ..Tuning::default() });
            let diver = &mut world.crew.divers[0];
            (diver.at, diver.pos) = (At::Water, vec3(x, y, floor_height(x, y) + up));
            (diver.heading, diver.tilt) = (n as f32 * 1.3 + turn, tilt);
            let mut drawn = DrawList::new();
            world.draw_seat(0, &mut drawn);
            let (camera, full) = (drawn.commands().iter())
                .find_map(|command| match &command.op {
                    Op::Scene { camera, mood, .. } => Some((*camera, mood.haze.expect("murk").full)),
                    _ => None,
                })
                .expect("a scene");
            let key = |name: &'static str, at: Vec3| (name, [at.x, at.y, at.z].map(f32::to_bits));
            let solid = |command: &Command| match command.op {
                Op::Solid { name, pos, .. } => Some(key(name, pos)),
                _ => None,
            };
            let drawn: std::collections::BTreeSet<_> = drawn.commands().iter().filter_map(solid).collect();
            let mut whole = DrawList::new();
            abyss::seabed::draw(&mut whole, camera.from, full, world.tick, Hidden { folds: true, ..Hidden::NOTHING });
            for command in whole.commands() {
                let Op::Solid { name, pos, angle, orient, scale, dress, .. } = &command.op else { continue };
                all += 1;
                if drawn.contains(&key(name, *pos)) {
                    continue;
                }
                left_out += 1;
                let turn = orient.unwrap_or(Turn3::about_z(*angle));
                for corner in assets.mesh(name).expect("a mesh").corners() {
                    let at = *pos + turn.apply(vec3(corner.x, corner.y, corner.height)) * *scale;
                    // Down the way the light goes, as far as a shadow falls.
                    let falls = if dress.no_shadow { 0 } else { 6 };
                    for down in 0..=falls {
                        let at = at - abyss::water::LIGHT * (down as f32 * 12.0);
                        if down > 0 && at.z < floor_height(at.x, at.y) - 6.0 {
                            break;
                        }
                        let shows = camera.project(at, CANVAS_SIZE).is_some_and(on);
                        assert!(!shows, "{name} at {pos:?} is left out of a view from {:?}", camera.from);
                    }
                }
            }
        }
    }
    println!("{left_out} of {all} left out");
    assert!(left_out * 2 > all, "{left_out} of {all} left out");
}

/// One who stands ashore cannot cut, so no ore that must be cut is where one would stand to it.
#[test]
fn no_ore_to_cut_is_in_wading_depth() {
    for spot in all_spots() {
        if let Stands::Node(ore) = spot.stands {
            assert!(-spot.z > abyss::shore::SWIMS + 1.0, "{ore:?} at {}, {} is {} deep", spot.x, spot.y, -spot.z);
        }
    }
}
