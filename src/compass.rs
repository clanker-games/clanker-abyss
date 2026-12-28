//! The compass along the top of the picture: north, the boat, the crew, their
//! bases and their pins, each at the way it lies from the diver.
//!
//! The strip is a piece of a round of [`ROUND`] pixels, whose middle is the way
//! the diver faces: by their own heading and from their own body, never from the
//! camera, which stands to their side. So what is in the middle is what they swim
//! to, and looking up or down moves nothing. Everything is placed on the round
//! once, in whole pixels, and the round is turned: what is on it keeps its
//! distance from all else as one looks about.
//!
//! It is worked from the state and holds none. Whatever else is drawn near the
//! top of the picture asks [`clear_of`], which keeps it from under the strip.

use std::f32::consts::TAU;

use engine::prelude::*;

use crate::crew::COLORS;
use crate::hud::{AMBER, BACK, GOOD, INK, WARN};
use crate::marks::WORDS_ON;
use crate::pins::{self, PLATE};
use crate::craft::CraftKind;
use crate::{CANVAS_SIZE, World, rig};

/// The pixels of a whole turn: a quarter is 120, and 15 degrees are 20.
pub const ROUND: i32 = 480;

/// The middle of the strip, how far to each side of it things are drawn, and where
/// the boat and the crew are held who are past that.
pub const MIDDLE: i32 = CANVAS_SIZE.0 as i32 / 2;
pub const SHOWN: i32 = 120;
pub const HELD: i32 = 132;

/// Over how many pixels the letters and the ticks fade at each end.
const FADES: i32 = 16;

/// What is nearer than this is left out: one sees it.
const BY_IT: f32 = 60.0;

/// How near the middle a thing is named, and how near two signs may be.
const NAMED: i32 = 12;
const APART: i32 = 10;
const CREW_APART: i32 = 8;
/// By how much farther the boat's sign is moved to the right than to the left.
const RATHER: i32 = 6;

/// The strip, and all that is the compass's: the strip with the mark of the way ahead
/// that stands on it and the words under it.
pub const STRIP: Rect = Rect::new(178.0, 4.0, 284.0, 28.0);
pub const PLACE: Rect = Rect::new(174.0, 0.0, 292.0, 45.0);

/// Where the words' plates lie, and how high they are.
const WORDS_Y: f32 = 33.0;
const WORDS_HIGH: f32 = 12.0;

/// Its tag, and the ids of its parts: the strip and its ticks are 0, a letter 1 to
/// 4, the mark of the way ahead [`AHEAD`], a member's sign theirs over [`CREW`], a base's its place in the list over
/// [`BASES`], a pin's its number over [`PINS`]. The words are [`WORDS`] and 0 for the
/// left, 1 for the middle and 2 for the right.
pub const TAG: &str = "compass";
pub const AHEAD: u32 = 5;
pub const BOAT: u32 = 10;
pub const RIG: u32 = 11;
pub const CREW: u32 = 20;
pub const BASES: u32 = 40;
pub const PINS: u32 = 100;
pub const WORDS: u32 = 200;

/// `rect`, or if it is where the compass is, as wide and high under it: for what is
/// drawn near the top of the picture.
pub fn clear_of(rect: Rect) -> Rect {
    if rect.overlaps(PLACE) { Rect::new(rect.x, PLACE.bottom() + 2.0, rect.w, rect.h) } else { rect }
}

/// The plate of some words that stand over a thing, or, where the compass is in
/// their way, under it, from `under` down.
pub fn over_or_under(over: Rect, under: f32) -> Rect {
    let clear = clear_of(over);
    if clear == over { over } else { Rect::new(clear.x, clear.y.max(under), clear.w, clear.h) }
}

/// Where on the round a bearing lies, east at 0 and south a quarter on.
fn on_round(bearing: f32) -> i32 {
    (bearing * ROUND as f32 / TAU).round() as i32
}

/// A place on the round as it is from the middle, to the right over 0. The round is
/// cut a little to the left of dead astern: what one swims straight away from stays
/// at the right end, and does not jump from end to end.
fn from_middle(place: i32) -> i32 {
    (place + 224).rem_euclid(ROUND) - 224
}

/// How far two places on the round are from one another.
fn between(a: i32, b: i32) -> i32 {
    let off = (a - b).rem_euclid(ROUND);
    off.min(ROUND - off)
}

/// A thing on the round: where, what it is called and how far it is.
struct Thing {
    place: i32,
    name: String,
    color: Color,
    /// In units.
    far: f32,
}

impl Thing {
    fn said(&self) -> String {
        format!("{} {}m", self.name, (self.far / 8.0) as i32)
    }
}

