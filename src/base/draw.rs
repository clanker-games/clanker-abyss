//! How a base looks: its shells and legs from outside, its rooms from inside,
//! and the ghost of a part about to be placed.

use std::f32::consts::FRAC_PI_2;

use engine::prelude::*;

use super::build::Ghost;
use super::parts::{Goes, Part};
use super::plan::{self, HIGH, SIDES};
use super::{Base, CELL, Piece};
use crate::craft::interior::{self, Inside, Leaf, Skin, slid};
use crate::pieces;
use crate::seabed;
use crate::ways::{heading_tilt, pointing};
use crate::water;

const LEG: Color = Color::hex(0x5f_67_7a);
const SHELL: Color = Color::hex(0xaa_b1_bf);
const STEEL: Color = Color::hex(0x83_8b_9c);
const STEEL_DARK: Color = Color::hex(0x5f_67_7a);
const DARK: Color = Color::hex(0x43_4a_5c);
const GLASS: Color = Color::hex(0x49_e0_d0);
const LAMP: Color = Color::hex(0xea_ff_fa);

/// The colors of a craft's or a base's inside, by its trim and its power.
pub fn skin(trim: Color, lit: bool) -> Skin {
    if lit {
        Skin {
            wall: SHELL,
            floor: Color::hex(0x5f_67_7a),
            steel: STEEL,
            dark: Color::hex(0x2c_31_40),
            trim,
            lamp: LAMP,
            screen: GLASS,
        }
    } else {
        // On the emergency lamps: everything two shades down, and red.
        Skin {
            wall: DARK,
            floor: Color::hex(0x2c_31_40),
            steel: DARK,
            dark: Color::hex(0x10_14_1c),
            trim: Color::hex(0x8c_2f_4a),
            lamp: Color::hex(0xff_5a_4a),
            screen: Color::hex(0x10_14_1c),
        }
    }
}

/// A solid that comes plain and with a trim of each paint: `NAME`,
/// `NAME_2` where its corners need two, and `NAME_trim_N`.
struct Shape {
    plain: &'static [&'static str],
    trim: [&'static str; 8],
}

macro_rules! shape {
    ($name:literal: $($plain:literal),*) => {
        Shape {
            plain: &[$($plain),*],
            trim: [
                concat!($name, "_trim_0"),
                concat!($name, "_trim_1"),
                concat!($name, "_trim_2"),
                concat!($name, "_trim_3"),
                concat!($name, "_trim_4"),
                concat!($name, "_trim_5"),
                concat!($name, "_trim_6"),
                concat!($name, "_trim_7"),
            ],
        }
    };
}

const ROOM: Shape = shape!("base_room": "base_room", "base_room_2");
const SUIT_BAY: Shape = shape!("base_suit": "base_suit", "base_suit_2");
const DOME: Shape = shape!("base_dome": "base_dome", "base_dome_2");
const POOL: Shape = shape!("base_pool": "base_pool", "base_pool_2");
const TUBE: Shape = shape!("base_tube": "base_tube");
const SHAFT: Shape = shape!("base_shaft": "base_shaft");
const FOUNDATION: Shape = shape!("base_foundation": "base_foundation");
const WINDOW: Shape = shape!("base_window": "base_window");
const HATCH: Shape = shape!("base_hatch": "base_hatch");
const BRACE: Shape = shape!("base_brace": "base_brace");
const TURBINE: Shape = shape!("base_turbine": "base_turbine");
const HEAT_TAP: Shape = shape!("base_tap": "base_tap");
const LAMP_POST: Shape = shape!("base_lamp": "base_lamp");
const SENTRY: Shape = shape!("base_sentry": "base_sentry");
const RIG: Shape = shape!("base_rig": "base_rig", "base_rig_2");
/// What joins a room, whose shell nearly fills its cell, and what joins a
/// tube, to the cell's edge.
const JOIN: Shape = shape!("base_join":);
const LINK: Shape = shape!("base_link": "base_link");

struct Pen<'a, 'b> {
    base: &'a Base,
    d: &'b mut DrawList,
    tag: u32,
    /// How strongly its lamps shine: 0 with no power.
    shine: f32,
}

/// How strongly a color of a base's outside gives light: its lamps, and its
/// panes by the lamps behind them.
fn gives(color: Color) -> f32 {
    match color {
        LAMP => 1.0,
        GLASS => 0.5,
        _ => 0.0,
    }
}

impl Pen<'_, '_> {
    fn cuboid(&mut self, middle: Vec3, size: Vec3, color: Color) {
        self.d
            .block(self.base.frame.to_world(middle), size, color)
            .turn(self.base.frame.heading)
            .shine(self.shine * gives(color))
            .tag("base", self.tag);
    }

