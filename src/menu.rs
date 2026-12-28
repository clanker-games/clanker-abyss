//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-24: the depth line. The rows hang down a rope from the bright
//! surface to the dark, with a buoy at the one chosen, and the dive so far is
//! beside them. The tablet is a page of it, looked at while the game is paused.

use engine::prelude::*;

use crate::crew::At;
use crate::supply::contracts::ContractId;
use crate::supply::gauges::{METRE, current};
use crate::supply::screens::{Hands, Page, View};
use crate::{FIRE, World};

/// The water beside the rope: its color at the surface, on the way and below.
const WATER: [(f32, [u8; 3]); 3] = [
    (0.0, [0x1f, 0x7f, 0x9d]),
    (0.45, [0x0f, 0x4a, 0x6c]),
    (1.0, [0x06, 0x18, 0x2a]),
];
const WIDE: f32 = 260.0;
/// From one tone of the water to the next.
const TONE: f32 = 4.0;

const ROPE: Color = Color::rgba(0xcf, 0xf6, 0xee, 0x66);
const KNOT: Color = Color::rgba(0xcf, 0xf6, 0xee, 0x99);
const ROPE_X: f32 = 39.75;
const BUOY: Color = Color::hex(0xff5a3c);
const WRITTEN: Color = Color::hex(0xc7e8ec);
const SAND: Color = Color::hex(0xffc85a);
const DEEP: Color = Color::rgba(0x06, 0x18, 0x2a, 0xee);
const PALE: Color = Color::hex(0xcff6ee);
const SOFT: Color = Color::hex(0x7fb8c0);

const TITLE: f32 = 20.0;
const WORDS: f32 = 13.0;
const SMALL: f32 = 10.0;
const FACTS: f32 = 11.5;

/// The panel of the dive.
pub const DIVE: Rect = Rect::new(432.0, 150.0, 200.0, 127.0);
const INSIDE: f32 = 14.0;

/// The colors of the engine's own panels, and where the rows are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0x0b2f47,
    row: 0x0f3b57,
    chosen: 0x1a5f80,
    edge: 0xff5a3c,
    ink: 0xffffff,
    dim: 0xa9d3da,
    warn: 0xffc85a,
    rows: Some(MenuRows { at: (65.0, 75.0), wide: 175.0, pitch: 33.0, gap: 0.0, foot: 318.0 }),
};

pub const PAGES: &[MenuPage] = &[MenuPage::new("tablet", "Tablet")];

/// The color of the water `down` of the way, 0 to 1.
fn water(down: f32) -> Color {
    let below = WATER.iter().position(|(at, _)| *at >= down).unwrap_or(WATER.len() - 1).max(1);
    let ((from, over), (to, under)) = (WATER[below - 1], WATER[below]);
    let share = ((down - from) / (to - from)).clamp(0.0, 1.0);
    let mix = |part: usize| {
        let (a, b) = (f32::from(over[part]), f32::from(under[part]));
        (a + (b - a) * share).round() as u8
    };
    Color::rgb(mix(0), mix(1), mix(2))
}

/// The largest size up to `size` at which `words`, bold, are no wider than `room`.
fn fitted(words: &str, size: f32, room: f32) -> f32 {
    size * (room / bold_width(words, size).max(1.0)).min(1.0)
}

