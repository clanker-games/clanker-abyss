//! The chart of the sea, on the table in the boat's wheelhouse and in the
//! GRAMPUS's command room: the whole crater from above, shown where the crew
//! has been, with where everyone is, and the page on which they set pins.
//!
//! The picture of the ground is an asset, `assets/chart.png`, written from the
//! shape of the sea by `examples/seabed.rs` with [`picture`]. What the crew has
//! seen of it is [`Explored`], a bit for each square of 64 units, kept in the
//! save. The page is an [`Open`](crate::vessels::hands::Open) of
//! [`Page::Chart`](crate::vessels::hands::Page), worked by [`World::work_chart`]
//! and drawn by [`World::draw_chart`]; both ask [`World::on_chart`], so what a
//! press does is always what the foot of the page says it will.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::{Aboard, CraftKind};
use crate::crew::{At, COLORS};
use crate::heights::{self, ATOLL, BARGES, BLUE_HOLE, EAST, Over, SOUTH, Zone};
use crate::letters::width;
use crate::pins::{self, PinKind};
use crate::seabed::{self, assets, floor_height};
use crate::supply::pages::pointer;
use crate::supply::screens::Hands;
use crate::vessels::VesselEvent;
use crate::vessels::hands::Page;
use crate::{Event, FIRE, MINE, World, finds};

/// The picture's width and height, in pixels, and the units of the sea a pixel is.
pub const PICTURE: (usize, usize) = (432, 288);
pub const UNITS: f32 = EAST / PICTURE.0 as f32;

/// The colors of the depths, each down to so many metres and the last beyond.
pub const DEPTHS: [(u32, Color); 10] = [
    (5, Color::hex(0x9f_d8_c4)),
    (8, Color::hex(0x7c_c8_bf)),
    (12, Color::hex(0x58_b0_b4)),
    (16, Color::hex(0x3f_97_a6)),
    (24, Color::hex(0x2f_7d_96)),
    (36, Color::hex(0x26_66_84)),
    (55, Color::hex(0x1f_50_70)),
    (80, Color::hex(0x18_3c_5b)),
    (110, Color::hex(0x12_2b_47)),
    (u32::MAX, Color::hex(0x0c_1d_35)),
];
/// Land up to 3 m over the water, and higher.
const SAND: Color = Color::hex(0xd6_c3_8c);
const ROCK: Color = Color::hex(0x83_8b_9c);

/// The color of ground at a height over the water, in units.
pub fn color_at(height: f64) -> Color {
    if height >= 0.0 {
        return if height <= 24.0 { SAND } else { ROCK };
    }
    let color = DEPTHS.iter().find(|(to, _)| -height <= f64::from(*to) * 8.0);
    color.map_or(DEPTHS[DEPTHS.len() - 1].1, |(_, color)| *color)
}

/// The picture of the whole sea from above, north at the top, row by row: what
/// `assets/chart.png` holds. It is of the ground's top, so no tunnel shows but
/// where it is open, and is lit from the north-west. Worked as the heights are,
/// in `f64`, so it is the same on every machine.
pub fn picture() -> Vec<Color> {
    let side = heights::COLUMNS as usize + 1;
    let tops: Vec<f64> = (0..side * (heights::ROWS as usize + 1))
        .map(|at| match heights::corner((at % side) as i32, (at / side) as i32) {
            (_, Over::Rock { top, .. }) => f64::from(top),
            (floor, _) => f64::from(floor),
        })
        .collect();
    // The middle of a pixel, straight between the corners round it.
    let height = |x: usize, y: usize| {
        let wide = f64::from(heights::COLUMNS) / PICTURE.0 as f64;
        let (gx, gy) = ((x as f64 + 0.5) * wide, (y as f64 + 0.5) * wide);
        let (i, j) = (gx as usize, gy as usize);
        let (fx, fy) = (gx - i as f64, gy - j as f64);
        let at = |i: usize, j: usize| tops[j * side + i];
        let row = |j: usize| at(i, j) + (at(i + 1, j) - at(i, j)) * fx;
        row(j) + (row(j + 1) - row(j)) * fy
    };
    let (across, down) = PICTURE;
    let all: Vec<f64> = (0..across * down).map(|at| height(at % across, at / across)).collect();
    let of = |x: usize, y: usize| all[y.min(down - 1) * across + x.min(across - 1)];
    (0..across * down)
        .map(|at| {
            let (x, y) = (at % across, at / across);
            let color = color_at(all[at]);
            // Under 0 it falls away to the south-east, from the light.
            let rise = of(x + 1, y + 1) - of(x.saturating_sub(1), y.saturating_sub(1));
            let light = if rise > 8.0 {
                1.12
            } else if rise < -8.0 {
                0.86
            } else {
                1.0
            };
            let lit = |part: u8| (f64::from(part) * light + 0.5).min(255.0) as u8;
            Color::rgb(lit(color.r), lit(color.g), lit(color.b))
        })
        .collect()
}

// ---- What the crew has seen of it ----

