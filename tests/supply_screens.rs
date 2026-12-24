//! The pages: every widget is on the page and apart from the others, can be
//! reached by the arrows alone, and does what it says by a press.

use abyss::supply::contracts::ContractId;
use abyss::supply::gear::Slot;
use abyss::supply::goods::{Class, GOODS, Good};
use abyss::supply::pages::ICONS;
use abyss::supply::screens::{BODY, Hands, HEAD, Page, Press, SHELVES, Shelf, View, Widget, widgets};
use abyss::supply::stock::Stock;
use abyss::supply::{Asked, Kit, Place, Supply, SupplyEvent, SupplyTuning};
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

const ABOARD: Place = Place {
    stores: true,
    uplink: true,
    workshop: true,
    boat: vec2(500.0, 500.0),
};

const PRESSED: Hands = Hands {
    look: (0, 0),
    arrows: (0, 0),
    press: true,
    pressed: true,
    back: false,
};

const HOLDING: Hands = Hands {
    pressed: false,
    ..PRESSED
};

struct Player {
    supply: Supply,
    kit: Kit,
    place: Place,
    tuning: SupplyTuning,
    rng: Rng,
    ids: Ids,
    tick: u32,
    events: Vec<SupplyEvent>,
}

impl Player {
    fn at(page: Page) -> Player {
        let tuning = Tuning::default().supply;
        let mut player = Player {
            supply: Supply::new(&tuning),
            kit: Kit::default(),
            place: ABOARD,
            tuning,
            rng: Rng::new(1),
            ids: Ids::new(),
            tick: 0,
            events: Vec::new(),
        };
        player.kit.screen.open(page, &player.supply);
        player
    }

    fn widgets(&self) -> Vec<Widget> {
        let view = View {
            supply: &self.supply,
            kit: &self.kit,
            place: &self.place,
            tuning: &self.tuning,
        };
        widgets(&self.kit.screen, &view)
    }

    fn hands(&mut self, hands: Hands) {
        self.tick += 1;
        let mut asked = Asked {
            tick: self.tick,
            rng: &mut self.rng,
            ids: &mut self.ids,
            tuning: &self.tuning,
            events: &mut self.events,
        };
        self.supply.work_screen(0, &hands, &mut self.kit, &self.place, &mut asked, &|_, _| true);
        if let Err(problem) = self.supply.check(&[&self.kit], self.tick, &self.tuning) {
            panic!("{problem}");
        }
    }

    fn press(&mut self, press: Press) {
        let widget = (self.widgets().into_iter())
            .find(|widget| widget.press == press)
            .unwrap_or_else(|| panic!("{press:?} is not on the page"));
        self.kit.screen.cursor = widget.rect.center();
        self.hands(PRESSED);
        self.hands(Hands::default());
    }
}

/// A crew far along with something of everything, so every page is full.
fn rich(page: Page) -> Player {
    let mut player = Player::at(page);
    player.supply.contracts.met.extend(ContractId::all().take(9));
    player.supply.credits = 50_000;
    for good in Good::all() {
        player.supply.stores.add(good, 40);
    }
    for good in Good::all().filter(|good| good.carried()).take(12) {
        player.kit.pack.add(good, 1);
    }
    for slot in Slot::ALL {
        player.kit.worn.wear(slot.gear()[0]);
    }
    player.kit.screen.basket = Stock::of(&[(Good::Medgel, 3), (Good::Pike, 1)]);
    player.kit.screen.open(page, &player.supply);
    player
}

/// Every state of a full page: each shelf, each tier.
fn every_page() -> Vec<Player> {
    let mut all = Vec::new();
    for page in Page::ALL {
        let count = if page == Page::Pack || page == Page::Workshop { 1 } else { 7 };
        for (place, shelf) in SHELVES.into_iter().enumerate().take(count) {
            let mut player = rich(page);
            player.kit.screen.shelf = shelf;
            player.kit.screen.tier = (place as u32).min(4) + 1;
            all.push(player);
        }
    }
    all
}

