//! The drawing of the pages: every widget of [`super::screens`], what stands
//! round them, the foot that says what is under the pointer, and the pointer.

use engine::prelude::*;

use super::contracts::{ContractId, TIERS, opened_by};
use super::craft::{self, recipe_of};
use super::drops;
use super::gauges::{METRE, draw_prey};
use super::gear::Slot;
use super::goods::{Class, GOODS, Good};
use super::requests::{RequestId, Sort, haunt, prey_title};
use super::rig::Mount;
use super::Refusal;
use super::stock::Stock;
use super::uplink::{self, Float};
use super::screens::{
    BODY, CELLS_ACROSS, FITS, FOOT, HEAD, LEFT, PACK_AT, Page, Press, RANK, RIGHT, STORE_CELLS,
    STORES_AT, SUIT, Screen, Shelf, View, Widget, asks, contract_card, contracts_of, mount_row, on_the_way, request_buttons,
    request_card, bench_title, under, widgets, Comes, PARTS, comes, part_card, part_columns,
};
use crate::keys;
use crate::letters::{fitting, width};

const INK: Color = Color::hex(0xe6_f4_f1);
const DIM: Color = Color::hex(0x86_a9_b5);
const FAINT: Color = Color::hex(0x68_88_96);
const GOLD: Color = Color::hex(0xff_c8_5a);
const GOOD: Color = Color::hex(0x7f_e3_a0);
const BAD: Color = Color::hex(0xff_7a_66);
const SHEET: Color = Color::rgba(7, 20, 32, 236);
const PANEL: Color = Color::hex(0x10_2a_3c);
const CARD: Color = Color::hex(0x17_3a_50);
const CARD_LIT: Color = Color::hex(0x23_57_74);
const CARD_OFF: Color = Color::hex(0x12_2b_3b);
const PLATE: Color = Color::rgba(150, 200, 220, 40);
const EDGE: Color = Color::hex(0x06_10_18);
const PRESS: Color = Color::hex(0xd9_8a_1f);
const PRESS_LIT: Color = Color::hex(0xf5_ae_3c);

/// The signs that follow the goods in the icons.
const LOCK: usize = GOODS.len();
const TICK: usize = GOODS.len() + 1;
const COIN: usize = GOODS.len() + 2;

/// How many icons the sheet has.
pub const ICONS: usize = GOODS.len() + 3;

/// From one line of words to the next.
const LINE: f32 = 11.0;

/// A pencil on the list: everything it draws is the hud's.
struct Pencil<'a> {
    d: &'a mut DrawList,
}

impl Pencil<'_> {
    fn text(&mut self, x: f32, y: f32, text: &str, color: Color) {
        self.d.text(vec2(x, y), text, color).tag("page", 0);
    }

    /// Text that ends at `right`.
    fn ends(&mut self, right: f32, y: f32, text: &str, color: Color) {
        self.text(right - width(text), y, text, color);
    }

    fn middle(&mut self, rect: Rect, text: &str, color: Color) {
        let x = rect.center().x - width(text) / 2.0;
        self.text(x, (rect.center().y - 4.0).round(), text, color);
    }

    fn panel(&mut self, rect: Rect, radius: f32, color: Color) {
        self.d.round_rect(rect, radius, color).tag("page", 0);
    }

    fn icon(&mut self, x: f32, y: f32, frame: usize) {
        self.d.sprite("icon", vec2(x, y)).frame(frame as u32).tag("page", 0);
    }

    /// A good's icon, on a plate a little lighter than the page, which its dark
    /// edge shows against.
    fn good(&mut self, x: f32, y: f32, good: Good) {
        self.panel(Rect::new(x - 1.0, y - 1.0, 18.0, 18.0), 3.0, PLATE);
        self.icon(x, y, good as usize);
    }

    /// A thin bar with a share filled, and more of it that could be.
    fn bar(&mut self, rect: Rect, share: f32, ready: f32, color: Color) {
        let round = rect.h / 2.0;
        self.d.round_rect(rect, round, crate::hud::WELL).tag("page", 0);
        for (share, color) in [(ready, GOLD), (share, color)] {
            let wide = (rect.w * share.clamp(0.0, 1.0)).round();
            if wide > 0.0 {
                let part = Rect::new(rect.x, rect.y, wide, rect.h);
                self.d.round_rect(part, round, color).tag("page", 0);
            }
        }
    }

    /// Text in lines as long as `wide` of the widest letters, broken at spaces: how many.
    fn wrapped(&mut self, x: f32, y: f32, wide: usize, text: &str, color: Color) -> usize {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().expect("there is always a line");
            if last.is_empty() {
                last.push_str(word);
            } else if width(last) + width(word) + 4.0 <= wide as f32 * 8.0 {
                last.push(' ');
                last.push_str(word);
            } else {
                lines.push(word.to_string());
            }
        }
        for (place, line) in lines.iter().enumerate() {
            self.text(x, y + place as f32 * LINE, line, color);
        }
        lines.len()
    }
}

/// A count where there is room for three digits.
fn short(count: u32) -> String {
    count.min(999).to_string()
}

