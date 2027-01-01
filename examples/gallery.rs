//! Draws the game's solids to `out/gallery/NAME.png`, read from the assets
//! folder as it stands, so a change to a mesh script shows with no build:
//!
//! `cargo run -q --release --example gallery -- OUT CELL...`
//!
//! A CELL is a solid's name, a start of names with `*` for a cell each, or
//! several joined by `+` in one cell, each moved by an `@X,Y,Z` after it. With
//! no cells it draws every solid but the seabed's. Before the cells:
//!
//! - `--turn DEGREES` turns each thing, 30 unless said, and `--tilt DEGREES`
//!   is how far above level the eye is, 28 unless said.
//! - `--water DEPTH` draws the first cell alone, at its own size, on sand in
//!   the game's light and water at that depth, from `--back UNITS` away.
//! - `--figures PHASE` draws a diver in each suit and pose instead of cells.
//! - `--beasts PHASE` draws every creature put together, at one phase.
//! - `--stroke NAME LONG` draws one creature, so long, at the eight places of
//!   its stroke, and in a last row at four of them bent to the right; NAME is as in `beasts::Beast`.
//! - `--squid PHASE` draws the giant squid at six things it does: swimming, flaring,
//!   reaching, and holding a diver, a small sub and the large one.
//! - `--true` draws every cell at one scale, to compare sizes.

use std::path::Path;

use abyss::water::{LIGHT, LIT, SHADE};
use engine::assets::Assets;
use engine::prelude::*;

const SIZE: (u32, u32) = (1280, 800);
const CELL: f32 = 100.0;

struct Part {
    name: &'static str,
    at: Vec3,
}

fn fail(problem: impl std::fmt::Display) -> ! {
    eprintln!("{problem}");
    std::process::exit(1);
}

/// The palette and every mesh of the folder.
fn load() -> Assets {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut files = Vec::new();
    let entries = std::fs::read_dir(&folder).unwrap_or_else(|error| fail(error));
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "palette.txt" || (name.ends_with(".mesh") && name != "caves.mesh") {
            let bytes = std::fs::read(entry.path()).unwrap_or_else(|error| fail(error));
            files.push((name, bytes));
        }
    }
    files.sort_by_key(|(name, _)| (name != "palette.txt", name.clone()));
    let files: Vec<AssetFile<'_>> = (files.iter())
        .map(|(name, bytes)| AssetFile { name, bytes })
        .collect();
    Assets::load(&files).unwrap_or_else(|errors| fail(errors))
}

fn cells(words: &[String], assets: &Assets) -> Vec<(String, Vec<Part>)> {
    let mut out = Vec::new();
    let part = |word: &str| {
        let (name, at) = word.split_once('@').unwrap_or((word, "0,0,0"));
        let at: Vec<f32> = at.split(',').filter_map(|v| v.parse().ok()).collect();
        if assets.mesh(name).is_none() || at.len() != 3 {
            fail(format!("no solid {word}"));
        }
        Part {
            name: Box::leak(name.to_string().into_boxed_str()),
            at: vec3(at[0], at[1], at[2]),
        }
    };
    for word in words {
        if let Some(start) = word.strip_suffix('*') {
            for mesh in assets
                .meshes()
                .filter(|mesh| mesh.name().starts_with(start))
            {
                out.push((mesh.name().to_string(), vec![part(mesh.name())]));
            }
        } else {
            let label = word.split(['+', '@']).next().unwrap_or(word).to_string();
            out.push((label, word.split('+').map(part).collect()));
        }
    }
    out
}

/// The box round a cell's parts: its low and its high corner.
fn bounds(parts: &[Part], assets: &Assets) -> (Vec3, Vec3) {
    let (mut low, mut high) = (vec3(1e9, 1e9, 1e9), vec3(-1e9, -1e9, -1e9));
    for part in parts {
        let (a, b) = assets.mesh(part.name).expect("a known solid").bounds();
        low = vec3(
            low.x.min(a[0] + part.at.x),
            low.y.min(a[1] + part.at.y),
            low.z.min(a[2] + part.at.z),
        );
        high = vec3(
            high.x.max(b[0] + part.at.x),
            high.y.max(b[1] + part.at.y),
            high.z.max(b[2] + part.at.z),
        );
    }
    (low, high)
}