#[test]
fn every_widget_is_on_its_page_and_none_lies_over_another() {
    for player in every_page() {
        let (all, screen) = (player.widgets(), &player.kit.screen);
        for (place, widget) in all.iter().enumerate() {
            let within = BODY.contains_rect(widget.rect) || HEAD.contains_rect(widget.rect);
            assert!(within, "{:?}: {widget:?} is off the page", screen.page);
            for other in &all[place + 1..] {
                let over = widget.rect.overlaps(other.rect);
                assert!(!over, "{:?}: {widget:?} over {other:?}", screen.page);
            }
        }
    }
}

#[test]
fn the_arrows_alone_reach_every_widget_of_every_page() {
    for player in every_page() {
        let all = player.widgets();
        let start = player.kit.screen.cursor;
        let mut reached: Vec<Press> = Vec::new();
        let mut ahead = vec![start];
        while let Some(from) = ahead.pop() {
            for way in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let mut kit = player.kit.clone();
                kit.screen.cursor = from;
                let mut events = Vec::new();
                let mut asked = Asked {
                    tick: 1,
                    rng: &mut Rng::new(1),
                    ids: &mut Ids::new(),
                    tuning: &player.tuning,
                    events: &mut events,
                };
                let hands = Hands {
                    arrows: way,
                    ..Hands::default()
                };
                let mut supply = player.supply.clone();
                supply.work_screen(0, &hands, &mut kit, &player.place, &mut asked, &|_, _| true);
                let at = kit.screen.cursor;
                let Some(on) = all.iter().find(|widget| widget.rect.contains(at)) else {
                    continue;
                };
                if !reached.contains(&on.press) {
                    reached.push(on.press);
                    ahead.push(at);
                }
            }
        }
        for widget in &all {
            let page = player.kit.screen.page;
            assert!(reached.contains(&widget.press), "{page:?}: no way to {:?}", widget.press);
        }
    }
}

#[test]
fn a_basket_is_filled_ordered_and_emptied() {
    let mut player = Player::at(Page::Orders);
    player.supply.credits = 300;
    player.press(Press::Shelf(Shelf::Of(Class::Field)));
    player.press(Press::Buy(Good::Medgel));
    player.press(Press::Buy(Good::Medgel));
    player.press(Press::Buy(Good::Flare));
    player.press(Press::Unbuy(Good::Flare));
    assert_eq!(player.kit.screen.basket, Stock::of(&[(Good::Medgel, 2)]));
    player.press(Press::Launch);
    assert!(player.kit.screen.basket.is_empty());
    assert_eq!(player.supply.drops.len(), 1);
    let said = player.kit.screen.said.clone().unwrap();
    assert!(said.good && said.text.contains("lands in"), "{said:?}");
}

#[test]
fn what_is_locked_says_why_and_changes_nothing() {
    let mut player = Player::at(Page::Orders);
    player.press(Press::Shelf(Shelf::Of(Class::Vessel)));
    player.press(Press::Buy(Good::Pike));
    assert!(player.kit.screen.basket.is_empty());
    assert_eq!(player.kit.screen.said.as_ref().unwrap().text, "Meet its contract first");
    player.press(Press::Launch);
    assert!(player.supply.drops.is_empty());
}

#[test]
fn a_held_press_sells_one_then_more_and_more() {
    let mut player = Player::at(Page::Orders);
    player.supply.stores.add(Good::Copper, 60);
    player.press(Press::Shelf(Shelf::Sell));
    let widget = player.widgets().into_iter().find(|w| w.press == Press::Sell(Good::Copper));
    player.kit.screen.cursor = widget.unwrap().rect.center();
    player.hands(PRESSED);
    assert_eq!(player.supply.stores.count(Good::Copper), 59);
    for _ in 0..20 {
        player.hands(HOLDING);
    }
    assert_eq!(player.supply.stores.count(Good::Copper), 59);
    for _ in 0..180 {
        player.hands(HOLDING);
    }
    // Sold out, and the hold does no harm to what takes its place.
    assert_eq!(player.supply.stores.count(Good::Copper), 0);
    assert_eq!(player.supply.credits, 60 * Good::Copper.about().worth);
}

