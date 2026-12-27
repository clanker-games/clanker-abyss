//! The MARLIN as players have her: her deck, her posts, what she calls up and what it
//! brings.

use abyss::craft::CraftKind;
use abyss::hunt::{HuntEvent, Load};
use abyss::marlin::{HARPOON, PORT_GUN, STARBOARD_GUN};
use abyss::supply::goods::Good;
use abyss::{Event, World};
use engine::prelude::*;

mod hunters;
use hunters::{Hunter, Role, marlin, quiet};

/// How a hunt went.
#[derive(Debug, Default)]
struct Hunt {
    steps: u32,
    hull: i32,
    lowest: i32,
    waves: u32,
    came: u32,
    catch: u32,
    biogel: i32,
    bites: u32,
    shots: u32,
    hits: u32,
    lost: bool,
}

fn crew(count: u8, deep: f32, load: Load) -> Vec<Hunter> {
    let roles: &[Role] = match count {
        1 => &[Role::Alone],
        2 => &[Role::Gun(HARPOON), Role::Mender(PORT_GUN)],
        3 => &[Role::Gun(HARPOON), Role::Gun(STARBOARD_GUN), Role::Mender(PORT_GUN)],
        _ => &[Role::Gun(HARPOON), Role::Gun(STARBOARD_GUN), Role::Mender(PORT_GUN), Role::Helm],
    };
    let hand = |n: usize, role: Role| Hunter { member: n as u8 + 1, role, deep, winds: n == 0, load };
    roles.iter().enumerate().map(|(n, role)| hand(n, *role)).collect()
}

/// Let a crew of so many hunt from where a scenario puts her, till the last wave is
/// beaten.
fn hunt(start: &str, hands: &[Hunter], most: u32) -> (World, Hunt) {
    let mut world = quiet(start);
    // All of them aboard.
    let id = marlin(&world).id;
    world.step_players(&vec![Input::NONE; hands.len()], &mut Vec::new());
    for hand in hands {
        let diver = world.crew.get_mut(hand.member);
        diver.at = abyss::crew::At::Deck { craft: id };
        diver.pos = vec3(-34.0, f32::from(hand.member) * 3.0 - 6.0, abyss::marlin::DECK);
    }
    let gel = world.supply.stores.count(Good::Biogel) as i32;
    let mut said = Hunt { lowest: i32::MAX, ..Hunt::default() };
    let mut events = Vec::new();
    for step in 0..most {
        let inputs: Vec<Input> = hands.iter().map(|hand| hand.hand(&world)).collect();
        events.clear();
        world.step_players(&inputs, &mut events);
        world.check_invariants().unwrap_or_else(|problem| panic!("step {step}: {problem}"));
        for event in &events {
            if std::env::var_os("LOG").is_some() && matches!(event, Event::Hunt(what) if !matches!(what, HuntEvent::Shot { .. })) {
                println!("{step}: {event:?}");
            }
            match event {
                Event::Hunt(HuntEvent::Answered { count, .. }) => {
                    said.waves += 1;
                    said.came += count;
                }
                Event::Hunt(HuntEvent::Shot { .. }) => said.shots += 1,
                Event::Hit { .. } | Event::Killed { .. } => said.hits += 1,
                Event::Bitten { .. } => said.bites += 1,
                Event::Hunt(HuntEvent::Beaten { haul, .. }) => said.catch += haul,
                Event::CraftLost { kind: CraftKind::Marlin, .. } => said.lost = true,
                _ => {}
            }
        }
        said.steps = step;
        if said.lost {
            break;
        }
        said.lowest = said.lowest.min(marlin(&world).hull.points);
        // And what floats is gaffed.
        let over = events.iter().any(|event| matches!(event, Event::Hunt(HuntEvent::Beaten { .. })));
        if over {
            for _ in 0..240 {
                world.step_players(&vec![Input::NONE; hands.len()], &mut events);
            }
            break;
        }
    }
    said.biogel = world.supply.stores.count(Good::Biogel) as i32 - gel;
    said.hull = if said.lost { 0 } else { marlin(&world).hull.points };
    (world, said)
}

#[test]
fn a_crew_of_any_size_hunts_from_her_deck() {
    for (count, deep) in [(1, 60.0), (2, 60.0), (4, 60.0), (1, 150.0), (2, 150.0), (4, 150.0)] {
        let (_, said) = hunt("fishing", &crew(count, deep, Load::Chum), 60 * 60 * 6);
        println!("{count} at {deep}: {said:?}");
    }
}
