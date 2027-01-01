//! The consoles a diver works at: the refit console, with a craft's fittings,
//! paint and name, and the damage console, with its rooms, doors, pumps and
//! breaches. A base's control console is the second one too.
//!
//! A panel is worked with the arrows, `a` and `b`. Its state is the row the
//! diver is on and what they have turned it to. What it is told to do comes
//! back as an [`Order`], for the game to do: a panel changes nothing itself.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::deck::{Deck, Through, is_shut};
use super::fit::{Class, Fits, Fitting, Stats, slots};
use super::hull::Hull;
use super::look::Look;

const INK: Color = Color::hex(0xcf_f6_ee);
const DIM: Color = Color::hex(0x7f_b8_c0);
const WARN: Color = Color::hex(0xff_5a_4a);
const AMBER: Color = Color::hex(0xff_c8_5a);
const GOOD: Color = Color::hex(0x6a_e0_a0);
const BACK: Color = Color::rgba(4, 14, 24, 226);
const ROW: Color = Color::rgba(73, 224, 208, 46);
const WET: Color = Color::hex(0x2a_86_9c);

/// Where a diver is on a panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Panel {
    pub row: u8,
    /// On a slot's row, which of what could go in it is shown: 0 is what is
    /// in it now.
    pub pick: u8,
}

/// What a panel was told to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Fit a part from the stores in a slot, what was there back to them.
    Fit { slot: usize, fitting: Fitting },
    /// Put what is in a slot back in the stores.
    Unfit { slot: usize },
    /// Change a part of the look by one along its list.
    Look { part: usize, by: i32 },
    /// Shut a door that is open, or open one that is shut.
    Door { index: usize },
    ShutAll,
    OpenAll,
    Pumps,
    Leave,
}

/// The rows of a look, after a craft's slots.
const LOOKS: [&str; 4] = ["PAINT", "TRIM", "NAME", ""];

/// What could go in a slot from the stores, `have` saying how many of a part
/// they hold: what is laid over another only with that, in the stores or fitted.
pub fn choices(fits: &Fits, slot: usize, have: &dyn Fn(Fitting) -> u32) -> Vec<Fitting> {
    offered(fits, slot, have).filter(|(_, short)| short.is_none()).map(|(fitting, _)| fitting).collect()
}

/// A part in the stores that waits for the one it is laid over, and that one.
pub fn waiting(fits: &Fits, slot: usize, have: &dyn Fn(Fitting) -> u32) -> Option<(Fitting, Fitting)> {
    offered(fits, slot, have).find_map(|(fitting, short)| Some((fitting, short?)))
}

/// Every part in the stores that is made for a slot, and what is short under it.
fn offered(fits: &Fits, slot: usize, have: &dyn Fn(Fitting) -> u32) -> impl Iterator<Item = (Fitting, Option<Fitting>)> {
    (Fitting::ALL.into_iter())
        .filter(move |fitting| have(*fitting) > 0 && fits.may(slot, *fitting).is_ok())
        .filter_map(move |fitting| {
            let (takes, _) = fits.change(slot, fitting);
            // Nothing goes in for what is fitted, or lies under what is.
            (!takes.is_empty()).then(|| (fitting, takes.into_iter().find(|layer| have(*layer) == 0)))
        })
}

fn turned(at: u8, by: i32, len: usize) -> u8 {
    (i32::from(at) + by).rem_euclid(len.max(1) as i32) as u8
}

impl Panel {
    /// One step at the refit console, `pressed` the buttons that went down.
    pub fn refit(
        &mut self,
        pressed: &Input,
        fits: &Fits,
        have: &dyn Fn(Fitting) -> u32,
    ) -> Option<Order> {
        if pressed.b {
            return Some(Order::Leave);
        }
        let count = fits.slots.len();
        let rows = count + LOOKS.len();
        let by = pressed.axis_y() as i32;
        if by != 0 {
            self.row = turned(self.row, by, rows);
            self.pick = 0;
        }
        let across = pressed.axis_x() as i32;
        let row = self.row as usize;
        if row >= count {
            let by = if pressed.a { 1 } else { across };
            return (by != 0).then_some(Order::Look { part: row - count, by });
        }
        // What is in the slot, what the stores have for it, and, with
        // something in it, nothing.
        let held = fits.slots[row];
        let offered = choices(fits, row, have);
        let len = 1 + offered.len() + usize::from(held.is_some());
        self.pick = turned(self.pick.min(len as u8 - 1), across, len);
        if !pressed.a || self.pick == 0 {
            return None;
        }
        let order = match offered.get(self.pick as usize - 1) {
            Some(fitting) => Order::Fit { slot: row, fitting: *fitting },
            None => Order::Unfit { slot: row },
        };
        self.pick = 0;
        Some(order)
    }

