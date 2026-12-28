//! A diver's turn at supply: the first hour's loop by the keys alone, from an
//! empty pack to a better tank on their back.

use abyss::life::{Kind, Life};
use abyss::supply::contracts::ContractId;
use abyss::supply::gear::Slot;
use abyss::supply::goods::{Class, Good};
use abyss::supply::screens::{Page, Press, Shelf, View, widgets};
use abyss::supply::stock::Stock;
use abyss::supply::turn::{Given, HEAL_HOLD, Station, Turn, offers};
use abyss::supply::{Asked, Kit, Place, Supply, SupplyEvent};
use abyss::{FIRE, Tuning};
use engine::prelude::*;

const ACTS: &[Action] = &[
    Action::new("fire", "Strike"),
    Action::new("mine", "Cut"),
    Action::new("use", "Use"),
    Action::new("pack", "Pack"),
];
const USE: Act = Act::of(ACTS, "use");
const PACK: Act = Act::of(ACTS, "pack");

struct Diver {
    supply: Supply,
    kit: Kit,
    life: Life,
    tuning: Tuning,
    rng: Rng,
    ids: Ids,
    tick: u32,
    at: Vec3,
    aboard: bool,
    station: Station,
    air: f32,
    health: f32,
    prev: Input,
    events: Vec<SupplyEvent>,
}

impl Diver {
    fn new() -> Diver {
        let tuning = Tuning::default();
        let (rng, ids) = (Rng::new(1), Ids::new());
        let at = abyss::seabed::BASE_SITE + vec3(0.0, -108.0, 55.0);
        let life = Life::default();
        Diver {
            supply: Supply::new(&tuning.supply),
            kit: Kit::default(),
            life,
            tuning,
            rng,
            ids,
            tick: 0,
            at,
            aboard: false,
            station: Station::None,
            air: 40.0,
            health: 100.0,
            prev: Input::NONE,
            events: Vec::new(),
        }
    }

    fn place(&self) -> Place {
        Place {
            stores: self.aboard,
            uplink: self.aboard,
            workshop: self.aboard,
            suits: false,
            base: false,
            boat: self.at.ground(),
            ..Place::NOWHERE
        }
    }

    fn turn<'a>(&self, input: &'a Input, prev: &'a Input) -> Turn<'a> {
        Turn {
            by: 4,
            place: self.place(),
            station: self.station,
            at: self.at,
            hand: self.at,
            aim: vec3(0.0, -1.0, 0.0),
            in_water: !self.aboard,
            free: !self.aboard,
            claimed: false,
            air: self.air,
            health: self.health,
            health_most: 100.0,
            input,
            prev,
            fire: FIRE,
            using: USE,
            pack: PACK,
        }
    }

    fn step(&mut self, input: Input) -> Given {
        self.tick += 1;
        let prev = self.prev;
        let turn = self.turn(&input, &prev);
        let mut events = Vec::new();
        self.supply.step(self.tick, &[], &self.tuning.supply, &mut events);
        let mut asked = Asked {
            tick: self.tick,
            rng: &mut self.rng,
            ids: &mut self.ids,
            tuning: &self.tuning.supply,
            events: &mut events,
        };
        let life = (&mut self.life, &self.tuning.life);
        let given = self.supply.turn(&turn, &mut self.kit, life, &mut asked, &|_, _| true);
        self.health = (self.health + given.health).min(100.0);
        self.air += given.air;
        self.events.append(&mut events);
        self.prev = input;
        self.supply.check(&[&self.kit], self.tick, &self.tuning.supply).unwrap();
        given
    }

    /// Press an action or a button and let it go.
    fn tap(&mut self, input: Input) -> Given {
        let given = self.step(input);
        self.step(Input::NONE);
        given
    }

    fn press(&mut self, press: Press) {
        let place = self.place();
        let view = View {
            supply: &self.supply,
            kit: &self.kit,
            place: &place,
            tuning: &self.tuning.supply,
        };
        let on = (widgets(&self.kit.screen, &view).into_iter())
            .find(|widget| widget.press == press)
            .unwrap_or_else(|| panic!("{press:?} is not there"));
        self.kit.screen.cursor = on.rect.center();
        self.tap(Input { a: true, ..Input::NONE });
    }
}

fn holding(act: Act) -> Input {
    Input::NONE.holding(act)
}

