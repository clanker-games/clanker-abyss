//! Draws a hunt from the deck of the MARLIN, by hands made of code, as strips of film to
//! `out/fishing/`: `cargo run -q --example fishing -- NAME START CREW DEEP SEAT FROM
//! EVERY COUNT TICK`. CREW hands of 1 to 4 hunt, and one of 0 only steers, with the pot DEEP units down; COUNT
//! pictures are what SEAT sees, from step FROM on, EVERY so many steps; SEAT 0 is an eye
//! off her bow. TICK is the hour it begins at: 0 is the morning a new world has, and the
//! night's middle is at about 60000. For a START of `giant` the hook has the big bait.

use abyss::hunt::Load;
use abyss::{CANVAS_SIZE, World, marlin};
use engine::assets::Assets;
use engine::prelude::*;

#[path = "../tests/hunters/mod.rs"]
mod hunters;
use hunters::{Hunter, Role, quiet};

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [name, start, numbers @ ..] = &words[..] else { panic!("NAME START CREW DEEP SEAT FROM EVERY COUNT TICK") };
    let numbers: Vec<u32> = numbers.iter().map(|word| word.parse().expect("a whole number")).collect();
    let [crew, deep, seat, from, every, count, tick] = numbers[..] else { panic!("seven numbers: CREW DEEP SEAT FROM EVERY COUNT TICK") };
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/fishing").expect("the folder can be made");
    let mut world = quiet(start);
    world.tick = tick;
    let id = hunters::marlin(&world).id;
    let load = if start == "giant" && deep >= 160 { Load::Bait } else { Load::Chum };
    let roles = [Role::Gun(marlin::HARPOON), Role::Mender(marlin::PORT_GUN), Role::Gun(marlin::STARBOARD_GUN), Role::Helm];
    let hands: Vec<Hunter> = (0..crew.max(1) as usize)
        .map(|n| Hunter { member: n as u8 + 1, role: if crew == 0 { Role::Helm } else if crew == 1 { Role::Alone } else { roles[n] }, deep: deep as f32, winds: n == 0, load })
        .collect();
    world.step_players(&hands.iter().map(|hand| Input { member: hand.member, ..Input::NONE }).collect::<Vec<_>>(), &mut Vec::new());
    for hand in &hands {
        let diver = world.crew.get_mut(hand.member);
        diver.at = abyss::crew::At::Deck { craft: id };
        diver.pos = vec3(-34.0, f32::from(hand.member) * 3.0 - 6.0, marlin::DECK);
    }
    for step in 0..from + every * count {
        if step >= from && (step - from).is_multiple_of(every) {
            let mut d = DrawList::new();
            if seat == 0 { world.draw_from(&mut d, off_her_bow(&world)) } else { world.draw_seat(seat - 1, &mut d) }
            abyss::hud::name_buttons(&mut d, engine::Device::Keyboard);
            let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
            let path = format!("out/fishing/{name}-{:02}.png", (step - from) / every);
            picture.write_png(&path, 1).expect("a picture");
        }
        let inputs: Vec<Input> = hands.iter().map(|hand| Input { member: hand.member, ..hand.hand(&world) }).collect();
        world.step_players(&inputs, &mut Vec::new());
    }
    println!("out/fishing/{name}-*.png");
}

/// An eye off her bow, over the water, and what it looks at.
fn off_her_bow(world: &World) -> (Vec3, Vec3) {
    let frame = hunters::marlin(world).frame();
    (frame.to_world(vec3(120.0, 105.0, 38.0)), frame.to_world(vec3(0.0, 0.0, 8.0)))
}