/// The page a player has open, over the whole canvas; nothing for none.
pub fn draw(view: &View, tick: u32, d: &mut DrawList) {
    let screen = &view.kit.screen;
    let Some(page) = screen.page else {
        return;
    };
    let all = widgets(screen, view);
    let hovered = under(&all, screen.cursor).copied();
    let mut p = Pencil { d };
    if page == Page::Parts {
        // Over the sea, which goes on behind it.
        let most = part_columns().iter().map(|(_, goods)| goods.len()).max().unwrap_or(0);
        let low = part_card(0, most.saturating_sub(1)).bottom() + 6.0;
        p.panel(Rect::new(PARTS.x, PARTS.y - 20.0, PARTS.w, low - PARTS.y + 20.0), 5.0, SHEET);
        p.text(PARTS.x + 8.0, PARTS.y - 13.0, "PICK A PART TO BUILD", INK);
    } else if page == Page::Rig {
        // Between its panels one sees oneself on the rig.
        p.panel(HEAD, 4.0, PANEL);
        p.panel(SUIT, 5.0, PANEL);
        p.panel(FITS, 5.0, PANEL);
    } else {
        p.panel(Rect::new(2.0, 1.0, 636.0, 347.0), 6.0, SHEET);
        p.panel(HEAD, 4.0, PANEL);
        p.panel(BODY, 4.0, PANEL);
    }
    p.panel(FOOT, 4.0, PANEL);
    if page != Page::Parts {
        p.icon(HEAD.right() - 20.0, HEAD.y + 4.0, COIN);
        let credits = view.supply.credits.to_string();
        p.ends(HEAD.right() - 24.0, HEAD.y + 8.0, &credits, GOLD);
    }

    match page {
        Page::Contracts if screen.requests => requests(&mut p, view),
        Page::Contracts => contracts(&mut p, view, screen),
        Page::Orders => orders(&mut p, view, screen, tick),
        Page::Workshop => workshop(&mut p, view),
        Page::Parts => {
            for (column, (title, _)) in part_columns().into_iter().enumerate() {
                p.text(part_card(column, 0).x + 4.0, PARTS.y + 7.0, title, DIM);
            }
        }
        Page::Pack => pack(&mut p, view),
        Page::Rig => suit(&mut p, view),
    }
    for widget in &all {
        let lit = hovered.is_some_and(|over| over.press == widget.press);
        draw_widget(&mut p, view, screen, page, widget, lit);
    }
    foot(&mut p, view, hovered.as_ref());
    pointer(d, screen.cursor, Color::hex(0xff_ff_ff), ("page", 1));
}

