//! Plays a script and draws its last frame, without the engine's tools, whose
//! first build is long: `cargo run -q --example shot -- START OUT "SCRIPT"`,
//! and `SCRIPT` again for each frame more, each going on from the last, into
//! `OUT_1.png`, `OUT_2.png` and on.

use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::Device;
use engine::buttons::Names;
use engine::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [start, out, scripts @ ..] = args.as_slice() else {
        return Err("START OUT SCRIPT...".into());
    };
    let assets = Assets::load(World::ASSETS).map_err(|errors| errors.to_string())?;
    let tuning = Tuning {
        start: start.clone(),
        ..Tuning::default()
    };
    let mut world = World::new(1, tuning);
    for (at, script) in scripts.iter().enumerate() {
        let run = Run::from_state(world, 0, Script::parse_for::<World>(script)?);
        let mut runner = run.runner();
        while runner.frame() < run.end() {
            runner.step();
        }
        world = runner.state().clone();
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
        let path = format!("{out}_{}.png", at + 1);
        abyss::hud::name_buttons(&mut list, Device::Keyboard);
        rasterize_at(&list, &assets, World::CANVAS_SIZE, Overlay::Off).write_png(std::path::Path::new(&path), 1)?;
        println!("{path}: {} events, frame {}", runner.events().len(), world.tick);
    }
    Ok(())
}