    /// A solid at a cell's middle, turned `side` quarters.
    fn shape(&mut self, shape: &Shape, at: Vec3, side: usize) {
        let frame = self.base.frame;
        let turn = frame.heading + (side % 4) as f32 * FRAC_PI_2;
        let trim = shape.trim[self.base.trim as usize];
        for name in shape.plain.iter().copied().chain([trim]) {
            pieces::draw(self.d, name, frame.to_world(at), Turn3::about_z(turn), 1.0, self.shine, ("base", self.tag));
        }
    }

    /// A box turned `side` quarters about a cell's middle, given as it stands
    /// for side 0, whose way out is +x.
    fn sided(&mut self, at: Vec3, side: usize, off: Vec3, size: Vec3, color: Color) {
        let (sin, cos) = match side % 4 {
            0 => (0.0, 1.0),
            1 => (1.0, 0.0),
            2 => (0.0, -1.0),
            _ => (-1.0, 0.0),
        };
        let off = vec3(off.x * cos - off.y * sin, off.x * sin + off.y * cos, off.z);
        let size = if side.is_multiple_of(2) { size } else { vec3(size.y, size.x, size.z) };
        self.cuboid(at + off, size, color);
    }
}

/// Every base within `reach` of the eye from outside. `within` is the base
/// the eye is inside, drawn by [`draw_inside`].
/// `doors` are the hatches that are not shut, as `World::doors` has them.
pub fn draw(
    d: &mut DrawList,
    bases: &[Base],
    eye: Vec3,
    reach: f32,
    within: Option<u32>,
    tick: u32,
    doors: &[Door],
) {
    for base in bases {
        for piece in &base.pieces {
            let at = base.frame.to_world(piece.foot());
            // The line that ties what stands alone to its base goes on out of sight.
            let long = if piece.alone.is_some() { 280.0 } else { CELL * 1.5 };
            if (at - eye).length() > reach + long {
                continue;
            }
            // From inside one sees what stands outside, and no shells but
            // those of rooms through a window: near enough to leave out.
            if within == Some(base.id) && piece.part.goes() != Goes::Yard {
                continue;
            }
            let shine = if base.hull.dark() { 0.0 } else { water::shine(at, eye, reach) };
            let mut pen = Pen { base, d, tag: piece.id, shine };
            draw_piece(&mut pen, piece, tick, open(doors, piece).0);
            if piece.alone.is_some() {
                let line = cable(base, piece.foot());
                draw_cable(d, &line, (eye, reach), LEG, ("base", piece.id));
            }
        }
    }
}