fn draw_widget(p: &mut Pencil, view: &View, screen: &Screen, page: Page, w: &Widget, lit: bool) {
    let (rect, supply) = (w.rect, view.supply);
    let back = match (w.live, lit) {
        (true, true) => CARD_LIT,
        (true, false) => CARD,
        (false, true) => CARD,
        (false, false) => CARD_OFF,
    };
    let ink = if w.live { INK } else { FAINT };
    // A row of text on a card, in its middle.
    let line = (rect.center().y - 4.0).round();
    let button = |p: &mut Pencil, text: &str| {
        let color = match (w.live, lit) {
            (true, true) => PRESS_LIT,
            (true, false) => PRESS,
            _ => CARD_OFF,
        };
        p.panel(rect, 4.0, color);
        p.middle(rect, text, if w.live { Color::hex(0x0c_18_22) } else { FAINT });
    };
    match w.press {
        Press::Page(tab) => {
            let on = tab == page;
            if on || lit {
                p.panel(rect, 4.0, if on { PRESS } else { CARD_LIT });
            }
            let color = if on { Color::hex(0x0c_18_22) } else { ink };
            p.middle(rect, tab.title(), color);
        }
        Press::Shelf(shelf) => {
            let on = shelf == screen.shelf;
            p.panel(rect, 4.0, if on { PRESS } else { back });
            let color = if on { Color::hex(0x0c_18_22) } else { INK };
            p.text(rect.x + 5.0, line, shelf.title(), color);
        }
        Press::Bench(bench) => {
            let on = bench == screen.bench;
            p.panel(rect, 4.0, if on { PRESS } else { back });
            p.middle(rect, bench_title(bench), if on { Color::hex(0x0c_18_22) } else { INK });
        }
        Press::Tier(tier) => {
            let on = tier == screen.tier && !screen.requests;
            let open = tier <= supply.contracts.tier();
            p.panel(rect, 4.0, if on { PRESS } else { back });
            let color = match (on, open) {
                (true, _) => Color::hex(0x0c_18_22),
                (false, true) => INK,
                (false, false) => FAINT,
            };
            let name = format!("{tier} {}", TIERS[tier as usize - 1]);
            p.text(rect.x + 6.0, line, &name, color);
            let met = contracts_of(tier).all(|id| supply.contracts.is_met(id));
            if met {
                p.icon(rect.right() - 18.0, rect.y + 1.0, TICK);
            } else if !open {
                p.icon(rect.right() - 18.0, rect.y + 1.0, LOCK);
            }
        }
        Press::Requests => {
            let on = screen.requests;
            p.panel(rect, 4.0, if on { PRESS } else { back });
            let open = asks(supply);
            let color = match (on, open) {
                (true, _) => Color::hex(0x0c_18_22),
                (false, true) => INK,
                (false, false) => FAINT,
            };
            p.text(rect.x + 6.0, line, "REQUESTS", color);
            if !open {
                p.icon(rect.right() - 18.0, rect.y + 1.0, LOCK);
            } else if !on && supply.requests.open.iter().any(|open| supply.is_ready(open.id)) {
                p.icon(rect.right() - 18.0, rect.y + 1.0, COIN);
            }
        }
        Press::Buy(good) => {
            p.panel(rect, 4.0, back);
            p.good(rect.x + 4.0, line - 4.0, good);
            p.text(rect.x + 24.0, line, good.title(), ink);
            if w.live {
                let price = supply.price(good);
                let enough = price <= supply.credits;
                let color = if enough { GOLD } else { BAD };
                p.ends(rect.right() - 5.0, line, &price.to_string(), color);
            } else {
                p.icon(rect.right() - 20.0, line - 4.0, LOCK);
            }
        }
        Press::Unbuy(good) => {
            if lit {
                p.panel(rect, 3.0, CARD_LIT);
            }
            p.good(rect.x + 2.0, rect.y, good);
            let count = screen.basket.count(good);
            let count = format!("x{count}");
            let name = fitting(good.title(), rect.w - 32.0 - width(&count));
            p.text(rect.x + 22.0, line, name, INK);
            p.ends(rect.right() - 4.0, line, &count, GOLD);
        }
        Press::Launch => {
            let (cost, _) = supply.cost(&screen.basket, view.tuning);
            let text = if !view.place.uplink {
                "NO ORDERS HERE".to_string()
            } else if screen.basket.is_empty() {
                "ORDER".to_string()
            } else {
                format!("ORDER {cost}")
            };
            button(p, &text);
        }
        Press::Sell(good) => {
            p.panel(rect, 4.0, back);
            p.good(rect.x + 4.0, line - 4.0, good);
            let text = format!("{} {}", supply.stores.count(good), good.title());
            p.text(rect.x + 24.0, line, &text, ink);
            let worth = format!("+{}", good.about().worth);
            p.ends(rect.right() - 5.0, line, &worth, GOOD);
        }
        Press::Send(id) => {
            let owed = supply.contracts.owed(id);
            let ready: u32 = (owed.iter())
                .map(|&(good, count)| count.min(supply.stores.count(good)))
                .sum();
            let whole = owed.iter().all(|&(good, count)| supply.stores.count(good) >= count);
            let text = match (ready, whole) {
                _ if !supply.contracts.is_open(id) => "LOCKED".to_string(),
                (_, true) => "SEND UP AND FINISH".to_string(),
                _ if supply.needs(id, &Stock::new()).making > 0 => "BEING MADE".to_string(),
                (0, _) => "NOTHING TO SEND".to_string(),
                (ready, false) => format!("SEND UP {ready}"),
            };
            button(p, &text);
        }
        Press::Parts(_) | Press::PartsFor(_) => button(p, "MAKE THE PARTS"),
        Press::Meet(id) => {
            let making = supply.needs_of(id.request().goods(), &Stock::new()).making > 0;
            button(p, if w.live { "SEND IT UP" } else if making { "BEING MADE" } else { "NOT ALL HERE" });
        }
        Press::LetGo(id) => {
            let sure = screen.letting_go == Some(id);
            p.panel(rect, 4.0, if sure { BAD } else if lit { CARD_LIT } else { PANEL });
            p.middle(rect, if sure { "SURE?" } else { "LET GO" }, if sure { Color::hex(0x0c_18_22) } else { DIM });
        }
        Press::Make(good) => {
            p.panel(rect, 4.0, back);
            p.good(rect.x + 4.0, line - 4.0, good);
            p.text(rect.x + 24.0, line, good.title(), ink);
            if supply.contracts.opened(good) {
                let have = supply.stores.count(good) + view.kit.pack.count(good);
                if have > 0 {
                    p.ends(rect.right() - 5.0, line, &have.to_string(), DIM);
                }
            } else {
                p.icon(rect.right() - 20.0, line - 4.0, LOCK);
            }
        }
        Press::Part(good) => {
            p.panel(rect, 4.0, back);
            p.good(rect.x + 4.0, line - 4.0, good);
            let comes = comes(good, supply);
            let ink = if comes == Comes::Short { DIM } else if comes.in_hand() { INK } else { FAINT };
            p.text(rect.x + 24.0, line, good.title(), ink);
            let right = rect.right() - 5.0;
            match comes {
                Comes::Kits(count) => p.ends(right, line, &format!("x{}", count.min(99)), GOLD),
                Comes::Makes => p.icon(right - 15.0, line - 4.0, TICK),
                Comes::Short => {}
                Comes::Orders => p.icon(right - 15.0, line - 4.0, COIN),
                Comes::Locked => p.icon(right - 15.0, line - 4.0, LOCK),
            }
        }
        Press::TakeOff(slot) => {
            p.panel(rect, 4.0, if lit { CARD_LIT } else { CARD });
            let worn = view.kit.worn.at(slot);
            if let Some(good) = worn {
                p.good(rect.x + 5.0, rect.y + 6.0, good);
            }
            p.text(rect.x + 26.0, rect.y + 4.0, slot.title(), DIM);
            let name = worn.map_or(slot.bare(), Good::title);
            p.text(rect.x + 26.0, rect.y + 15.0, name, if worn.is_some() { INK } else { FAINT });
        }
        Press::Unfit(good) => {
            p.panel(rect, 4.0, back);
            p.good(rect.x + 6.0, rect.y + 16.0, good);
            let mount = Mount::of(good).map_or("", Mount::title);
            p.text(rect.x + 8.0, rect.y + 5.0, mount, DIM);
            p.text(rect.x + 28.0, rect.y + 20.0, good.title(), INK);
            // One past what the suit holds hangs on it and does nothing.
            if !view.kit.works(good, view.tuning) {
                p.text(rect.x + 28.0, rect.y + 32.0, "idle: suit full", GOLD);
            }
        }
        Press::Fit(good) => {
            p.panel(rect, 4.0, back);
            p.good(rect.x + 6.0, rect.y + 6.0, good);
            p.text(rect.x + 28.0, rect.y + 5.0, good.title(), ink);
            let mount = Mount::of(good).map_or("", Mount::title);
            p.text(rect.x + 28.0, rect.y + 17.0, mount, FAINT);
            let right = rect.right() - 6.0;
            if view.kit.rig.has(good) {
                p.icon(rect.right() - 20.0, rect.y + 6.0, TICK);
                p.ends(right - 18.0, rect.y + 17.0, "ON", GOOD);
                return;
            }
            let (said, color) = match supply.plan_fit(good) {
                Ok(None) => ("IN STORES", GOLD),
                Ok(Some(_)) => ("CAN MAKE", INK),
                Err(Refusal::NotOpen) => {
                    p.icon(rect.right() - 20.0, rect.y + 6.0, LOCK);
                    return;
                }
                Err(_) => ("SHORT", DIM),
            };
            p.ends(right, rect.y + 17.0, said, color);
        }
        Press::Packed(good) | Press::Stored(good) => {
            let of = match w.press {
                Press::Packed(_) => &view.kit.pack,
                _ => &supply.stores,
            };
            p.panel(rect, 3.0, back);
            // The cell is its plate.
            p.icon(rect.x + 1.0, rect.y + 1.0, good as usize);
            let count = of.count(good);
            if count > 1 {
                // Over the icon's corner, so with a dark edge to be read by.
                let (count, right, y) = (short(count), rect.right() - 1.0, rect.bottom() - 9.0);
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    p.ends(right + dx, y + dy, &count, EDGE);
                }
                p.ends(right, y, &count, GOLD);
            }
        }
    }
}

