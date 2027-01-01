//! The pages a player works supply with: orders, contracts, the workshop and
//! their own pack.
//!
//! A page is a list of [`Widget`]s, places on the canvas that can be pressed,
//! which [`widgets`] works out from the state. The step and the drawing (in
//! [`super::pages`]) both ask it, so what is pressed is always what is seen.
//! The game's mouse turns the view, so a page has a pointer of its own, moved
//! by the same counts: the mouse and a pad's right stick move it, the arrows
//! and the d-pad jump it to the next widget that way, `{a}` or a click
//! presses, and `{b}` goes back.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::contracts::{CONTRACTS, ContractId, TIERS};
use super::craft::{self, RECIPES};
use super::drops;
use super::gear::Slot;
use super::goods::{Class, Good};
use super::requests::{self, RequestId, Sort};
use super::rig::{self, Mount};
use super::stock::Stock;
use super::uplink::Sends;
use super::{Asked, Command, Kit, Place, Refusal, Supply, SupplyEvent, SupplyTuning};
use crate::base::parts::{Goes, Part};

/// A page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Contracts,
    Orders,
    Workshop,
    Pack,
    /// What a suit bay fits, for who stands on its rig.
    Rig,
    /// The parts of a base, for who builds: none of the tablet's.
    Parts,
}

impl Page {
    pub const ALL: [Page; 6] = [Page::Contracts, Page::Orders, Page::Workshop, Page::Pack, Page::Rig, Page::Parts];

    pub const fn title(self) -> &'static str {
        match self {
            Page::Contracts => "CONTRACTS",
            Page::Orders => "ORDERS",
            Page::Workshop => "WORKSHOP",
            Page::Pack => "PACK",
            Page::Rig => "SUIT BAY",
            Page::Parts => "BUILD",
        }
    }

    /// Whether the page is of use where the player stands.
    pub const fn here(self, place: &Place) -> bool {
        match self {
            Page::Contracts | Page::Orders => !matches!(place.sends(), Sends::Never),
            Page::Workshop | Page::Pack | Page::Parts => true,
            Page::Rig => place.suits,
        }
    }
}

/// A shelf of the orders page: a class of goods to buy, or what the stores
/// have to sell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shelf {
    Of(Class),
    Sell,
}

pub const SHELVES: [Shelf; 7] = [
    Shelf::Of(Class::Gear),
    Shelf::Of(Class::Field),
    Shelf::Of(Class::Base),
    Shelf::Of(Class::Vessel),
    Shelf::Of(Class::Fitting),
    Shelf::Of(Class::Part),
    Shelf::Sell,
];

impl Shelf {
    pub const fn title(self) -> &'static str {
        match self {
            Shelf::Of(class) => class.title(),
            Shelf::Sell => "SELL",
        }
    }
}

/// What a page tells the player for a moment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Said {
    pub text: String,
    pub good: bool,
    /// The steps it shows for yet.
    pub left: u32,
}

/// The steps a page's word shows for.
const SAID_STEPS: u32 = 150;

/// A player's page: which is open, where their pointer is, their basket.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Screen {
    pub page: Option<Page>,
    /// The page of the terminal they last had open.
    pub last: Page,
    pub cursor: Vec2,
    pub shelf: Shelf,
    /// The tier the contracts page shows, from 1.
    pub tier: u32,
    /// Whether it shows the requests and not a tier.
    #[serde(default)]
    pub requests: bool,
    /// The request whose LET GO has been pressed once: a second press does it.
    #[serde(default)]
    pub letting_go: Option<RequestId>,
    /// The shelf of the workshop: a class of goods, or None for all of them.
    #[serde(default)]
    pub bench: Option<Class>,
    pub basket: Stock,
    pub said: Option<Said>,
    /// The steps the press, and an arrow, have been held for: a held one
    /// repeats.
    pub held: u32,
    pub arrow: u32,
    /// The part a builder has just picked, till their hands take it.
    #[serde(default)]
    pub picked: Option<Good>,
}

impl Default for Screen {
    fn default() -> Screen {
        Screen {
            page: None,
            last: Page::Contracts,
            cursor: vec2(320.0, 180.0),
            shelf: SHELVES[0],
            tier: 1,
            requests: false,
            letting_go: None,
            bench: None,
            basket: Stock::new(),
            said: None,
            held: 0,
            arrow: 0,
            picked: None,
        }
    }
}

