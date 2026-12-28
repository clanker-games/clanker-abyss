//! Builds a base on the shelf by the rules of building and draws it from
//! outside and inside to `out/base/`: `cargo run -q --example base`.

use abyss::base::build::{self, Ghost, may_place, place};
use abyss::base::draw::{draw, draw_ghost, draw_inside};
use abyss::base::parts::Part;
use abyss::craft::deck::{DIVER_EYE, Frame};
use abyss::seabed::{self, BASE_SITE};
use abyss::water::{LIGHT, LIT, Round, SHADE};
use abyss::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/base").expect("the folder can be made");
    let tuning = Tuning::default().base;
    let (mut bases, mut ids) = (Vec::new(), Ids::new());
    let frame = Frame::new(BASE_SITE + vec3(0.0, 0.0, 48.0), 0.3);
    let mut add = |bases: &mut Vec<_>, part: Part, cell: [i8; 3], side: u8| {
        let ghost = Ghost {
            base: bases.first().map(|base: &abyss::base::Base| base.id),
            frame,
            part,
            cell,
            side,
            ok: Ok(()),
            alone: None,
        };
        let may = may_place(bases.first(), &ghost, &tuning, &|_, _| false, &|_| false);
        if let Err(why) = may {
            println!("{} at {cell:?} side {side}: {}", part.title(), why.title());
        }
        place(bases, &ghost, &mut ids, &tuning);
    };
    for (part, cell, side) in [
        (Part::Room, [0, 0, 0], 0),
        (Part::Foundation, [0, 0, -1], 0),
        (Part::Tube, [1, 0, 0], 0),
        (Part::Room, [2, 0, 0], 0),
        (Part::Tube, [0, 1, 0], 0),
        (Part::Dome, [0, 2, 0], 0),
        (Part::Shaft, [1, 1, 0], 0),
        (Part::Shaft, [1, 1, 1], 0),
        (Part::Room, [2, 1, 1], 0),
        (Part::DockPool, [-3, 0, 0], 0),
        (Part::Tube, [-1, 0, 0], 0),
        (Part::Turbine, [0, -1, 0], 0),
        (Part::Lamp, [3, 0, 0], 0),
        (Part::Hatch, [2, 0, 0], 3),
        (Part::Window, [2, 0, 0], 1),
        (Part::Window, [0, 0, 0], 3),
        (Part::Brace, [2, 1, 1], 0),
        (Part::Window, [2, 1, 1], 1),
        (Part::Locker, [0, 0, 0], 0),
        (Part::Fabricator, [0, 0, 0], 2),
        (Part::Bunk, [0, 0, 0], 3),
        (Part::Cells, [0, 0, 0], 1),
    ] {
        add(&mut bases, part, cell, side);
    }
    let base = &bases[0];
    base.check(&tuning).expect("a sound base");
    println!("rated {} at {}", base.stats(&tuning).rated, base.depth());

    let shot = |name: &str, camera: Camera3, eye: Vec3, inside: bool| {
        let mut d = DrawList::new();
        let far = Color::rgb(28, 118, 150);
        d.scene(camera)
            .light(LIGHT)
            .shadows(200.0)
            .shadow_steps(1)
            .soft()
            .tint(LIT, SHADE)
            .haze(far, 60.0, 520.0)
            .sky(Color::rgb(130, 210, 220), far);
        seabed::draw(&mut d, eye, 520.0, 60, abyss::water::Hidden::NOTHING);
        draw(&mut d, &bases, eye, 520.0, inside.then_some(base.id), 60, &[]);
        if inside {
            draw_inside(&mut d, base, eye, 60, &[], (&[], &[]));
        } else {
            let mut ghost = Ghost { base: Some(base.id), frame, part: Part::Room, cell: [2, -1, 0], side: 0, alone: None, ok: Ok(()) };
            draw_ghost(&mut d, &ghost, 0);
            ghost = Ghost { part: Part::DockPool, cell: [0, 3, 0], ok: Err(build::Why::Ground), ..ghost };
            draw_ghost(&mut d, &ghost, 0);
        }
        d.end_scene();
        abyss::water::finish(&mut d, eye, 60, if inside { Round::Windows } else { Round::Open });
        rasterize_at(&d, &assets, (640, 360), Overlay::Off)
            .write_png(format!("out/base/{name}.png"), 1)
            .expect("a picture");
    };
    for (name, from, at) in [
        ("above", vec3(210.0, -190.0, 130.0), vec3(0.0, 30.0, 0.0)),
        ("low", vec3(-190.0, -140.0, 24.0), vec3(-20.0, 20.0, 10.0)),
        ("back", vec3(-60.0, 260.0, 60.0), vec3(10.0, 20.0, 10.0)),
    ] {
        let (from, at) = (frame.to_world(from), frame.to_world(at));
        shot(name, Camera3::look(from, at), from, false);
    }
    let up = vec3(0.0, 0.0, DIVER_EYE);
    for (name, feet, look) in [
        ("room", vec3(-17.0, -6.0, 0.0), vec3(1.0, 0.35, -0.15)),
        ("dome", vec3(-16.0, 80.0, 0.0), vec3(0.8, 0.75, -0.12)),
        ("pool", vec3(-96.0, 58.0, 0.0), vec3(-0.6, -0.7, -0.3)),
        ("tube", vec3(20.0, 0.0, 0.0), vec3(1.0, 0.02, -0.1)),
        ("shaft", vec3(48.0, 34.0, 0.0), vec3(0.1, 1.0, 0.1)),
        ("upstairs", vec3(78.0, 32.0, 26.0), vec3(0.8, 0.6, -0.1)),
    ] {
        let eye = frame.to_world(feet + up);
        let camera = Camera3::look(eye, eye + frame.way_out(look) * 10.0).angle(1.15).near(0.4);
        shot(name, camera, eye, true);
    }
}
