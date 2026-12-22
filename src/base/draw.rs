//! How a base looks: its shells and legs from outside, its rooms from inside,
//! and the ghost of a part about to be placed.

use engine::prelude::*;

use super::build::{Ghost, place_of};
use super::parts::{Goes, Part};
use super::plan::{self, HIGH, SIDES};
use super::{Base, CELL, Piece, cell_at};
use crate::craft::interior::{Inside, Skin};
use crate::craft::outside::color;
use crate::seabed;

const SHELL: Color = Color::hex(0xaa_b1_bf);
const STEEL: Color = Color::hex(0x83_8b_9c);
const DARK: Color = Color::hex(0x43_4a_5c);
const GLASS: Color = Color::hex(0x49_e0_d0);
const LAMP: Color = Color::hex(0xea_ff_fa);
const HOT: Color = Color::hex(0xe8_70_8a);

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

struct Pen<'a, 'b> {
    base: &'a Base,
    d: &'b mut DrawList,
    tag: u32,
}

impl Pen<'_, '_> {
    fn cuboid(&mut self, middle: Vec3, size: Vec3, color: Color) {
        self.d
            .block(self.base.frame.to_world(middle), size, color)
            .turn(self.base.frame.heading)
            .tag("base", self.tag);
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
pub fn draw(d: &mut DrawList, bases: &[Base], eye: Vec3, reach: f32, within: Option<u32>, tick: u32) {
    for base in bases {
        for piece in &base.pieces {
            let at = base.frame.to_world(cell_at(piece.cell));
            if (at - eye).length() > reach + CELL * 1.5 {
                continue;
            }
            // From inside one sees what stands outside, and no shells but
            // those of rooms through a window: near enough to leave out.
            if within == Some(base.id) && piece.part.goes() != Goes::Yard {
                continue;
            }
            let mut pen = Pen { base, d, tag: piece.id };
            draw_piece(&mut pen, piece, tick);
        }
    }
}

fn draw_piece(pen: &mut Pen, piece: &Piece, tick: u32) {
    let at = plan::middle(piece.part, piece.cell);
    let trim = color(pen.base.trim);
    let lit = !pen.base.hull.dark();
    let glow = if lit { LAMP } else { DARK };
    let up = |z: f32| vec3(0.0, 0.0, z);
    match piece.part {
        Part::Room | Part::DockPool => {
            let half = plan::half(piece.part) + 1.5;
            pen.cuboid(at + up(HIGH / 2.0), vec3(half * 2.0, half * 2.0, HIGH), SHELL);
            pen.cuboid(at + up(HIGH + 1.0), vec3(half * 2.0 - 5.0, half * 2.0 - 5.0, 3.0), STEEL);
            pen.cuboid(at + up(-1.0), vec3(half * 2.0 + 1.0, half * 2.0 + 1.0, 2.4), trim);
            for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                pen.cuboid(at + vec3(x * half, y * half, HIGH / 2.0), vec3(3.0, 3.0, HIGH + 1.0), trim);
            }
            if piece.part == Part::DockPool {
                let (x, y) = plan::POOL;
                pen.cuboid(at + up(-2.6), vec3(x * 2.0 + 4.0, y * 2.0 + 4.0, 1.2), trim);
                pen.cuboid(at + up(-3.0), vec3(x * 2.0, y * 2.0, 1.2), glow);
                for side in [-1.0, 1.0] {
                    pen.cuboid(at + vec3(side * 34.0, 0.0, HIGH + 3.5), vec3(5.0, 60.0, 3.0), trim);
                }
            } else {
                draw_joins(pen, piece, at, half);
            }
            legs(pen, piece, at, half - 4.0);
        }
        Part::Dome => {
            let half = plan::ROOM_HALF + 1.5;
            pen.cuboid(at + up(-1.0), vec3(half * 2.0, half * 2.0, 2.4), trim);
            pen.cuboid(at + up(HIGH * 0.42), vec3(half * 2.0 - 2.0, half * 2.0 - 2.0, HIGH * 0.8), GLASS);
            pen.cuboid(at + up(HIGH * 0.92), vec3(half * 1.4, half * 1.4, 4.0), SHELL);
            for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                pen.cuboid(at + vec3(x * half, y * half, HIGH * 0.42), vec3(2.4, 2.4, HIGH * 0.86), SHELL);
                pen.cuboid(at + vec3(x * half, 0.0, HIGH * 0.42), vec3(1.4, 1.4, HIGH * 0.86), SHELL);
                pen.cuboid(at + vec3(0.0, y * half, HIGH * 0.42), vec3(1.4, 1.4, HIGH * 0.86), SHELL);
            }
            draw_joins(pen, piece, at, half);
            legs(pen, piece, at, half - 4.0);
        }
        Part::Tube | Part::Shaft => {
            let half = plan::TUBE_HALF + 1.5;
            let tall = if piece.part == Part::Shaft { HIGH + 4.0 } else { HIGH };
            pen.cuboid(at + up(tall / 2.0), vec3(half * 2.0, half * 2.0, tall), SHELL);
            pen.cuboid(at + up(HIGH - 1.0), vec3(half * 2.0 + 1.4, half * 2.0 + 1.4, 2.6), trim);
            draw_joins(pen, piece, at, half);
            legs(pen, piece, at, 0.0);
        }
        Part::Foundation => {
            let half = CELL / 2.0;
            pen.cuboid(at + up(super::LEVEL - 4.0), vec3(CELL - 1.0, CELL - 1.0, 4.0), STEEL);
            pen.cuboid(at + up(super::LEVEL - 1.8), vec3(CELL - 7.0, CELL - 7.0, 0.6), DARK);
            for side in 0..4 {
                pen.sided(at, side, vec3(half - 1.5, 0.0, super::LEVEL - 7.5), vec3(3.0, CELL - 6.0, 3.0), trim);
            }
            legs(pen, piece, at + up(super::LEVEL - 4.0), half - 5.0);
        }
        Part::Window => {
            let side = piece.side as usize;
            let out = plan::ROOM_HALF + 2.0;
            pen.sided(at, side, vec3(out, 0.0, 12.0), vec3(1.6, 31.0, 15.0), DARK);
            pen.sided(at, side, vec3(out + 0.6, 0.0, 12.0), vec3(1.6, 28.0, 12.0), if lit { GLASS } else { DARK });
            for bar in [-7.0, 7.0] {
                pen.sided(at, side, vec3(out + 1.2, bar, 12.0), vec3(1.6, 1.0, 12.0), DARK);
            }
        }
        Part::Hatch => {
            let side = piece.side as usize;
            let out = plan::ROOM_HALF + 2.0;
            pen.sided(at, side, vec3(out + 1.0, 0.0, 9.5), vec3(5.0, 16.0, 19.0), trim);
            pen.sided(at, side, vec3(out + 3.2, 0.0, 9.0), vec3(2.0, 11.0, 15.0), DARK);
            pen.sided(at, side, vec3(out + 4.2, 0.0, 11.5), vec3(1.0, 5.0, 4.0), glow);
            pen.sided(at, side, vec3(out + 6.0, 0.0, -0.5), vec3(10.0, 14.0, 1.6), STEEL);
            pen.sided(at, side, vec3(out + 3.0, 0.0, 20.5), vec3(3.0, 5.0, 2.0), if tick % 90 < 45 { LAMP } else { trim });
        }
        Part::Brace => {
            let side = piece.side as usize;
            let out = plan::ROOM_HALF + 2.5;
            for x in [-13.0, 0.0, 13.0] {
                pen.sided(at, side, vec3(out, x, HIGH / 2.0), vec3(4.0, 3.4, HIGH + 2.0), STEEL);
            }
            pen.sided(at, side, vec3(out + 1.0, 0.0, HIGH / 2.0), vec3(3.0, 34.0, 3.4), trim);
        }
        Part::Turbine => {
            pen.cuboid(at + up(1.5), vec3(20.0, 20.0, 3.0), DARK);
            pen.cuboid(at + up(14.0), vec3(3.4, 3.4, 26.0), STEEL);
            pen.cuboid(at + vec3(2.0, 0.0, 28.0), vec3(14.0, 6.0, 6.0), trim);
            let turn = (tick % 240) as f32 / 240.0 * std::f32::consts::TAU;
            let frame = pen.base.frame;
            for blade in 0..3 {
                let angle = turn + blade as f32 * std::f32::consts::TAU / 3.0;
                let spin = Turn3::about(vec3(1.0, 0.0, 0.0), angle);
                let off = spin.apply(vec3(0.0, 0.0, 9.0));
                pen.d
                    .block(frame.to_world(at + vec3(10.0, 0.0, 28.0) + off), vec3(1.0, 3.2, 18.0), SHELL)
                    .orient(Turn3::about_z(frame.heading) * spin)
                    .tag("base", pen.tag);
            }
            legs(pen, piece, at, 7.0);
        }
        Part::HeatTap => {
            pen.cuboid(at + up(3.0), vec3(26.0, 26.0, 6.0), DARK);
            pen.cuboid(at + up(12.0), vec3(16.0, 16.0, 14.0), STEEL);
            pen.cuboid(at + up(12.0), vec3(17.0, 9.0, 9.0), if lit { HOT } else { DARK });
            for (x, y) in [(10.0, 10.0), (-10.0, 10.0), (10.0, -10.0), (-10.0, -10.0)] {
                pen.cuboid(at + vec3(x, y, 11.0), vec3(3.0, 3.0, 18.0), trim);
            }
            legs(pen, piece, at, 9.0);
        }
        Part::Lamp => {
            pen.cuboid(at + up(1.0), vec3(8.0, 8.0, 2.0), DARK);
            pen.cuboid(at + up(13.0), vec3(1.8, 1.8, 24.0), STEEL);
            pen.cuboid(at + up(26.0), vec3(8.0, 8.0, 3.0), glow);
            pen.cuboid(at + up(28.0), vec3(9.0, 9.0, 1.2), trim);
            legs(pen, piece, at, 0.0);
        }
        Part::Locker | Part::Fabricator | Part::Bunk | Part::Cells => {}
    }
}

