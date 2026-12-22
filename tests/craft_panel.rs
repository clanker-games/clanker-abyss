//! The consoles: what the arrows choose and what an order is.

use abyss::Tuning;
use abyss::craft::deck::Deck;
use abyss::craft::fit::{Class, Fits, Fitting};
use abyss::craft::grampus;
use abyss::craft::hull::Hull;
use abyss::craft::panel::{Order, Panel};
use engine::prelude::*;

const A: Input = Input { a: true, ..Input::NONE };
const UP: Input = Input { up: true, ..Input::NONE };
const DOWN: Input = Input { down: true, ..Input::NONE };
const RIGHT: Input = Input { right: true, ..Input::NONE };

fn stores(fitting: Fitting) -> u32 {
    u32::from(matches!(fitting, Fitting::PlatingI | Fitting::PlatingII | Fitting::PikePlating))
}

#[test]
fn a_slot_offers_what_the_stores_have_for_it_and_taking_out_what_is_in_it() {
    let mut fits = Fits::bare(Class::Grampus);
    let mut panel = Panel::default();
    assert_eq!(panel.refit(&A, &fits, &stores), None, "nothing chosen yet");
    assert_eq!(panel.refit(&RIGHT, &fits, &stores), None);
    let order = panel.refit(&A, &fits, &stores);
    assert_eq!(order, Some(Order::Fit { slot: 0, fitting: Fitting::PlatingI }));
    fits.put(0, Fitting::PlatingI).unwrap();
    // Past the other plating is the empty slot: what is in it already is not
    // offered, nor a Pike's plating.
    for _ in 0..2 {
        panel.refit(&RIGHT, &fits, &stores);
    }
    assert_eq!(panel.refit(&A, &fits, &stores), Some(Order::Unfit { slot: 0 }));
}

#[test]
fn the_rows_past_the_slots_change_the_look() {
    let fits = Fits::bare(Class::Pike);
    let mut panel = Panel::default();
    assert_eq!(panel.refit(&UP, &fits, &stores), None);
    assert_eq!(panel.refit(&RIGHT, &fits, &stores), Some(Order::Look { part: 3, by: 1 }));
}

#[test]
fn the_damage_console_works_the_pumps_and_each_door() {
    let deck: Deck = grampus::deck(false);
    let stats = Tuning::default().vessels.grampus;
    let hull = Hull::whole(&stats, deck.rooms.len());
    let mut panel = Panel::default();
    assert_eq!(panel.damage(&A, &hull, &deck), Some(Order::Pumps));
    panel.damage(&DOWN, &hull, &deck);
    assert_eq!(panel.damage(&A, &hull, &deck), Some(Order::ShutAll));
    panel.damage(&DOWN, &hull, &deck);
    panel.damage(&DOWN, &hull, &deck);
    assert_eq!(panel.damage(&A, &hull, &deck), Some(Order::Door { index: 1 }));
    let b = Input { b: true, ..Input::NONE };
    assert_eq!(panel.damage(&b, &hull, &deck), Some(Order::Leave));
}