fn main() {
    let assets = load();
    let (mut turn, mut tilt, mut water, mut back) = (30.0_f32, 28.0_f32, None, 0.0_f32);
    let (mut words, mut one_scale, mut fitted) = (Vec::new(), false, false);
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "gallery".to_string());
    while let Some(word) = args.next() {
        let mut number = || -> f32 {
            let value = args.next().and_then(|v| v.parse().ok());
            value.unwrap_or_else(|| fail(format!("{word} takes a number")))
        };
        match word.as_str() {
            "--turn" => turn = number(),
            "--tilt" => tilt = number(),
            "--water" => water = Some(number()),
            "--back" => back = number(),
            // With things from a suit bay on, before `--figures`.
            "--fitted" => fitted = true,
            "--figures" => {
                let phase = number() as u32;
                return figures(&assets, &out, phase, turn, tilt, fitted);
            }
            "--beasts" => {
                let phase = number() as u32;
                return creatures(&assets, &out, phase, turn, tilt);
            }
            "--squid" => {
                let phase = number() as u32;
                return squid(&assets, &out, phase, turn, tilt);
            }
            "--stroke" => {
                let name = args.next().unwrap_or_default();
                let long = args.next().and_then(|v| v.parse().ok()).unwrap_or(40.0);
                return stroke(&assets, &out, &name, long, turn, tilt);
            }
            "--true" => one_scale = true,
            _ => words.push(word),
        }
    }
    if words.is_empty() {
        words.push("*".to_string());
    }
    let cells = cells(&words, &assets);
    let turned = Turn3::about_z(turn.to_radians());
    let (up, level) = trig::sin_cos(tilt.to_radians());
    let mut d = DrawList::new();

    if let Some(depth) = water {
        let (_, parts) = &cells[0];
        let (low, high) = bounds(parts, &assets);
        let size = (high - low).length();
        let middle = vec3(0.0, 0.0, (low.z + high.z) / 2.0);
        let away = if back > 0.0 { back } else { size * 1.25 };
        let look = abyss::water::look(abyss::seabed::START_BOAT + vec3(0.0, 0.0, -depth), 0, &abyss::Tuning::default().water);
        let eye = middle + vec3(0.0, level * away, up * away);
        d.scene(Camera3::look(eye, middle).angle(1.0))
            .light(LIGHT)
            .soft()
            .tint(LIT, SHADE)
            .shadows(size * 1.5)
            .shadow_steps(1)
            .haze(look.far, look.from, look.full)
            .sky(look.up, look.far);
        d.block(
            vec3(0.0, 0.0, low.z - 1.0),
            vec3(2400.0, 2400.0, 2.0),
            Color::hex(0xb5_a0_70),
        );
        for part in parts {
            d.solid(part.name, turned.apply(part.at)).orient(turned);
        }
        d.end_scene();
    } else {
        let count = cells.len() as f32;
        let columns = (count * SIZE.0 as f32 / SIZE.1 as f32)
            .sqrt()
            .ceil()
            .min(count);
        let rows = (count / columns).ceil();
        let step = vec2(CELL, CELL);
        let high = (rows * step.y).max(columns * step.x * SIZE.1 as f32 / SIZE.0 as f32);
        let middle = vec3(
            (columns - 1.0) * step.x / 2.0,
            0.0,
            -(rows - 1.0) * step.y / 2.0,
        );
        let camera = Camera3::look(middle + vec3(0.0, 4000.0, 0.0), middle).height(high);
        let sizes: Vec<f32> = (cells.iter())
            .map(|(_, parts)| {
                let (low, high) = bounds(parts, &assets);
                (high - low).length()
            })
            .collect();
        let largest = sizes.iter().copied().fold(1.0, f32::max);
        d.clear(Color::hex(0x2a_6f_88));
        // The eye is level, so each thing is tipped toward it instead, and the
        // light with it.
        let tipped = Turn3::about(vec3(1.0, 0.0, 0.0), -tilt.to_radians());
        let lit = tipped.apply(LIGHT);
        d.scene(camera).light(lit).soft().tint(LIT, SHADE);
        let mut names = Vec::new();
        for (k, (label, parts)) in cells.iter().enumerate() {
            let place = vec3(
                (k as f32 % columns) * step.x,
                0.0,
                -(k as f32 / columns).floor() * step.y,
            );
            let (low, high) = bounds(parts, &assets);
            let size = if one_scale { largest } else { sizes[k] };
            let scale = CELL * 0.86 / size;
            let center = (low + high) * 0.5;
            let turn = tipped * turned;
            for part in parts {
                d.solid(part.name, place + turn.apply((part.at - center) * scale))
                    .orient(turn)
                    .scale(scale);
            }
            let wide = high - low;
            names.push((
                place + vec3(-CELL * 0.46, 0.0, -CELL * 0.42),
                format!("{label} {:.0}x{:.0}x{:.0}", wide.x, wide.y, wide.z),
            ));
        }
        d.end_scene();
        for (place, name) in names {
            if let Some(at) = camera.project(place, SIZE) {
                d.text(at, name, Color::WHITE);
            }
        }
    }

    finish(&d, &assets, &out);
}