fn contracts(p: &mut Pencil, view: &View, screen: &Screen) {
    let supply = view.supply;
    for (place, id) in contracts_of(screen.tier).enumerate() {
        let on = contract_card(place);
        let (contract, met) = (id.contract(), supply.contracts.is_met(id));
        let open = supply.contracts.is_open(id);
        p.panel(on, 5.0, if met || open { CARD } else { CARD_OFF });
        let (x, right) = (on.x + 8.0, on.right() - 8.0);
        let title = if met || open { INK } else { DIM };
        p.text(x, on.y + 7.0, contract.title, title);
        if met {
            p.icon(right - 14.0, on.y + 3.0, TICK);
        }
        let lines = p.wrapped(x, on.y + 19.0, 23, contract.note, DIM);
        let mut y = on.y + 23.0 + lines as f32 * LINE;
        for &(good, wants) in contract.wants {
            let given = if met { wants } else { supply.contracts.given(id, good) };
            let ready = given + supply.stores.count(good).min(wants - given);
            p.good(x, y, good);
            p.text(x + 22.0, y + 2.0, good.title(), title);
            // What is sent up and what lies ready in the stores, as the line
            // over the scene counts it.
            let count = format!("{ready}/{wants}");
            let color = match ready {
                _ if given == wants => GOOD,
                ready if ready == wants => GOLD,
                _ => INK,
            };
            p.ends(right, y + 2.0, &count, color);
            let share = |count: u32| count as f32 / wants as f32;
            let bar = Rect::new(x + 22.0, y + 12.0, right - x - 22.0, 2.0);
            p.bar(bar, share(given), if met { 0.0 } else { share(ready) }, GOOD);
            y += 18.0;
        }
        if open {
            to_find(p, &supply.needs(id, &Stock::new()).gather, contract.wants, x, right, &mut y);
        }
        y += 3.0;
        p.text(x, y + 4.0, "PAYS", DIM);
        p.icon(right - 16.0, y, COIN);
        p.ends(right - 18.0, y + 4.0, &contract.pays.to_string(), GOLD);
        y += 18.0;
        opens(p, id, x, y, right, title);
    }
}

/// The requests: the crew's rank over them, and a column for each sort.
fn requests(p: &mut Pencil, view: &View) {
    let supply = view.supply;
    if !asks(supply) {
        p.text(18.0, 72.0, "Orbit asks favors only of crews it knows.", INK);
        p.text(18.0, 84.0, "Meet the contracts of the REEF, and small jobs come here that never end.", DIM);
        return;
    }
    p.panel(RANK, 4.0, CARD_OFF);
    let y = RANK.y + 5.0;
    let met = supply.requests.met;
    p.text(RANK.x + 8.0, y, supply.requests.rank().unwrap_or("No rank yet"), GOLD);
    p.text(RANK.x + 128.0, y, &format!("{met} met"), INK);
    let to_go = match supply.requests.next_rank() {
        Some((from, title)) => format!("{} more to: {title}", from - met),
        None => "There is no higher rank".to_string(),
    };
    p.ends(RANK.right() - 8.0, y, &to_go, DIM);
    for sort in Sort::ALL {
        match supply.requests.of(sort) {
            Some(open) => request(p, view, open.id, open.slain),
            None => no_request(p, view, sort),
        }
    }
}

