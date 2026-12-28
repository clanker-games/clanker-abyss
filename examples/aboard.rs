//! Draws the large sub's rooms from inside, each from a diver's eyes, to
//! `out/aboard/`: `cargo run -q --example aboard`.

use std::f32::consts::PI;

use abyss::World;
use abyss::craft::deck::{DIVER_EYE, Frame};
use abyss::craft::fit::{Class, Fits, Fitting};
use abyss::craft::grampus;
use abyss::craft::interior::{HERE, Inside, Skin};
use abyss::water::{LIGHT, LIT, SHADE};
use engine::assets::Assets;
use engine::prelude::*;

const SIZE: (u32, u32) = (640, 360);

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/aboard").expect("the folder can be made");
    let deck = grampus::deck(true);
    let mut fits = Fits::bare(Class::Grampus);
    fits.slots[0] = Some(Fitting::Medbay);
    let mut water = vec![0.0; deck.rooms.len()];
    water[grampus::PUMPS] = 0.25;
    let frame = Frame::new(vec3(3480.0, 2620.0, -150.0), 0.4);
    let skin = Skin {
        wall: Color::hex(0xaa_b1_bf),
        floor: Color::hex(0x5f_67_7a),
        steel: Color::hex(0x83_8b_9c),
        dark: Color::hex(0x2c_31_40),
        trim: Color::hex(0xe3_ad_27),
        lamp: Color::hex(0xea_ff_fa),
        screen: Color::hex(0x49_e0_d0),
    };
    let inside = Inside {
        frame,
        deck: &deck,
        windows: &grampus::WINDOWS,
        whats: grampus::whats(&fits),
        water: &water,
        shut: 1 << 3,
        doors: &[],
        lids: &[],
        wheel: Vec2::ZERO,
        lit: true,
        skin,
        tag: 1,
        tick: 100,
        ways: HERE,
    };
    let (up, low) = (grampus::UPPER, grampus::LOWER);
    for (name, feet, look, down) in [
        ("helm", vec3(128.0, 6.0, up), -0.1, 0.05),
        ("command", vec3(56.0, -8.0, up), 0.25, 0.12),
        ("workshop", vec3(-12.0, -10.0, up), 0.5, 0.12),
        ("medbay", vec3(-10.0, 12.0, up), -1.2, 0.15),
        ("power", vec3(-24.0, 14.0, up), PI + 0.4, 0.1),
        ("engine", vec3(-84.0, 4.0, up), PI, 0.1),
        ("dive", vec3(68.0, -14.0, low), 0.6, 0.25),
        ("bay", vec3(54.0, -20.0, low), PI - 0.35, 0.3),
        ("hold", vec3(-36.0, -8.0, low), PI, 0.1),
        ("pumps", vec3(-104.0, 4.0, low), PI, 0.15),
    ] {
        let eye = feet + vec3(0.0, 0.0, DIVER_EYE);
        let (sin, cos) = trig::sin_cos(look);
        let at = eye + vec3(cos, sin, -down) * 10.0;
        let mut d = DrawList::new();
        d.scene(Camera3::look(frame.to_world(eye), frame.to_world(at)).angle(1.15).near(0.4))
            .light(LIGHT)
            .soft()
            .tint(LIT, SHADE)
            .haze(Color::rgb(24, 104, 136), 60.0, 460.0)
            .sky(Color::rgb(110, 190, 200), Color::rgb(24, 104, 136));
        abyss::seabed::draw(&mut d, frame.to_world(eye), 460.0, 100, abyss::water::Hidden::NOTHING);
        inside.draw(&mut d, eye);
        d.end_scene();
        abyss::water::finish(&mut d, frame.to_world(eye), 100, abyss::water::Round::Windows);
        let picture = rasterize_at(&d, &assets, SIZE, Overlay::Off);
        println!("out/aboard/{name}.png");
        picture.write_png(format!("out/aboard/{name}.png"), 1).expect("a picture");
    }
}
