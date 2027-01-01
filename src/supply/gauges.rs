//! What a diver sees of their own state while no page is open: air, health
//! and depth, what is in hand, the pack, the contract the crew is on, where
//! the drops are, and a line for each thing that comes in.
//!
//! It reads plain numbers in a [`Vitals`], so the diver's module and this one
//! know nothing of each other.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::contracts::{CONTRACTS, ContractId};
use super::drops::{Drop, DropTuning, Phase};
use super::gear::{Slot, Stats, Strain};
use super::goods::Good;
use super::requests::prey_title;
use super::rig::Ready;
use super::{Kit, Supply, SupplyTuning};
use crate::letters::{room, width};
use crate::{hud, keys};

/// The units of a metre: all that a player reads is in metres.
pub const METRE: f32 = 8.0;

const INK: Color = Color::hex(0xe6_f4_f1);
const DIM: Color = Color::hex(0x9c_c0_ca);
const GOLD: Color = Color::hex(0xff_c8_5a);
const GOOD: Color = Color::hex(0x7f_e3_a0);
const BAD: Color = Color::hex(0xff_5f_4d);
const AIR: Color = Color::hex(0x6f_dd_f0);
const BACK: Color = hud::BACK;
const EDGE: Color = Color::rgba(2, 8, 14, 210);

/// The steps of a spare lung whose bar is full.
const SPARE: f32 = 1800.0;

/// The steps a line of the feed shows for, and the most lines.
const NOTE_STEPS: u32 = 200;
const NOTES: usize = 5;

/// A line of a diver's feed: goods that came in, or a word.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub good: Option<Good>,
    pub count: u32,
    pub text: String,
    /// The steps it shows for yet.
    pub left: u32,
}

impl Kit {
    /// Tell the diver of goods that came in: more of a good joins its line.
    pub fn note_goods(&mut self, good: Good, count: u32) {
        if let Some(note) = self.notes.iter_mut().find(|note| note.good == Some(good)) {
            note.count += count;
            note.left = NOTE_STEPS;
            return;
        }
        self.push_note(Some(good), count, good.title().to_string());
    }

    /// Tell the diver something, once while it shows.
    pub fn note(&mut self, text: &str) {
        if let Some(note) = self.notes.iter_mut().find(|note| note.text == text) {
            note.left = NOTE_STEPS;
            return;
        }
        self.push_note(None, 0, text.to_string());
    }

    /// Tell the diver something that takes longer to read: it shows for
    /// `steps`.
    pub fn note_for(&mut self, text: &str, steps: u32) {
        self.note(text);
        if let Some(note) = self.notes.iter_mut().find(|note| note.text == text) {
            note.left = steps;
        }
    }

    fn push_note(&mut self, good: Option<Good>, count: u32, text: String) {
        if self.notes.len() >= NOTES {
            self.notes.remove(0);
        }
        self.notes.push(Note {
            good,
            count,
            text,
            left: NOTE_STEPS,
        });
    }

    /// One step of the feed.
    pub fn step_notes(&mut self) {
        for note in &mut self.notes {
            note.left -= 1;
        }
        self.notes.retain(|note| note.left > 0);
    }
}

/// A diver's own numbers, for their gauges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    /// The steps of air left, in warm water. None out of the water, where
    /// there is no need of it.
    pub air: Option<f32>,
    pub health: f32,
    pub health_most: f32,
    /// Units under the surface.
    pub depth: f32,
    pub strain: Strain,
    /// The steps of air in a spare lung while they breathe from it, or 0.
    pub spare: f32,
}

struct Pencil<'a>(&'a mut DrawList);