/// The column of a sort of which none is open.
fn no_request(p: &mut Pencil, view: &View, sort: Sort) {
    let on = request_card(sort as usize);
    p.panel(on, 5.0, CARD_OFF);
    let (x, y) = (on.x + 8.0, on.y + 7.0);
    if view.supply.contracts.tier() < sort.from() {
        p.text(x, y, "Bigger jobs", DIM);
        p.icon(on.right() - 22.0, on.y + 3.0, LOCK);
        p.wrapped(x, y + 14.0, 23, "They come with the contracts of the TRENCH.", FAINT);
        return;
    }
    p.text(x, y, "Nothing asked", DIM);
    let seconds = view.supply.requests.waits[sort as usize].div_ceil(60);
    p.wrapped(x, y + 14.0, 23, "Orbit is making up its mind. The next comes in", FAINT);
    p.text(x, y + 48.0, &format!("{}:{:02}", seconds / 60, seconds % 60), INK);
}

fn request(p: &mut Pencil, view: &View, id: RequestId, slain: u32) {
    let (supply, request) = (view.supply, id.request());
    let on = request_card(request.sort as usize);
    p.panel(on, 5.0, CARD);
    let (x, right) = (on.x + 8.0, on.right() - 8.0);
    p.text(x, on.y + 7.0, request.title, INK);
    let lines = p.wrapped(x, on.y + 19.0, 23, request.note, DIM);
    let mut y = on.y + 23.0 + lines as f32 * LINE;
    for &(good, wants) in request.goods() {
        let ready = supply.stores.count(good).min(wants);
        p.good(x, y, good);
        p.text(x + 20.0, y + 2.0, good.title(), INK);
        p.ends(right, y + 2.0, &format!("{ready}/{wants}"), if ready == wants { GOLD } else { INK });
        let bar = Rect::new(x + 20.0, y + 12.0, right - x - 20.0, 2.0);
        p.bar(bar, 0.0, ready as f32 / wants as f32, GOOD);
        y += 18.0;
    }
    if let Some((kind, count)) = request.prey() {
        draw_prey(p.d, vec2(x, y), "page");
        p.text(x + 20.0, y + 2.0, prey_title(kind), INK);
        p.ends(right, y + 2.0, &format!("{slain}/{count}"), INK);
        let bar = Rect::new(x + 20.0, y + 12.0, right - x - 20.0, 2.0);
        p.bar(bar, slain as f32 / count as f32, 0.0, GOOD);
        let lines = p.wrapped(x + 20.0, y + 20.0, 21, haunt(kind), DIM);
        y += 23.0 + lines as f32 * LINE;
        // It is met where it is done: there is nothing to press.
        p.text(x, request_buttons(request.sort as usize).0.y + 5.0, "PAID WHEN DONE", DIM);
    }
    to_find(p, &supply.needs_of(request.goods(), &Stock::new()).gather, request.goods(), x, right, &mut y);
    y += 3.0;
    p.text(x, y + 4.0, "PAYS", DIM);
    p.icon(right - 16.0, y, COIN);
    p.ends(right - 18.0, y + 4.0, &request.pays.to_string(), GOLD);
    y += 18.0;
    for &(good, count) in request.gives {
        p.text(x, y + 4.0, "AND", DIM);
        p.good(right - 16.0, y, good);
        p.ends(right - 18.0, y + 4.0, &format!("{count} {}", good.title()), GOLD);
        y += 18.0;
    }
}

/// What is still to be picked up for the parts that are wanted: on a line, or
/// under its name in as many lines as it takes where there is too much of it.
fn to_find(p: &mut Pencil, gather: &[(Good, u32)], wants: &[(Good, u32)], x: f32, right: f32, y: &mut f32) {
    if gather.is_empty() || !wants.iter().any(|(good, _)| recipe_of(*good).is_some()) {
        return;
    }
    p.text(x, *y + 4.0, "TO FIND", DIM);
    let wide = |count: u32| width(&count.to_string()) + 23.0;
    let all: f32 = gather.iter().map(|(_, count)| wide(*count)).sum();
    if all > right - x - 58.0 {
        *y += 14.0;
    }
    let mut at = right;
    for (good, count) in gather.iter().rev() {
        // The gap before the first of a line is none of its width.
        if at - wide(*count) + 5.0 < x {
            at = right;
            *y += 16.0;
        }
        p.ends(at, *y + 4.0, &count.to_string(), INK);
        at -= wide(*count);
        p.good(at + 5.0, *y, *good);
    }
    *y += 18.0;
}

/// The goods a contract opens: their icons, and the names of a few.
fn opens(p: &mut Pencil, id: ContractId, x: f32, y: f32, right: f32, ink: Color) {
    let goods = id.contract().opens;
    if goods.is_empty() {
        return;
    }
    p.text(x, y + 4.0, "OPENS", DIM);
    // Closer together where there are many, to stay clear of the word, and then in rows.
    let wide = right - x - 44.0;
    let row = goods.len().min((wide / 16.0) as usize);
    let step = (wide / row as f32).floor().min(20.0);
    let first = right - row as f32 * step + step - 16.0;
    for (place, good) in goods.iter().enumerate() {
        p.good(first + (place % row) as f32 * step, y + (place / row) as f32 * 18.0, *good);
    }
    let y = y + ((goods.len() - 1) / row) as f32 * 18.0;
    let names: Vec<&str> = goods.iter().map(|good| good.title()).collect();
    let names = names.join(", ");
    // Where there is room for them over the button.
    let lines = names.len() as f32 / 19.0;
    if y + 20.0 + lines.ceil() * 10.0 < contract_card(0).bottom() - 25.0 {
        p.wrapped(x, y + 20.0, 23, &names, ink);
    }
}

