//! Writes `assets/seabed.mesh` from `abyss::seabed::seabed_mesh`, the same
//! function the sub's floor is worked from. Run it after any change to the
//! seabed's heights: `cargo run -q --example seabed`.

use std::path::Path;

fn main() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/seabed.mesh");
    let text = abyss::seabed::seabed_mesh();
    if let Err(error) = std::fs::write(&path, &text) {
        eprintln!("{}: {error}", path.display());
        std::process::exit(1);
    }
    println!("{}: {} lines", path.display(), text.lines().count());
}
