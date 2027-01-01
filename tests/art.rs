//! The figures put together by code: every part they name is in the assets,
//! and a diver is as tall as the game takes one to be.

use abyss::World;
use abyss::beasts::{self, Beast, FISH, Motion};
use abyss::figure::{self, Gear, PAINTS, Pose, Stance, Tool};
use engine::assets::Assets;
use engine::prelude::*;

const TOOLS: [Tool; 12] = [
    Tool::Cutter,
    Tool::Knife,
    Tool::Scanner,
    Tool::Welder,
    Tool::Torch,
    Tool::Builder,
    Tool::Speargun,
    Tool::BoltGun,
    Tool::ShockLance,
    Tool::RailSpear,
    Tool::Flare,
    Tool::Scooter,
];

fn assets() -> &'static Assets {
    Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"))
}

fn scene(fill: impl FnOnce(&mut DrawList)) -> DrawList {
    let mut d = DrawList::new();
    d.scene(Camera3::look(vec3(0.0, 90.0, 20.0), vec3(0.0, 0.0, 5.0)));
    fill(&mut d);
    d.end_scene();
    d
}

/// The lowest and the highest corner of all a scene's solids.
fn heights(d: &DrawList) -> (f32, f32) {
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for command in d.commands() {
        let Op::Solid {
            name,
            pos,
            scale,
            orient,
            ..
        } = &command.op
        else {
            continue;
        };
        let turn = orient.unwrap_or(Turn3::NONE);
        for corner in assets().mesh(name).expect("a known solid").corners() {
            let place = turn.apply(vec3(corner.x, corner.y, corner.height) * *scale) + *pos;
            low = low.min(place.z);
            high = high.max(place.z);
        }
    }
    (low, high)
}

#[test]
fn every_part_of_every_figure_is_in_the_assets() {
    let list = scene(|d| {
        for suit in 0..5 {
            for (k, pose) in Pose::ALL.into_iter().enumerate() {
                for (n, tool) in TOOLS.into_iter().enumerate() {
                    let gear = Gear {
                        suit,
                        tank: suit,
                        fins: k % 3,
                        lamp: k % 3,
                        rig: [(k % 3) as u8, (n % 3) as u8, (k % 3) as u8, (n % 3) as u8],
                        paint: n,
                        skin: k % 4,
                    };
                    let stance = Stance::new(pose, (k * 40) as u32).holding(tool);
                    let at = vec3(0.0, 0.0, 0.0);
                    figure::draw(d, at, Turn3::NONE, &gear, &stance, (1.0, 1.0), ("diver", 0));
                    assert!(figure::tool_tip(at, Turn3::NONE, &stance).is_some());
                }
            }
        }
        for beast in Beast::ALL {
            let motion = Motion {
                beat: 70,
                bite: 1.0,
                bend: 0.5,
                seen: None,
                arms: None,
                ..Motion::default()
            };
            beasts::draw(
                d,
                beast,
                vec3(0.0, 0.0, 0.0),
                Turn3::NONE,
                1.0,
                &motion,
                ("beast", 0),
            );
        }
        for fish in FISH.into_iter().chain(["shark_sail", "great_sail"]) {
            d.solid(fish, vec3(0.0, 0.0, 0.0));
        }
    });
    list.check_names(assets())
        .unwrap_or_else(|problem| panic!("{problem}"));
    list.check_scenes()
        .unwrap_or_else(|problem| panic!("{problem}"));
}

#[test]
fn a_solid_in_paints_comes_in_every_paint() {
    for name in ["boat_paint", "diver_band", "sub_paint"] {
        for paint in 0..PAINTS.len() {
            let solid = format!("{name}_{paint}");
            assert!(assets().mesh(&solid).is_some(), "no {solid}");
        }
        assert!(assets().mesh(&format!("{name}_{}", PAINTS.len())).is_none());
    }
}