#[test]
fn the_first_loop_from_an_empty_pack_to_a_better_tank() {
    let mut diver = Diver::new();
    let supply = diver.tuning.supply.clone();
    // Gathered on the reef, then aboard: it is stowed by itself.
    diver.kit.gather(Good::Copper, 6, &supply);
    diver.kit.gather(Good::Scrap, 6, &supply);
    diver.aboard = true;
    diver.step(Input::NONE);
    assert!(diver.kit.pack.is_empty());
    // The terminal opens on the contracts, and the first is met.
    diver.station = Station::Terminal;
    let given = diver.tap(holding(USE));
    assert!(given.busy);
    assert_eq!(diver.kit.screen.page, Some(Page::Contracts));
    diver.press(Press::Send(ContractId::FirstClaim));
    assert!(diver.supply.contracts.is_met(ContractId::FirstClaim));
    // Its pay buys the tank it opened.
    diver.press(Press::Page(Page::Orders));
    diver.press(Press::Shelf(Shelf::Of(Class::Gear)));
    diver.press(Press::Buy(Good::SteelTank));
    diver.press(Press::Launch);
    assert_eq!(diver.supply.drops.len(), 1);
    diver.tap(Input { b: true, ..Input::NONE });
    assert!(!diver.kit.screen.is_open());
    // It lands, and the diver swims out and opens it.
    diver.aboard = false;
    diver.station = Station::None;
    while diver.supply.drops[0].lands + 90 > diver.tick {
        diver.step(Input::NONE);
    }
    diver.at = diver.supply.drops[0].at.at_height(-6.0);
    let turn = diver.turn(&Input::NONE, &Input::NONE);
    assert_eq!(offers(&diver.supply, &diver.kit, &turn, diver.tick, &supply), Some("open the pod"));
    diver.tap(holding(USE));
    assert_eq!(diver.kit.pack, Stock::of(&[(Good::SteelTank, 1)]));
    assert!(diver.supply.drops.is_empty());
    // On their back, out in the water.
    diver.tap(holding(PACK));
    diver.press(Press::Packed(Good::SteelTank));
    assert_eq!(diver.kit.worn.at(Slot::Tank), Some(Good::SteelTank));
    assert_eq!(diver.kit.stats(&supply).air, 75 * 60);
    diver.tap(holding(PACK));
    assert!(!diver.kit.screen.is_open());
}

#[test]
fn an_open_page_has_the_hands_and_nothing_is_struck() {
    let mut diver = Diver::new();
    diver.tap(holding(PACK));
    for _ in 0..60 {
        assert!(diver.step(holding(FIRE)).busy);
    }
    assert!(!diver.events.iter().any(|event| matches!(event, SupplyEvent::Stroke { .. })));
}

#[test]
fn a_diver_strikes_as_fast_as_the_weapon_lets_them_and_takes_what_is_left() {
    let mut diver = Diver::new();
    let at = diver.at + vec3(0.0, -14.0, 0.0);
    diver.life.loose(&mut diver.ids, &diver.tuning.life, Kind::Snapper, at);
    let wait = diver.tuning.supply.hands.knife.wait;
    for _ in 0..wait * 2 {
        diver.step(holding(FIRE));
        for creature in &mut diver.life.creatures {
            creature.pos = at;
        }
    }
    let strokes = diver.events.iter().filter(|e| matches!(e, SupplyEvent::Stroke { .. })).count();
    assert_eq!(strokes, 2);
    assert!(diver.life.creatures.is_empty());
    diver.step(Input::NONE);
    assert_eq!(diver.kit.pack.count(Good::Biogel), 1);
}

#[test]
fn a_held_use_heals_and_the_last_breath_is_a_flask_s() {
    let mut diver = Diver::new();
    diver.kit.pack = Stock::of(&[(Good::Medgel, 2), (Good::AirFlask, 1)]);
    diver.health = 30.0;
    for _ in 0..HEAL_HOLD * 3 {
        diver.step(holding(USE));
    }
    assert_eq!(diver.health, 80.0);
    assert_eq!(diver.kit.pack.count(Good::Medgel), 1);
    diver.air = 0.5;
    diver.step(Input::NONE);
    assert!(diver.air > 30.0);
    assert_eq!(diver.kit.pack.count(Good::AirFlask), 0);
}

#[test]
fn a_flare_from_the_pack_burns_ahead_of_the_diver() {
    let mut diver = Diver::new();
    diver.kit.pack = Stock::of(&[(Good::Flare, 1)]);
    diver.tap(holding(PACK));
    diver.press(Press::Packed(Good::Flare));
    assert_eq!(diver.supply.hands.flares.len(), 1);
}

#[test]
fn a_lost_diver_s_pack_stays_where_they_fell_and_can_be_fetched() {
    let mut diver = Diver::new();
    diver.kit.pack = Stock::of(&[(Good::Cobalt, 5)]);
    diver.kit.worn.wear(Good::Fins);
    let (at, tick) = (diver.at, diver.tick);
    diver.supply.lose(&mut diver.kit, at, tick, &mut diver.ids);
    assert!(diver.kit.pack.is_empty() && diver.kit.worn.at(Slot::Fins).is_some());
    diver.step(Input::NONE);
    assert_eq!(diver.kit.pack.count(Good::Cobalt), 5);
}

#[test]
fn use_does_nothing_with_nothing_near() {
    let mut diver = Diver::new();
    let given = diver.tap(holding(USE));
    assert_eq!(given, Given::default());
}