impl Pencil<'_> {
    fn text(&mut self, x: f32, y: f32, text: &str, color: Color) {
        self.0.text(vec2(x, y), text, color).tag("gauge", 0);
    }

    fn ends(&mut self, right: f32, y: f32, text: &str, color: Color) {
        self.text(right - width(text), y, text, color);
    }

    fn panel(&mut self, rect: Rect) {
        self.0.round_rect(rect, 5.0, BACK).tag("gauge", 0);
    }

    fn bar(&mut self, rect: Rect, share: f32, color: Color) {
        hud::bar(self.0, rect, share, color, ("gauge", 0));
    }

    fn good(&mut self, x: f32, y: f32, good: Good) {
        self.0
            .sprite("icon", vec2(x, y))
            .frame(good as u32)
            .tag("gauge", 0);
    }
}

/// The diver's gauges, at the lower left: air, health and depth.
pub fn draw_vitals(d: &mut DrawList, vitals: &Vitals, stats: &Stats, tick: u32) {
    let mut p = Pencil(d);
    let (x, y) = (8.0, 288.0);
    p.panel(Rect::new(x, y, 178.0, 54.0));
    let blink = tick % 30 < 18;
    // Air, in the seconds it lasts at this depth.
    let spares = vitals.spare > 0.0;
    let left = vitals.air.map(|air| if spares { vitals.spare } else { air });
    // What a spare lung holds is little beside a tank: its bar is its own.
    let whole = if spares { vitals.spare.max(SPARE) } else { stats.air.max(1) as f32 };
    let share = left.map_or(1.0, |air| air / whole);
    let low = share < 0.25;
    // In the cold each breath takes more of it.
    let cold = vitals.air.is_some() && vitals.strain.air > 1.35;
    let (name, color) = if spares {
        ("SPARE", GOLD)
    } else if cold && tick % 120 < 60 { ("COLD", GOLD) } else { ("AIR", DIM) };
    p.text(x + 7.0, y + 7.0, name, color);
    let bar = Rect::new(x + 56.0, y + 7.0, 88.0, 7.0);
    p.bar(bar, share, if low { BAD } else { AIR });
    match left {
        Some(air) if !low || blink => {
            let seconds = (air / vitals.strain.air.max(0.1) / 60.0).ceil();
            p.ends(x + 172.0, y + 7.0, &format!("{seconds:.0}"), if low { BAD } else { INK });
        }
        Some(_) => {}
        None => p.ends(x + 172.0, y + 7.0, "OK", GOOD),
    }
    let health = vitals.health / vitals.health_most.max(1.0);
    let hurt = health < 0.35;
    p.text(x + 7.0, y + 23.0, "HEALTH", DIM);
    let color = if hurt { BAD } else { GOOD };
    p.bar(Rect::new(x + 56.0, y + 23.0, 88.0, 7.0), health, color);
    if !hurt || blink {
        p.ends(x + 172.0, y + 23.0, &format!("{:.0}", vitals.health.max(0.0).ceil()), color);
    }
    // Depth, against what the suit is good for.
    let deep = vitals.depth.max(0.0) / stats.depth.max(1.0);
    let color = match deep {
        _ if vitals.strain.crush > 0.0 => BAD,
        0.85.. => GOLD,
        _ => INK,
    };
    p.text(x + 7.0, y + 39.0, "DEPTH", DIM);
    p.bar(Rect::new(x + 56.0, y + 39.0, 88.0, 7.0), deep, color);
    p.ends(x + 172.0, y + 39.0, &format!("{:.0}m", vitals.depth.max(0.0) / METRE), color);
}

/// The top of what a suit bay has fitted, over the gauges.
pub const FITTED_Y: f32 = 262.0;