#[test]
fn a_diver_stands_14_tall_with_their_feet_on_the_ground() {
    for suit in 0..5 {
        let gear = Gear {
            suit,
            ..Gear::default()
        };
        let list = scene(|d| {
            let stance = Stance::new(Pose::Stand, 0);
            figure::draw(
                d,
                vec3(0.0, 0.0, 0.0),
                Turn3::NONE,
                &gear,
                &stance,
                (1.0, 1.0),
                ("diver", 0),
            );
        });
        let (low, high) = heights(&list);
        assert!(low.abs() < 0.7, "suit {suit}: feet at {low}");
        assert!((13.0..=16.5).contains(&high), "suit {suit}: {high} tall");
    }
}

#[test]
fn a_held_tool_points_where_it_is_aimed() {
    let mut stance = Stance::new(Pose::Tread, 0).holding(Tool::Cutter);
    let tip = figure::tool_tip(vec3(0.0, 0.0, 0.0), Turn3::NONE, &stance).expect("a tool");
    assert!(tip.x > 7.0 && tip.z.abs() < 6.0, "level: {tip:?}");
    stance.aim = 0.8;
    let down = figure::tool_tip(vec3(0.0, 0.0, 0.0), Turn3::NONE, &stance).expect("a tool");
    assert!(down.z < tip.z - 3.0, "aimed down: {down:?} from {tip:?}");
}

/// docs/sounds.md has a row for every sound there is, and names none there is not.
#[test]
fn the_sounds_are_listed() {
    let sounds = std::fs::read_to_string("assets/sounds.toml").expect("the sounds");
    let there: std::collections::BTreeSet<&str> = sounds
        .lines()
        .filter(|line| !line.starts_with(['#', '[']) || line.starts_with('[') && !line.starts_with("[["))
        .filter_map(|line| match line.strip_prefix('[') {
            Some(rest) => rest.split(']').next(),
            None => line.split_once(" = {").map(|(name, _)| name),
        })
        .chain(World::ASSETS.iter().filter_map(|file| file.name.strip_suffix(".wav")))
        .collect();
    let list = std::fs::read_to_string("docs/sounds.md").expect("the list");
    let listed: std::collections::BTreeSet<&str> = list
        .lines()
        .filter(|line| line.starts_with("| `"))
        .filter_map(|line| line.split('|').nth(1))
        .flat_map(|cell| cell.split('`').skip(1).step_by(2))
        .collect();
    assert_eq!(there, listed);
}

/// Each recording has its line in CREDITS.txt, which ships with the game, and
/// goes round without a click: its last sample is no farther from its first
/// than one is from the next.
#[test]
fn recordings_are_credited_and_go_round() {
    let credits = std::fs::read_to_string("CREDITS.txt").expect("the credits");
    let mut found = 0;
    for file in World::ASSETS {
        let Some(name) = file.name.strip_suffix(".wav") else { continue };
        found += 1;
        assert!(credits.contains(&format!("assets/{name}.wav: ")), "{name} has no credit");
        let sound = assets().sound(name).unwrap_or_else(|| panic!("no sound {name}")).sound();
        let steepest = sound.samples.windows(2).map(|two| (two[1] - two[0]).abs()).fold(0.0, f32::max);
        let seam = sound.samples[0] - sound.samples[sound.samples.len() - 1];
        assert!(seam.abs() <= steepest, "{name} clicks as it comes round");
    }
    assert_eq!(found, 4);
}

