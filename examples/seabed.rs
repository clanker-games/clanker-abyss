//! Writes `assets/sea.land`, the floor, `assets/caves.mesh`, the rock over the
//! tunnels, `assets/trim.mesh`, the cut corners of the floor's patches,
//! `assets/surface.mesh`, the waves and the land over them, `assets/rim.mesh`, what
//! stands on that land and behind it,
//! `assets/ship.mesh`, and `assets/chart.png`, the picture of the chart. Run it after any change to the shape of
//! the sea: `cargo run -q --release --example seabed`.

use std::path::Path;

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    abyss::seabed::write_anew();
    let floor = abyss::seabed::floor_files();
    for (name, text) in [
        ("sea.land", floor.land),
        ("baked.txt", floor.baked),
        ("caves.mesh", floor.caves),
        ("trim.mesh", floor.trim),
        ("floor.mesh", abyss::ground::floor_mesh()),
        ("rim.mesh", abyss::rim::rim_mesh()),
        ("surface.mesh", abyss::surface::surface_mesh()),
        ("ship.mesh", abyss::wreck::wreck_mesh()),
    ] {
        let path = folder.join(name);
        if let Err(error) = std::fs::write(&path, &text) {
            eprintln!("{}: {error}", path.display());
            std::process::exit(1);
        }
        println!("{}: {} lines, {} bytes", path.display(), text.lines().count(), text.len());
    }
    let side = abyss::chart::SIDE as u32;
    let picture = engine::rgba_png_bytes(side, side, &abyss::chart::picture());
    let path = folder.join("chart.png");
    if let Err(error) = std::fs::write(&path, &picture) {
        eprintln!("{}: {error}", path.display());
        std::process::exit(1);
    }
    println!("{}: {} bytes", path.display(), picture.len());
}