fn orders(p: &mut Pencil, view: &View, screen: &Screen, tick: u32) {
    p.panel(RIGHT, 4.0, CARD_OFF);
    if screen.shelf == Shelf::Sell && view.supply.stores.is_empty() {
        p.text(112.0, 45.0, "The stores are empty.", DIM);
        p.text(112.0, 57.0, "Bring ore aboard to sell it.", DIM);
    }
    // Where nothing is ordered from, the panel says how selling goes there instead.
    if !view.place.uplink && view.place.float != Float::None {
        p.text(RIGHT.x + 5.0, RIGHT.y + 5.0, "THE FLOAT", DIM);
        let text = match view.place.float {
            Float::Out => "It is out. The next goes in a minute.",
            _ => "All you sell goes up on one float, once you close this. It hums, and hunters come.",
        };
        p.wrapped(RIGHT.x + 5.0, RIGHT.y + 20.0, 17, text, INK);
    } else {
        p.text(RIGHT.x + 5.0, RIGHT.y + 5.0, "YOUR ORDER", DIM);
    }
    if !view.place.uplink && screen.basket.is_empty() {
    } else if screen.basket.is_empty() {
        p.wrapped(RIGHT.x + 5.0, RIGHT.y + 20.0, 17, "Pick goods to add them here.", FAINT);
    } else {
        let fee = drops::packed(&screen.basket, view.tuning.drop.load).0.len() as u32 * view.tuning.drop.fee;
        let y = RIGHT.bottom() - 38.0;
        p.text(RIGHT.x + 5.0, y, "Pod fee", DIM);
        p.ends(RIGHT.right() - 5.0, y, &fee.to_string(), DIM);
        if view.place.cable.is_some() {
            p.text(RIGHT.x + 5.0, y - 11.0, uplink::goes_to(&screen.basket, view.place, view.tuning), GOLD);
        }
    }
    // What is on its way, under the shelves.
    let y = LEFT.y + 190.0;
    let coming = on_the_way(view.supply, tick);
    let floating = view.supply.drops.len() - coming.len();
    if !coming.is_empty() || floating > 0 {
        p.text(LEFT.x + 2.0, y, "DROPS", DIM);
    }
    for (place, drop) in coming.iter().take(4).enumerate() {
        let text = format!("in {} s", drop.seconds(tick));
        p.text(LEFT.x + 2.0, y + 12.0 + place as f32 * 11.0, &text, INK);
    }
    if floating > 0 {
        let text = format!("{floating} afloat");
        p.text(LEFT.x + 2.0, y + 12.0 + coming.len().min(4) as f32 * 11.0, &text, GOLD);
    }
}

fn workshop(p: &mut Pencil, view: &View) {
    if view.kit.screen.bench == Some(Class::Base) {
        let said = "{build} builds these, out of the stores.";
        keys::line(p.d, vec2(110.0, 60.0), said, INK, ("page", 0));
    }
    // The stores' raw goods and beside them the parts, down the left.
    let stock = if view.place.workshop { &view.supply.stores } else { &view.kit.pack };
    p.panel(LEFT, 4.0, CARD_OFF);
    for (column, class) in [Class::Raw, Class::Part].into_iter().enumerate() {
        let x = LEFT.x + 3.0 + column as f32 * 45.0;
        for (place, good) in Good::all().filter(|good| good.class() == class && !good.hunted()).enumerate() {
            let y = LEFT.y + 5.0 + place as f32 * 21.0;
            let count = stock.count(good);
            p.good(x, y, good);
            p.ends(x + 42.0, y + 4.0, &short(count), if count > 0 { INK } else { FAINT });
        }
    }
    p.panel(RIGHT, 4.0, CARD_OFF);
    let (x, y) = (RIGHT.x + 5.0, RIGHT.y + 5.0);
    p.text(x, y, if view.place.workshop { "BEING MADE" } else { "BY HAND" }, DIM);
    if !view.place.workshop {
        let text = "Away from a workshop you can make a few things from your pack.";
        p.wrapped(x, y + 15.0, 17, text, DIM);
        return;
    }
    if view.supply.jobs.is_empty() {
        p.wrapped(x, y + 15.0, 17, "Pick something to make it.", FAINT);
    }
    for (place, job) in view.supply.jobs.iter().take(12).enumerate() {
        let y = y + 14.0 + place as f32 * 20.0;
        p.good(x, y, job.good);
        p.text(x + 22.0, y + 2.0, fitting(job.good.title(), 116.0), INK);
        let done = 1.0 - job.left as f32 / job.steps as f32;
        p.bar(Rect::new(x + 22.0, y + 12.0, 116.0, 2.0), done, 0.0, GOOD);
    }
}