/// What a suit bay has fitted to them, over the gauges: a tile each, filled as far as
/// it is ready and edged in light while it is at work, and its button beside it while it
/// has one that does something.
pub fn draw_fitted(d: &mut DrawList, ready: &[Ready], key: impl Fn(Good) -> Option<&'static str>) {
    let mut p = Pencil(d);
    let (mut x, y) = (8.0, FITTED_Y);
    for fitted in ready {
        if let Some(mark) = key(fitted.good) {
            let wide = room(mark) + 7.0;
            p.panel(Rect::new(x + 18.0, y + 4.0, wide + 4.0, 15.0));
            // Its tile is on its left: a longer name grows to both sides, within the panel.
            keys::key(p.0, vec2(x + 25.0, y + 8.0), room(mark), mark, if fitted.share >= 1.0 { INK } else { DIM }, false, ("gauge", 0));
        }
        if fitted.busy {
            p.0.round_rect(Rect::new(x - 1.0, y - 1.0, 24.0, 25.0), 5.0, GOLD).tag("gauge", 0);
        }
        p.panel(Rect::new(x, y, 22.0, 23.0));
        if fitted.busy {
            p.0.round_rect(Rect::new(x, y, 22.0, 23.0), 4.0, Color::rgb(24, 46, 60)).tag("gauge", 0);
        }
        p.good(x + 3.0, y + 2.0, fitted.good);
        p.bar(Rect::new(x + 2.0, y + 18.0, 18.0, 4.0), fitted.share, if fitted.share >= 1.0 { GOOD } else { AIR });
        x += key(fitted.good).map_or(25.0, |mark| room(mark) + 32.0);
    }
}

/// Whose buttons do something now: the pack's, and those of the tool and the weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackKeys {
    pub pack: bool,
    pub hands: bool,
}

/// The pack and what is in hand, at the lower right, each with its button.
pub fn draw_pack(d: &mut DrawList, kit: &Kit, stats: &Stats, shown: PackKeys) {
    let mut p = Pencil(d);
    let (right, y) = (632.0, 288.0);
    p.panel(Rect::new(right - 150.0, y, 150.0, 54.0));
    let x = right - 143.0;
    let (holds, room) = (kit.pack.bulk(), stats.pack);
    let color = if holds >= room { GOLD } else { INK };
    // One column of buttons, the names in line after it.
    let both = crate::letters::room("{mine}").max(crate::letters::room("{fire}"));
    let names = x + both.max(crate::letters::room("{tablet}")) + 4.0;
    let mut key = |y: f32, wide: f32, mark: &str| keys::under(p.0, vec2(names - 4.0, y), wide, mark, true, ("gauge", 0));
    if shown.pack {
        key(y + 7.0, crate::letters::room("{tablet}"), "{tablet}");
    }
    if shown.hands {
        key(y + 30.0, both, "{mine}");
        key(y + 42.0, both, "{fire}");
    }
    let (title, color_of) = if holds >= room { ("FULL", GOLD) } else { ("PACK", DIM) };
    p.text(if shown.pack { names } else { x }, y + 7.0, title, color_of);
    p.ends(right - 7.0, y + 7.0, &format!("{holds}/{room}"), color);
    let share = holds as f32 / room.max(1) as f32;
    p.bar(Rect::new(x, y + 19.0, 136.0, 5.0), share, if holds >= room { GOLD } else { AIR });
    for (place, slot) in [Slot::Tool, Slot::Weapon].into_iter().enumerate() {
        let y = y + 28.0 + place as f32 * 12.0;
        let worn = kit.worn.at(slot);
        let name = worn.map_or(slot.bare(), Good::title);
        p.text(if shown.hands { names } else { x }, y + 2.0, name, INK);
    }
}

/// How much nearer to met another contract is than the first that is open,
/// for it to be the one the crew is on.
pub(super) const NEARER: f32 = 0.4;

/// The contract the crew is on: the first that is open, till another is much
/// nearer to being met.
pub fn current(supply: &Supply) -> Option<ContractId> {
    let mut best: Option<(ContractId, f32)> = None;
    for contract in CONTRACTS.iter().filter(|contract| supply.contracts.is_open(contract.id)) {
        let share = supply.share(contract.id);
        if best.is_none_or(|(_, most)| share > most + NEARER) {
            best = Some((contract.id, share));
        }
    }
    best.map(|(id, _)| id)
}