/// What a widget does when it is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Page(Page),
    Shelf(Shelf),
    /// A shelf of the workshop, None for all of them.
    Bench(Option<Class>),
    Tier(u32),
    Requests,
    /// One more in the basket, and one fewer.
    Buy(Good),
    Unbuy(Good),
    Launch,
    Sell(Good),
    Send(ContractId),
    /// Make the parts a contract is short of, as far as the goods go.
    Parts(ContractId),
    /// The same of a request, and to let it go.
    Meet(RequestId),
    PartsFor(RequestId),
    LetGo(RequestId),
    Make(Good),
    TakeOff(Slot),
    /// A good of the pack, and one of the stores.
    Packed(Good),
    Stored(Good),
    /// An attachment in the list of them, which goes on or comes off; and what is on
    /// a place of the suit, which comes off.
    Fit(Good),
    Unfit(Good),
    /// A part of a base: to build with on its own page, and told of in the workshop.
    Part(Good),
}

impl Press {
    /// The good it is about, whose lines the foot of the page shows.
    pub fn good(self, kit: &Kit) -> Option<Good> {
        match self {
            Press::Buy(good)
            | Press::Unbuy(good)
            | Press::Sell(good)
            | Press::Make(good)
            | Press::Packed(good)
            | Press::Stored(good)
            | Press::Fit(good)
            | Press::Unfit(good)
            | Press::Part(good) => Some(good),
            Press::TakeOff(slot) => kit.worn.at(slot),
            _ => None,
        }
    }

    /// Whether it goes on while it is held down.
    fn repeats(self) -> bool {
        matches!(
            self,
            Press::Buy(_)
                | Press::Unbuy(_)
                | Press::Sell(_)
                | Press::Make(_)
                | Press::Packed(_)
                | Press::Stored(_)
        )
    }
}

/// A place on a page that can be pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Widget {
    pub rect: Rect,
    pub press: Press,
    /// Whether a press does something now.
    pub live: bool,
}

/// What a page is worked out from.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub supply: &'a Supply,
    pub kit: &'a Kit,
    pub place: &'a Place,
    pub tuning: &'a SupplyTuning,
}

/// A player's hands on a page in one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hands {
    /// How far the pointer is moved, in the mouse's counts.
    pub look: (i32, i32),
    /// The arrows held: right less left, and down less up.
    pub arrows: (i32, i32),
    /// The press, held, and whether it went down in this step.
    pub press: bool,
    pub pressed: bool,
    /// Whether back went down in this step.
    pub back: bool,
}

impl Hands {
    /// From a step's input and the last's. `click` is the game's own action
    /// that the mouse's left button holds.
    pub fn of(input: &Input, prev: &Input, click: Act) -> Hands {
        let fresh = input.newly_pressed(prev);
        Hands {
            look: (i32::from(input.look.0), i32::from(input.look.1)),
            arrows: (input.axis_x() as i32, input.axis_y() as i32),
            press: input.a || input.held(click),
            pressed: fresh.a || fresh.held(click),
            back: fresh.b,
        }
    }
}

// Where the parts of a page stand. The canvas is 640 by 360, and the hint bar
// has its last 11 rows.
pub const HEAD: Rect = Rect::new(6.0, 5.0, 628.0, 24.0);
pub const BODY: Rect = Rect::new(6.0, 33.0, 628.0, 268.0);
pub const FOOT: Rect = Rect::new(6.0, 305.0, 628.0, 40.0);
/// The column at the left of the body and the one at its right.
pub const LEFT: Rect = Rect::new(10.0, 37.0, 92.0, 260.0);
pub const RIGHT: Rect = Rect::new(482.0, 37.0, 148.0, 260.0);

/// A good's card in a list of two columns.
fn card(place: usize) -> Rect {
    card_of(place, 0)
}

/// The same of a page with so many: where they are more than fill it, each is
/// less high, down to the height of an icon.
fn card_of(place: usize, count: usize) -> Rect {
    card_under(0.0, place, count)
}

/// The same with `top` of the page over them for something else.
fn card_under(top: f32, place: usize, count: usize) -> Rect {
    let (column, row) = (place % 2, place / 2);
    let step = ((LEFT.h - top) / count.div_ceil(2).max(1) as f32).floor().clamp(18.0, 26.0);
    Rect::new(106.0 + column as f32 * 187.0, 37.0 + top + row as f32 * step, 184.0, step - 2.0)
}

/// The workshop's shelves, by the class of what they make: None is all of them.
pub const BENCHES: [Option<Class>; 6] = [
    None,
    Some(Class::Part),
    Some(Class::Field),
    Some(Class::Gear),
    Some(Class::Fitting),
    Some(Class::Base),
];

/// How much of the workshop's page its shelves take, and the most recipes there is
/// room for under them.
const BENCHES_HIGH: f32 = 20.0;
pub const BENCH_CARDS: usize = 26;
/// How much of it the line takes that says how a base's parts are made.
const TOLD_HIGH: f32 = 16.0;