    /// One step at the damage console, or at a base's: a row for the pumps, a
    /// row for every door at once, and a row a door.
    pub fn damage(&mut self, pressed: &Input, hull: &Hull, deck: &Deck) -> Option<Order> {
        if pressed.b {
            return Some(Order::Leave);
        }
        let rows = 2 + deck.doors.len();
        self.row = turned(self.row.min(rows as u8 - 1), pressed.axis_y() as i32, rows);
        if !pressed.a {
            return None;
        }
        Some(match self.row {
            0 => Order::Pumps,
            1 if (0..deck.doors.len()).all(|index| is_shut(hull.shut, index)) => Order::OpenAll,
            1 => Order::ShutAll,
            door => Order::Door { index: door as usize - 2 },
        })
    }

    /// The refit console's page.
    pub fn draw_refit(
        &self,
        d: &mut DrawList,
        fits: &Fits,
        look: &Look,
        stats: (&Stats, &Stats),
        have: &dyn Fn(Fitting) -> u32,
    ) {
        let (now, then) = stats;
        frame(d, "REFIT", &look.name());
        let left = 60.0;
        for (slot, sort) in slots(fits.class).iter().enumerate() {
            let y = 70.0 + slot as f32 * 13.0;
            let here = self.row as usize == slot;
            let held = fits.slots.get(slot).copied().flatten();
            if here {
                d.round_rect(Rect::new(left - 4.0, y - 2.0, 300.0, 12.0), 3.0, ROW).tag("hud", 0);
            }
            say(d, vec2(left, y), sort.title(), if here { INK } else { DIM });
            let offered = choices(fits, slot, have);
            let shown = if here && self.pick > 0 {
                offered.get(self.pick as usize - 1).map_or("TAKE OUT", |fitting| fitting.title())
            } else {
                held.map_or("-", Fitting::title)
            };
            let changed = here && self.pick > 0;
            say(d, vec2(left + 72.0, y), shown, if changed { AMBER } else if held.is_some() { GOOD } else { DIM });
            if let Some((_, under)) = waiting(fits, slot, have).filter(|_| offered.is_empty() && !changed) {
                say(d, vec2(left + 180.0, y), &format!("WANTS {}", under.title()), AMBER);
            }
            if !offered.is_empty() && !changed {
                say(d, vec2(left + 180.0, y), &format!("{} IN STORES", offered.len()), AMBER);
            }
            if changed {
                say(d, vec2(left + 180.0, y), "{a} FIT IT", AMBER);
            }
        }
        let count = fits.slots.len();
        let words = look.name();
        let (first, second) = words.split_once(' ').unwrap_or((&words, ""));
        for (part, title) in LOOKS.iter().enumerate() {
            let y = 76.0 + (count + part) as f32 * 13.0;
            let here = self.row as usize == count + part;
            if here {
                d.round_rect(Rect::new(left - 4.0, y - 2.0, 300.0, 12.0), 3.0, ROW).tag("hud", 0);
            }
            say(d, vec2(left, y), title, if here { INK } else { DIM });
            let shown = [look.paint.title(), look.trim.title(), first, second][part];
            let at = vec2(left + 72.0, y);
            say(d, at, shown, INK);
            if part < 2 {
                let paint = [look.paint, look.trim][part];
                d.rect(Rect::new(left + 140.0, y - 1.0, 24.0, 9.0), paint.color()).tag("hud", 0);
            }
            if here {
                say(d, vec2(left + 180.0, y), "< >", AMBER);
            }
        }
        // The note of what is shown, and the craft's numbers with it.
        let x = 380.0;
        let shown = self.shown(fits, have);
        let torpedoes = |stats: &Stats| (if fits.class == Class::Marlin { stats.tubes } else { stats.torpedoes }) as f32;
        let (title, note) = shown.map_or(("", ""), |fitting| (fitting.title(), fitting.note()));
        say(d, vec2(x, 70.0), title, INK);
        for (line, words) in wrapped_words(note, 24).iter().enumerate() {
            say(d, vec2(x, 83.0 + line as f32 * 11.0), words, DIM);
        }
        // In metres, 8 units to one, where a player reads metres elsewhere.
        for (line, (title, a, b, (over, places, unit))) in [
            ("SPEED", now.speed, then.speed, (8.0, 1, " M/S")),
            ("RATED TO", now.rated, then.rated, (8.0, 0, "M")),
            ("HULL", now.hull as f32, then.hull as f32, (1.0, 0, "")),
            ("POWER", now.power, then.power, (1.0, 0, "")),
            ("MAKES", now.makes, then.makes, (1.0, 1, "")),
            ("NOISE", now.noise, then.noise, (1.0, 1, "")),
            ("LAMPS", now.lamp, then.lamp, (8.0, 0, "M")),
            ("CARGO", now.hold as f32, then.hold as f32, (1.0, 0, "")),
            // A fishing boat's racks hold depth charges, which nothing changes.
            ("TORPEDOES", torpedoes(now), torpedoes(then), (1.0, 0, "")),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 124.0 + line as f32 * 13.0;
            let shown = |v: f32| format!("{:.*}{unit}", places, v / over);
            say(d, vec2(x, y), title, DIM);
            say(d, vec2(x + 84.0, y), &shown(a), INK);
            if (a - b).abs() > 0.01 {
                // Quieter is better; more of anything else is.
                let better = (b > a) != (title == "NOISE");
                say(d, vec2(x + 148.0, y), &format!("> {}", shown(b)), if better { GOOD } else { WARN });
            }
        }
    }