/// The contract in hand and the crew's credits, at the upper right, with what
/// this diver carries counted. Once every contract is met, the request in hand.
pub fn draw_contract(d: &mut DrawList, supply: &Supply, kit: &Kit) {
    let mut p = Pencil(d);
    let (right, y) = (632.0, 6.0);
    let x = right - 158.0;
    let id = current(supply);
    let request = if id.is_none() { supply.request_in_hand() } else { None };
    let (title, wants) = match (id, request) {
        (Some(id), _) => (id.contract().title, id.contract().wants),
        (_, Some(id)) => (id.request().title, id.request().goods()),
        _ => ("ALL DONE", [].as_slice()),
    };
    let prey = request.and_then(|id| id.request().prey());
    let lines = wants.len() + usize::from(prey.is_some());
    p.panel(Rect::new(x - 6.0, y, 164.0, 20.0 + lines as f32 * 15.0 + 4.0));
    // A purse of six figures leaves no room for the title.
    let purse = match supply.credits {
        credits @ 100_000.. => format!("{}k", credits / 1000),
        credits => credits.to_string(),
    };
    p.ends(right - 7.0, y + 7.0, &purse, GOLD);
    p.text(x, y + 7.0, title, if id.is_some() || request.is_some() { INK } else { GOOD });
    if let (Some((kind, count)), Some(open)) = (prey, request.and_then(|id| supply.requests.get(id))) {
        let y = y + 19.0;
        draw_prey(p.0, vec2(x - 2.0, y), "gauge");
        p.text(x + 18.0, y + 4.0, prey_title(kind), DIM);
        p.ends(right - 7.0, y + 4.0, &format!("{}/{count}", open.slain), INK);
    }
    for (place, &(good, wants)) in wants.iter().enumerate() {
        let y = y + 19.0 + place as f32 * 15.0;
        let given = id.map_or(0, |id| supply.contracts.given(id, good));
        let have = given + supply.stores.count(good) + kit.pack.count(good);
        let done = have >= wants;
        p.good(x - 2.0, y, good);
        p.text(x + 18.0, y + 4.0, good.title(), if done { GOOD } else { DIM });
        let count = format!("{}/{wants}", have.min(wants));
        p.ends(right - 7.0, y + 4.0, &count, if done { GOOD } else { INK });
    }
}

/// The sign of a hunter to kill, 16 pixels a side, where a good has its icon:
/// jaws.
pub(super) fn draw_prey(d: &mut DrawList, at: Vec2, tag: &'static str) {
    let teeth = |y: f32, tip: f32| {
        let row = [(1.0, y), (15.0, y), (13.0, tip), (10.5, (y + tip) / 2.0), (8.0, tip), (5.5, (y + tip) / 2.0), (3.0, tip)];
        row.map(|(x, y)| at + vec2(x, y))
    };
    for points in [teeth(2.0, 8.5), teeth(15.0, 9.5)] {
        d.polygon(&points, BAD).tag(tag, 0);
    }
}

/// The feed, over the pack: the newest line lowest.
pub fn draw_notes(d: &mut DrawList, kit: &Kit) {
    let mut p = Pencil(d);
    for (back, note) in kit.notes.iter().rev().enumerate() {
        let y = 268.0 - back as f32 * 18.0;
        let color = if note.left < 30 { DIM } else { INK };
        match note.good {
            Some(good) => {
                let text = format!("+{} {}", note.count, note.text);
                let x = 626.0 - width(&text);
                p.0.round_rect(Rect::new(x - 24.0, y - 1.0, 656.0 - x, 17.0), 5.0, BACK).tag("gauge", 0);
                p.good(x - 20.0, y, good);
                p.text(x, y + 4.0, &text, color);
            }
            None => {
                // A word is read, so it stands on a back whatever is behind it.
                let wide = width(&note.text);
                p.0.round_rect(Rect::new(626.0 - wide - 6.0, y - 1.0, wide + 12.0, 17.0), 5.0, BACK).tag("gauge", 0);
                p.ends(626.0, y + 4.0, &note.text, color);
            }
        }
    }
}

