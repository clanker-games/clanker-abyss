//! Draws how a diver moves as strips of film, a row a move and a figure every
//! so many steps, close up and with nothing round it, to `out/moves/NAME.png`:
//! `cargo run -q --example moves` for all of them, `-- NAME...` for some, or
//! `-- NAME EVERY WAY` for one, its steps apart and the degrees it is seen
//! from: 0 is from its right side, 90 from ahead. Each is played by the game
//! itself, from a script.

use std::f32::consts::PI;

use abyss::crew::At;
use abyss::figure;
use abyss::life::Kind;
use abyss::supply::goods::Good;
use abyss::ways::facing;
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

const COLUMNS: usize = 12;
const ACROSS: f32 = 22.0;
const DOWN: f32 = 24.0;
/// The most rows on a sheet.
const ROWS: usize = 3;

/// A move: its name, the weapon worn, the script, the first step drawn, the
/// steps from one figure to the next, and what is done to the world before.
struct Move {
    name: &'static str,
    weapon: Option<Good>,
    script: &'static str,
    from: u64,
    every: u64,
    set: Set,
}

#[derive(Clone, Copy, PartialEq)]
enum Set {
    /// On the boat's deck.
    Deck,
    /// Alone in open water over the reef.
    Sea,
    /// There, and bitten at step 10 from a side: degrees from ahead.
    Bitten(f32),
    /// There, out cold at step 10.
    Out,
    /// A mate out cold beside them, revived at step 20. The mate is drawn.
    Mate,
    Friend,
}

const fn sea(name: &'static str, weapon: Option<Good>, script: &'static str, from: u64, every: u64) -> Move {
    Move { name, weapon, script, from, every, set: Set::Sea }
}

const fn set(name: &'static str, script: &'static str, from: u64, every: u64, set: Set) -> Move {
    Move { name, weapon: None, script, from, every, set }
}

const MOVES: [Move; 25] = [
    sea("knife", None, "wait:30 fire:1 wait:60", 30, 2),
    sea("knife-swim", None, "up:40 up+fire:1 up:60", 40, 2),
    sea("bolt", Some(Good::BoltGun), "wait:30 fire:1 wait:60", 30, 1),
    sea("lance", Some(Good::ShockLance), "wait:30 fire:1 wait:60", 30, 3),
    sea("spear", Some(Good::RailSpear), "wait:30 fire:1 wait:60", 30, 4),
    sea("spear-swim", Some(Good::RailSpear), "up:40 up+fire:1 up:60", 40, 4),
    sea("start", None, "wait:10 up:80", 10, 3),
    sea("stop", None, "up:60 wait:80", 58, 4),
    sea("strafe", None, "wait:10 right:80", 10, 4),
    sea("rise", None, "wait:10 a:80", 10, 4),
    sea("turn", None, "up:40 up~14,0:60 up:40", 40, 6),
    sea("swap", None, "wait:20 mine:30 wait:30", 18, 3),
    set("bitten-ahead", "wait:80", 9, 3, Set::Bitten(0.0)),
    set("bitten-side", "wait:80", 9, 3, Set::Bitten(90.0)),
    set("out", "wait:140", 9, 8, Set::Out),
    set("revived", "wait:140", 18, 5, Set::Mate),
    set("reviver", "wait:140", 18, 5, Set::Friend),
    set("walk", "wait:10 up:40 wait:40", 8, 4, Set::Deck),
    set("run", "up:200", 12, 4, Set::Deck),
    set("run-back", "down:200", 12, 4, Set::Deck),
    set("run-right", "right:200", 12, 4, Set::Deck),
    set("run-slant", "up+left:200", 12, 4, Set::Deck),
    set("stand", "wait:300", 10, 18, Set::Deck),
    sea("swim", None, "up:200", 80, 4),
    sea("still", None, "wait:200", 40, 11),
];

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/moves").expect("the folder can be made");
    let asked: Vec<&Move> = MOVES.iter().filter(|m| words.is_empty() || words.iter().any(|w| w == m.name)).collect();
    assert!(!asked.is_empty(), "the moves are {:?}", MOVES.map(|m| m.name));
    let numbers: Vec<f32> = words.iter().filter_map(|word| word.parse().ok()).collect();
    let every = numbers.first().map(|every| *every as u64);
    let way = numbers.get(1).copied().unwrap_or(25.0);

    for rows in asked.chunks(ROWS) {
        let name = rows.iter().map(|m| m.name).collect::<Vec<_>>().join("+");
        let mut d = DrawList::new();
        d.clear(Color::hex(0x2a_6f_88));
        let middle = vec3((COLUMNS - 1) as f32 / 2.0 * ACROSS, 0.0, -((rows.len() - 1) as f32) / 2.0 * DOWN);
        let canvas = (COLUMNS as u32 * 160, rows.len() as u32 * 175);
        d.scene(Camera3::look(middle + vec3(0.0, 900.0, 0.0), middle).height(rows.len() as f32 * DOWN))
            .light(vec3(-0.4, 0.7, 0.9))
            .soft();
        for (row, shown) in rows.iter().enumerate() {
            film(&mut d, shown, every.unwrap_or(shown.every), way, row);
        }
        d.end_scene();
        let picture = rasterize_at(&d, &assets, canvas, Overlay::Off);
        picture.write_png(format!("out/moves/{name}.png"), 1).expect("a picture");
        println!("out/moves/{name}.png");
    }
}