/// `THE SLOPE` as `The slope`.
fn quiet(title: &str) -> String {
    let lower = title.to_lowercase();
    let mut letters = lower.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

/// The contract nearest done, and how much of what it wants there is.
fn contract(world: &World, member: u8, id: ContractId) -> (String, String) {
    let (supply, kit) = (&world.supply, &world.crew.get(member).kit);
    let (mut has, mut wants) = (0, 0);
    for &(good, count) in id.contract().wants {
        let have = supply.contracts.given(id, good) + supply.stores.count(good) + kit.pack.count(good);
        has += have.min(count);
        wants += count;
    }
    (quiet(id.contract().title), format!("{has} of {wants}"))
}

/// What the panel says of the dive of `member`: a name and what it is at.
pub fn dive_lines(world: &World, member: u8) -> Vec<(String, String)> {
    let diver = world.crew.get(member);
    let supply = &world.tuning.supply;
    let stats = diver.kit.stats(supply);
    let depth = (-world.body(member).z).max(0.0);
    let depth = if diver.at == At::Water { depth } else { 0.0 };
    // The seconds the air lasts at this depth, as the gauge has them.
    let seconds = (diver.air as f32 / stats.strain(depth, &supply.gear).air.max(0.1) / 60.0).ceil();
    let mut lines = vec![
        ("Air".to_string(), format!("{seconds:.0} s")),
        ("Depth limit".to_string(), format!("{:.0} m", stats.depth / METRE)),
        ("Pack".to_string(), format!("{} of {}", diver.kit.pack.bulk(), stats.pack)),
    ];
    if let Some(id) = current(&world.supply) {
        lines.push(contract(world, member, id));
    }
    lines
}

pub fn draw(world: &World, seat: u32, menu: &MenuView, d: &mut DrawList) {
    let high = World::CANVAS_SIZE.1 as f32;
    for tone in 0..(high / TONE) as u32 {
        let y = tone as f32 * TONE;
        d.rect(Rect::new(0.0, y, WIDE, TONE), water((y + TONE / 2.0) / high));
    }
    let bar = |d: &mut DrawList, x: f32, y: f32, w: f32, h: f32, color: Color| {
        d.polygon(&[vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], color);
    };
    bar(d, ROPE_X - 0.75, 0.0, 1.5, high, ROPE);
    let room = WIDE - 65.0 - 10.0;
    let size = fitted(&menu.title, TITLE, room);
    d.bold_words(vec2(65.0, 38.0 + (TITLE - size) / 2.0), &menu.title, size, Color::WHITE);

    let mut foot = 75.0;
    for row in &menu.rows {
        let [x, y, w, h] = row.at;
        foot = y + h;
        let middle = y + h / 2.0;
        if row.chosen {
            d.ellipse(vec2(ROPE_X, middle), 6.5, 6.5, Color::WHITE);
            d.ellipse(vec2(ROPE_X, middle), 4.5, 4.5, BUOY);
        } else {
            bar(d, ROPE_X - 4.25, middle - 0.75, 8.5, 1.5, KNOT);
        }
        let mut say = |x: f32, words: &str| {
            let at = vec2(x, middle - WORDS / 2.0);
            match row.chosen {
                true => d.bold_words(at, words, WORDS, Color::WHITE),
                false => d.words(at, words, WORDS, WRITTEN),
            }
        };
        say(x, &row.words);
        if let Some(value) = &row.value {
            let value = format!("< {value} >");
            say(x + w - bold_width(&value, WORDS), &value);
        }
    }
    if let Some((note, _)) = &menu.note {
        d.words(vec2(65.0, foot + 7.0), note, SMALL, SAND);
    }

    let Some(member) = world.crew.seated(seat).map(|diver| diver.member) else {
        return;
    };
    d.round_rect(DIVE, 7.0, DEEP);
    let (left, right) = (DIVE.x + INSIDE, DIVE.right() - INSIDE);
    d.words(vec2(left, DIVE.y + INSIDE), "This dive", WORDS, PALE);
    for (line, (name, value)) in dive_lines(world, member).into_iter().enumerate() {
        let y = DIVE.y + INSIDE + WORDS + 12.5 + line as f32 * 20.4;
        d.words(vec2(left, y), &name, FACTS, SOFT);
        d.words(vec2(right - words_width(&value, FACTS), y), &value, FACTS, PALE);
    }
}

/// Opens the tablet on this copy of the world, at the pack, as its key does.
pub fn open(world: &mut World, seat: u32) {
    let Some(member) = world.crew.seated(seat).map(|diver| diver.member) else { return };
    let mut screen = world.crew.get(member).kit.screen.clone();
    // Nobody builds while the game is paused.
    if !screen.is_open() || screen.page == Some(Page::Parts) {
        screen.open(Page::Pack, &world.supply);
    }
    let diver = world.crew.get_mut(member);
    diver.panel = None;
    diver.build = None;
    diver.kit.screen = screen;
}

/// A step of the tablet: its pages, shelves and tiers are turned and its goods
/// read. What would change the game says that it is paused, and does nothing.
pub fn step(world: &mut World, seat: u32, input: &Input, prev: &Input) -> PageStep {
    let Some(member) = world.crew.seated(seat).map(|diver| diver.member) else {
        return PageStep::Close;
    };
    let mut screen = world.crew.get(member).kit.screen.clone();
    // The window lets the mouse go while the menu is open.
    if let Some(at) = input.pointer.filter(|_| input.pointer != prev.pointer) {
        screen.cursor = vec2(at.0 as f32, at.1 as f32);
    }
    let view = View {
        supply: &world.supply,
        kit: &world.crew.get(member).kit,
        place: &world.supply_place(member),
        tuning: &world.tuning.supply,
    };
    screen.browse(&Hands::of(input, prev, FIRE), &view);
    let open = screen.is_open();
    world.crew.get_mut(member).kit.screen = screen;
    if open { PageStep::Stay } else { PageStep::Close }
}