fn pack(p: &mut Pencil, view: &View) {
    let (kit, stats) = (view.kit, view.kit.stats(view.tuning));
    p.text(LEFT.x + 2.0, LEFT.y + 3.0, "WORN", DIM);
    let wide = CELLS_ACROSS as f32 * 31.0;
    p.text(PACK_AT.x, PACK_AT.y - 11.0, "PACK", DIM);
    let (holds, room) = (kit.pack.bulk(), stats.pack);
    let full = if holds >= room { GOLD } else { INK };
    p.ends(PACK_AT.x + wide - 1.0, PACK_AT.y - 11.0, &format!("{holds}/{room}"), full);
    if kit.pack.is_empty() {
        p.text(PACK_AT.x, PACK_AT.y + 6.0, "Empty.", FAINT);
    }
    p.text(STORES_AT.x, STORES_AT.y - 11.0, "THE CREW'S STORES", DIM);
    if !view.place.stores {
        p.wrapped(STORES_AT.x, STORES_AT.y + 6.0, 26, "Come aboard to reach them.", FAINT);
    } else if view.supply.stores.is_empty() {
        p.text(STORES_AT.x, STORES_AT.y + 6.0, "Empty.", FAINT);
    } else if view.supply.stores.lines().count() > STORE_CELLS {
        p.ends(STORES_AT.x + wide - 1.0, STORES_AT.y - 11.0, "AND MORE", FAINT);
    }
    // What the gear comes to, under the pack.
    let y = 190.0;
    p.panel(Rect::new(PACK_AT.x, y, wide - 1.0, 107.0), 4.0, CARD_OFF);
    let lines = [
        ("AIR", format!("{} s", stats.air / 60)),
        ("DEPTH", format!("{:.0} m", stats.depth / METRE)),
        ("SPEED", format!("{:.0}%", stats.speed * 100.0)),
        ("CUTTING", format!("x{}", stats.cut)),
        ("LIGHT", if stats.lamp > 0.0 { format!("{:.0}", stats.lamp) } else { "none".into() }),
        ("BITES STOPPED", format!("{:.0}%", stats.armor * 100.0)),
        ("COLD STOPPED", format!("{:.0}%", stats.warmth * 100.0)),
    ];
    let on = kit.rig.on.len();
    let mut lines = lines.to_vec();
    if on > 0 {
        lines.push(("FITTED TO SUIT", format!("{} of {}", kit.working(view.tuning).len(), kit.holds(view.tuning))));
    }
    let step = if lines.len() > 7 { 12.0 } else { 14.0 };
    for (place, (name, value)) in lines.iter().enumerate() {
        let y = y + 7.0 + place as f32 * step;
        p.text(PACK_AT.x + 8.0, y, name, DIM);
        p.ends(PACK_AT.x + wide - 9.0, y, value, INK);
    }
}

/// A suit bay's page: the suit and what is on each place of it, and beside it all that
/// a bay fits. The figure between the two is the diver, in the scene.
fn suit(p: &mut Pencil, view: &View) {
    let kit = view.kit;
    let worn = kit.worn.at(Slot::Suit);
    let (x, right) = (SUIT.x + 10.0, SUIT.right() - 10.0);
    p.text(x, SUIT.y + 6.0, "YOUR SUIT", DIM);
    if let Some(good) = worn {
        p.good(x, SUIT.y + 18.0, good);
    }
    p.text(x + if worn.is_some() { 22.0 } else { 0.0 }, SUIT.y + 22.0, worn.map_or(Slot::Suit.bare(), Good::title), INK);
    let (on, holds) = (kit.working(view.tuning).len(), kit.holds(view.tuning));
    let say = if holds == 1 { "Holds 1 thing".to_string() } else { format!("Holds {holds} things") };
    p.text(x, SUIT.y + 43.0, &say, DIM);
    p.ends(right, SUIT.y + 43.0, &format!("{on}/{holds}"), if on >= holds { GOLD } else { INK });
    for (place, mount) in Mount::ALL.into_iter().enumerate().filter(|(_, mount)| kit.rig.at(*mount).is_none()) {
        let rect = mount_row(place);
        p.panel(rect, 4.0, CARD_OFF);
        p.text(rect.x + 8.0, rect.y + 5.0, mount.title(), DIM);
        p.text(rect.x + 28.0, rect.y + 20.0, "Nothing", FAINT);
    }
    p.text(FITS.x + 10.0, FITS.y + 6.0, "THIS BAY FITS", DIM);
}