/// The squares from west to east and from north to south, and how wide one is in
/// units.
const SQUARES: (usize, usize) = (144, 96);
const SQUARE: f32 = EAST / SQUARES.0 as f32;
/// Of these the first so many of a row are the first crater's, which had the whole
/// chart until v0.8: three words a row, all its rows first, and after them two words a
/// row for the squares east of it.
const FIRST: usize = 96;
const FIRST_WORDS: usize = FIRST / 32 * SQUARES.1;
const WORDS: usize = FIRST_WORDS + 2 * SQUARES.1;

/// Which word a square's bit is in, and which bit of it.
const fn bit_of(i: usize, j: usize) -> (usize, usize) {
    if i < FIRST { (j * (FIRST / 32) + i / 32, i % 32) } else { (FIRST_WORDS + j * 2 + (i - FIRST) / 32, (i - FIRST) % 32) }
}

/// The steps between two looks round, and how far one charts from where they
/// swim, walk or ride, from the boat and a PIKE, and from what has rooms.
pub const EVERY: u32 = 10;
pub const SWIMMING: f32 = 240.0;
pub const SAILING: f32 = 320.0;
pub const LARGE: f32 = 448.0;
/// What is charted when a crew begins: the reef round the boat, short of the
/// blue hole.
pub const AT_FIRST: f32 = 400.0;
/// What an old save says was seen round each piece that was cut there.
const ROUND_A_CUT: f32 = 192.0;

/// The squares of the sea the crew has charted, a bit each, row by row. Empty
/// is a save's from before there was a chart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Explored(Vec<u32>);

impl Explored {
    /// A chart with nothing on it.
    pub fn blank() -> Explored {
        Explored(vec![0; WORDS])
    }

    /// Whether it is a whole chart, as a world always has.
    pub fn is_whole(&self) -> bool {
        self.0.len() == WORDS
    }

    /// A save's chart as one of the whole sea: what was charted before the sea grew
    /// stays charted, with blank paper east of it. None for one from before there was
    /// a chart.
    pub fn grown(mut self) -> Option<Explored> {
        if self.0.len() == FIRST_WORDS {
            self.0.resize(WORDS, 0);
        }
        self.is_whole().then_some(self)
    }

    fn square(&self, i: usize, j: usize) -> bool {
        let (word, bit) = bit_of(i, j);
        self.0.get(word).is_some_and(|word| word >> bit & 1 == 1)
    }

    /// Whether a place is charted.
    pub fn has(&self, at: Vec2) -> bool {
        let square = |v: f32, far: f32| (0.0..far).contains(&v).then_some((v / SQUARE) as usize);
        square(at.x, EAST).zip(square(at.y, SOUTH)).is_some_and(|(i, j)| self.square(i, j))
    }

    /// Chart every square whose middle is within `reach` of a place.
    pub fn reveal(&mut self, at: Vec2, reach: f32) {
        for (i, j) in squares_near(at, reach) {
            let (word, bit) = bit_of(i, j);
            if let Some(word) = self.0.get_mut(word) {
                *word |= 1 << bit;
            }
        }
    }

    /// How much of the sea is charted, from 0 to 1. What is dry land counts for
    /// nothing: most of it lies behind the shore.
    pub fn share(&self) -> f32 {
        static WATER: OnceLock<Vec<u32>> = OnceLock::new();
        let water = WATER.get_or_init(|| {
            let mut all = Explored::blank();
            for (i, j) in (0..SQUARES.1).flat_map(|j| (0..SQUARES.0).map(move |i| (i, j))) {
                let (middle, (word, bit)) = (middle_of(i, j), bit_of(i, j));
                all.0[word] |= u32::from(floor_height(middle.x, middle.y) < 0.0) << bit;
            }
            all.0
        });
        let all: u32 = water.iter().map(|word| word.count_ones()).sum();
        let seen: u32 = water.iter().zip(&self.0).map(|(water, seen)| (water & seen).count_ones()).sum();
        seen as f32 / all.max(1) as f32
    }
}

fn middle_of(i: usize, j: usize) -> Vec2 {
    vec2((i as f32 + 0.5) * SQUARE, (j as f32 + 0.5) * SQUARE)
}

/// The squares whose middles are within `reach` of a place.
fn squares_near(at: Vec2, reach: f32) -> impl Iterator<Item = (usize, usize)> {
    let to = |v: f32, most: usize| (v / SQUARE).clamp(0.0, most as f32) as usize;
    let (left, right) = (to(at.x - reach, SQUARES.0), (to(at.x + reach, SQUARES.0) + 1).min(SQUARES.0));
    let (top, bottom) = (to(at.y - reach, SQUARES.1), (to(at.y + reach, SQUARES.1) + 1).min(SQUARES.1));
    (top..bottom)
        .flat_map(move |j| (left..right).map(move |i| (i, j)))
        .filter(move |&(i, j)| (middle_of(i, j) - at).length() <= reach)
}

/// How far one charts who is aboard a kind of craft.
const fn charts(kind: CraftKind) -> f32 {
    match kind {
        CraftKind::Jetski | CraftKind::Walker => SWIMMING,
        CraftKind::Tender | CraftKind::Pike | CraftKind::Marlin => SAILING,
        CraftKind::Grampus | CraftKind::Rig => LARGE,
    }
}