/// A shelf's name. That of all of them says so when there are more than it shows.
pub fn bench_title(bench: Option<Class>) -> &'static str {
    match bench {
        None if RECIPES.len() > BENCH_CARDS => "MOST",
        None => "ALL",
        Some(Class::Part) => "PARTS",
        Some(Class::Field) => "FIELD",
        Some(Class::Gear) => "GEAR",
        Some(Class::Fitting) => "SUBS",
        Some(Class::Base) => "BASE",
        Some(class) => class.title(),
    }
}

/// The cells of the pack and of the stores: how many across, and one's place.
pub const PACK_AT: Vec2 = vec2(190.0, 51.0);
pub const STORES_AT: Vec2 = vec2(412.0, 51.0);
pub const CELLS_ACROSS: usize = 7;

fn cell(at: Vec2, place: usize) -> Rect {
    let (column, row) = (place % CELLS_ACROSS, place / CELLS_ACROSS);
    Rect::new(at.x + column as f32 * 31.0, at.y + row as f32 * 24.0, 30.0, 23.0)
}

/// The two panels of a suit bay's page, with room between them to see oneself in.
pub const SUIT: Rect = Rect::new(8.0, 35.0, 196.0, 264.0);
pub const FITS: Rect = Rect::new(436.0, 35.0, 196.0, 264.0);

/// The row of a place on the suit, and that of an attachment in their list.
pub fn mount_row(place: usize) -> Rect {
    Rect::new(SUIT.x + 4.0, SUIT.y + 58.0 + place as f32 * 51.0, SUIT.w - 8.0, 48.0)
}

pub fn fit_row(place: usize) -> Rect {
    Rect::new(FITS.x + 4.0, FITS.y + 17.0 + place as f32 * 30.5, FITS.w - 8.0, 29.0)
}

/// How a builder comes by a part of a base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comes {
    /// So many kits of it are in the stores.
    Kits(u32),
    /// The stores have what one is made of.
    Makes,
    /// They are short for one.
    Short,
    /// Nobody makes one here: orbit sells it.
    Orders,
    Locked,
}

impl Comes {
    /// Whether a builder may take it in hand.
    pub fn in_hand(self) -> bool {
        matches!(self, Comes::Kits(_) | Comes::Makes | Comes::Short)
    }
}

/// How the crew comes by a part now.
pub fn comes(good: Good, supply: &Supply) -> Comes {
    let open = |good: Good| supply.contracts.opened(good);
    match supply.stores.count(good) {
        0 if !open(good) => Comes::Locked,
        0 if craft::recipe_of(good).is_none() => Comes::Orders,
        0 if craft::plan(good, &supply.stores, &open).is_some() => Comes::Makes,
        0 => Comes::Short,
        kits => Comes::Kits(kits),
    }
}