/// The compass of one diver.
pub fn draw(world: &World, member: u8, d: &mut DrawList) {
    let diver = world.crew.get(member);
    let body = world.body(member);
    let turn = on_round(world.view_of(member).0);
    let seen = |place: i32| from_middle(place - turn);
    let place = |to: Vec3| on_round(trig::atan2(to.y, to.x));
    // How far a thing is, for one that is not right here.
    let off = |at: Vec3| Some(at - body).filter(|to| to.length() >= BY_IT);

    let home = world.crafts.home();
    // A crew with no boat goes by the rig as another does by its boat.
    let (at_sea, name) = if home.kind == CraftKind::Rig { (false, rig::NAME) } else { (true, "BOAT") };
    let boat = off(home.pos).filter(|_| diver.aboard() != Some(home.id)).map(|to| Thing {
        place: place(to),
        name: name.into(),
        color: GOOD,
        far: to.length(),
    });
    let crew: Vec<(u8, Thing)> = (world.crew.divers.iter())
        .filter(|mate| mate.here() && mate.member != member)
        .filter_map(|mate| {
            let to = off(world.body(mate.member))?;
            let own = COLORS[usize::from(mate.member) - 1];
            let (name, color) = match mate.out {
                0 => (format!("DIVER {}", mate.member), own),
                _ => ("HELP".into(), if world.tick % 30 < 18 { WARN } else { own }),
            };
            Some((mate.member, Thing { place: place(to), name, color, far: to.length() }))
        })
        .collect();
    // The bases and then the pins, each by how far it is, and none that would lie on
    // the sign of one before it. What is nearer than the boat comes first, and then her
    // own sign, a little to a side of it: it is what one meets on the way to her. It
    // goes by the round and not by what shows of it, so none comes or goes as one turns.
    let bases = &world.crafts.bases;
    let mut signs: Vec<(Sign, Thing)> = Vec::new();
    let mut found: Vec<(u32, Sign, Thing)> = Vec::new();
    for (index, base) in (0..).zip(bases) {
        if let Some(to) = off(base.frame.pos).filter(|_| diver.aboard() != Some(base.id)) {
            let name = if bases.len() > 1 { format!("BASE {}", index + 1) } else { "BASE".into() };
            found.push((index, Sign::Base(index), Thing { place: place(to), name, color: INK, far: to.length() }));
        }
    }
    let rig = world.crafts.rig();
    if let Some(to) = off(rig.pos).filter(|_| at_sea && diver.aboard() != Some(rig.id)) {
        found.push((0, Sign::Rig, Thing { place: place(to), name: rig::NAME.into(), color: GOOD, far: to.length() }));
    }
    let nearest = |a: &(u32, Sign, Thing), b: &(u32, Sign, Thing)| a.2.far.total_cmp(&b.2.far).then(a.0.cmp(&b.0));
    found.sort_by(nearest);
    let mut pinned: Vec<(u32, Sign, Thing)> = (world.pins.iter())
        .filter_map(|pin| {
            // Over the ground: a pin has no depth.
            let to = off(pin.at.at_height(body.z))?;
            let thing = Thing { place: place(to), name: pin.kind.title().into(), color: pin.color(), far: to.length() };
            Some((pin.id, Sign::Pin(pin.id, pin.kind), thing))
        })
        .collect();
    pinned.sort_by(nearest);
    let near = |thing: &Thing| boat.as_ref().is_some_and(|boat| thing.far < boat.far);
    let (nearer, farther): (Vec<_>, Vec<_>) = found.into_iter().chain(pinned).partition(|(.., thing)| near(thing));
    for (_, sign, thing) in nearer {
        if signs.iter().all(|(_, other)| between(other.place, thing.place) >= APART) {
            signs.push((sign, thing));
        }
    }
    let boat_sign = boat.as_ref().map(|boat| beside(boat.place, &signs));
    if let Some(at) = boat_sign {
        signs.retain(|(_, other)| between(other.place, at) >= APART);
    }
    for (_, sign, thing) in farther {
        if signs.iter().map(|(_, other)| other.place).chain(boat_sign).all(|other| between(other, thing.place) >= APART) {
            signs.push((sign, thing));
        }
    }

    d.round_rect(STRIP, 4.0, BACK).tag(TAG, 0);
    draw_ahead(d);
    draw_points(d, &seen);
    draw_crew(d, &crew, &seen);
    if let Some(x) = boat_sign.map(seen) {
        draw_boat(d, center(x.clamp(-HELD, HELD), 25.5), if x.abs() > HELD { x.signum() } else { 0 }, at_sea);
    }
    for (sign, thing) in &signs {
        let x = seen(thing.place);
        if x.abs() > SHOWN {
            continue;
        }
        let at = center(x, 25.5);
        match *sign {
            Sign::Base(index) => draw_base(d, at, BASES + index),
            Sign::Rig => {
                d.round_rect(Rect::centered(at, PLATE * 2.0, PLATE * 2.0), 2.0, WORDS_ON).tag(TAG, RIG);
                draw_platform(d, at, RIG);
            }
            Sign::Pin(id, kind) => pins::icon(d, at, kind, thing.color, TAG, PINS + id),
        }
    }

    // What is ahead by its name, under the middle, and the boat at the side she is
    // on: each has a place of its own, so none jumps about or lies on another. She is
    // named in the middle only with nothing nearer ahead: at the side she is told of
    // all the same.
    let aside = |thing: &Thing| seen(thing.place).abs();
    let boat_ahead = boat.as_ref().filter(|boat| aside(boat) <= NAMED);
    let named = (crew.iter().map(|(_, mate)| mate))
        .chain(signs.iter().map(|(_, thing)| thing))
        .filter(|thing| aside(thing) <= NAMED)
        .filter(|thing| boat_ahead.is_none_or(|boat| thing.far < boat.far || aside(thing) < aside(boat)))
        .min_by_key(|thing| aside(thing))
        .or(boat_ahead);
    if let Some(thing) = named {
        let said = thing.said();
        let left = MIDDLE as f32 - wide(&said) / 2.0;
        draw_words(d, left, &said, thing.color, WORDS + 1);
    }
    if let Some(boat) = boat.as_ref().filter(|boat| !named.is_some_and(|named| std::ptr::eq(named, *boat))) {
        let said = boat.said();
        // Behind what is ahead she is always at the right: her words would go from
        // side to side as one sways on the way to her.
        let (left, side) = if seen(boat.place) < -NAMED {
            (PLACE.x, 0)
        } else {
            (PLACE.right() - wide(&said), 2)
        };
        draw_words(d, left, &said, boat.color, WORDS + side);
    }
}