/// The collars where a piece joins the next, from its shell to the cell's
/// edge.
fn draw_joins(pen: &mut Pen, piece: &Piece, at: Vec3, half: f32) {
    let trim = color(pen.base.trim);
    for (side, _) in SIDES.iter().enumerate() {
        if !pen.base.joined(piece, side) {
            continue;
        }
        let long = CELL / 2.0 - half + 0.6;
        let out = half + long / 2.0;
        pen.sided(at, side, vec3(out, 0.0, 9.5), vec3(long, 14.0, 20.0), SHELL);
        // A passage has glass along it, over its rail.
        if long > 8.0 {
            pen.sided(at, side, vec3(out, 0.0, 12.0), vec3(long - 3.0, 14.8, 9.0), GLASS);
            pen.sided(at, side, vec3(out, 0.0, 19.6), vec3(long, 9.0, 1.6), trim);
        }
        pen.sided(at, side, vec3(CELL / 2.0, 0.0, 9.5), vec3(2.0, 16.0, 21.6), trim);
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
            pen.cuboid(foot - vec3(0.0, 0.0, down / 2.0), vec3(3.6, 3.6, down), DARK);
            pen.cuboid(foot - vec3(0.0, 0.0, down - 1.8), vec3(8.0, 8.0, 1.6), STEEL);
        }
    }
}

/// A base's rooms as an eye inside sees them. `eye` is in the sea.
pub fn draw_inside(d: &mut DrawList, base: &Base, eye: Vec3, tick: u32) {
    let inside = plan::inside(base);
    let deck = inside.deck();
    let lit = !base.hull.dark();
    let drawn = Inside {
        frame: base.frame,
        deck: &deck,
        windows: &inside.windows,
        whats: &inside.whats,
        water: &base.hull.water,
        shut: base.hull.shut,
        lit,
        skin: skin(color(base.trim), lit),
        tag: base.id,
        tick,
    };
    drawn.draw(d, base.frame.to_local(eye));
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
        Goes::Cell if matches!(ghost.part, Part::Tube | Part::Shaft) => vec3(CELL, 19.0, HIGH),
        Goes::Cell | Goes::Yard => vec3(across - 2.0, across - 2.0, HIGH),
        Goes::Wall if ghost.side.is_multiple_of(2) => vec3(4.0, 30.0, 18.0),
        Goes::Wall => vec3(30.0, 4.0, 18.0),
        Goes::Corner => vec3(13.0, 13.0, 14.0),
    };
    let middle = place_of(ghost.part, ghost.cell, ghost.side);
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
