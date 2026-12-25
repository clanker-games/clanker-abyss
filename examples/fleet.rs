//! Draws the crafts from outside to `out/fleet/`, in clear light and in the
//! water's: `cargo run -q --example fleet`.

use abyss::World;
use abyss::craft::fit::{Class, Fits};
use abyss::craft::look::{Look, Paint};
use abyss::craft::outside;
use abyss::water::{LIGHT, LIT, SHADE};
use engine::assets::Assets;
use engine::prelude::*;

fn shot(assets: &Assets, name: &str, camera: Camera3, murk: bool, draw: impl Fn(&mut DrawList)) {
    let mut d = DrawList::new();
    d.clear(Color::hex(0x1c_5f_7a));
    let scene = d.scene(camera).light(LIGHT).shadows(260.0).shadow_steps(1).soft().tint(LIT, SHADE);
    if murk {
        let far = Color::rgb(20, 92, 122);
        scene.haze(far, 60.0, 560.0).sky(Color::rgb(100, 180, 196), far);
    }
    draw(&mut d);
    d.end_scene();
    rasterize_at(&d, assets, (640, 360), Overlay::Off)
        .write_png(format!("out/fleet/{name}.png"), 1)
        .expect("a picture");
}

fn main() {
    let assets = Assets::load(World::ASSETS).unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/fleet").expect("the folder can be made");
    let o = vec3(0.0, 0.0, 0.0);
    let look = |paint, trim| Look::fresh(paint, trim, 1);
    let big = |d: &mut DrawList, look: Look, at: Vec3| {
        outside::draw(d, &Fits::bare(Class::Grampus), &look, (at, Turn3::NONE), 20, &|_| 1.0, 1, None);
    };
    for (name, from) in [
        ("bow", vec3(330.0, 210.0, 90.0)),
        ("side", vec3(20.0, 430.0, 30.0)),
        ("stern", vec3(-330.0, -230.0, 130.0)),
        ("belly", vec3(170.0, 260.0, -190.0)),
    ] {
        shot(&assets, name, Camera3::look(from, o).angle(0.75), false, |d| {
            big(d, look(Paint::Amber, Paint::White), o);
            outside::draw(d, &Fits::bare(Class::Pike), &look(Paint::Coral, Paint::White), (vec3(60.0, 120.0, -30.0), Turn3::NONE), 9, &|_| 1.0, 2, None);
        });
    }
    shot(&assets, "water", Camera3::look(vec3(230.0, 200.0, -140.0), vec3(0.0, 0.0, -180.0)).angle(1.0), true, |d| {
        big(d, look(Paint::White, Paint::Coral), vec3(0.0, 0.0, -180.0));
    });
    shot(&assets, "pikes", Camera3::look(vec3(70.0, 90.0, 60.0), vec3(0.0, 0.0, 0.0)).angle(0.8), false, |d| {
        for (at, paint) in Paint::ALL.into_iter().enumerate() {
            let at = vec3((at % 4) as f32 * 42.0 - 60.0, (at / 4) as f32 * -44.0 + 14.0, 0.0);
            outside::draw(d, &Fits::bare(Class::Pike), &look(paint, paint), (at, Turn3::about_z(0.6)), 9, &|_| 1.0, 2, None);
        }
    });
}