    /// The fitting a refit row shows: the one offered, or the one held.
    pub fn shown(&self, fits: &Fits, have: &dyn Fn(Fitting) -> u32) -> Option<Fitting> {
        let slot = self.row as usize;
        let held = fits.slots.get(slot).copied().flatten();
        if self.pick == 0 {
            return held;
        }
        choices(fits, slot, have).get(self.pick as usize - 1).copied()
    }

    /// The craft as it would be with what the row shows, for its numbers.
    pub fn would_be(&self, fits: &Fits, have: &dyn Fn(Fitting) -> u32) -> Fits {
        let mut then = fits.clone();
        let slot = self.row as usize;
        if self.pick > 0 && slot < then.slots.len() {
            match self.shown(fits, have) {
                Some(fitting) => then.slots[slot] = Some(fitting),
                None => then.slots[slot] = None,
            }
        }
        then
    }

    /// The damage console's page. `lines` are said under the title, each with
    /// whether it is a worry: a base's power, air and strength.
    pub fn draw_damage(
        &self,
        d: &mut DrawList,
        name: &str,
        hull: &Hull,
        deck: &Deck,
        lines: &[(String, bool)],
    ) {
        frame(d, "DAMAGE CONTROL", name);
        for (at, (line, worry)) in lines.iter().enumerate() {
            let place = vec2(60.0 + (at % 2) as f32 * 160.0, 68.0 + (at / 2) as f32 * 12.0);
            say(d, place, line, if *worry { WARN } else { INK });
        }
        let map = Rect::new(60.0, 100.0, 330.0, 190.0);
        draw_map(d, map, hull, deck, self.row.checked_sub(2).map(usize::from));
        let x = 408.0;
        // As many rows as fit, moved so that the one chosen shows.
        let rows = 2 + deck.doors.len();
        let fit = 17;
        let first = (self.row as usize).saturating_sub(fit / 2).min(rows.saturating_sub(fit));
        for row in first..rows.min(first + fit) {
            let y = 70.0 + (row - first) as f32 * 13.0;
            let here = self.row as usize == row;
            if here {
                d.round_rect(Rect::new(x - 4.0, y - 2.0, 180.0, 12.0), 3.0, ROW).tag("hud", 0);
            }
            let ink = if here { INK } else { DIM };
            let (title, state, good) = match row {
                0 if hull.dark() => ("PUMPS".to_string(), "NO POWER", false),
                0 => ("PUMPS".to_string(), if hull.pumps { "ON" } else { "OFF" }, hull.pumps),
                1 => ("EVERY DOOR".to_string(), "", true),
                _ => {
                    let door = &deck.doors[row - 2];
                    let shut = is_shut(hull.shut, row - 2);
                    let title = format!("{} {}", row - 1, deck.rooms[door.rooms.1].title);
                    (title, if shut { "SHUT" } else { "OPEN" }, !shut)
                }
            };
            say(d, vec2(x, y), &title, ink);
            say(d, vec2(x + 124.0, y), state, if good { GOOD } else { AMBER });
        }
    }
}