fn draw_piece(pen: &mut Pen, piece: &Piece, tick: u32, door: f32) {
    let at = piece.foot();
    let lit = !pen.base.hull.dark();
    let glow = if lit { LAMP } else { DARK };
    let glass = if lit { GLASS } else { DARK };
    let side = piece.side as usize;
    match piece.part {
        Part::Room => {
            pen.shape(&ROOM, at, 0);
            draw_joins(pen, piece, at, &JOIN);
            legs(pen, piece, at, plan::ROOM_HALF - 4.0);
        }
        Part::SuitBay => {
            pen.shape(&ROOM, at, 0);
            pen.shape(&SUIT_BAY, at, 0);
            draw_joins(pen, piece, at, &JOIN);
            legs(pen, piece, at, plan::ROOM_HALF - 4.0);
        }
        Part::DockPool => {
            pen.shape(&POOL, at, 0);
            let (x, y) = plan::POOL;
            pen.cuboid(at + vec3(0.0, 0.0, -2.8), vec3(x * 2.0, y * 2.0, 1.2), glow);
            legs(pen, piece, at, plan::POOL_HALF - 6.0);
        }
        Part::Dome => {
            pen.shape(&DOME, at, 0);
            draw_joins(pen, piece, at, &JOIN);
            legs(pen, piece, at, plan::ROOM_HALF - 4.0);
        }
        Part::Tube => {
            pen.shape(&TUBE, at, 0);
            draw_joins(pen, piece, at, &LINK);
            legs(pen, piece, at, 0.0);
        }
        Part::Shaft => {
            pen.shape(&SHAFT, at, 0);
            draw_joins(pen, piece, at, &LINK);
            legs(pen, piece, at, 0.0);
        }
        Part::Foundation => {
            pen.shape(&FOUNDATION, at, 0);
            legs(pen, piece, at + vec3(0.0, 0.0, super::LEVEL - 5.0), CELL / 2.0 - 5.0);
        }
        Part::Window => {
            pen.shape(&WINDOW, at, side);
            let pane = vec3(plan::ROOM_HALF + 1.9, 0.0, 12.0);
            pen.sided(at, side, pane, vec3(1.2, 29.0, 13.4), glass);
        }
        Part::Hatch => {
            pen.shape(&HATCH, at, side);
            let out = plan::ROOM_HALF + 1.5;
            // Its door slides apart behind the frame, with a lit pane in it.
            let plate = |aside, z, deep, color, lit| Leaf { aside, z, deep, color, lit };
            let parts = [
                plate((0.12, 6.0), (0.8, 17.0), (-0.4, 0.4), STEEL_DARK, false),
                plate((0.0, 0.12), (0.8, 17.0), (-0.4, 0.2), DARK, false),
                plate((0.12, 2.5), (11.1, 14.1), (0.0, 0.7), glow, true),
                plate((1.0, 5.2), (2.2, 7.0), (0.0, 0.6), STEEL, false),
                plate((0.4, 1.1), (7.6, 10.2), (0.0, 0.8), Color::hex(0xff_c0_3a), false),
            ];
            slid(6.0, door, &parts, |(from, to), leaf| {
                let deep = vec3((leaf.deep.0 + leaf.deep.1) / 2.0, 0.0, 0.0);
                let middle = vec3(plan::ROOM_HALF + 1.9, (from + to) / 2.0, (leaf.z.0 + leaf.z.1) / 2.0);
                let size = vec3(leaf.deep.1 - leaf.deep.0, to - from, leaf.z.1 - leaf.z.0);
                pen.sided(at, side, middle + deep, size, leaf.color);
            });
            let blink = if tick % 90 < 45 { LAMP } else { DARK };
            pen.sided(at, side, vec3(out + 3.0, 0.0, 20.4), vec3(2.4, 4.0, 1.8), blink);
        }
        Part::Brace => pen.shape(&BRACE, at, side),
        Part::Turbine => {
            pen.shape(&TURBINE, at, 0);
            let turn = (tick % 240) as f32 / 240.0 * std::f32::consts::TAU;
            let spin = Turn3::about(vec3(1.0, 0.0, 0.0), turn);
            let frame = pen.base.frame;
            pen.d
                .solid("base_turbine_blades", frame.to_world(at + vec3(11.0, 0.0, 28.0)))
                .orient(Turn3::about_z(frame.heading) * spin)
                .tag("base", pen.tag);
            legs(pen, piece, at, 7.0);
        }
        Part::HeatTap => {
            pen.shape(&HEAT_TAP, at, 0);
            legs(pen, piece, at, 9.0);
        }
        Part::Lamp => {
            pen.shape(&LAMP_POST, at, 0);
            pen.cuboid(at + vec3(2.7, 0.0, 25.8), vec3(0.8, 7.0, 5.0), glow);
            legs(pen, piece, at, 0.0);
        }
        // Its head turns: `sentry::draw`.
        Part::Sentry => {
            pen.shape(&SENTRY, at, 0);
            legs(pen, piece, at, 0.0);
        }
        // What of it moves, and its pipes: `World::draw_works`.
        Part::Rig => {
            pen.shape(&RIG, at, 0);
            legs(pen, piece, at, 15.0);
        }
        Part::Locker | Part::Fabricator | Part::Bunk | Part::Cells | Part::Uplink | Part::Extractor | Part::Turret => {}
    }
}

/// The way of the cable that ties what stands alone, its foot at `foot` in a base's
/// frame, to the nearest piece of it: along the floor, and up to that piece's floor.
pub fn cable(base: &Base, foot: Vec3) -> Vec<Vec3> {
    let Some((piece, _)) = base.nearest(foot) else {
        return Vec::new();
    };
    let (from, held) = (base.frame.to_world(foot), base.frame.to_world(piece.foot()));
    let back = (from - held).ground();
    let half = f32::from(piece.part.across()) * CELL * 0.36;
    let to = held + (back.normalized() * half.min(back.length())).at_height(0.0);
    let parts = ((to - from).ground().length() / 22.0).ceil().max(1.0) as u32;
    let lies = |n: u32| {
        let at = from.ground() + (to - from).ground() * (n as f32 / parts as f32);
        at.at_height(seabed::floor_height(at.x, at.y) + 1.0)
    };
    // A platform is reached under its top.
    let up = if piece.part == Part::Foundation { super::LEVEL - 5.0 } else { 0.0 };
    (0..=parts).map(lies).chain([to + vec3(0.0, 0.0, up)]).collect()
}