/// Where on the round the boat's sign is, whose place is `at`: there, or as little to a
/// side as keeps it off the signs before it, which rather is the right. So it does not go
/// from side to side of one that is right on the way to her. With no room near it stays,
/// and they go.
fn beside(at: i32, signs: &[(Sign, Thing)]) -> i32 {
    let free = |by: &i32| signs.iter().all(|(_, other)| between(other.place, at + by) >= APART);
    let cost = |by: &i32| if *by < 0 { RATHER - by } else { *by };
    (-2 * APART..=2 * APART).filter(free).min_by_key(cost).map_or(at, |by| at + by)
}

/// What a sign on the strip is of.
enum Sign {
    Rig,
    Base(u32),
    Pin(u32, pins::PinKind),
}

/// The middle of what stands `x` from the strip's middle: of the pixel there.
fn center(x: i32, y: f32) -> Vec2 {
    vec2((MIDDLE + x) as f32 + 0.5, y)
}

/// The mark of the way ahead: a small wedge on the strip's upper edge that points into
/// it, over the letters, and a line on its lower edge, under the signs. So it hides
/// none of them.
fn draw_ahead(d: &mut DrawList) {
    let middle = MIDDLE as f32 + 0.5;
    d.rect(Rect::new(middle - 5.5, 0.0, 11.0, 4.0), BACK).tag(TAG, AHEAD);
    for (row, wide) in [(1.0, 7.0), (2.0, 5.0), (3.0, 3.0), (4.0, 1.0)] {
        d.rect(Rect::new(middle - wide / 2.0, row, wide, 1.0), INK).tag(TAG, AHEAD);
    }
    d.rect(Rect::new(middle - 3.5, 31.0, 7.0, 1.0), INK).tag(TAG, AHEAD);
}

/// The letters of the four winds and the ticks between them.
fn draw_points(d: &mut DrawList, seen: &impl Fn(i32) -> i32) {
    for tick in 0..ROUND / 20 {
        let x = seen(tick * 20);
        let left = SHOWN - x.abs();
        if left <= 0 {
            continue;
        }
        let faded = |color: Color| Color::rgba(color.r, color.g, color.b, (left.min(FADES) * 255 / FADES) as u8);
        let at = (MIDDLE + x) as f32;
        if tick % 6 == 0 {
            let (letter, color) = [("E", INK), ("S", INK), ("W", INK), ("N", AMBER)][(tick / 6) as usize];
            d.text(vec2(at - 4.0, 6.0), letter, faded(color)).tag(TAG, 1 + (tick / 6) as u32);
        } else {
            let high = if tick % 3 == 0 { 5.0 } else { 3.0 };
            d.rect(Rect::new(at, 14.0 - high, 1.0, high), faded(INK)).tag(TAG, 0);
        }
    }
}