/// The columns of the parts' page, by where a part goes: what each is headed, and what is
/// in it, so that a new part finds its place by itself.
pub fn part_columns() -> [(&'static str, Vec<Good>); 4] {
    let of = |takes: fn(Part) -> bool| Part::ALL.into_iter().filter(|part| takes(*part)).filter_map(Good::of_part).collect();
    [
        ("THE BASE", of(|part| part.goes() == Goes::Cell || part == Part::Foundation)),
        ("IN ITS ROOMS", of(|part| matches!(part.goes(), Goes::Wall | Goes::Corner))),
        ("NEAR THE BASE", of(|part| part.goes() == Goes::Yard && part != Part::Foundation)),
        ("ON THE SEA FLOOR", of(|part| part.goes() == Goes::Ground)),
    ]
}

/// The sheet of the parts' page, and a part's card by its column and its place there.
pub const PARTS: Rect = Rect::new(6.0, 62.0, 628.0, 239.0);

pub fn part_card(column: usize, place: usize) -> Rect {
    Rect::new(PARTS.x + 4.0 + column as f32 * 156.0, PARTS.y + 20.0 + place as f32 * 24.0, 152.0, 22.0)
}

/// Why an attachment cannot go on a diver's suit now, or Ok.
pub fn may_fit(good: Good, supply: &Supply, kit: &Kit, tuning: &SupplyTuning) -> Result<(), Refusal> {
    supply.plan_fit(good)?;
    let off = Mount::of(good).and_then(|mount| kit.rig.at(mount)).is_some();
    if kit.rig.on.len() - usize::from(off) >= kit.holds(tuning) { Err(Refusal::SuitFull) } else { Ok(()) }
}

/// The contracts of a tier.
pub fn contracts_of(tier: u32) -> impl Iterator<Item = ContractId> {
    CONTRACTS.iter().filter(move |c| c.tier == tier).map(|c| c.id)
}

/// The column of a contract on its page.
pub fn contract_card(place: usize) -> Rect {
    Rect::new(10.0 + place as f32 * 208.0, 61.0, 204.0, 236.0)
}

/// The line over the requests, with the crew's rank.
pub const RANK: Rect = Rect::new(10.0, 59.0, 620.0, 18.0);

/// The column of a sort of request, in the order of the sorts.
pub fn request_card(place: usize) -> Rect {
    Rect::new(10.0 + place as f32 * 208.0, 81.0, 204.0, 216.0)
}

/// The buttons of a request: the large one that meets it, and the small one
/// that lets it go.
pub fn request_buttons(place: usize) -> (Rect, Rect) {
    let on = request_card(place);
    let y = on.bottom() - 24.0;
    (Rect::new(on.x + 8.0, y, 122.0, 18.0), Rect::new(on.x + 134.0, y, 62.0, 18.0))
}

/// The goods a shelf shows: those to buy, the open ones first, or what the
/// stores have that orbit pays for.
pub fn shelf_goods(shelf: Shelf, supply: &Supply) -> Vec<Good> {
    match shelf {
        Shelf::Of(class) => {
            let of = |open: bool| {
                Good::all().filter(move |good| {
                    // What is gathered and sold too is with what it makes.
                    let on = if good.class() == Class::Raw { Class::Part } else { good.class() };
                    on == class
                        && good.about().price > 0
                        && supply.sells(*good) == open
                        // Who has the boat needs no other.
                        && !(*good == Good::Tender && supply.has_boat)
                })
            };
            of(true).chain(of(false)).collect()
        }
        Shelf::Sell => (supply.stores.lines())
            .map(|(good, _)| good)
            .filter(|good| good.about().worth > 0)
            .take(20)
            .collect(),
    }
}

/// Whether some part that what is owed is short of can be made now.
fn makes_for(supply: &Supply, owed: &[(Good, u32)], kit: &Kit, place: &Place) -> bool {
    let make = supply.needs_of(owed, &Stock::new()).make;
    place.workshop && make.iter().any(|(good, _)| supply.plan(*good, kit, place).is_ok())
}

/// The recipes a shelf of the workshop lists: the open ones first, and no more than
/// there is room for. Those of a base's parts are on their own shelf alone, with the
/// parts that orbit sells: a builder makes them as they set them, `World::makes_part`.
/// Not those of a suit bay.
pub fn listed_recipes(supply: &Supply, bench: Option<Class>) -> Vec<Good> {
    if bench == Some(Class::Base) {
        let parts = || Part::ALL.into_iter().filter_map(Good::of_part);
        let near = |good: &Good| comes(*good, supply) != Comes::Locked;
        return parts().filter(near).chain(parts().filter(|good| !near(good))).collect();
    }
    let of = |open: bool| {
        (RECIPES.iter())
            .map(|recipe| recipe.makes)
            .filter(|good| !matches!(good.class(), Class::Base | Class::Attachment))
            .filter(move |good| bench.is_none_or(|class| class == good.class()))
            .filter(move |good| supply.contracts.opened(*good) == open)
    };
    of(true).chain(of(false)).take(BENCH_CARDS).collect()
}

/// Every widget of the page that is open, none for none.
pub fn widgets(screen: &Screen, view: &View) -> Vec<Widget> {
    let mut all = Vec::new();
    let Some(page) = screen.page else {
        return all;
    };
    let mut put = |rect: Rect, press: Press, live: bool| all.push(Widget { rect, press, live });
    if page == Page::Parts {
        for (column, (_, goods)) in part_columns().into_iter().enumerate() {
            for (place, good) in goods.into_iter().enumerate() {
                put(part_card(column, place), Press::Part(good), comes(good, view.supply).in_hand());
            }
        }
        return all;
    }
    let mut x = HEAD.x + 4.0;
    // A suit bay's tab shows only where there is one.
    for tab in Page::ALL.into_iter().filter(|tab| *tab != Page::Parts && (*tab != Page::Rig || view.place.suits)) {
        let wide = crate::letters::width(tab.title()) + 16.0;
        put(Rect::new(x, HEAD.y + 4.0, wide, 16.0), Press::Page(tab), tab.here(view.place));
        x += wide + 4.0;
    }
    let (supply, kit) = (view.supply, view.kit);
    match page {
        Page::Contracts => {
            // While the large sub's float is out nothing more goes up.
            let up = view.place.sends() == Sends::Now;
            for (place, _) in TIERS.iter().enumerate() {
                let rect = Rect::new(10.0 + place as f32 * 104.0, 37.0, 100.0, 18.0);
                put(rect, Press::Tier(place as u32 + 1), true);
            }
            put(Rect::new(530.0, 37.0, 100.0, 18.0), Press::Requests, true);
            if screen.requests {
                for open in &supply.requests.open {
                    let request = open.id.request();
                    let (rect, let_go) = request_buttons(request.sort as usize);
                    let ready = supply.is_ready(open.id);
                    if request.prey().is_some() {
                        // A hunt is paid for by itself.
                    } else if !ready && makes_for(supply, request.goods(), kit, view.place) {
                        put(rect, Press::PartsFor(open.id), true);
                    } else {
                        put(rect, Press::Meet(open.id), ready && up);
                    }
                    put(let_go, Press::LetGo(open.id), true);
                }
                return all;
            }
            for (place, id) in contracts_of(screen.tier).enumerate() {
                let on = contract_card(place);
                let rect = Rect::new(on.x + 8.0, on.bottom() - 24.0, on.w - 16.0, 18.0);
                let owed = supply.contracts.owed(id);
                let some = owed.iter().any(|(good, _)| supply.stores.count(*good) > 0);
                if supply.contracts.is_open(id) && makes_for(supply, &owed, kit, view.place) {
                    put(rect, Press::Parts(id), true);
                } else if !supply.contracts.is_met(id) {
                    put(rect, Press::Send(id), supply.contracts.is_open(id) && some && up);
                }
            }
        }
        Page::Orders => {
            for (place, shelf) in SHELVES.into_iter().enumerate() {
                let rect = Rect::new(LEFT.x, LEFT.y + place as f32 * 26.0, LEFT.w, 24.0);
                put(rect, Press::Shelf(shelf), true);
            }
            let goods = shelf_goods(screen.shelf, supply);
            let count = goods.len();
            for (place, good) in goods.into_iter().enumerate() {
                let rect = card_of(place, count);
                match screen.shelf {
                    Shelf::Sell => put(rect, Press::Sell(good), view.place.sends() == Sends::Now),
                    Shelf::Of(_) => put(rect, Press::Buy(good), supply.sells(good)),
                }
            }
            for (place, (good, _)) in screen.basket.lines().take(BASKET_LINES).enumerate() {
                let y = RIGHT.y + 16.0 + place as f32 * 18.0;
                put(Rect::new(RIGHT.x, y, RIGHT.w, 17.0), Press::Unbuy(good), true);
            }
            let (cost, _) = supply.cost(&screen.basket, view.tuning);
            let live = view.place.uplink && !screen.basket.is_empty() && cost <= supply.credits;
            let rect = Rect::new(RIGHT.x + 4.0, RIGHT.bottom() - 24.0, RIGHT.w - 8.0, 20.0);
            put(rect, Press::Launch, live);
        }
        Page::Workshop => {
            for (place, bench) in BENCHES.into_iter().enumerate() {
                put(Rect::new(106.0 + place as f32 * 62.0, 37.0, 59.0, 16.0), Press::Bench(bench), true);
            }
            let recipes = listed_recipes(supply, screen.bench);
            let count = recipes.len();
            for (place, good) in recipes.into_iter().enumerate() {
                if screen.bench == Some(Class::Base) {
                    put(card_under(BENCHES_HIGH + TOLD_HIGH, place, count), Press::Part(good), true);
                    continue;
                }
                let live = supply.plan(good, kit, view.place).is_ok();
                put(card_under(BENCHES_HIGH, place, count), Press::Make(good), live);
            }
        }
        Page::Pack => {
            for (place, slot) in Slot::ALL.into_iter().enumerate() {
                let rect = Rect::new(LEFT.x, LEFT.y + 14.0 + place as f32 * 30.0, 172.0, 28.0);
                let on = kit.worn.at(slot).is_some();
                put(rect, Press::TakeOff(slot), on && view.place.stores);
            }
            for (place, (good, _)) in kit.pack.lines().enumerate() {
                put(cell(PACK_AT, place), Press::Packed(good), true);
            }
            if view.place.stores {
                for (place, (good, _)) in supply.stores.lines().take(STORE_CELLS).enumerate() {
                    put(cell(STORES_AT, place), Press::Stored(good), good.carried());
                }
            }
        }
        Page::Rig => {
            for (place, mount) in Mount::ALL.into_iter().enumerate() {
                if let Some(good) = kit.rig.at(mount) {
                    put(mount_row(place), Press::Unfit(good), true);
                }
            }
            for (place, good) in rig::attachments().enumerate() {
                let live = kit.rig.has(good) || may_fit(good, supply, kit, view.tuning).is_ok();
                put(fit_row(place), Press::Fit(good), live);
            }
        }
        Page::Parts => {}
    }
    all
}

/// Whether orbit has begun to ask for things.
pub fn asks(supply: &Supply) -> bool {
    supply.contracts.tier() >= requests::FROM
}

/// The most lines of a basket and cells of the stores a page has room for.
pub const BASKET_LINES: usize = 10;
pub const STORE_CELLS: usize = 70;

/// The widget under the pointer.
pub fn under(widgets: &[Widget], cursor: Vec2) -> Option<&Widget> {
    widgets.iter().find(|widget| widget.rect.contains(cursor))
}

/// The nearest widget from `from` the way the arrows point: one ahead, and
/// rather straight ahead than aside.
fn toward(widgets: &[Widget], from: Vec2, way: (i32, i32)) -> Option<Vec2> {
    let here = under(widgets, from).map_or(from, |widget| widget.rect.center());
    let ahead = vec2(way.0 as f32, way.1 as f32);
    let mut best: Option<(Vec2, f32)> = None;
    for widget in widgets {
        let to = widget.rect.center() - here;
        let along = to.dot(ahead);
        if along < 4.0 {
            continue;
        }
        let aside = (to.x * ahead.y - to.y * ahead.x).abs();
        let far = along + aside * 2.5;
        if best.is_none_or(|(_, least)| far < least) {
            best = Some((widget.rect.center(), far));
        }
    }
    best.map(|(at, _)| at)
}

/// Whether something held for `steps` goes again now: at once, then after a
/// while, then quickly.
fn again(steps: u32) -> bool {
    match steps {
        0 => false,
        1 => true,
        2..=22 => false,
        23..=80 => (steps - 23).is_multiple_of(6),
        _ => steps.is_multiple_of(2),
    }
}

impl Screen {
    pub fn is_open(&self) -> bool {
        self.page.is_some()
    }

    /// Open a page, its pointer on the first thing to press there.
    pub fn open(&mut self, page: Page, supply: &Supply) {
        self.page = Some(page);
        if matches!(page, Page::Contracts | Page::Orders) {
            self.last = page;
        }
        self.tier = supply.contracts.tier();
        // With no contract left the requests are what there is to do.
        self.requests = supply.contracts.all_met();
        self.letting_go = None;
        self.said = None;
        // The press that opened it is not a press on it.
        self.held = 0;
        self.arrow = 0;
        self.cursor = match page {
            Page::Contracts if self.requests => {
                let first = supply.requests.open.first().map_or(Sort::Goods, |open| open.id.request().sort);
                request_buttons(first as usize).0.center()
            }
            Page::Contracts => {
                let on = contract_card(0);
                vec2(on.center().x, on.bottom() - 15.0)
            }
            Page::Orders => card(0).center(),
            Page::Workshop => card_under(BENCHES_HIGH, 0, BENCH_CARDS).center(),
            Page::Pack => cell(PACK_AT, 0).center(),
            Page::Rig => fit_row(0).center(),
            Page::Parts => part_card(0, 0).center(),
        };
    }

    /// Open the parts' page with the pointer on one of them.
    pub fn open_parts(&mut self, on: Option<Good>, supply: &Supply) {
        self.open(Page::Parts, supply);
        let at = part_columns().into_iter().enumerate().find_map(|(column, (_, goods))| {
            let place = goods.into_iter().position(|good| Some(good) == on)?;
            Some(part_card(column, place).center())
        });
        self.cursor = at.unwrap_or(self.cursor);
    }

    pub fn close(&mut self) {
        self.page = None;
        self.said = None;
    }

    pub fn say(&mut self, text: impl Into<String>, good: bool) {
        self.said = Some(Said {
            text: text.into(),
            good,
            left: SAID_STEPS,
        });
    }

    /// One step of the hands on the page the menu has of it while the game is
    /// paused: what would order, make or wear says so instead, and nothing of
    /// the basket or a request changes.
    pub fn browse(&mut self, hands: &Hands, view: &View) {
        let (basket, letting_go) = (self.basket.clone(), self.letting_go);
        let asked = self.step(hands, view).is_some();
        let changed = self.basket != basket || (self.letting_go.is_some() && self.letting_go != letting_go);
        if asked || changed {
            (self.basket, self.letting_go) = (basket, letting_go);
            self.say("Paused: resume to do that", false);
        }
    }

    /// One step of the player's hands on their page: what they ask for.
    fn step(&mut self, hands: &Hands, view: &View) -> Option<Command> {
        if let Some(said) = &mut self.said {
            said.left -= 1;
        }
        self.said = self.said.take().filter(|said| said.left > 0);
        if self.page.is_some_and(|page| !page.here(view.place)) {
            // The player was carried away from the terminal.
            self.close();
        }
        self.page?;
        if hands.back {
            self.close();
            return None;
        }
        let all = widgets(self, view);
        if hands.look != (0, 0) {
            let speed = view.tuning.cursor;
            self.cursor += vec2(hands.look.0 as f32, hands.look.1 as f32) * speed;
            self.cursor.x = self.cursor.x.clamp(2.0, 637.0);
            self.cursor.y = self.cursor.y.clamp(2.0, 347.0);
        }
        self.arrow = if hands.arrows == (0, 0) { 0 } else { self.arrow + 1 };
        if again(self.arrow)
            && let Some(at) = toward(&all, self.cursor, hands.arrows)
        {
            self.cursor = at;
        }
        // A press counts from the step it goes down on, on this page.
        self.held = match (hands.pressed, hands.press && self.held > 0) {
            (true, _) => 1,
            (false, true) => self.held + 1,
            (false, false) => 0,
        };
        let widget = under(&all, self.cursor).copied()?;
        if self.held != 1 && !(widget.press.repeats() && again(self.held)) {
            return None;
        }
        if !widget.live {
            if self.held == 1 {
                self.say(why_not(widget.press, view), false);
            }
            return None;
        }
        self.pressed(widget.press, view)
    }

    fn pressed(&mut self, press: Press, view: &View) -> Option<Command> {
        // Only a second press in a row lets a request go.
        let sure = self.letting_go.take();
        match press {
            Press::Page(page) => {
                let cursor = self.cursor;
                self.open(page, view.supply);
                self.cursor = cursor;
            }
            Press::Shelf(shelf) => self.shelf = shelf,
            Press::Bench(bench) => self.bench = bench,
            Press::Tier(tier) => (self.tier, self.requests) = (tier, false),
            Press::Requests => self.requests = true,
            Press::Buy(good) => {
                let kinds = self.basket.lines().count();
                if self.basket.count(good) == 0 && kinds >= BASKET_LINES {
                    self.say("Launch this order first", false);
                } else {
                    self.basket.add(good, 1);
                    // What it goes over comes with it, where the crew has none.
                    let mut bare = good;
                    while let Some(under) = bare.over().filter(|_| view.supply.lies_bare(bare, &self.basket, view.place)) {
                        self.basket.add(under, 1);
                        self.say(format!("With {}: it goes over that", under.title()), true);
                        bare = under;
                    }
                }
            }
            Press::Unbuy(good) => {
                self.basket.take(good, 1);
            }
            Press::Launch => return Some(Command::Order(self.basket.clone())),
            Press::Sell(good) => return Some(Command::Sell(good, 1)),
            Press::Send(id) => return Some(Command::Send(id)),
            Press::Parts(id) => return Some(Command::MakeFor(id)),
            Press::Meet(id) => return Some(Command::Meet(id)),
            Press::PartsFor(id) => return Some(Command::MakeForRequest(id)),
            Press::LetGo(id) if sure == Some(id) => return Some(Command::LetGo(id)),
            Press::LetGo(id) => self.letting_go = Some(id),
            Press::Make(good) => return Some(Command::Make(good)),
            Press::TakeOff(slot) => return Some(Command::TakeOff(slot)),
            Press::Fit(good) if view.kit.rig.has(good) => return Some(Command::Unfit(good)),
            Press::Fit(good) => return Some(Command::Fit(good)),
            Press::Unfit(good) => return Some(Command::Unfit(good)),
            Press::Part(good) if self.page == Some(Page::Parts) => {
                self.close();
                self.picked = Some(good);
            }
            Press::Part(good) => {
                let bought = craft::recipe_of(good).is_none();
                self.say(if bought { "Order it from orbit, and set it with a kit" } else { "You make it as you set it" }, true);
            }
            Press::Packed(good) => {
                return Some(if Slot::of(good).is_some() {
                    Command::Wear(good)
                } else if view.place.stores {
                    Command::Stow(good, 1)
                } else {
                    Command::Use(good)
                });
            }
            Press::Stored(good) => {
                return Some(if Slot::of(good).is_some() {
                    Command::Wear(good)
                } else {
                    Command::Take(good, 1)
                });
            }
        }
        None
    }
}

/// Why a press on a widget that is not live does nothing.
fn why_not(press: Press, view: &View) -> &'static str {
    let refusal = match press {
        Press::Page(_) | Press::TakeOff(_) => Refusal::NotHere,
        Press::Buy(_) => Refusal::NotOpen,
        Press::Launch if !view.place.uplink => Refusal::NoOrders,
        Press::Launch if view.kit.screen.basket.is_empty() => return "Put something in the order",
        Press::Launch => Refusal::Credits,
        Press::Send(id) if !view.supply.contracts.is_open(id) => {
            return "Meet the last tier's contracts first";
        }
        Press::Send(_) | Press::Meet(_) | Press::Sell(_) if view.place.sends() == Sends::Later => Refusal::FloatOut,
        Press::Send(_) | Press::Meet(_) => return "Gather what it wants first",
        Press::Make(good) => match view.supply.plan(good, view.kit, view.place) {
            Err(refusal) => refusal,
            Ok(_) => Refusal::Nothing,
        },
        Press::Fit(good) => may_fit(good, view.supply, view.kit, view.tuning).err().unwrap_or(Refusal::Nothing),
        Press::Stored(good) if good.class() == Class::Attachment => return "A suit bay fits that",
        Press::Stored(_) => return "Too big to carry",
        Press::Part(good) if comes(good, view.supply) == Comes::Orders => return "Order it from orbit",
        Press::Part(_) => Refusal::NotOpen,
        _ => Refusal::Nothing,
    };
    refusal.text()
}