/// A cable by the places it goes by, as far as the eye sees.
pub fn draw_cable(d: &mut DrawList, line: &[Vec3], (eye, reach): (Vec3, f32), color: Color, tag: (&'static str, u32)) {
    for ends in line.windows(2) {
        let (from, along) = (ends[0], ends[1] - ends[0]);
        let middle = from + along * 0.5;
        if (middle - eye).length() > reach + 20.0 || along.length() < 0.5 {
            continue;
        }
        let (heading, tilt) = heading_tilt(along);
        d.block(middle, vec3(along.length() + 0.8, 1.5, 1.5), color).orient(pointing(heading, tilt)).no_shadow().tag(tag.0, tag.1);
    }
}

/// What joins a piece to the next, from its shell to the cell's edge, on each
/// side that is joined.
fn draw_joins(pen: &mut Pen, piece: &Piece, at: Vec3, join: &Shape) {
    for side in 0..SIDES.len() {
        if pen.base.joined(piece, side) {
            pen.shape(join, at, side);
        }
    }
}

/// A piece's legs down to the ground, one under each corner `half` off its
/// middle, or one alone.
fn legs(pen: &mut Pen, piece: &Piece, at: Vec3, half: f32) {
    let under = piece.cells().any(|[x, y, level]| pen.base.at([x, y, level - 1]).is_some());
    if under {
        return;
    }
    let spots: &[(f32, f32)] = if half > 0.0 {
        &[(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
    } else {
        &[(0.0, 0.0)]
    };
    for (x, y) in spots {
        let foot = at + vec3(x * half, y * half, 0.0);
        let place = pen.base.frame.to_world(foot);
        let down = place.z - seabed::floor_height(place.x, place.y) + 2.0;
        if down > 0.5 {
            pen.cuboid(foot - vec3(0.0, 0.0, down / 2.0), vec3(3.2, 3.2, down), LEG);
            let ground = place - vec3(0.0, 0.0, down - 2.0);
            pen.d.solid("base_foot", ground).tag("base", pen.tag);
        }
    }
}

/// Do something with a base's rooms, as they are drawn.
/// `doors` is how far open each door between them is, as `World::room_doors`
/// has them.
pub fn with_rooms<T>(base: &Base, tick: u32, doors: &[f32], work: impl FnOnce(&Inside) -> T) -> T {
    let inside = plan::inside(base);
    let deck = inside.deck();
    let lit = !base.hull.dark();
    work(&Inside {
        frame: base.frame,
        deck: &deck,
        windows: &inside.windows,
        whats: &inside.whats,
        water: &base.hull.water,
        shut: base.hull.shut,
        doors,
        lids: &[],
        wheel: Vec2::ZERO,
        lit,
        skin: skin(base.trim.color(), lit),
        tag: base.id,
        tick,
        ways: interior::HERE,
    })
}

/// A base's rooms as an eye inside sees them. `eye` is in the sea; `doors` are
/// the hatches' as [`draw`] takes them, `between` those between rooms and `lids` the
/// gratings over the ladders' wells.
pub fn draw_inside(d: &mut DrawList, base: &Base, eye: Vec3, tick: u32, doors: &[Door], (between, lids): (&[f32], &[f32])) {
    with_rooms(base, tick, between, |inside| {
        let eye = base.frame.to_local(eye);
        Inside { lids, ..*inside }.draw(d, eye);
        for piece in base.pieces.iter().filter(|piece| piece.part == Part::Hatch) {
            let middle = plan::middle(Part::Room, piece.cell);
            let (_, way) = SIDES[piece.side as usize % 4];
            let feet = middle + vec3(f32::from(way[0]), f32::from(way[1]), 0.0) * 15.0;
            if inside.shows(eye, feet) {
                draw_inner_door(d, inside, piece, open(doors, piece).1);
            }
        }
    });
}

/// How far open the doors of a hatch are, the outer one and the inner one: its
/// piece's number, and 0 to 1 for each.
pub type Door = (u32, f32, f32);

fn open(doors: &[Door], piece: &Piece) -> (f32, f32) {
    doors.iter().find(|(id, ..)| *id == piece.id).map_or((0.0, 0.0), |(_, outer, inner)| (*outer, *inner))
}

/// The inner side of a hatch: its frame on the wall, and its door, two leaves
/// with a hole for the window, that slides apart before the dark of the lock.
fn draw_inner_door(d: &mut DrawList, inside: &Inside, piece: &Piece, door: f32) {
    let (skin, frame) = (&inside.skin, inside.frame);
    let turned = Turn3::about_z(piece.side as f32 * FRAC_PI_2);
    let turn = Turn3::about_z(frame.heading + piece.side as f32 * FRAC_PI_2);
    let wall = plan::middle(Part::Room, piece.cell) + turned.apply(vec3(plan::ROOM_HALF, 0.0, 0.0));
    let mut set = |low: Vec3, high: Vec3, color: Color| {
        let at = frame.to_world(wall) + turn.apply((low + high) * 0.5);
        d.block(at, high - low, color).orient(turn).no_shadow().tag("inside", inside.tag);
    };
    for side in [-1.0, 1.0] {
        let (near, far): (f32, f32) = (6.0 * side, 7.6 * side);
        set(vec3(-1.5, near.min(far), 0.0), vec3(0.0, near.max(far), 18.6), skin.trim);
    }
    set(vec3(-1.5, -6.0, 17.0), vec3(0.0, 6.0, 18.6), skin.trim);
    set(vec3(-2.2, -6.0, 0.0), vec3(0.0, 6.0, 0.7), skin.steel);
    if door > 0.0 {
        set(vec3(-0.35, -6.0, 0.0), vec3(-0.15, 6.0, 17.0), Color::hex(0x10_14_1c));
    }
    let plate = |aside, z, deep, color| Leaf { aside, z, deep, color, lit: false };
    let parts = [
        plate((0.12, 6.0), (0.7, 9.0), (-1.1, -0.4), skin.steel),
        plate((0.12, 6.0), (14.0, 17.0), (-1.1, -0.4), skin.steel),
        plate((3.0, 6.0), (9.0, 14.0), (-1.1, -0.4), skin.steel),
        plate((0.0, 0.12), (0.7, 9.0), (-0.9, -0.4), skin.dark),
        plate((0.0, 0.12), (14.0, 17.0), (-0.9, -0.4), skin.dark),
        // Handles at its middle, and a panel in each leaf.
        plate((0.4, 1.2), (5.4, 8.4), (-1.35, -1.1), skin.trim),
        plate((1.8, 5.2), (2.0, 5.0), (-1.25, -1.1), skin.dark),
    ];
    slid(6.0, door, &parts, |(from, to), leaf| {
        set(vec3(leaf.deep.0, from, leaf.z.0), vec3(leaf.deep.1, to, leaf.z.1), leaf.color);
    });
}

/// The part about to be placed: an open frame of thin bars, green where it
/// may go and red where it may not.
pub fn draw_ghost(d: &mut DrawList, ghost: &Ghost, tick: u32) {
    let color = match (ghost.ok, tick % 30 < 15) {
        (Ok(()), true) => Color::hex(0x6a_e0_a0),
        (Ok(()), false) => Color::hex(0x9a_ff_c8),
        (Err(_), true) => Color::hex(0xff_5a_4a),
        (Err(_), false) => Color::hex(0xc0_40_38),
    };
    let across = f32::from(ghost.part.across()) * CELL;
    let size = match ghost.part.goes() {
        Goes::Yard if ghost.alone.is_some() => vec3(ghost.part.stands().0 * 2.0, ghost.part.stands().0 * 2.0, HIGH),
        Goes::Cell if matches!(ghost.part, Part::Tube | Part::Shaft) => vec3(CELL, 19.0, HIGH),
        Goes::Cell | Goes::Yard => vec3(across - 2.0, across - 2.0, HIGH),
        Goes::Wall if ghost.side.is_multiple_of(2) => vec3(4.0, 30.0, 18.0),
        Goes::Wall => vec3(30.0, 4.0, 18.0),
        Goes::Corner => vec3(13.0, 13.0, 14.0),
        Goes::Ground if ghost.part == Part::Turret => vec3(12.0, 12.0, 18.0),
        Goes::Ground => vec3(20.0, 20.0, 34.0),
    };
    let middle = ghost.place();
    let mut bar = |off: Vec3, size: Vec3| {
        d.block(ghost.frame.to_world(middle + off), size, color)
            .turn(ghost.frame.heading)
            .no_shadow()
            .tag("ghost", 0);
    };
    let half = size * 0.5;
    let thin = 1.2;
    for a in [-1.0, 1.0] {
        for b in [-1.0, 1.0] {
            bar(vec3(0.0, a * half.y, b * half.z), vec3(size.x + thin, thin, thin));
            bar(vec3(a * half.x, 0.0, b * half.z), vec3(thin, size.y + thin, thin));
            bar(vec3(a * half.x, b * half.y, 0.0), vec3(thin, thin, size.z + thin));
        }
    }
}