/// The foot: the good under the pointer, or what the page is for.
fn foot(p: &mut Pencil, view: &View, over: Option<&Widget>) {
    let screen = &view.kit.screen;
    let (x, y) = (FOOT.x + 6.0, FOOT.y + 6.0);
    let good = over.and_then(|widget| widget.press.good(view.kit));
    if let Some(good) = good {
        let sprite = p.d.sprite("icon_big", vec2(x, FOOT.y + 4.0));
        sprite.frame(good as u32).tag("page", 0);
        p.text(x + 38.0, y, good.title(), INK);
        p.text(x + 38.0, y + 11.0, good.about().note, DIM);
        third_line(p, view, over.map(|widget| widget.press), good, x + 38.0, y + 22.0);
    } else {
        let aboard = view.place.float != Float::None;
        let text = match screen.page {
            Some(Page::Contracts) => {
                match over.map(|widget| widget.press) {
                    Some(Press::LetGo(_)) => "Let it go: orbit asks for something else in some minutes. Press twice.",
                    Some(Press::Meet(_)) => "Send up all it wants at once, out of the crew's stores.",
                    Some(Press::Parts(_) | Press::PartsFor(_)) => "Make every part it wants that you have the goods for.",
                    _ if aboard => "The float takes up what you send from here. Its hum calls hunters.",
                    _ if screen.requests => "Small jobs that never end. They pay well, and no contract waits on them.",
                    _ => "Send up what a contract wants. Meet every contract of a tier to open the next.",
                }
            }
            Some(Page::Orders) if aboard => "Sell here: a float takes it up, and hums. Order at the boat, the rig or an uplink.",
            Some(Page::Orders) if view.place.cable.is_some_and(|cable| cable.pool) => {
                "Pods come down the cable, into the stores. A vessel floats over the base."
            }
            Some(Page::Orders) if view.place.cable.is_some() => {
                "Pods come down the cable. With no dock pool here fittings go to the rig."
            }
            Some(Page::Orders) => {
                "Order goods and they drop close by. A pod costs the same full or not."
            }
            Some(Page::Workshop) if screen.bench == Some(Class::Base) => {
                "A tick: the stores can make it as you set it. A coin: orbit sells it."
            }
            Some(Page::Parts) => "A tick: the stores can make it now. A coin: orbit sells it. Point at one to see what it takes.",
            Some(Page::Workshop) => "Parts that are short are made on the way, if you have the ore.",
            Some(Page::Rig) => "A better suit holds more. Each place takes one of the two made for it.",
            _ => "Pick gear to wear it, and goods to move them.",
        };
        // Beside what the page has just said, not under it.
        let said = screen.said.as_ref().map_or(0, |said| (width(&said.text) / 8.0) as usize + 4);
        p.wrapped(x, y + 2.0, 76 - said, text, DIM);
    }
    if let Some(said) = &screen.said {
        let wide = width(&said.text) + 14.0;
        let rect = Rect::new(FOOT.right() - wide - 5.0, FOOT.y + 5.0, wide, 16.0);
        p.panel(rect, 4.0, if said.good { GOOD } else { BAD });
        p.middle(rect, &said.text, Color::hex(0x0c_18_22));
    }
}

/// What matters most of a good on this page: what opens it, what it is made
/// of, or how many there are.
fn third_line(p: &mut Pencil, view: &View, press: Option<Press>, good: Good, x: f32, y: f32) {
    let supply = view.supply;
    let fits = matches!(press, Some(Press::Fit(_) | Press::Unfit(_)));
    if fits && view.kit.rig.has(good) {
        p.text(x, y, "On your suit: press to take it off, into the stores", DIM);
        return;
    }
    let part = matches!(press, Some(Press::Part(_)));
    // An attachment is made as it is fitted, and a part of a base as it is set, unless one
    // lies in the stores.
    let making = matches!(press, Some(Press::Make(_))) || ((fits || part) && supply.stores.count(good) == 0);
    // What is gathered is had without a contract: one opens its orders alone.
    let ordered = good.class() != Class::Raw || matches!(press, Some(Press::Buy(_)));
    // Nor does what is there to set wait for one.
    let there = part && supply.stores.count(good) > 0;
    if let Some(id) = opened_by(good).filter(|_| ordered && !there && !supply.contracts.opened(good)) {
        let contract = id.contract();
        let tier = TIERS[contract.tier as usize - 1];
        p.text(x, y, &format!("Opened by {} ({tier})", contract.title), GOLD);
        return;
    }
    if let Some(recipe) = recipe_of(good).filter(|_| making) {
        let stock = if view.place.workshop || fits || part { &supply.stores } else { &view.kit.pack };
        // What is short can be made on the way, if there is the ore.
        let all = craft::plan(good, stock, &|good| supply.contracts.opened(good)).is_some();
        let mut x = x;
        for &(part, count) in recipe.from {
            let have = stock.count(part);
            let text = format!("{} {have}/{count}", part.title());
            p.text(x, y, &text, if have >= count { GOOD } else if all { GOLD } else { BAD });
            x += width(&text) + 14.0;
        }
        if recipe.count > 1 {
            p.text(x, y, &format!("makes {}", recipe.count), DIM);
        }
        return;
    }
    let mut parts = Vec::new();
    if let Some(under) = good.over().filter(|_| matches!(press, Some(Press::Buy(_)))) {
        let mut order = view.kit.screen.basket.clone();
        order.add(good, 1);
        let bare = supply.lies_bare(good, &order, view.place);
        parts.push(if bare { format!("{} comes with it", under.title()) } else { format!("over the {} you have", under.title()) });
    }
    let stored = supply.stores.count(good);
    if stored > 0 {
        parts.push(format!("{stored} in the stores"));
    }
    match Slot::of(good) {
        Some(slot) if view.kit.worn.at(slot) == Some(good) => parts.push("you wear it".to_string()),
        Some(slot) => {
            let worn = view.kit.worn.at(slot).map_or(slot.bare(), Good::title);
            parts.push(format!("in place of: {worn}"));
        }
        None => {}
    }
    if part && stored == 0 {
        parts.push(format!("order it from orbit for {}", supply.price(good)));
    }
    if parts.is_empty() && recipe_of(good).is_some() && matches!(press, Some(Press::Buy(_))) {
        parts.push("you can make this at the workshop too".to_string());
    }
    p.text(x, y, &parts.join("  "), DIM);
}

/// The pointer: an arrow with a dark edge.
pub(crate) fn pointer(d: &mut DrawList, at: Vec2, color: Color, (tag, id): (&'static str, u32)) {
    let shape = [(0.0, 0.0), (0.0, 13.0), (3.4, 10.0), (5.6, 15.0), (8.2, 13.8), (6.0, 9.0), (10.0, 9.0)];
    let points = shape.map(|(x, y)| at + vec2(x, y));
    d.stroke(&points, 2.0, EDGE).closed().tag(tag, id);
    d.polygon(&points, color).tag(tag, id);
}


