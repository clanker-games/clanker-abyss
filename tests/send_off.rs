//! What is sold and sent up goes in one lifter, when its diver closes the page.

use abyss::craft::Does;
use abyss::crew::At;
use abyss::supply::SupplyEvent;
use abyss::supply::goods::{Class, Good};
use abyss::supply::screens::{Page, Press, Shelf, View, widgets};
use abyss::supply::stock::Stock;
use abyss::{Event, Tuning, World};
use engine::prelude::*;

/// Four at the console, the selling shelf open before the first `sellers` of them
/// and the pointer on copper.
fn at_the_desk(sellers: u8) -> World {
    let mut world = World::new(1, Tuning { start: "deck".into(), ..Tuning::default() });
    let mut events = Vec::new();
    for _ in 0..3 {
        // Who does nothing has not come yet.
        world.step_players(&[Input { up: true, ..Input::NONE }; 4], &mut events);
    }
    assert_eq!(world.crew.here().len(), 4);
    world.life.creatures.clear();
    world.supply.stores = Stock::of(&[(Good::Copper, 200)]);
    world.supply.credits = 0;
    let desk = abyss::boat::STATIONS.iter().find(|station| station.does == Does::Orders).expect("a console");
    let home = world.crafts.home().id;
    for member in 1..=4 {
        let place = world.supply_place(member);
        let supply = world.supply.clone();
        let diver = world.crew.get_mut(member);
        (diver.at, diver.pos) = (At::Deck { craft: home }, desk.to);
        if member > sellers {
            continue;
        }
        diver.kit.screen.open(Page::Orders, &supply);
        diver.kit.screen.shelf = Shelf::Sell;
        let view = View { supply: &supply, kit: &diver.kit, place: &place, tuning: &world.tuning.supply };
        let all = widgets(&diver.kit.screen, &view);
        let copper = all.iter().find(|widget| widget.press == Press::Sell(Good::Copper)).expect("copper is sold");
        diver.kit.screen.cursor = copper.rect.center();
    }
    assert_eq!(Good::Copper.class(), Class::Raw);
    world
}

fn played(world: World, script: &str) -> (World, Vec<(u64, Event)>) {
    let run = Run::from_state(world, 0, Script::parse_for::<World>(script).expect("a valid script"));
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events = runner.events().iter().map(|event| (event.frame, event.event.clone())).collect();
    (runner.into_state(), events)
}

/// The frames at which what a test asks for came.
fn when(events: &[(u64, Event)], is: fn(&SupplyEvent) -> bool) -> Vec<u64> {
    let of = |event: &Event| matches!(event, Event::Supply { what, .. } if is(what));
    events.iter().filter(|(_, event)| of(event)).map(|(frame, _)| *frame).collect()
}

const SALE: fn(&SupplyEvent) -> bool = |what| matches!(what, SupplyEvent::Sold { .. });
const ROCKET: fn(&SupplyEvent) -> bool = |what| matches!(what, SupplyEvent::LiftedOff { .. });

#[test]
fn thirty_sales_are_paid_at_once_and_go_up_in_one_lifter_as_the_page_closes() {
    let taps = "a:1 wait:5 ".repeat(30);
    // While the page is open they are paid, and nothing leaves the deck.
    let (open, events) = played(at_the_desk(1), &format!("#1 {taps}wait:90"));
    assert_eq!(when(&events, SALE).len(), 30);
    assert_eq!(open.supply.credits, 30 * Good::Copper.about().worth);
    assert!(when(&events, ROCKET).is_empty() && open.supply.lifts.is_empty());
    // Then one goes, and no other after it.
    let (closed, events) = played(at_the_desk(1), &format!("#1 {taps}wait:90 use:1 wait:330"));
    let (sales, rockets) = (when(&events, SALE), when(&events, ROCKET));
    assert_eq!((sales.len(), rockets.len()), (30, 1));
    assert!(rockets[0] > sales[29] + 90, "it left at {rockets:?}, before the page closed");
    assert!(closed.supply.lifts.is_empty() && !closed.crew.get(1).kit.loaded);
}

#[test]
fn a_page_closed_with_nothing_sold_sends_nothing() {
    let (_, events) = played(at_the_desk(1), "#1 wait:10 use:1 wait:120");
    assert!(when(&events, ROCKET).is_empty());
}

#[test]
fn each_of_a_crew_sends_their_own_and_a_friends_open_page_holds_nobody_up() {
    // Two close in one step, and the third sells on.
    let script = "#1 a:1 wait:20 use:1 wait:90 | #2 a:1 wait:20 use:1 wait:90 | #3 a:1 wait:111";
    let run = Run::from_state(at_the_desk(3), 0, Script::parse_for::<World>(script).expect("a valid script"));
    if let Err(problem) = check_determinism(&run) {
        panic!("{problem}");
    }
    if let Err(problem) = check_restore(&run) {
        panic!("{problem}");
    }
    let (after, events) = played(at_the_desk(3), script);
    let rockets = when(&events, ROCKET);
    assert_eq!((when(&events, SALE).len(), rockets.len()), (3, 2));
    assert!(rockets[1] >= rockets[0] + 60, "one through the other: {rockets:?}");
    assert!(after.crew.get(3).kit.loaded);
}

/// One who leaves the match with the page open has closed it.
#[test]
fn what_is_sold_goes_up_when_its_seller_leaves() {
    let mut world = at_the_desk(2);
    let mut events = Vec::new();
    let press = Input::NONE.holding(abyss::FIRE);
    world.step_players(&[Input::NONE, press, Input::NONE, Input::NONE], &mut events);
    assert!(world.crew.get(2).kit.loaded, "nothing was sold: {events:?}");
    events.clear();
    for _ in 0..3 {
        world.step_players(&[Input::NONE, Input::AWAY, Input::NONE, Input::NONE], &mut events);
    }
    assert!(world.crew.get(2).seat.is_none());
    let rockets = events.iter().filter(|event| matches!(event, Event::Supply { what: SupplyEvent::LiftedOff { .. }, .. }));
    assert_eq!(rockets.count(), 1);
}
