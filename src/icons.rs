//! The goods' icons, as flat shapes that are sharp at any size. `src/icons.txt` has
//! them, written by `scripts/icons.py`: a line for a shape, its color and the places
//! round it, and an empty line before each icon.

use std::sync::OnceLock;

use engine::prelude::*;

/// The side of the square an icon is drawn on with its dark edge, in its own units.
const SIDE: f32 = 16.0;
/// The steps of a unit a place is written in, and how wide the edge round an icon is.
const STEPS: f32 = 32.0;
const EDGE: f32 = 1.0;

type Shape = (Color, Vec<Vec2>);

fn icons() -> &'static [Vec<Shape>] {
    static ICONS: OnceLock<Vec<Vec<Shape>>> = OnceLock::new();
    ICONS.get_or_init(|| {
        let text = include_str!("icons.txt");
        let mut all: Vec<Vec<Shape>> = Vec::new();
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            if line.is_empty() {
                all.push(Vec::new());
            } else if let Some(icon) = all.last_mut() {
                icon.extend(shape(line));
            }
        }
        all
    })
}

fn shape(line: &str) -> Option<Shape> {
    let (color, places) = line.split_once(' ')?;
    let place = |place: &str| {
        let (x, y) = place.split_once(',')?;
        Some(vec2(x.parse().ok()?, y.parse().ok()?) * (1.0 / STEPS) + vec2(EDGE, EDGE))
    };
    let color = Color::hex(u32::from_str_radix(color, 16).ok()?);
    Some((color, places.split(' ').filter_map(place).collect()))
}

/// How many icons there are.
pub fn count() -> usize {
    icons().len()
}

/// An icon with its top-left at a place, so many pixels a side.
pub fn draw(d: &mut DrawList, icon: usize, at: Vec2, side: f32, tag: (&'static str, u32)) {
    let Some(shapes) = icons().get(icon) else { return };
    for (color, places) in shapes {
        let places: Vec<Vec2> = places.iter().map(|place| at + *place * (side / SIDE)).collect();
        d.polygon(&places, *color).tag(tag.0, tag.1);
    }
}