#[test]
fn a_contract_is_met_from_its_page_and_the_next_tier_is_shown() {
    let mut player = Player::at(Page::Contracts);
    for id in ContractId::all().take(3) {
        for &(good, count) in id.contract().wants {
            player.supply.stores.add(good, count);
        }
    }
    for id in [ContractId::Footing, ContractId::WorkingKit, ContractId::FirstClaim] {
        player.press(Press::Send(id));
        assert!(player.supply.contracts.is_met(id));
    }
    assert_eq!(player.kit.screen.tier, 2);
}

#[test]
fn the_press_that_opens_a_page_does_not_press_on_it() {
    let mut player = Player::at(Page::Contracts);
    player.supply.stores.add(Good::Scrap, 6);
    // Still held from the step that opened it.
    for _ in 0..60 {
        player.hands(HOLDING);
    }
    assert_eq!(player.supply.stores.count(Good::Scrap), 6);
}

#[test]
fn the_mouse_moves_the_pointer_and_back_closes() {
    let mut player = Player::at(Page::Pack);
    let from = player.kit.screen.cursor;
    let look = |x, y| Hands {
        look: (x, y),
        ..Hands::default()
    };
    player.hands(look(50, -10));
    assert!(player.kit.screen.cursor.x > from.x && player.kit.screen.cursor.y < from.y);
    player.hands(look(30000, 30000));
    let at = player.kit.screen.cursor;
    assert!(canvas_rect(abyss::CANVAS_SIZE).contains(at), "off the canvas at {at:?}");
    player.hands(Hands {
        back: true,
        ..Hands::default()
    });
    assert!(!player.kit.screen.is_open());
}

#[test]
fn a_player_carried_off_from_the_terminal_loses_the_page() {
    let mut player = Player::at(Page::Orders);
    player.place = Place::default();
    player.hands(Hands::default());
    assert!(!player.kit.screen.is_open());
}

#[test]
fn every_good_has_an_icon() {
    let assets = Assets::load(World::ASSETS).unwrap();
    for name in ["icon", "icon_big"] {
        let sprite = assets.sprite(name).unwrap();
        assert_eq!(sprite.frame_count(), ICONS, "{name}: run scripts/icons.py");
    }
    assert_eq!(ICONS, GOODS.len() + 3);
}

/// The small icon of each good and sign as it looks on a page's color, its 256
/// pixels as red, green and blue.
fn small_icons(on: [f32; 3]) -> Vec<Vec<[f32; 3]>> {
    let assets = Assets::load(World::ASSETS).unwrap();
    let sprite = assets.sprite("icon").unwrap();
    let laid = |frame: usize, x: u32, y: u32| {
        let color = sprite.pixel(frame, x, y);
        let share = f32::from(color.a) / 255.0;
        let over = [color.r, color.g, color.b];
        std::array::from_fn(|k| on[k] + (f32::from(over[k]) - on[k]) * share)
    };
    (0..ICONS)
        .map(|frame| (0..256).map(|dot| laid(frame, dot % 16, dot / 16)).collect())
        .collect()
}

fn icon_name(frame: usize) -> &'static str {
    let signs = ["the lock", "the tick", "the coin"];
    GOODS.get(frame).map_or_else(|| signs[frame - GOODS.len()], |about| about.title)
}

/// How far two colors are apart, over their three parts.
fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).abs()).sum()
}

/// What a card of a page is, one that can be pressed and one that cannot.
const CARDS: [[f32; 3]; 2] = [[23.0, 58.0, 80.0], [18.0, 43.0, 59.0]];

