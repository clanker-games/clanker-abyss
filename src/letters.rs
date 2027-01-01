//! How what is written over the scene looks: the engine's smooth letters, as the menu has
//! them, and the icons as shapes, so a window of any size draws all of it at its own.
//!
//! The rest of the game writes as ever, with `d.text`, `d.sprite("icon")` and
//! `d.rect_outline`, on a list of its own, and [`set`] puts it on the frame's. So a test
//! reads what the screen says as text ([`crate::World::draw_lines`]), and nothing that a
//! window could only enlarge can slip in: there is no other way onto the frame. How wide
//! a text comes out is [`width`], never its count of letters.

use std::sync::OnceLock;

use engine::buttons::{Letters, Names};
use engine::prelude::*;
use engine::{FIGTREE, FIGTREE_BOLD, Face};

use crate::{World, chart, icons};

/// The height of a line of words, and of one in capitals or numbers alone.
const WORDS: f32 = 11.5;
const CAPITALS: f32 = 10.0;
/// That of a button's name, and how wide the engine's picture of a mouse is.
const NAMES: f32 = 10.0;
const MOUSE: f32 = 9.0;

/// How a button's name is written.
pub(crate) const OF_BUTTONS: Letters = Letters { face: &FIGTREE_BOLD, size: NAMES };

/// The room that a button between words is given at most, and how much of it on a side.
const WORN: f32 = 20.0;
const APART: f32 = 3.0;

/// From the top of a text's place to the middle of its capitals, for each of its scale.
const MIDDLE: f32 = 3.5;

/// The letters a text is in, and how high its line is.
fn style(text: &str, scale: u32) -> (&'static Face, f32) {
    // `COPPER x4` and `39m` are of the second sort too.
    let small = pieces(text).any(|piece| !is_mark(piece) && piece.as_bytes().windows(2).any(|two| two.iter().all(u8::is_ascii_lowercase)));
    let (face, size) = if small { (&FIGTREE, WORDS) } else { (&FIGTREE_BOLD, CAPITALS) };
    (face, size * scale as f32)
}

/// How wide a text comes out, each button in it as wide as [`room`] has it.
pub fn width(text: &str) -> f32 {
    width_at(text, 1)
}

/// The same for one at a whole scale, as of `d.text_scaled`.
pub fn width_at(text: &str, scale: u32) -> f32 {
    laid(text, scale).last().map_or(0.0, |(_, x, wide)| x + wide)
}

/// The pieces of a text, each with where it begins and how wide it is. A button between
/// words has up to [`APART`] more on each side of its room than a space gives, so that
/// the key of one bound to `Space` ([`crate::keys::key`]) still lies on no letter.
pub(crate) fn laid(text: &str, scale: u32) -> Vec<(&str, f32, f32)> {
    let (face, size) = style(text, scale);
    let all: Vec<&str> = pieces(text).collect();
    let mut x = 0.0;
    let mut laid = Vec::new();
    for (at, &piece) in all.iter().enumerate() {
        if !is_mark(piece) {
            let wide = face.width(piece, size);
            laid.push((piece, x, wide));
            x += wide;
            continue;
        }
        let wide = room(piece);
        let apart = ((WORN - wide) / 2.0).clamp(0.0, APART);
        let before = at.checked_sub(1).map(|at| all[at]);
        // Two spaces are room enough, and a button that begins a line has none to keep.
        if before.is_some_and(|words| words.ends_with(' ') && !words.ends_with("  ")) {
            x += apart;
        }
        laid.push((piece, x, wide));
        x += wide;
        if before.is_some() && all.get(at + 1).is_some_and(|words| words.starts_with(' ') && !words.starts_with("  ")) {
            x += apart;
        }
    }
    laid
}

/// As much of the start of a text as there is room for.
pub(crate) fn fitting(text: &str, wide: f32) -> &str {
    let ends = text.char_indices().map(|(at, _)| at).chain([text.len()]);
    ends.map(|end| &text[..end]).take_while(|part| width(part) <= wide).last().unwrap_or("").trim_end()
}

fn is_mark(piece: &str) -> bool {
    piece.starts_with('{') && piece.ends_with('}')
}

/// A text cut into the buttons it names, `{fire}`, and what is between them.
pub(crate) fn pieces(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let mark = rest.starts_with('{').then(|| rest.find('}')).flatten();
        let next = rest.char_indices().skip(1).find(|(_, letter)| *letter == '{').map_or(rest.len(), |(at, _)| at);
        let (piece, after) = rest.split_at(mark.map_or(next, |close| close + 1));
        rest = after;
        (!piece.is_empty()).then_some(piece)
    })
}