impl Supply {
    /// One step of a player at their page, and what they ask for done.
    pub fn work_screen(
        &mut self,
        by: u32,
        hands: &Hands,
        kit: &mut Kit,
        place: &Place,
        asked: &mut Asked,
        open: &impl Fn(Vec2, f32) -> bool,
    ) {
        let mut screen = kit.screen.clone();
        let view = View {
            supply: self,
            kit,
            place,
            tuning: asked.tuning,
        };
        let command = screen.step(hands, &view);
        kit.screen = screen;
        let Some(command) = command else {
            return;
        };
        let before = asked.events.len();
        match self.act(by, &command, kit, place, asked, open) {
            Err(refusal) => kit.screen.say(refusal.text(), false),
            Ok(()) => {
                if let Command::Order(_) = command {
                    kit.screen.basket = Stock::new();
                }
                if let Command::MakeFor(_) | Command::MakeForRequest(_) = command {
                    kit.screen.say("The bench is at work", true);
                }
                for event in &asked.events[before..] {
                    if let Some(text) = said_of(event, self, asked.tick) {
                        kit.screen.say(text, true);
                    }
                    if let SupplyEvent::TierOpened { tier } = event {
                        kit.screen.tier = *tier;
                    }
                    if matches!(event, SupplyEvent::ContractMet { .. }) && self.contracts.all_met() {
                        kit.screen.requests = true;
                    }
                }
            }
        }
    }
}