/// The step of play the crew hears of the light in the east at, if nobody has been
/// there: about when their first dives are behind them.
const TOLD: u32 = 60 * 60 * 9;

impl World {
    /// Tell a crew that has not seen the second reef that it is there: a voice from
    /// orbit, once in a world.
    pub(crate) fn told_of_the_light(&mut self) {
        if self.played != TOLD || self.explored.has(ATOLL) {
            return;
        }
        for diver in self.crew.divers.iter_mut().filter(|diver| diver.here()) {
            for line in ["Orbit: a light flashes in the east,", "past the gap in the islands.", "Shallow water there, and garnet."] {
                diver.kit.note_for(line, 60 * 14);
            }
        }
    }

    /// Chart what the crew is near: each who is awake, by where they are or by
    /// the craft or the base they are in. An empty craft charts nothing.
    pub(crate) fn explore(&mut self) {
        for member in self.crew.here() {
            let diver = self.crew.get(member);
            if !diver.awake() {
                continue;
            }
            let (at, reach) = match diver.aboard().and_then(|id| self.crafts.aboard(id)) {
                None => (self.body(member), SWIMMING),
                Some(Aboard::Craft(craft)) => (craft.pos, charts(craft.kind)),
                Some(Aboard::Base(base)) => (base.frame.pos, LARGE),
            };
            self.explored.reveal(at.ground(), reach);
        }
    }

    /// The chart of a save from before there was one, by what else the save has:
    /// where the crew has surely been.
    pub(crate) fn charted_by_what_is_kept(&self) -> Explored {
        let mut seen = Explored::blank();
        seen.reveal(seabed::START_BOAT.ground(), AT_FIRST);
        for craft in &self.crafts.list {
            seen.reveal(craft.pos.ground(), charts(craft.kind));
        }
        for base in &self.crafts.bases {
            seen.reveal(base.frame.pos.ground(), LARGE);
        }
        for (_, find) in finds::places().iter().enumerate().filter(|(find, _)| self.opened(*find)) {
            seen.reveal(find.ground(), SWIMMING);
        }
        for diver in self.crew.divers.iter().filter(|diver| diver.known && diver.at == At::Ashore) {
            seen.reveal(diver.pos.ground(), SWIMMING);
        }
        for node in &self.mining.touched {
            seen.reveal(node.pos().ground(), ROUND_A_CUT);
        }
        seen
    }
}

// ---- The page ----

/// Where the parts of the page stand on the canvas.
const SHEET: Rect = Rect::new(2.0, 1.0, 636.0, 347.0);
const HEAD: Rect = Rect::new(6.0, 5.0, 628.0, 24.0);
pub const MAP: Rect = Rect::new(8.0, 33.0, PICTURE.0 as f32, PICTURE.1 as f32);
const SIDE_BAR: Rect = Rect::new(446.0, 33.0, 188.0, 288.0);
const FOOT: Rect = Rect::new(6.0, 325.0, 628.0, 20.0);
/// The most glyphs the foot has room for.
pub const FOOT_LONG: usize = 76;
/// The first line of the crew and their crafts, how far apart they are and how
/// many there is room for.
const LIST: f32 = 142.0;
const LINE: f32 = 11.0;
const LINES: usize = 10;

/// How near a pin the pointer takes hold of it, in pixels.
const HOLD: f32 = 7.0;
/// The steps the pointer goes a pixel at a time under an arrow, and then how
/// many it goes.
const SLOW: u32 = 12;
const FAST: f32 = 3.0;
/// How long nobody else takes a pin off that somebody has just set, nor sets one where
/// somebody has just taken one off, in steps: who presses there has not seen it yet.
const FRESH: u32 = 30;

const BACK: Color = Color::rgba(7, 20, 32, 236);
const PANEL: Color = Color::hex(0x10_2a_3c);
const ROW: Color = Color::hex(0x23_57_74);
const INK: Color = Color::hex(0xe6_f4_f1);
const DIM: Color = Color::hex(0x86_a9_b5);
const EDGE: Color = Color::hex(0x06_10_18);
const AMBER: Color = Color::hex(0xff_c8_5a);
const GOOD: Color = Color::hex(0x7f_e3_a0);
const BAD: Color = Color::hex(0xff_7a_66);
/// The blank paper of what nobody has seen, and the same at its edge.
const BLANK: Color = Color::hex(0x39_43_4d);
const EDGE_OF_BLANK: Color = Color::rgba(0x39, 0x43, 0x4d, 150);

/// A diver's hand at the chart.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Table {
    /// Where their pointer is, on the canvas.
    pub cursor: Vec2,
    /// What their next pin says.
    pub kind: PinKind,
    /// The steps an arrow has been held for.
    pub arrow: u32,
    /// The number of the last pin they set, and when.
    #[serde(default)]
    pub pinned: Option<(u32, u32)>,
    /// Where the last pin they took off was, and when.
    #[serde(default)]
    pub took: Option<(Vec2, u32)>,
}

impl Default for Table {
    fn default() -> Table {
        Table { cursor: MAP.center(), kind: PinKind::default(), arrow: 0, pinned: None, took: None }
    }
}