/// A diver in each suit, a row, and each pose, a column.
fn figures(assets: &Assets, out: &str, phase: u32, turn: f32, tilt: f32, fitted: bool) {
    use abyss::figure::{Gear, Pose, Stance, Tool};
    let poses = [
        (Pose::Swim, None),
        (Pose::Swim, Some(Tool::Cutter)),
        (Pose::Swim, Some(Tool::Scooter)),
        (Pose::Tread, None),
        (Pose::Tread, Some(Tool::Speargun)),
        (Pose::Stand, None),
        (Pose::Walk, Some(Tool::Torch)),
        (Pose::Walk, None),
        (Pose::Helm, None),
        (Pose::Climb, None),
        (Pose::Limp, None),
        (Pose::Leap, None),
        (Pose::Haul, None),
        (Pose::Ride, None),
    ];
    let mut d = DrawList::new();
    let middle = vec3(6.0 * 22.0, 0.0, -2.0 * 25.0);
    d.clear(Color::hex(0x2a_6f_88));
    let tipped = Turn3::about(vec3(1.0, 0.0, 0.0), -tilt.to_radians());
    d.scene(Camera3::look(middle + vec3(0.0, 900.0, 0.0), middle).height(160.0))
        .light(tipped.apply(LIGHT))
        .soft()
        .tint(LIT, SHADE);
    for suit in 0..5 {
        for (column, &(pose, tool)) in poses.iter().enumerate() {
            let gear = Gear {
                suit,
                tank: suit,
                fins: suit.min(2),
                lamp: suit.min(2),
                rig: if fitted { [1 + (column % 2) as u8, 1 + (suit % 2) as u8, 1 + (column % 2) as u8, 1 + (suit % 2) as u8] } else { [0; 4] },
                paint: (suit + column) % 8,
                skin: column % 4,
            };
            let stance = Stance::new(pose, phase);
            let stance = tool.map_or(stance, |tool| stance.holding(tool));
            let lift = if pose.wet() { 0.0 } else { -7.0 };
            let turn = tipped * Turn3::about_z(turn.to_radians());
            let at = vec3(column as f32 * 22.0, 0.0, -(suit as f32) * 25.0);
            let at = at + turn.apply(vec3(0.0, 0.0, lift));
            abyss::figure::draw(&mut d, at, turn, &gear, &stance, (1.0, 1.0), ("diver", 0));
        }
    }
    d.end_scene();
    finish(&d, assets, out);
}

/// Every creature, sized to its cell.
fn creatures(assets: &Assets, out: &str, phase: u32, turn: f32, tilt: f32) {
    use abyss::beasts::{self, Beast, Motion};
    let list = [
        (Beast::Snapper, 24.0, 4.0),
        (Beast::Lancer, 52.0, 0.0),
        (Beast::Maw, 62.0, 8.0),
        (Beast::Coiler, 58.0, 22.0),
        (Beast::Clamper, 28.0, 0.0),
        (Beast::Emberwing, 60.0, 4.0),
        (Beast::Warden, 280.0, 60.0),
        (Beast::Jelly, 20.0, 0.0),
        (Beast::JellyGlow, 20.0, 0.0),
        (Beast::Drifter, 30.0, 0.0),
        (Beast::Skate, 44.0, 6.0),
        (Beast::Cinder, 38.0, 0.0),
        (Beast::Turtle, 40.0, 0.0),
        (Beast::WhaleShark, 176.0, 22.0),
        (Beast::Shark, 46.0, 0.0),
        (Beast::GreatShark, 104.0, 0.0),
        (Beast::Squid, 230.0, 0.0),
    ];
    let mut d = DrawList::new();
    let middle = vec3(250.0, 0.0, -100.0);
    d.clear(Color::hex(0x2a_6f_88));
    let tipped = Turn3::about(vec3(1.0, 0.0, 0.0), -tilt.to_radians());
    d.scene(Camera3::look(middle + vec3(0.0, 4000.0, 0.0), middle).height(375.0))
        .light(tipped.apply(LIGHT))
        .soft()
        .tint(LIT, SHADE);
    for (k, &(beast, long, back)) in list.iter().enumerate() {
        let at = vec3((k % 6) as f32 * 100.0, 0.0, -((k / 6) as f32) * 100.0);
        let size = 92.0 / long;
        let turn = tipped * Turn3::about_z(turn.to_radians());
        let motion = Motion {
            beat: phase,
            bite: (phase % 256) as f32 / 256.0,
            bend: 0.0,
            seen: None,
            arms: None,
            ..Motion::default()
        };
        let at = at + turn.apply(vec3(back * size, 0.0, 0.0));
        beasts::draw(&mut d, beast, at, turn, size, &motion, ("beast", k as u32));
    }
    d.end_scene();
    finish(&d, assets, out);
}

