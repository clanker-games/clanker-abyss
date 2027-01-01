//! Writes `assets/sea.land`, the floor, `assets/caves.mesh`, the rock over the
//! tunnels, `assets/trim.mesh`, the cut corners of the floor's patches,
//! `assets/surface.mesh`, the waves and the land over them, `assets/rim.mesh`, what
//! stands on that land and behind it,
//! `assets/ship.mesh`, and in `src/` `chart.txt`, the ground of the chart, and `lanes.txt`,
//! where the fish swim. Run it after any change to the shape of the sea: `cargo run -q --release --example seabed`.

use std::path::Path;

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    // What stands on the floor is worked from the heights in the file: where it is of
    // another shape of the sea, that comes first.
    let bare = abyss::seabed::bare_land();
    let heights = |text: &str| -> Vec<String> {
        text.lines().skip_while(|line| !line.starts_with("heights")).take_while(|line| *line != "keys").map(String::from).collect()
    };
    let land = folder.join("sea.land");
    if std::fs::read_to_string(&land).is_ok_and(|text| heights(&text) != heights(&bare)) {
        write(&land, bare.as_bytes());
    }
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
        ("../src/chart.txt", abyss::chart::drawing()),
        ("../src/lanes.txt", abyss::shoals::lanes_file()),
    ] {
        let path = folder.join(name);
        write(&path, text.as_bytes());
        println!("{}: {} lines, {} bytes", path.display(), text.lines().count(), text.len());
    }
}

fn write(path: &Path, bytes: &[u8]) {
    if let Err(error) = std::fs::write(path, bytes) {
        eprintln!("{}: {error}", path.display());
        std::process::exit(1);
    }
}