impl Table {
    /// Put the pointer on a place of the sea.
    pub(crate) fn point_at(&mut self, at: Vec2) {
        self.cursor = held_in(on_map(at));
        self.arrow = 0;
    }
}

/// What the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OnChart {
    /// The row of a kind of pin.
    Kind(PinKind),
    /// A pin, by its number.
    Pin(u32),
    /// A place of the sea with none.
    Sea(Vec2),
    Nothing,
}

/// Where a place of the sea is on the canvas, and back: None off the map.
pub fn on_map(at: Vec2) -> Vec2 {
    MAP.pos() + at * (1.0 / UNITS)
}

pub fn in_sea(cursor: Vec2) -> Option<Vec2> {
    MAP.contains(cursor).then(|| (cursor - MAP.pos()) * UNITS)
}

fn held_in(cursor: Vec2) -> Vec2 {
    vec2(cursor.x.clamp(2.0, 637.0), cursor.y.clamp(2.0, 347.0))
}

/// The row of a kind of pin, by its place in [`PinKind::ALL`].
pub fn kind_row(place: usize) -> Rect {
    Rect::new(SIDE_BAR.x + 3.0, 36.0 + place as f32 * 16.0, SIDE_BAR.w - 6.0, 15.0)
}

/// What a kind of pin is good for.
const fn note(kind: PinKind) -> &'static str {
    match kind {
        PinKind::Place => "any place to find again",
        PinKind::Ore => "ore to come back for",
        PinKind::Danger => "something that bites",
        PinKind::Salvage => "scrap and boxes",
        PinKind::Camp => "ground for a base",
    }
}

/// Each zone's name: its middle on the picture, in pixels, and where in the sea
/// one has to have been, about, for it to show.
const NAMES: [(Zone, Vec2, Vec2); 14] = [
    (Zone::Reef, vec2(128.0, 184.0), vec2(3060.0, 4330.0)),
    (Zone::BlueHole, vec2(98.0, 216.0), BLUE_HOLE),
    (Zone::Kelp, vec2(56.0, 186.0), vec2(1330.0, 4130.0)),
    (Zone::Graveyard, vec2(230.0, 183.0), vec2(4900.0, 3900.0)),
    (Zone::Flats, vec2(150.0, 250.0), vec2(3200.0, 5333.0)),
    (Zone::Wall, vec2(100.0, 140.0), vec2(2133.0, 2987.0)),
    (Zone::Hollows, vec2(214.0, 120.0), vec2(4560.0, 2560.0)),
    (Zone::Vents, vec2(67.0, 91.0), vec2(1430.0, 1950.0)),
    (Zone::Trench, vec2(144.0, 35.0), vec2(3072.0, 747.0)),
    (Zone::Lantern, vec2(360.0, 210.0), ATOLL),
    (Zone::Kelp, vec2(402.0, 236.0), vec2(8560.0, 4760.0)),
    (Zone::Graveyard, vec2(330.0, 156.0), BARGES),
    (Zone::Wall, vec2(330.0, 82.0), vec2(6900.0, 1900.0)),
    (Zone::Hollows, vec2(376.0, 106.0), vec2(7980.0, 2270.0)),
];
/// How near a zone's heart is near enough for its name.
const KNOWN: f32 = 500.0;