#[test]
fn no_two_small_icons_are_near_the_same() {
    let icons = small_icons(CARDS[0]);
    for (one, a) in icons.iter().enumerate() {
        for (other, b) in icons.iter().enumerate().skip(one + 1) {
            let sum: f32 = a.iter().zip(b).map(|(&a, &b)| apart(a, b)).sum();
            // Of 255, for each part of each pixel. The three platings were 5
            // apart when a player could not tell them.
            let mean = sum / 768.0;
            assert!(mean > 18.0, "{} and {}: {mean:.1}", icon_name(one), icon_name(other));
        }
    }
}

#[test]
fn every_small_icon_stands_out_from_the_page() {
    for card in CARDS {
        let light = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        for (frame, icon) in small_icons(card).iter().enumerate() {
            let clear = (icon.iter())
                .filter(|&&dot| apart(dot, card) >= 150.0 && light(dot) > light(card))
                .count();
            // Of 256. What was lost on the page had 10 to 20.
            assert!(clear >= 42, "{}: {clear} pixels are clear of the page", icon_name(frame));
        }
    }
}

#[test]
fn every_page_draws_with_no_text_off_the_canvas() {
    for player in every_page() {
        let mut list = DrawList::new();
        let view = View {
            supply: &player.supply,
            kit: &player.kit,
            place: &player.place,
            tuning: &player.tuning,
        };
        abyss::supply::pages::draw(&view, 1, &mut list);
        let mut count = 0;
        for command in list.commands() {
            if let Op::Text { pos, text, .. } = &command.op {
                count += 1;
                let right = pos.x + text.len() as f32 * 8.0;
                assert!(pos.x >= 4.0 && right <= 638.0, "\"{text}\" from {} to {right}", pos.x);
            }
        }
        assert!(count > 10);
    }
}

/// The pages at both ends of the game: a crew that has everything, and one with
/// nothing on each tier, which has the most still to find.
fn full_and_empty_pages() -> Vec<Player> {
    let mut all = every_page();
    for tier in 1..=5 {
        let mut player = Player::at(Page::Contracts);
        let before = ContractId::all().filter(|id| id.contract().tier < tier);
        player.supply.contracts.met.extend(before);
        player.kit.screen.open(Page::Contracts, &player.supply);
        player.kit.screen.tier = tier;
        all.push(player);
    }
    all
}

#[test]
fn no_icon_lies_over_another_or_over_a_word() {
    for player in full_and_empty_pages() {
        let screen = &player.kit.screen;
        let page = format!("{:?} {:?} {}", screen.page, screen.shelf, screen.tier);
        let mut list = DrawList::new();
        let view = View {
            supply: &player.supply,
            kit: &player.kit,
            place: &player.place,
            tuning: &player.tuning,
        };
        abyss::supply::pages::draw(&view, 1, &mut list);
        let (mut icons, mut words) = (Vec::new(), Vec::new());
        for command in list.commands() {
            match &command.op {
                Op::Sprite { name: "icon", pos, frame, .. } => {
                    icons.push((Rect::new(pos.x, pos.y, 16.0, 16.0), icon_name(*frame as usize)));
                }
                Op::Text { pos, text, .. } => {
                    words.push((Rect::new(pos.x, pos.y, text.len() as f32 * 8.0, 8.0), text));
                }
                _ => {}
            }
        }
        for (place, (icon, name)) in icons.iter().enumerate() {
            for (other, over) in &icons[..place] {
                assert!(!icon.overlaps(*other), "{page}: {name} over {over}");
            }
            // The count of a cell of the pack stands on its icon, with an edge.
            for (word, text) in words.iter().filter(|_| screen.page != Some(Page::Pack)) {
                assert!(!icon.overlaps(*word), "{page}: {name} and \"{text}\"");
            }
        }
    }
}