/// How many times a second a sound ticks: 3 ms of its part over 1.2 kHz that
/// stand 10 dB over what is round them.
fn ticks(name: &str) -> f32 {
    let sound = assets().sound(name).unwrap_or_else(|| panic!("no sound {name}")).sound();
    // Two low-passes at 1.2 kHz for 44,100 samples a second, each taken away.
    let keep = 1.0 - 7540.0 / (sound.rate as f32 + 7540.0);
    let (mut low, mut lower) = (0.0, 0.0);
    let high: Vec<f32> = (sound.samples.iter())
        .map(|&x| {
            low = keep * low + (1.0 - keep) * x;
            lower = keep * lower + (1.0 - keep) * (x - low);
            x - low - lower
        })
        .collect();
    let power: Vec<f32> = high
        .chunks_exact(sound.rate as usize * 3 / 1000)
        .map(|part| part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32)
        .collect();
    let ticks = (1..power.len())
        .filter(|&i| {
            let mut near = power[i.saturating_sub(10)..(i + 10).min(power.len())].to_vec();
            near.sort_by(f32::total_cmp);
            power[i] > 1e-6 && power[i] > 9.0 * near[near.len() / 2] && power[i] > 4.0 * power[i - 1]
        })
        .count();
    ticks as f32 / sound.seconds()
}

/// What is heard all the time in the water or on deck does not tick: the owner
/// called nine ticks a second over the reef annoying.
#[test]
fn the_water_does_not_tick() {
    for name in ["shallows", "deep", "trench", "waves", "laps", "base_hum"] {
        let ticks = ticks(name);
        assert!(ticks < 1.0, "{name} ticks {ticks} times a second");
    }
}

/// What goes on and on has no grains to tell apart: the owner heard them as a
/// tapping, a rattle and a crackle.
#[test]
fn what_hums_does_not_rattle() {
    for name in ["shallows", "boat_engine", "sub_motor", "cutter", "base_hum", "flare"] {
        let sound = assets().sound(name).unwrap_or_else(|| panic!("no sound {name}"));
        let grains = sound.layer_shares().iter().any(|(kind, _)| *kind == "grains");
        assert!(!grains, "{name} has grains");
    }
}

/// Grains with `pace` go from their first pitch and level to their last, which
/// in a sound that goes round is a climb and a drop every time it does.
#[test]
fn what_goes_round_does_not_climb() {
    let sounds = std::fs::read_to_string("assets/sounds.toml").expect("the sounds");
    let mut paced = 0;
    for layer in sounds.replace('\r', "").split("\n\n").filter(|part| part.contains("\npace = ")) {
        paced += 1;
        for field in ["hz", "pace", "each"] {
            let start = format!("{field} = [");
            let pair = layer.lines().find_map(|line| line.strip_prefix(&start)).expect("a pair");
            let (from, to) = pair.trim_end_matches(']').split_once(", ").expect("two numbers");
            assert_eq!(from, to, "{field} moves in {layer}");
        }
    }
    assert!(paced > 0, "no layer has `pace`");
}

/// The swells and the laps keep their pitch: noise that slides up as it swells
/// was heard as wind.
#[test]
fn the_sea_is_no_wind() {
    let sounds = std::fs::read_to_string("assets/sounds.toml").expect("the sounds");
    let sounds = sounds.replace('\r', "");
    for name in ["waves", "laps", "shallows"] {
        let start = format!("[[{name}.layer]]\nkind = \"noise\"");
        for layer in sounds.split("\n\n").filter(|part| part.starts_with(&start)) {
            let Some(pair) = layer.lines().find_map(|line| line.strip_prefix("hz = [")) else { continue };
            let (from, to) = pair.trim_end_matches(']').split_once(", ").expect("two numbers");
            let (from, to): (f32, f32) = (from.parse().expect("a pitch"), to.parse().expect("a pitch"));
            assert!(to <= from, "{name} slides up: {layer}");
        }
    }
}

/// The solids of a mesh file's text, each as its faces: three places and a color.
fn faces_of(text: &str) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut solids = std::collections::BTreeMap::new();
    let mut corners = std::collections::BTreeMap::new();
    let mut name = String::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["solid", solid] => {
                name = (*solid).to_string();
                corners.clear();
                solids.insert(name.clone(), Vec::new());
            }
            ["corner", corner, place @ ..] => {
                corners.insert((*corner).to_string(), place.join(" "));
            }
            ["triangle", a, b, c, look @ ..] => {
                let face = [a, b, c].map(|corner| corners[*corner].clone()).join(", ");
                let faces: &mut Vec<String> = solids.get_mut(&name).expect("a triangle is in a solid");
                faces.push(format!("{face}: {}", look.join(" ")));
            }
            _ => {}
        }
    }
    solids
}