/// The names on a chart: each zone the crew has been near, in two lines, with
/// where each stands on the canvas.
pub fn names(seen: &Explored) -> Vec<(Zone, [(&'static str, Rect); 2])> {
    let known = |zone: Zone, heart: Vec2| match zone {
        // It is a find: only one who has been over it has its name.
        Zone::BlueHole => seen.has(heart),
        _ => squares_near(heart, KNOWN).any(|(i, j)| seen.square(i, j)),
    };
    (NAMES.into_iter())
        .filter(|&(zone, _, heart)| known(zone, heart))
        .map(|(zone, middle, heart)| {
            let title = Zone::title_at(heart);
            let (first, last) = title.rsplit_once(' ').unwrap_or((title, ""));
            let line = |text: &'static str, down: f32| {
                let wide = width(text);
                (text, Rect::new((MAP.x + middle.x - wide / 2.0).round(), MAP.y + middle.y + down, wide, 8.0))
            };
            (zone, [line(first, -9.0), line(last, 0.0)])
        })
        .collect()
}

impl World {
    /// What a diver's pointer is on.
    pub fn on_chart(&self, member: u8) -> OnChart {
        let cursor = self.crew.get(member).chart.cursor;
        if let Some(place) = (0..PinKind::ALL.len()).find(|place| kind_row(*place).contains(cursor)) {
            return OnChart::Kind(PinKind::ALL[place]);
        }
        match in_sea(cursor) {
            None => OnChart::Nothing,
            Some(at) => self.pin_near(at, HOLD * UNITS).map_or(OnChart::Sea(at), |pin| OnChart::Pin(pin.id)),
        }
    }

    /// One step of a diver at the chart.
    pub(crate) fn work_chart(&mut self, member: u8, events: &mut Vec<Event>) {
        let look = self.tuning.supply.cursor;
        let diver = self.crew.get_mut(member);
        let hands = Hands::of(&diver.input, &diver.prev, FIRE);
        if hands.back {
            diver.panel = None;
            return;
        }
        let next = diver.input.newly_pressed(&diver.prev).held(MINE);
        let table = &mut diver.chart;
        table.arrow = if hands.arrows == (0, 0) { 0 } else { table.arrow.saturating_add(1) };
        let glide = if table.arrow > SLOW { FAST } else { 1.0 };
        let go = vec2(hands.look.0 as f32, hands.look.1 as f32) * look
            + vec2(hands.arrows.0 as f32, hands.arrows.1 as f32) * glide;
        table.cursor = held_in(table.cursor + go);
        if next {
            let place = PinKind::ALL.iter().position(|kind| *kind == table.kind).unwrap_or(0);
            table.kind = PinKind::ALL[(place + 1) % PinKind::ALL.len()];
        }
        let kind = table.kind;
        if !hands.pressed {
            return;
        }
        match self.on_chart(member) {
            OnChart::Kind(kind) => self.crew.get_mut(member).chart.kind = kind,
            // Two who press for one place at once both mean to have a pin there.
            OnChart::Pin(id) if self.just_pinned(id, member) => {}
            OnChart::Pin(id) => {
                let at = self.pins.iter().find(|pin| pin.id == id).map(|pin| pin.at);
                self.drop_pin(member, id, events);
                self.crew.get_mut(member).chart.took = at.map(|at| (at, self.tick));
            }
            // And two who press to take one off both mean it gone.
            OnChart::Sea(at) if self.just_taken(at, member) => {}
            OnChart::Sea(at) => {
                let pin = self.set_pin(member, at, kind, events);
                self.crew.get_mut(member).chart.pinned = pin.map(|id| (id, self.tick));
                if pin.is_none() {
                    let at = self.body(member).into();
                    events.push(Event::Vessel(VesselEvent::Refused { member, at }));
                }
            }
            OnChart::Nothing => {}
        }
    }

    /// Whether somebody else than `member` has only just set a pin.
    fn just_pinned(&self, id: u32, member: u8) -> bool {
        let mut mates = self.crew.divers.iter().filter(|mate| mate.member != member);
        mates.any(|mate| mate.chart.pinned.is_some_and(|(pin, at)| pin == id && self.tick.wrapping_sub(at) < FRESH))
    }

    /// Whether somebody else than `member` has only just taken a pin off by a place.
    fn just_taken(&self, by: Vec2, member: u8) -> bool {
        let mut mates = self.crew.divers.iter().filter(|mate| mate.member != member);
        mates.any(|mate| {
            mate.chart.took.is_some_and(|(at, when)| (at - by).length() <= HOLD * UNITS && self.tick.wrapping_sub(when) < FRESH)
        })
    }

    /// The line at the foot of a diver's chart: what is under their pointer and
    /// what a press would do, and whether it warns.
    pub fn chart_foot(&self, member: u8) -> (String, bool) {
        let from_boat = |at: Vec2| {
            let far = (at - self.crafts.home().pos.ground()).length() / 8.0;
            format!("{}m from the {}", far as i32, if self.crafts.tender().is_some() { "boat" } else { "rig" })
        };
        match self.on_chart(member) {
            OnChart::Nothing => ("Point at the sea, or at the sign for your next pin".into(), false),
            OnChart::Kind(kind) => (format!("{}, {}: {{fire}} for your next pin", kind.title(), note(kind)), false),
            OnChart::Pin(id) => {
                let Some(pin) = self.pins.iter().find(|pin| pin.id == id) else {
                    return (String::new(), false);
                };
                let by = if pin.member == member { "you".into() } else { format!("diver {}", pin.member) };
                let far = from_boat(pin.at);
                // For a moment a friend's new one is not taken off: `work_chart`.
                let does = if self.just_pinned(id, member) { "" } else { ": {fire} takes it off" };
                (format!("{}, set by {by}, {far}{does}", pin.kind.title()), false)
            }
            OnChart::Sea(at) if pins::dry_rim(at) => ("No water there: no pin".into(), true),
            OnChart::Sea(_) if self.pins.len() >= pins::MOST => ("The chart is full: take a pin off first".into(), true),
            OnChart::Sea(at) if !self.explored.has(at) => (format!("Not charted yet  {}", from_boat(at)), false),
            OnChart::Sea(at) => {
                let top = seabed::ground_height(at.x, at.y) / 8.0;
                let ground = if top < 0.0 {
                    format!("{}  {}m deep", Zone::title_at(at), (-top).round() as i32)
                } else {
                    format!("DRY LAND  {}m high", top.round() as i32)
                };
                (format!("{ground}  {}", from_boat(at)), false)
            }
        }
    }

    /// The chart as a diver has it open, over the whole canvas.
    pub(crate) fn draw_chart(&self, member: u8, d: &mut DrawList) {
        for (rect, color) in [(SHEET, BACK), (HEAD, PANEL), (SIDE_BAR, PANEL), (FOOT, PANEL)] {
            d.round_rect(rect, 4.0, color).tag("chart", 0);
        }
        d.text(vec2(14.0, 13.0), "CHART", INK).tag("chart", 0);
        let share = format!("{}% OF THE SEA CHARTED", (self.explored.share() * 100.0) as i32);
        d.text(vec2(HEAD.right() - 8.0 - width(&share), 13.0), share, DIM).tag("chart", 0);
        self.draw_map(member, d);
        self.draw_side(member, d);
        let (said, warns) = self.chart_foot(member);
        d.text(vec2(14.0, 331.0), said, if warns { AMBER } else { INK }).tag("chart", 0);
        let reads = |mate: u8| self.crew.get(mate).panel.is_some_and(|open| open.page == Page::Chart);
        for mate in self.crew.here().into_iter().filter(|mate| *mate != member && reads(*mate)) {
            let at = self.crew.get(mate).chart.cursor;
            if MAP.contains(at) {
                pointer(d, at, color_of(mate), ("chart_hand", u32::from(mate)));
            }
        }
        pointer(d, self.crew.get(member).chart.cursor, Color::hex(0xff_ff_ff), ("chart_hand", u32::from(member)));
    }

    fn draw_map(&self, member: u8, d: &mut DrawList) {
        d.sprite("chart", MAP.pos()).tag("chart", 0);
        self.draw_blank(d);
        let mut line = 1024.0;
        while line < EAST {
            let far = (line / UNITS).round();
            let color = Color::rgba(230, 244, 241, 28);
            d.rect(Rect::new(MAP.x + far, MAP.y, 1.0, MAP.h), color).tag("chart", 0);
            if line < SOUTH {
                d.rect(Rect::new(MAP.x, MAP.y + far, MAP.w, 1.0), color).tag("chart", 0);
            }
            line += 1024.0;
        }
        words(d, vec2(MAP.center().x - 4.0, MAP.y + 3.0), "N", INK);
        for (_, lines) in names(&self.explored) {
            for (text, rect) in lines {
                words(d, rect.pos(), text, INK);
            }
        }
        for base in &self.crafts.bases {
            house(d, on_map(base.frame.pos.ground()), base.id);
        }
        // What is docked is where its host is, whose sign stands for both.
        for craft in self.crafts.list.iter().filter(|craft| craft.docked.is_none() && craft.sinking == 0) {
            let at = on_map(craft.pos.ground());
            if craft.kind == CraftKind::Tender {
                arrow(d, at, craft.heading, craft.id);
            } else if craft.kind == CraftKind::Rig {
                platform(d, at, craft.id);
            } else {
                lozenge(d, at, if craft.dead { BAD } else { AMBER }, craft.id);
            }
        }
        for pin in &self.pins {
            pins::icon(d, on_map(pin.at), pin.kind, pin.color(), "chart_pin", pin.id);
        }
        for mate in self.crew.here().into_iter().filter(|mate| *mate != member).chain([member]) {
            // One out cold blinks.
            if self.crew.get(mate).out > 0 && self.tick % 40 >= 24 {
                continue;
            }
            let id = u32::from(mate);
            let (at, way) = self.stands_on_map(mate);
            if let Some(way) = way {
                d.stroke(&[at, at + way * 8.0], 3.0, EDGE).tag("chart_crew", id);
            }
            if mate == member {
                d.ellipse(at, 5.0, 5.0, EDGE).tag("chart_crew", id);
                d.ellipse(at, 4.2, 4.2, Color::hex(0xff_ff_ff)).tag("chart_crew", id);
            }
            d.ellipse(at, 3.4, 3.4, EDGE).tag("chart_crew", id);
            if let Some(way) = way {
                d.stroke(&[at, at + way * 8.0], 1.4, color_of(mate)).tag("chart_crew", id);
            }
            d.ellipse(at, 2.6, 2.6, color_of(mate)).tag("chart_crew", id);
        }
    }

    /// Where a member's dot is on the canvas, and the way they look. Those aboard
    /// something stand in a row under its sign, which they would hide, as they
    /// would one another.
    fn stands_on_map(&self, member: u8) -> (Vec2, Option<Vec2>) {
        let diver = self.crew.get(member);
        let Some((id, aboard)) = diver.aboard().and_then(|id| Some((id, self.crafts.aboard(id)?))) else {
            return (on_map(self.body(member).ground()), Some(Vec2::from_angle(self.view_of(member).0)));
        };
        let mates: Vec<u8> = self.crew.here().into_iter().filter(|mate| self.crew.get(*mate).aboard() == Some(id)).collect();
        let place = mates.iter().position(|mate| *mate == member).unwrap_or(0) as f32;
        let along = (place - (mates.len() as f32 - 1.0) / 2.0) * 9.0;
        (on_map(aboard.pose(self.tick).pos.ground()) + vec2(along, 12.0), None)
    }

    /// Blank paper over what nobody has seen, thinner where it meets what
    /// somebody has: a strip for each run of squares along a row.
    fn draw_blank(&self, d: &mut DrawList) {
        let seen = &self.explored;
        let near = |i: usize, j: usize| {
            let (rows, columns) = (j.saturating_sub(1)..(j + 2).min(SQUARES.1), i.saturating_sub(1)..(i + 2).min(SQUARES.0));
            rows.into_iter().any(|j| columns.clone().any(|i| seen.square(i, j)))
        };
        let paper = |i: usize, j: usize| match (seen.square(i, j), near(i, j)) {
            (true, _) => None,
            (false, true) => Some(EDGE_OF_BLANK),
            (false, false) => Some(BLANK),
        };
        let wide = SQUARE / UNITS;
        for j in 0..SQUARES.1 {
            let mut from = 0;
            while from < SQUARES.0 {
                let color = paper(from, j);
                let to = (from + 1..SQUARES.0).find(|i| paper(*i, j) != color).unwrap_or(SQUARES.0);
                if let Some(color) = color {
                    let rect = Rect::new(MAP.x + from as f32 * wide, MAP.y + j as f32 * wide, (to - from) as f32 * wide, wide);
                    d.rect(rect, color).tag("chart_blank", 0);
                }
                from = to;
            }
        }
    }

    /// The column beside the map: the signs to choose from, who and what is
    /// where, and what the colors mean.
    fn draw_side(&self, member: u8, d: &mut DrawList) {
        let (x, chosen) = (SIDE_BAR.x + 8.0, self.crew.get(member).chart.kind);
        let pointed = self.on_chart(member);
        for (place, kind) in PinKind::ALL.into_iter().enumerate() {
            let row = kind_row(place);
            let on = kind == chosen;
            if on {
                d.round_rect(row, 3.0, ROW).tag("chart", 0);
            } else if pointed == OnChart::Kind(kind) {
                d.round_rect(row, 3.0, Color::hex(0x17_3a_50)).tag("chart", 0);
            }
            pins::icon(d, vec2(x + 6.0, row.y + 7.5), kind, color_of(member), "chart", 0);
            d.text(vec2(x + 18.0, row.y + 4.0), kind.title(), if on { INK } else { DIM }).tag("chart", 0);
        }
        let full = self.pins.len() >= pins::MOST;
        let count = format!("PINS {}/{}", self.pins.len(), pins::MOST);
        d.text(vec2(x, 122.0), count, if full { AMBER } else { INK }).tag("chart", 0);

        // Short, since a name stands before it.
        let zone = |at: Vec3| {
            let title = Zone::title_at(at.ground());
            let title = title.strip_prefix("THE ").unwrap_or(title);
            title.strip_prefix("SHIP ").unwrap_or(title)
        };
        let mut lines: Vec<(String, &str, Color)> = Vec::new();
        for mate in [member].into_iter().chain(self.crew.here().into_iter().filter(|mate| *mate != member)) {
            let name = if mate == member { "YOU".into() } else { format!("DIVER {mate}") };
            let place = if self.crew.get(mate).out > 0 { "OUT COLD" } else { zone(self.body(mate)) };
            lines.push((name, place, color_of(mate)));
        }
        // Where the rig is nobody needs to be told.
        for craft in self.crafts.list.iter().filter(|craft| craft.sinking == 0 && craft.kind != CraftKind::Rig) {
            let (place, color) = match craft.kind {
                _ if craft.dead => ("WRECKED", BAD),
                _ if craft.docked.is_some() => ("DOCKED", AMBER),
                CraftKind::Tender => (zone(craft.pos), GOOD),
                _ => (zone(craft.pos), AMBER),
            };
            // One with a long name goes by it alone, without her kind before it.
            let name = self.name_of(craft.id);
            let short = name.split_once(' ').map_or(name.as_str(), |(_, own)| own);
            let name = if width(&name) > SIDE_BAR.w - 16.0 { short.to_string() } else { name };
            lines.push((name, place, color));
        }
        // Who is where on one line, or on two where a name is long.
        let (mut line, mut left_out) = (0, 0);
        for (name, place, color) in lines {
            let two = width(&name) + width(place) + 8.0 > SIDE_BAR.w - 16.0;
            if line + 1 + usize::from(two) > LINES {
                left_out += 1;
                continue;
            }
            let y = LIST + line as f32 * LINE;
            d.text(vec2(x, y), name, color).tag("chart", 0);
            line += 1 + usize::from(two);
            d.text(vec2(SIDE_BAR.right() - 8.0 - width(place), y + if two { LINE } else { 0.0 }), place, DIM).tag("chart", 0);
        }
        if left_out > 0 {
            d.text(vec2(SIDE_BAR.right() - 64.0, 122.0), format!("+{left_out} MORE"), DIM).tag("chart", 0);
        }

        // One strip of the colors of the depths, with where some of them end.
        d.text(vec2(x, 262.0), "DEPTH IN M", INK).tag("chart", 0);
        let wide = ((SIDE_BAR.w - 16.0) / DEPTHS.len() as f32).floor();
        for (place, (to, color)) in DEPTHS.into_iter().enumerate() {
            let left = x + place as f32 * wide;
            d.rect(Rect::new(left, 275.0, wide, 10.0), color).tag("chart", 0);
            if place % 2 == 1 && to != u32::MAX {
                let said = to.to_string();
                d.rect(Rect::new(left + wide - 1.0, 275.0, 1.0, 13.0), DIM).tag("chart", 0);
                d.text(vec2(left + wide - width(&said) / 2.0, 291.0), said, DIM).tag("chart", 0);
            }
        }
    }
}

/// The picture of the ground with its top-left at a place, as boxes of one color each: a
/// window draws those at its own size, and a picture only enlarged.
pub(crate) fn draw_ground(d: &mut DrawList, at: Vec2, tag: (&'static str, u32)) {
    static BOXES: OnceLock<Vec<(Rect, Color)>> = OnceLock::new();
    for (rect, color) in BOXES.get_or_init(boxes) {
        d.rect(Rect::new(at.x + rect.x, at.y + rect.y, rect.w, rect.h), *color).tag(tag.0, tag.1);
    }
}

/// The picture cut into boxes, each as wide as it can be and then as high.
fn boxes() -> Vec<(Rect, Color)> {
    let Some(sprite) = assets().sprite("chart") else { return Vec::new() };
    let (wide, high) = (PICTURE.0 as u32, PICTURE.1 as u32);
    let of = |x: u32, y: u32| sprite.pixel(0, x, y);
    let mut done = vec![false; PICTURE.0 * PICTURE.1];
    let mut boxes = Vec::new();
    for (y, x) in (0..high).flat_map(|y| (0..wide).map(move |x| (y, x))) {
        if done[(y * wide + x) as usize] {
            continue;
        }
        let color = of(x, y);
        let free = |done: &[bool], x: u32, y: u32| of(x, y) == color && !done[(y * wide + x) as usize];
        let right = (x..wide).find(|x| !free(&done, *x, y)).unwrap_or(wide);
        let low = (y..high).find(|y| !(x..right).all(|x| free(&done, x, *y))).unwrap_or(high);
        for y in y..low {
            done[(y * wide + x) as usize..(y * wide + right) as usize].fill(true);
        }
        boxes.push((Rect::new(x as f32, y as f32, (right - x) as f32, (low - y) as f32), color));
    }
    boxes
}

fn color_of(member: u8) -> Color {
    COLORS[usize::from(member) - 1]
}

/// Words on the map, with a dark edge on every side: over the pale shallows
/// they could not be read without.
fn words(d: &mut DrawList, at: Vec2, text: &str, color: Color) {
    for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        d.text(at + vec2(x, y), text, EDGE).tag("chart_name", 0);
    }
    d.text(at, text, color).tag("chart_name", 0);
}

/// A shape on the map with a dark edge.
fn sign(d: &mut DrawList, points: &[Vec2], color: Color, id: u32) {
    d.stroke(points, 2.4, EDGE).closed().tag("chart_craft", id);
    d.polygon(points, color).tag("chart_craft", id);
}

fn arrow(d: &mut DrawList, at: Vec2, heading: f32, id: u32) {
    let ahead = Vec2::from_angle(heading);
    let side = vec2(-ahead.y, ahead.x);
    sign(d, &[at + ahead * 7.5, at - ahead * 5.0 + side * 5.0, at - ahead * 5.0 - side * 5.0], GOOD, id);
}

fn lozenge(d: &mut DrawList, at: Vec2, color: Color, id: u32) {
    sign(d, &[(0.0, -5.0), (5.0, 0.0), (0.0, 5.0), (-5.0, 0.0)].map(|(x, y)| at + vec2(x, y)), color, id);
}

/// The rig from above: a square on its four feet.
fn platform(d: &mut DrawList, at: Vec2, id: u32) {
    let shape = [
        (-6.0, -6.0), (-3.5, -6.0), (-3.5, -4.0), (3.5, -4.0), (3.5, -6.0), (6.0, -6.0), (6.0, -3.5), (4.0, -3.5),
        (4.0, 3.5), (6.0, 3.5), (6.0, 6.0), (3.5, 6.0), (3.5, 4.0), (-3.5, 4.0), (-3.5, 6.0), (-6.0, 6.0),
        (-6.0, 3.5), (-4.0, 3.5), (-4.0, -3.5), (-6.0, -3.5),
    ];
    sign(d, &shape.map(|(x, y)| at + vec2(x, y)), GOOD, id);
}

fn house(d: &mut DrawList, at: Vec2, id: u32) {
    let shape = [(0.0, -5.5), (5.0, -1.0), (3.5, -1.0), (3.5, 4.0), (-3.5, 4.0), (-3.5, -1.0), (-5.0, -1.0)];
    sign(d, &shape.map(|(x, y)| at + vec2(x, y)), INK, id);
}

/// What must hold of the chart and of every pointer on it after each step.
pub(crate) fn check(world: &World) -> Result<(), String> {
    if !world.explored.is_whole() {
        return Err("the chart is not whole".into());
    }
    let off = |diver: &&crate::crew::Diver| held_in(diver.chart.cursor) != diver.chart.cursor;
    match world.crew.divers.iter().find(off) {
        Some(diver) => Err(format!("diver {} points off the chart, at {:?}", diver.member, diver.chart.cursor)),
        None => Ok(()),
    }
}
