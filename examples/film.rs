//! Draws a run as strips of film, to `out/film/NAME.png`: `cargo run -q --example film --
//! NAME START EVERY FROM "SCRIPT"`, one picture of what the first seat sees every EVERY
//! steps from step FROM on, sixteen at most, four a row. For a fight, which no one
//! picture shows. A START may be `squid:X,Y,Z,HEADING,TILT`, which puts the diver
//! in the water there, or the craft they steer, or `afloat+squid`, which has that creature hunt from 260 units
//! off; more than one with `+` again.

use abyss::crew::At;
use abyss::life::Kind;
use abyss::{CANVAS_SIZE, Tuning, World};
use engine::Device;
use engine::assets::Assets;
use engine::buttons::Names;
use engine::prelude::*;

/// The most pictures on a sheet, and how many a row.
const MOST: u64 = 16;
const ROW: usize = 4;

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/film").expect("the folder can be made");
    for five in words.chunks(5) {
        let [name, start, every, from, script] = five else {
            panic!("a film is a NAME, a START, EVERY, FROM and a SCRIPT");
        };
        let (every, from): (u64, u64) = (every.parse().expect("steps"), from.parse().expect("steps"));
        let (start, place) = start.split_once(':').map_or((start.as_str(), None), |(start, place)| (start, Some(place)));
        let mut parts = start.split('+');
        let mut world = World::new(1, Tuning { start: parts.next().unwrap_or("boat").into(), ..Tuning::default() });
        if let Some(place) = place {
            let n: Vec<f32> = place.split(',').map(|n| n.parse().expect("a number")).collect();
            let (at, helm) = (vec3(n[0], n[1], n[2]), world.crew.get(1).helm());
            if let Some(craft) = helm.and_then(|id| world.crafts.get_mut(id)) {
                (craft.pos, craft.heading) = (at, n[3]);
            } else {
                let diver = world.crew.get_mut(1);
                (diver.at, diver.pos, diver.heading, diver.tilt) = (At::Water, at, n[3], n[4]);
            }
        }
        for (n, name) in parts.enumerate() {
            let kind = Kind::ALL.into_iter().find(|kind| kind.tag() == name).unwrap_or_else(|| panic!("{name} is no creature"));
            let craft = world.crew.get(1).aboard().and_then(|id| world.crafts.get(id));
            let (at, heading) = craft.map_or((world.body(1), world.crew.get(1).heading), |craft| (craft.pos, craft.heading));
            let way = Vec2::from_angle(heading + 0.35 - 0.4 * n as f32) * 260.0;
            world.life.loose(&mut world.ids, &world.tuning.life, kind, (at.ground() + way).at_height(at.z.min(-40.0)));
        }
        for craft in &world.crafts.list {
            println!("{:?} at {:?}, heading {}", craft.kind, craft.pos, craft.heading);
        }
        let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{name}: {error}"));
        let run = Run::from_state(world, 0, script);
        let mut runner = run.runner();
        let mut taken = 0;
        while runner.frame() <= from + every * (MOST - 1) {
            let frame = runner.frame();
            if frame >= from && (frame - from).is_multiple_of(every) {
                let mut d = DrawList::new();
                runner.state().draw_seat(0, &mut d);
                d.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
                let picture = rasterize_at(&d, &assets, CANVAS_SIZE, Overlay::Off);
                picture.write_png(format!("out/film/{name}-{taken:02}.png"), 1).expect("a picture");
                taken += 1;
            }
            runner.step();
            if let Err(problem) = check_runner(&runner) {
                println!("{name}: frame {}: {problem}", runner.frame());
                break;
            }
        }
        println!("out/film/{name}-*.png: {taken}, for scripts/sheet.py, {ROW} a row");
    }
}