/// The pieces of every solid that is cut are its own faces, each once: when
/// this fails, run `python scripts/pieces.py`.
#[test]
fn the_pieces_are_the_solids_they_are_cut_from() {
    let read = |file: &str| {
        let path = format!("assets/{file}.mesh");
        faces_of(&std::fs::read_to_string(path).expect("a mesh file"))
    };
    let mut whole = std::collections::BTreeMap::new();
    for file in ["boat", "marlin", "jetski", "walker", "models", "diver", "vessels", "base", "reef", "giants", "atoll", "rig"] {
        whole.extend(read(file));
    }
    let pieces = read("pieces");
    assert!(abyss::pieces::PIECES.is_sorted_by_key(|(name, _)| *name));
    for (name, names) in abyss::pieces::PIECES {
        let mut cut: Vec<&String> = names.iter().flat_map(|piece| &pieces[*piece]).collect();
        let mut own: Vec<&String> = whole[*name].iter().collect();
        cut.sort();
        own.sort();
        assert_eq!(cut, own, "{name}: run python scripts/pieces.py");
    }
}

/// What hangs in the large sub's rooms is in the assets, lies on its wall and
/// clear of the next thing, and no room but the helm is bare.
#[test]
fn rooms_are_dressed() {
    use abyss::craft::deck::Stand;
    use abyss::craft::interior::{Side, What};
    use abyss::craft::{dress, grampus};

    let deck = grampus::deck(true);
    for (index, room) in deck.rooms.iter().enumerate() {
        let inside = |(stand, _): &(&Stand, &What)| stand.room == index;
        let whats: Vec<What> = (deck.stands.iter().zip(&grampus::WHATS)).filter(inside).map(|(_, what)| *what).collect();
        let hung = dress::hang(room, &whats, &deck, index, |_| Vec::new());
        assert!(hung.len() >= 4, "{} has {} things", room.title, hung.len());
        for thing in &hung {
            for name in [thing.solid.0, thing.solid.1] {
                assert!(assets().mesh(name).is_some(), "no solid {name}");
            }
            let run = if matches!(thing.side, Side::Fore | Side::Aft) { room.y } else { room.x };
            assert!(thing.along > run.0 + 1.0 && thing.along < run.1 - 1.0, "{}", room.title);
        }
        for pair in hung.windows(2).filter(|pair| pair[0].side == pair[1].side) {
            assert!(pair[1].along - pair[0].along >= 4.0, "{}: {} on {}", room.title, pair[1].solid.0, pair[0].solid.0);
        }
    }
}

/// A plainer solid for far off is there, and is plainer.
#[test]
fn far_solids_are_plainer() {
    assert!(abyss::pieces::FAR.is_sorted_by_key(|(name, _)| *name));
    let mut whole = faces_of(&std::fs::read_to_string("assets/reef.mesh").expect("a mesh file"));
    whole.extend(faces_of(&std::fs::read_to_string("assets/atoll.mesh").expect("a mesh file")));
    let far = faces_of(&std::fs::read_to_string("assets/far.mesh").expect("a mesh file"));
    // Kelp has a twin made by hand, by it.
    let far: std::collections::BTreeMap<_, _> = far.into_iter().chain(whole.clone()).collect();
    for (name, plain) in abyss::pieces::FAR {
        assert!(far[*plain].len() * 3 < whole[*name].len() * 2, "{plain} has {} faces", far[*plain].len());
        assert_eq!(abyss::pieces::far(name), *plain);
    }
    assert_eq!(abyss::pieces::far("boat_hull"), "boat_hull");
}