/// One row: the figure at each of its steps, side by side.
fn film(d: &mut DrawList, shown: &Move, every: u64, way: f32, row: usize) {
    let start = if shown.set == Set::Deck { "deck" } else { "dive" };
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    world.life.creatures.clear();
    world.tuning.life.upkeep_every = u32::MAX;
    if let Some(weapon) = shown.weapon {
        world.crew.get_mut(1).kit.worn.wear(weapon);
    }
    if start == "dive" {
        // Up off the ground, looking level.
        let diver = world.crew.get_mut(1);
        diver.pos = vec3(diver.pos.x, diver.pos.y, -14.0);
        diver.tilt = 0.0;
    }
    let mated = matches!(shown.set, Set::Mate | Set::Friend);
    let who = if shown.set == Set::Friend { 2 } else { 1 };
    let script = Script::parse_for::<World>(shown.script).expect("a script of the game's");
    // Each figure is turned back by where its diver faced at first.
    let faced = if shown.set == Set::Friend { PI } else { 0.0 } + world.view_of(1).0;
    let mut events = Vec::new();
    for step in 0..shown.from + every * COLUMNS as u64 {
        if step >= shown.from && (step - shown.from).is_multiple_of(every) {
            let column = (step - shown.from) / every;
            let (_, turn, stance) = world.figure(who);
            let diver = world.crew.get(who);
            let gear = diver.kit.figure(0, 1);
            let turn = Turn3::about_z(way.to_radians() - faced) * turn;
            let lift = if stance.wet { 0.0 } else { -7.0 };
            let at = vec3(column as f32 * ACROSS, 0.0, -(row as f32) * DOWN + lift);
            figure::draw(d, at, turn, &gear, &stance, (1.0, 1.0), ("diver", column as u32));
        }
        // A seat comes in at the first thing its player does.
        let comes = Input { a: step == 0, ..Input::NONE };
        let second = if mated { comes } else { Input::AWAY };
        world.step_players(&[script.input_at(step), second], &mut events);
        let faced = world.view_of(1).0;
        let diver = world.crew.get_mut(1);
        match shown.set {
            Set::Bitten(side) if step == 9 => {
                diver.health -= 20;
                let at = diver.pos + facing(faced + side.to_radians(), 0.0) * 14.0;
                world.life.loose(&mut world.ids, &world.tuning.life, Kind::Lancer, at);
            }
            Set::Bitten(_) if step == 10 => world.life.creatures.clear(),
            Set::Out if step == 9 => diver.health = 0,
            Set::Mate | Set::Friend if step == 1 => {
                let at = diver.pos;
                diver.health = 0;
                let friend = world.crew.get_mut(2);
                friend.at = At::Water;
                friend.pos = at + facing(faced, 0.0) * 18.0 + vec3(0.0, 0.0, 6.0);
                friend.heading = faced + PI;
                friend.tilt = 0.0;
            }
            Set::Mate | Set::Friend if step == 19 => {
                diver.out = 0;
                diver.health = 30;
            }
            _ => {}
        }
    }
}