/// A panel's sheet over the scene: its title, whose it is, and the buttons.
fn frame(d: &mut DrawList, title: &str, name: &str) {
    d.round_rect(Rect::new(44.0, 30.0, 552.0, 300.0), 6.0, BACK).tag("hud", 0);
    d.round_rect(Rect::new(48.0, 34.0, 544.0, 22.0), 4.0, ROW).tag("hud", 0);
    d.text_scaled(vec2(56.0, 38.0), title, 2, INK).tag("hud", 0);
    let wide = crate::letters::width(name);
    say(d, vec2(584.0 - wide, 41.0), name, AMBER);
    say(d, vec2(60.0, 312.0), "ARROWS CHOOSE   {a} DO IT   {b} LEAVE", DIM);
}

fn say(d: &mut DrawList, at: Vec2, text: &str, color: Color) {
    d.text(at, text, color).tag("hud", 0);
}

/// A line cut at spaces into lines of at most `wide` letters.
fn wrapped_words(text: &str, wide: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= wide => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// Every room from above, a floor under the one over it, each filled with its
/// water, its doors by their number, and its breaches as marks.
fn draw_map(d: &mut DrawList, map: Rect, hull: &Hull, deck: &Deck, chosen: Option<usize>) {
    let mut floors: Vec<f32> = deck.rooms.iter().map(|room| room.floor).collect();
    floors.sort_by(|a, b| b.total_cmp(a));
    floors.dedup();
    let span = |pick: fn(&super::deck::Room) -> (f32, f32)| {
        deck.rooms.iter().map(pick).fold((f32::MAX, f32::MIN), |(low, high), (a, b)| {
            (low.min(a), high.max(b))
        })
    };
    let (x, y) = (span(|room| room.x), span(|room| room.y));
    let gap = 10.0;
    let count = floors.len().max(1) as f32;
    let tall = (map.h - gap * (count - 1.0)) / count;
    let scale = (map.w / (x.1 - x.0).max(1.0)).min(tall / (y.1 - y.0).max(1.0));
    let used = (y.1 - y.0) * scale + gap;
    let place = |at: Vec2, floor: f32| {
        let level = floors.iter().position(|own| *own == floor).unwrap_or(0) as f32;
        vec2(
            (map.x + (at.x - x.0) * scale).round(),
            (map.y + level * used + (at.y - y.0) * scale).round(),
        )
    };
    for (index, room) in deck.rooms.iter().enumerate() {
        let low = place(vec2(room.x.0, room.y.0), room.floor);
        let high = place(vec2(room.x.1, room.y.1), room.floor);
        let (wide, deep) = (high.x - low.x, high.y - low.y);
        let share = hull.water.get(index).copied().unwrap_or(0.0);
        d.rect(Rect::new(low.x, low.y, wide, deep), Color::rgba(127, 184, 192, 40)).tag("hud", 0);
        let wet = (deep * share).round();
        if wet > 0.0 {
            d.rect(Rect::new(low.x, high.y - wet, wide, wet), WET).tag("hud", 0);
        }
        d.rect_outline(Rect::new(low.x, low.y, wide, deep), DIM).tag("hud", 0);
        if wide >= 26.0 {
            let fits = |long: &usize| crate::letters::width(&room.title[..*long]) <= wide - 5.0;
            let long = (0..=room.title.len()).rev().find(fits).unwrap_or(0);
            say(d, vec2(low.x + 3.0, low.y + 3.0), &room.title[..long], INK);
        }
    }
    for (index, door) in deck.doors.iter().enumerate() {
        let at = place(door.at, deck.rooms[door.rooms.0].floor);
        let size = match door.through {
            Through::X => vec2(4.0, 10.0),
            Through::Y => vec2(10.0, 4.0),
        };
        let color = if is_shut(hull.shut, index) { AMBER } else { GOOD };
        let grown = if chosen == Some(index) { 3.0 } else { 0.0 };
        d.rect(
            Rect::new(at.x - size.x / 2.0 - grown, at.y - size.y / 2.0 - grown, size.x + grown * 2.0, size.y + grown * 2.0),
            color,
        )
        .tag("hud", 0);
    }
    for breach in &hull.breaches {
        let at = place(breach.at.ground(), deck.rooms[breach.room as usize].floor);
        d.triangle(at + vec2(0.0, -6.0), at + vec2(6.0, 5.0), at + vec2(-6.0, 5.0), WARN).tag("hud", 0);
    }
}
