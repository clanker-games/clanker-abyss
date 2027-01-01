//! A diver's gauges: the feed, the contract shown, marks at the canvas's
//! edge, and that nothing is written off the canvas.

use abyss::supply::contracts::{CONTRACTS, ContractId};
use abyss::supply::gauges::{self, Vitals, current, mark_at};
use abyss::supply::goods::Good;
use abyss::supply::requests::{Open, REQUESTS};
use abyss::supply::{Kit, Supply};
use abyss::{CANVAS_SIZE, Tuning};
use engine::prelude::*;

#[test]
fn the_feed_joins_like_goods_and_forgets() {
    let mut kit = Kit::default();
    kit.note_goods(Good::Copper, 1);
    kit.note_goods(Good::Scrap, 1);
    kit.note_goods(Good::Copper, 2);
    assert_eq!(kit.notes.len(), 2);
    assert_eq!(kit.notes[0].count, 3);
    for text in ["a", "b", "c", "d", "d"] {
        kit.note(text);
    }
    assert_eq!(kit.notes.len(), 5);
    for _ in 0..300 {
        kit.step_notes();
    }
    assert!(kit.notes.is_empty());
}

#[test]
fn the_contract_shown_is_the_open_one_nearest_to_met() {
    let mut supply = Supply::new(&Tuning::default().supply);
    assert_eq!(current(&supply), Some(ContractId::FirstClaim));
    supply.stores.add(Good::Kelp, 8);
    supply.stores.add(Good::Silica, 8);
    assert_eq!(current(&supply), Some(ContractId::Footing));
    supply.contracts.met.extend(ContractId::all());
    assert_eq!(current(&supply), None);
}

#[test]
fn a_mark_is_on_the_thing_ahead_and_at_the_edge_for_one_behind_or_aside() {
    let (eye, facing) = (vec3(0.0, 0.0, 0.0), vec3(0.0, -1.0, 0.0));
    let camera = Camera3::look(eye, eye + facing);
    let at = |place: Vec3| mark_at(&camera, place, eye, facing, CANVAS_SIZE);
    let (ahead, on) = at(vec3(0.0, -300.0, 0.0));
    assert!(on && (ahead.x - 320.0).abs() < 1.0);
    // East is to the right of one who faces north.
    let (right, on) = at(vec3(300.0, 10.0, 0.0));
    assert!(!on && right.x > 600.0, "{right:?}");
    let (left, on) = at(vec3(-300.0, -10.0, 0.0));
    assert!(!on && left.x < 40.0, "{left:?}");
    let (behind, on) = at(vec3(20.0, 300.0, 0.0));
    assert!(!on && canvas_rect(CANVAS_SIZE).contains(behind), "{behind:?}");
}

#[test]
fn every_word_of_the_gauges_is_on_the_canvas_whatever_the_crew_has() {
    let tuning = Tuning::default().supply;
    let contracts = CONTRACTS.iter().map(|contract| (Some(contract.id), None));
    let requests = REQUESTS.iter().map(|request| (None, Some(request.id)));
    for (place, (contract, request)) in contracts.chain(requests).chain([(None, None)]).enumerate() {
        let mut supply = Supply::new(&tuning);
        supply.contracts.met.extend(ContractId::all().filter(|id| Some(*id) != contract));
        supply.requests.open = request.into_iter().map(|id| Open { id, slain: 0 }).collect();
        supply.credits = if contract.is_some() { 99_999 } else { 9_999_999 };
        let mut kit = Kit::default();
        kit.note_goods(Good::CompositeTank, 99);
        kit.note("Too big to carry: bring the boat to it");
        let stats = kit.stats(&tuning);
        let depth = place as f32 * 90.0;
        let vitals = Vitals {
            air: Some(200.0),
            health: 9.0,
            health_most: 100.0,
            depth,
            spare: 0.0,
            strain: stats.strain(depth, &tuning.gear),
        };
        assert_eq!((current(&supply), supply.request_in_hand()), (contract, request));
        let mut list = DrawList::new();
        gauges::draw(&mut list, &supply, &kit, &vitals, &tuning, 3);
        abyss::hud::name_buttons(&mut list, Device::Keyboard);
        let mut lines: Vec<(Rect, String)> = Vec::new();
        for command in list.commands() {
            if let Op::Text { pos, text, .. } = &command.op {
                let rect = Rect::new(pos.x, pos.y, abyss::letters::width(text), 8.0);
                let canvas = canvas_rect(CANVAS_SIZE);
                assert!(canvas.contains_rect(rect), "\"{text}\" at {pos:?}");
                // The dark copies of a line and of a button's name lie a pixel off.
                let over = lines.iter().any(|(other, words)| {
                    other.overlaps(rect) && (words != text || (other.x - rect.x).abs().max((other.y - rect.y).abs()) > 2.0)
                });
                assert!(!over, "{:?}: \"{text}\" lies on another line", (contract, request));
                lines.push((rect, text.clone()));
            }
        }
    }
}