/// The giant squid at what it does with its arms.
fn squid(assets: &Assets, out: &str, phase: u32, turn: f32, tilt: f32) {
    use abyss::beasts::{self, Beast, Motion};
    use abyss::squid::Arms;
    let held = |wide: f32, off: f32, axis: Vec3| Arms { share: 1.0, reach: 1.0, flash: 1.0, at: vec3(off, 0.0, 0.0), axis, wide, ..Arms::default() };
    let along = vec3(0.0, 1.0, 0.0);
    let list = [
        Arms::default(),
        Arms { flare: 1.0, flash: 1.0, ..Arms::default() },
        Arms { flare: 0.2, reach: 1.0, flash: 1.0, at: vec3(190.0, 20.0, 10.0), wide: 4.0, ..Arms::default() },
        held(3.0, 27.0, vec3(0.0, 0.0, 1.0)),
        held(11.0, 36.0, along),
        held(36.0, 61.0, along),
    ];
    let mut d = DrawList::new();
    let middle = vec3(260.0, 0.0, -110.0);
    d.clear(Color::hex(0x2a_6f_88));
    let tipped = Turn3::about(vec3(1.0, 0.0, 0.0), -tilt.to_radians());
    d.scene(Camera3::look(middle + vec3(0.0, 6000.0, 0.0), middle).height(470.0)).light(tipped.apply(LIGHT)).soft().tint(LIT, SHADE);
    for (k, arms) in list.into_iter().enumerate() {
        let at = vec3((k % 3) as f32 * 260.0, 0.0, -((k / 3) as f32) * 230.0);
        let turn = tipped * Turn3::about_z(turn.to_radians());
        let motion = Motion { beat: phase, bite: arms.flare, bend: 0.0, seen: None, arms: Some(arms), ..Motion::default() };
        beasts::draw(&mut d, Beast::Squid, at, turn, 1.0, &motion, ("beast", k as u32));
        if arms.share > 0.0 {
            let long = if arms.wide > 30.0 { 200.0 } else { arms.wide * 3.0 };
            let (a, b) = if arms.axis.z > 0.5 { (arms.wide, 14.0) } else { (arms.wide * 1.4, arms.wide * 1.4) };
            let size = if arms.axis.z > 0.5 { vec3(a * 1.4, a * 1.4, b) } else { vec3(a, long, b) };
            d.block(at + turn.apply(arms.at), size, Color::hex(0xe3_ad_27)).orient(turn);
        }
    }
    d.end_scene();
    finish(&d, assets, out);
}

/// One creature at places of its stroke, one beside another.
fn stroke(assets: &Assets, out: &str, name: &str, long: f32, turn: f32, tilt: f32) {
    use abyss::beasts::{self, Beast, Motion};
    let known = Beast::ALL.into_iter().find(|beast| format!("{beast:?}").eq_ignore_ascii_case(name));
    let beast = known.unwrap_or_else(|| fail(format!("no creature {name}")));
    let mut d = DrawList::new();
    let middle = vec3(150.0, 0.0, -100.0);
    d.clear(Color::hex(0x2a_6f_88));
    let tipped = Turn3::about(vec3(1.0, 0.0, 0.0), -tilt.to_radians());
    d.scene(Camera3::look(middle + vec3(0.0, 4000.0, 0.0), middle).height(270.0))
        .light(tipped.apply(LIGHT))
        .soft()
        .tint(LIT, SHADE);
    for k in 0..12_u32 {
        let at = vec3((k % 4) as f32 * 100.0, 0.0, -((k / 4) as f32) * 90.0);
        let bend = if k < 8 { 0.0 } else { 1.0 };
        let motion = Motion { beat: k * 32, bite: 0.0, bend, seen: None, arms: None, ..Motion::default() };
        let turn = tipped * Turn3::about_z(turn.to_radians()) * Turn3::about(vec3(1.0, 0.0, 0.0), bend * -0.3);
        beasts::draw(&mut d, beast, at, turn, 92.0 / long, &motion, ("beast", k));
    }
    d.end_scene();
    finish(&d, assets, out);
}

fn finish(d: &DrawList, assets: &Assets, out: &str) {
    let frame = rasterize_at(d, assets, SIZE, Overlay::Off);
    std::fs::create_dir_all("out/gallery").unwrap_or_else(|error| fail(error));
    let path = format!("out/gallery/{out}.png");
    (frame.write_png(&path, 1)).unwrap_or_else(|error| fail(error));
    println!("{path}");
}