/// Where a mark for `at` stands on a canvas: on it, or on the edge the way it
/// lies from the middle when it is off the canvas or behind the camera.
/// `true` is on it.
pub fn mark_at(camera: &Camera3, at: Vec3, eye: Vec3, facing: Vec3, canvas: (u32, u32)) -> (Vec2, bool) {
    let (wide, high) = (canvas.0 as f32, canvas.1 as f32);
    // Its top is low enough that a pod's words, over its mark, are clear of the compass.
    let within = Rect::new(16.0, 76.0, wide - 32.0, high - 152.0);
    let shown = camera.project(at, canvas);
    if let Some(on) = shown.filter(|on| within.contains(*on)) {
        return (on, true);
    }
    let middle = within.center();
    // Behind, or off to a side: the way is by the ground, right or left, and
    // up or down by height.
    let to = at - eye;
    let ahead = facing.ground().normalized();
    let aside = vec2(-ahead.y, ahead.x);
    let way = match shown {
        Some(on) => on - middle,
        None => vec2(to.ground().dot(aside), to.ground().dot(ahead).abs() * 0.4 - to.z),
    };
    let way = if way.length() > 0.01 { way.normalized() } else { vec2(0.0, 1.0) };
    let (half_w, half_h) = (within.w / 2.0, within.h / 2.0);
    let scale = (half_w / way.x.abs().max(0.001)).min(half_h / way.y.abs().max(0.001));
    (middle + way * scale, false)
}

/// A mark a drop: a pod in the sky with its seconds, one on the water with
/// how far it is.
pub fn draw_drop_marks(
    d: &mut DrawList,
    supply: &Supply,
    (camera, eye, facing): (&Camera3, Vec3, Vec3),
    canvas: (u32, u32),
    tick: u32,
    tuning: &DropTuning,
) {
    let mut p = Pencil(d);
    let seen = |drop: &&Drop| !(drop.vessel.is_some() && drop.phase(tick, tuning) == Phase::Down);
    for drop in supply.drops.iter().filter(seen) {
        let (at, text, color) = match drop.phase(tick, tuning) {
            Phase::Waiting => continue,
            Phase::Down => {
                let over = |at: Vec3| at + vec3(0.0, 0.0, 16.0);
                let at = drop.cable.and_then(|_| drop.pos(tick, tuning)).map_or(drop.at.at_height(16.0), over);
                (at, format!("{:.0}m", (at - eye).length() / METRE), GOLD)
            }
            _ => {
                let Some(pos) = drop.pos(tick, tuning) else {
                    continue;
                };
                (pos, format!("{} s", drop.seconds(tick)), INK)
            }
        };
        let (on, _) = mark_at(camera, at, eye, facing, canvas);
        let bob = if tick % 40 < 20 { 0.0 } else { 1.0 };
        let tip = on + vec2(0.0, -4.0 - bob);
        p.0.polygon(
            &[tip + vec2(-6.0, -11.0), tip + vec2(6.0, -11.0), tip],
            color,
        )
        .tag("drop_mark", drop.id);
        let wide = width(&text);
        p.0.round_rect(Rect::new(tip.x - wide / 2.0 - 4.0, tip.y - 24.0, wide + 8.0, 12.0), 4.0, EDGE).tag("drop_mark", drop.id);
        p.text(tip.x - wide / 2.0, tip.y - 21.0, &text, color);
    }
}

/// All of it, for a diver in the water or on a deck.
pub fn draw(
    d: &mut DrawList,
    supply: &Supply,
    kit: &Kit,
    vitals: &Vitals,
    tuning: &SupplyTuning,
    tick: u32,
) {
    let stats = kit.stats(tuning);
    draw_contract(d, supply, kit);
    draw_notes(d, kit);
    draw_pack(d, kit, &stats, PackKeys { pack: true, hands: true });
    draw_vitals(d, vitals, &stats, tick);
}