/// What a page says of an event the player just made.
fn said_of(event: &SupplyEvent, supply: &Supply, tick: u32) -> Option<String> {
    Some(match event {
        SupplyEvent::Ordered { .. } => {
            let last = supply.drops.last()?;
            format!("On its way: lands in {} s", last.seconds(tick))
        }
        SupplyEvent::Sold { credits, .. } => format!("Sold for {credits}"),
        SupplyEvent::Sent { pieces, .. } => format!("Sent up {pieces}"),
        SupplyEvent::ContractMet { credits, .. } => format!("Contract met: {credits} credits"),
        SupplyEvent::TierOpened { tier } => {
            format!("The {} tier is open", TIERS[(*tier as usize).clamp(1, TIERS.len()) - 1])
        }
        SupplyEvent::RequestMet { credits, .. } => format!("Request met: {credits} credits"),
        SupplyEvent::LetGo { .. } => "Let go: orbit thinks of another".to_string(),
        SupplyEvent::Made { good, .. } => format!("Made: {}", good.title()),
        SupplyEvent::Wore { good, .. } => format!("Wearing: {}", good.title()),
        SupplyEvent::Used { good, .. } => format!("Used: {}", good.title()),
        SupplyEvent::Fitted { good, .. } => format!("Fitted: {}", good.title()),
        SupplyEvent::Unfitted { good, .. } => format!("Taken off: {}", good.title()),
        _ => return None,
    })
}

/// The most drops a page's list has room for, soonest first.
pub fn on_the_way(supply: &Supply, tick: u32) -> Vec<&drops::Drop> {
    let mut coming: Vec<&drops::Drop> =
        supply.drops.iter().filter(|drop| drop.lands > tick).collect();
    coming.sort_by_key(|drop| (drop.lands, drop.id));
    coming
}
