//! Writes `assets/sea.land`, the floor, `assets/caves.mesh`, the rock over the
//! tunnels, `assets/trim.mesh`, the cut corners of the floor's patches,
//! `assets/surface.mesh`, the waves and the land over them, and
//! `assets/ship.mesh`. Run it after any change to the shape of
//! the sea: `cargo run -q --release --example seabed`.

use std::path::Path;

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    for (name, text) in [
        ("sea.land", abyss::seabed::sea_land()),
        ("caves.mesh", abyss::seabed::caves_mesh()),
        ("trim.mesh", abyss::seabed::trim_mesh()),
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
}