/// The room of a button, with its key round it: as wide as the longest name it begins
/// with on any device, so that nothing moves as a player takes up another.
pub fn room(mark: &str) -> f32 {
    static NAMED: OnceLock<[Names; 2]> = OnceLock::new();
    let names = NAMED.get_or_init(|| [Device::Keyboard, Device::Pad].map(|device| Names::begin(World::ACTIONS, device)));
    let wide = |names: &Names| match names.named(mark).trim() {
        name if name.starts_with("Mouse") || ["LMB", "RMB", "MMB"].contains(&name) => MOUSE,
        name => FIGTREE_BOLD.width(name, NAMES),
    };
    names.iter().map(wide).fold(0.0, f32::max).ceil() + 7.0
}

/// Puts what was written and drawn on `plain` onto a frame, in the letters of the game.
pub fn set(plain: &DrawList, d: &mut DrawList) {
    for command in plain.commands() {
        let tag = command.tag.map_or(("hud", 0), |tag| (tag.kind, tag.id));
        match &command.op {
            Op::Text { pos, text, color, scale } => write(d, *pos, text, *color, *scale, tag),
            Op::Sprite { name: "icon", pos, frame, .. } => icons::draw(d, *frame as usize, *pos, 16.0, tag),
            Op::Sprite { name: "icon_big", pos, frame, .. } => icons::draw(d, *frame as usize, *pos, 32.0, tag),
            Op::Sprite { name: "chart", pos, .. } => chart::draw_ground(d, *pos, tag),
            Op::RectOutline { rect, color } => outline(d, *rect, *color, tag),
            op => {
                let same = copy(d, op, tag);
                debug_assert!(same, "a {} is not for what is over the scene", op.name());
            }
        }
    }
}

/// Puts a command that a window draws sharp as it is onto a frame, or says there is none.
fn copy(d: &mut DrawList, op: &Op, tag: (&'static str, u32)) -> bool {
    let added = match op {
        Op::Rect { rect, color } => d.rect(*rect, *color),
        Op::RoundRect { rect, radius, color } => d.round_rect(*rect, *radius, *color),
        Op::Ellipse { center, radii, color } => d.ellipse(*center, radii.x, radii.y, *color),
        Op::Polygon { points, color } => d.polygon(points, *color),
        Op::Triangle { a, b, c, color } => d.triangle(*a, *b, *c, *color),
        Op::Button { pos, text, look } => d.button(*pos, text, look),
        Op::Stroke { points, width, closed, color } => {
            let stroke = d.stroke(points, *width, *color);
            if *closed { stroke.closed().tag(tag.0, tag.1) } else { stroke.tag(tag.0, tag.1) };
            return true;
        }
        _ => return false,
    };
    added.tag(tag.0, tag.1);
    true
}

/// The four sides of a box, a pixel wide, within it.
fn outline(d: &mut DrawList, rect: Rect, color: Color, tag: (&'static str, u32)) {
    let (wide, high) = (rect.w, rect.h);
    for (x, y, w, h) in [(0.0, 0.0, wide, 1.0), (0.0, high - 1.0, wide, 1.0), (0.0, 1.0, 1.0, high - 2.0), (wide - 1.0, 1.0, 1.0, high - 2.0)] {
        d.rect(Rect::new(rect.x + x, rect.y + y, w, h), color).tag(tag.0, tag.1);
    }
}

/// A line of text in smooth letters, its capitals where those of the 8×8 font would be.
fn write(d: &mut DrawList, pos: Vec2, text: &str, color: Color, scale: u32, tag: (&'static str, u32)) {
    let (face, size) = style(text, scale);
    let top = pos.y + MIDDLE * scale as f32 - size / 2.0;
    for (piece, x, wide) in laid(text, scale) {
        if is_mark(piece) {
            crate::keys::key(d, vec2(pos.x + x, pos.y), wide, piece, color, x == 0.0, tag);
        } else {
            for points in outlines(face, vec2(pos.x + x, top), piece, size) {
                d.polygon(&points, color).tag(tag.0, tag.1);
            }
        }
    }
}

/// The outlines of some letters, their line's top-left at a place: as the engine's
/// `d.words` has them, which gives them no tag.
fn outlines(face: &Face, at: Vec2, words: &str, size: f32) -> Vec<Vec<Vec2>> {
    let k = size / face.em as f32;
    let base = at.y + size / 2.0 + (face.up - face.down) as f32 * k / 2.0;
    let mut x = at.x;
    let mut all = Vec::new();
    for letter in words.chars() {
        let place = (letter as usize).checked_sub(' ' as usize).filter(|place| *place < face.letters.len());
        let letter = &face.letters[place.unwrap_or('?' as usize - ' ' as usize)];
        if !letter.outline.is_empty() {
            all.push(letter.outline.iter().map(|&(px, py)| vec2(x + px as f32 * k, base + py as f32 * k)).collect());
        }
        x += letter.wide as f32 * k;
    }
    all
}