/// The crew, a triangle each in their color. None is ever off the strip or on
/// another: they are moved apart, and one who is past an end is held at it and
/// points out of it.
fn draw_crew(d: &mut DrawList, crew: &[(u8, Thing)], seen: &impl Fn(i32) -> i32) {
    let mut row: Vec<(i32, i32, u8, Color)> = (crew.iter())
        .map(|(member, mate)| (seen(mate.place), 0, *member, mate.color))
        .collect();
    row.sort_by_key(|&(x, _, member, _)| (x, member));
    let mut least = -HELD;
    for mate in &mut row {
        mate.1 = mate.0.clamp(least, HELD.max(least));
        least = mate.1 + CREW_APART;
    }
    let mut most = HELD;
    for mate in row.iter_mut().rev() {
        mate.1 = mate.1.min(most);
        most = mate.1 - CREW_APART;
    }
    for (real, x, member, color) in row {
        let at = center(x, 17.5);
        let points = if real.abs() > HELD {
            let out = real.signum() as f32;
            [vec2(-2.5 * out, -3.5), vec2(-2.5 * out, 3.5), vec2(2.5 * out, 0.0)]
        } else {
            [vec2(-3.5, -2.5), vec2(3.5, -2.5), vec2(0.0, 2.5)]
        };
        d.triangle(at + points[0], at + points[1], at + points[2], color).tag(TAG, CREW + u32::from(member));
    }
}

/// The rig's sign: its deck on its legs, and the mast over it.
fn draw_platform(d: &mut DrawList, at: Vec2, id: u32) {
    for (x, y, wide, high) in [(-4.5, -0.5, 9.0, 2.0), (-3.5, 1.5, 1.5, 3.0), (2.0, 1.5, 1.5, 3.0), (-1.0, -4.5, 1.5, 4.0)] {
        d.rect(Rect::new(at.x + x, at.y + y, wide, high), GOOD).tag(TAG, id);
    }
}

/// The boat's sign, a hull with its wheelhouse, or the rig's where a crew has no boat, and outside it a chevron for the
/// end she is past: -1, 1, or 0 for one on the strip.
fn draw_boat(d: &mut DrawList, at: Vec2, past: i32, at_sea: bool) {
    d.round_rect(Rect::centered(at, PLATE * 2.0, PLATE * 2.0), 2.0, WORDS_ON).tag(TAG, BOAT);
    if at_sea {
        let hull = [(-4.5, 0.5), (4.5, 0.5), (3.0, 4.0), (-3.0, 4.0)].map(|(x, y)| at + vec2(x, y));
        d.polygon(&hull, GOOD).tag(TAG, BOAT);
        d.rect(Rect::new(at.x - 2.5, at.y - 3.5, 4.0, 3.0), GOOD).tag(TAG, BOAT);
    } else {
        draw_platform(d, at, BOAT);
    }
    if past != 0 {
        let out = past as f32;
        let tip = |x: f32, y: f32| at + vec2(x * out, y);
        d.triangle(tip(6.5, -3.5), tip(6.5, 3.5), tip(9.5, 0.0), GOOD).tag(TAG, BOAT);
    }
}

/// A base's sign: a dome on its floor.
fn draw_base(d: &mut DrawList, at: Vec2, id: u32) {
    d.round_rect(Rect::centered(at, PLATE * 2.0, PLATE * 2.0), 2.0, WORDS_ON).tag(TAG, id);
    let dome = [(-3.8, 2.0), (-3.4, -0.6), (-2.0, -2.7), (0.0, -3.6), (2.0, -2.7), (3.4, -0.6), (3.8, 2.0)];
    d.polygon(&dome.map(|(x, y)| at + vec2(x, y)), INK).tag(TAG, id);
    d.rect(Rect::new(at.x - 4.5, at.y + 2.5, 9.0, 1.0), INK).tag(TAG, id);
}

/// How wide the plate of some words is.
fn wide(said: &str) -> f32 {
    said.len() as f32 * 8.0 + 6.0
}

fn draw_words(d: &mut DrawList, left: f32, said: &str, color: Color, id: u32) {
    d.round_rect(Rect::new(left, WORDS_Y, wide(said), WORDS_HIGH), 3.0, WORDS_ON).tag(TAG, id);
    d.text(vec2(left + 3.0, WORDS_Y + 2.0), said, color).tag(TAG, id);
}
