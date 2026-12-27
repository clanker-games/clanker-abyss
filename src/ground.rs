//! How the floor looks: what each cell of it is made of, and how light or dark
//! each of its triangles is drawn.
//!
//! The land's file gives a cell one key and no more, so the key says only the
//! kind of ground, sand, rock or weed, from the middle of its ramp. The tone
//! is worked here, one number a triangle: a main tone by the zone, a slow
//! drift over it, slopes that turn from the light, hollows and crests, the
//! dark at the foot of what stands there, and the way two kinds come near one
//! another in value where they meet. It is written as the `sun` lines of
//! `assets/baked.txt`, which the scene's `.baked` reads (the engine's rule
//! 55): the frame works nothing out. No height is touched.

use std::fmt::Write as _;

use engine::prelude::*;

use crate::heights::{Over, from_shore, noise};
use crate::patches::{Class, Patches, SHADES};
use crate::seabed::{self, CELL, COLUMNS, ROWS, Zone, mixed};
use crate::water::LIGHT;

/// How much lighter the sand of the shallows is, in steps: 0 for the calm look
/// and 0.4 for the sunny one.
pub const SUNNY: f32 = 0.4;

/// The steps a triangle with none of the sun is lowered, what the scene's
/// `.baked` is given.
pub const STEPS: f32 = 3.0;
/// The cells a side of a piece of the land.
pub const PIECE: u32 = 15;

/// All of the sun.
pub const WHOLE: u16 = 256;

/// The ramps of the palette the ground takes its keys from.
const RAMPS: [&str; 6] = ["abcde", "KLMNO", "fghi", "1234", "pqrst", "uvwx"];

/// What a kind of ground is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sand,
    Rock,
    Weed,
    /// Ground of a color of its own: crusts by a vent, growth in the caves.
    Crust,
}

pub fn kind(key: char) -> Kind {
    match key {
        BED => Kind::Weed,
        'a'..='e' => Kind::Sand,
        'K'..='O' => Kind::Rock,
        'f'..='i' => Kind::Weed,
        _ => Kind::Crust,
    }
}

/// The key of a bed of weed on the sea's floor. It is the sand's own ramp a
/// little down it, which its trim turns to green ([`hue`]): so weed is as calm
/// a color as the sand it grows on, and past the trim, in the murk, a bed is
/// a darker place in the sand.
pub const BED: char = 'b';

/// How far the hue of ground of a class is turned from its key's, in degrees.
pub const fn hue(class: Class) -> i32 {
    match class {
        Class::Weed => 60,
        Class::Thin => 26,
        // The rock's blue the other way round: a warm gray.
        Class::Stain => 172,
        _ => 0,
    }
}


/// Where a key is on its ramp, and the ramp's last place.
fn place_on_ramp(key: char) -> (f32, f32) {
    for ramp in RAMPS {
        if let Some(at) = ramp.find(key) {
            return (at as f32, ramp.len() as f32 - 1.0);
        }
    }
    (0.0, 0.0)
}

/// How far the light raises level ground of a key, as its place on its ramp,
/// for ground that rises so much a unit along x and along y; and how squarely
/// that ground faces the light.
fn natural(key: char, rises: Vec2) -> (f32, f32) {
    let (at, last) = place_on_ramp(key);
    let up = vec3(-rises.x, -rises.y, 1.0);
    let dot = up.dot(LIGHT) / up.length();
    ((at + dot).clamp(0.0, last), dot / LIGHT.length())
}

/// The sun that draws ground of a key at a place `level` of its ramp, or as
/// near as it can: nothing is drawn lighter than the light makes it.
pub fn sun_for(key: char, rises: Vec2, level: f32) -> u16 {
    let (natural, facing) = natural(key, rises);
    if facing < 0.05 {
        return WHOLE;
    }
    let hidden = ((natural - level) / (STEPS * facing)).clamp(0.0, 1.0);
    WHOLE - (hidden * f32::from(WHOLE)).round() as u16
}

/// The main tone of a zone's sand, rock and weed, as places on their ramps,
/// and how strong everything that varies them is: more in the deep, where the
/// water's own color covers most of it.
const fn main_tones(zone: Zone) -> [f32; 4] {
    match zone {
        Zone::Reef => [3.85 + SUNNY, 2.65, 2.2, 1.0],
        Zone::Lantern => [4.0 + SUNNY, 2.9, 2.3, 1.0],
        Zone::BlueHole => [2.5, 2.3, 1.8, 1.15],
        Zone::Flats => [3.8 + SUNNY, 2.45, 2.0, 1.0],
        Zone::Kelp => [2.65 + SUNNY * 0.7, 2.1, 1.6, 1.1],
        Zone::Graveyard => [3.0, 2.9, 1.7, 1.1],
        Zone::Wall => [2.2, 2.2, 1.4, 1.3],
        Zone::Hollows => [1.7, 2.1, 1.2, 1.35],
        Zone::Vents => [1.5, 2.2, 1.0, 1.9],
        Zone::Trench => [1.15, 2.1, 1.0, 1.4],
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `value` held within `most` of 0, softly.
fn held(value: f32, most: f32) -> f32 {
    let share = value / most;
    most * share / (1.0 + share * share).sqrt()
}

/// A place on the sand's ramp drawn in under its last, 4, the more the nearer it
/// comes: bright sand is near the ramp's end, where all of it that lies toward
/// the light would be one color.
fn eased_to_white(level: f32) -> f32 {
    const OVER: f32 = 0.5;
    let under = 4.0 - level;
    4.0 - (under + (under * under + OVER * OVER).sqrt()) * 0.5
}

/// The floor as its look is worked from it.
pub struct Ground {
    /// The height of the ground at each corner: over a tunnel the rock's top.
    tops: Vec<f32>,
    corners: Vec<(i32, Over)>,
    /// A key a cell.
    pub keys: Vec<char>,
    /// Where each kind of ground lies.
    pub patches: Patches,
    /// How far each cell stands over the ground within four cells of it, and
    /// within twelve.
    over_near: Vec<f32>,
    over_far: Vec<f32>,
    /// For each cell the zones' tones, eased from zone to zone.
    tones: [Vec<f32>; 4],
    /// How near another kind is, from 0 for two cells off to 1 for beside.
    edge: Vec<f32>,
    /// How dark what stands there makes each triangle, two a cell.
    dark: Vec<f32>,
}

/// The mean of a square of values `reach` each way about each, by sums.
pub(crate) fn blurred(values: &[f32], across: i32, reach: i32) -> Vec<f32> {
    let side = (across + 1) as usize;
    let rows = values.len() as i32 / across;
    let mut sums = vec![0.0_f64; side * (rows + 1) as usize];
    for j in 0..rows as usize {
        let mut row = 0.0;
        for i in 0..across as usize {
            row += f64::from(values[j * across as usize + i]);
            sums[(j + 1) * side + i + 1] = sums[j * side + i + 1] + row;
        }
    }
    let mut out = Vec::with_capacity(values.len());
    for j in 0..rows {
        for i in 0..across {
            let (left, right) = ((i - reach).max(0) as usize, (i + reach + 1).min(across) as usize);
            let (top, bottom) = ((j - reach).max(0) as usize, (j + reach + 1).min(rows) as usize);
            let sum = sums[bottom * side + right] - sums[top * side + right] - sums[bottom * side + left]
                + sums[top * side + left];
            out.push((sum / ((right - left) * (bottom - top)) as f64) as f32);
        }
    }
    out
}

/// The corners of a cell's two triangles, cut from its first corner to its
/// last, as the land has them.
pub const HALVES: [[(i32, i32); 3]; 2] = [[(0, 0), (1, 0), (1, 1)], [(0, 0), (1, 1), (0, 1)]];

impl Ground {
    pub fn new() -> Ground {
        let across = COLUMNS + 1;
        let corners: Vec<(i32, Over)> =
            (0..across * (ROWS + 1)).map(|n| crate::heights::corner(n % across, n / across)).collect();
        let tops: Vec<f32> = (corners.iter())
            .map(|&(floor, over)| match over {
                Over::Rock { top, .. } => top as f32,
                _ => floor as f32,
            })
            .collect();
        let cells = (COLUMNS * ROWS) as usize;
        let top = |i: i32, j: i32| tops[(j * across + i) as usize];
        let middles: Vec<f32> = (0..COLUMNS * ROWS)
            .map(|n| {
                let (i, j) = (n % COLUMNS, n / COLUMNS);
                [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(a, b)| top(i + a, j + b)).sum::<f32>() * 0.25
            })
            .collect();
        let over = |reach: i32| -> Vec<f32> {
            blurred(&middles, COLUMNS, reach).iter().zip(&middles).map(|(mean, at)| at - mean).collect()
        };
        let (over_near, over_far) = (over(4), over(12));
        let mut ground = Ground {
            patches: Patches::new(&tops, &over_near),
            tops,
            corners,
            keys: Vec::new(),
            over_near,
            over_far,
            tones: std::array::from_fn(|_| Vec::new()),
            edge: vec![0.0; cells],
            dark: vec![0.0; cells * 2],
        };
        let zones: Vec<[f32; 4]> = (0..COLUMNS * ROWS)
            .map(|n| {
                let (x, y) = seabed::middle(n % COLUMNS, n / COLUMNS);
                main_tones(Zone::at(vec2(x, y)))
            })
            .collect();
        for which in 0..4 {
            let values: Vec<f32> = zones.iter().map(|zone| zone[which]).collect();
            ground.tones[which] = blurred(&blurred(&values, COLUMNS, 5), COLUMNS, 5);
        }
        ground.keys = seabed::floor_keys(&ground);
        ground.edge = ground.edges();
        ground.darken();
        ground
    }

    fn top(&self, i: i32, j: i32) -> f32 {
        self.tops[(j * (COLUMNS + 1) + i) as usize]
    }

    /// The floor at a corner and what is over it.
    pub fn corner(&self, i: i32, j: i32) -> (i32, Over) {
        self.corners[(j * (COLUMNS + 1) + i) as usize]
    }

    /// How far a cell stands over the ground round it, near by and farther.
    pub fn over(&self, i: i32, j: i32) -> (f32, f32) {
        let n = (j * COLUMNS + i) as usize;
        (self.over_near[n], self.over_far[n])
    }

    /// The key of a cell of the open floor under the water: that of the most of it.
    pub fn key(&self, (i, j): (i32, i32)) -> char {
        self.key_of(self.patches.most(i, j), (i, j))
    }

    /// The key a class of ground has in a cell, by its zone.
    pub fn key_of(&self, class: Class, (i, j): (i32, i32)) -> char {
        // The rim's wall is one rock all the way up: where a zone of pale rock ends on
        // it, the change showed as a line of teeth.
        let (x, y) = seabed::middle(i, j);
        let wall = crate::heights::on_the_rim(vec2(x, y)) || from_shore(f64::from(x), f64::from(y)) < 520.0;
        match (class, self.patches.zone(i, j)) {
            (Class::Weed, _) => BED,
            (Class::Crust, Zone::Hollows) => '2',
            (Class::Crust, _) => 'p',
            (Class::Rock | Class::Stain, Zone::Reef | Zone::Lantern | Zone::BlueHole | Zone::Flats) if !wall => 'N',
            (Class::Rock | Class::Stain, _) => 'M',
            (_, Zone::Reef | Zone::Lantern | Zone::Flats) => 'd',
            _ => 'c',
        }
    }

    /// Whether a cell is none of [`Patches`]': out of the water or in a tunnel.
    pub fn apart(&self, i: i32, j: i32) -> bool {
        let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| self.corner(i + a, j + b));
        let (low, high) = four.iter().fold((i32::MAX, i32::MIN), |(low, high), c| (low.min(c.0), high.max(c.0)));
        low + high > 0 || four.iter().any(|c| c.1 != Over::None)
    }

    /// How near each cell is to another kind of ground.
    fn edges(&self) -> Vec<f32> {
        const REACH: i32 = 2;
        (0..COLUMNS * ROWS)
            .map(|n| {
                let (i, j) = (n % COLUMNS, n / COLUMNS);
                let own = kind(self.keys[n as usize]);
                let mut least = f32::MAX;
                for dj in -REACH..=REACH {
                    for di in -REACH..=REACH {
                        let (x, y) = (i + di, j + dj);
                        if (0..COLUMNS).contains(&x) && (0..ROWS).contains(&y) && kind(self.keys[(y * COLUMNS + x) as usize]) != own {
                            least = least.min(((di * di + dj * dj) as f32).sqrt());
                        }
                    }
                }
                smooth(1.0 - (least - 1.0) / REACH as f32)
            })
            .collect()
    }

    /// The dark at the foot of what stands on the floor and stays there.
    fn darken(&mut self) {
        // Not the wreck and the landmarks, whose dark is cut in bands (`patches`).
        for (_, spot) in seabed::standing() {
            let much = spot.stands.darkens();
            if much <= 0.0 || seabed::roof(spot.x as f32, spot.y as f32).is_some() {
                continue;
            }
            let at = vec2(spot.x as f32, spot.y as f32);
            let wide = seabed::foot_of(spot.name()) * spot.scale();
            let reach = wide + 7.0 + wide * 0.8;
            let cell = |v: f32, cells: i32| ((v / CELL as f32).floor() as i32).clamp(0, cells - 1);
            for j in cell(at.y - reach, ROWS)..=cell(at.y + reach, ROWS) {
                for i in cell(at.x - reach, COLUMNS)..=cell(at.x + reach, COLUMNS) {
                    for half in 0..2 {
                        let off = (centre(i, j, half) - at).length();
                        let share = much * smooth((reach - off) / (reach - wide * 0.5));
                        let dark = &mut self.dark[(j * COLUMNS + i) as usize * 2 + half];
                        *dark = dark.max(share);
                    }
                }
            }
        }
    }

    /// The place on its ramp that ground of a key is drawn at in a triangle of
    /// a cell, at a place in it, on ground that rises so much a unit each way.
    pub fn level(&self, key: char, (i, j, half): (i32, i32, usize), at: Vec2, rises: Vec2) -> f32 {
        let n = (j * COLUMNS + i) as usize;
        let kind = kind(key);
        let strong = self.tones[3][n];
        let main = match kind {
            Kind::Sand => self.tones[0][n],
            Kind::Rock => self.tones[1][n],
            Kind::Weed if key == BED => self.tones[2][n],
            // Grass on an isle.
            Kind::Weed => 2.0,
            Kind::Crust => place_on_ramp(key).0 + 0.3,
        };
        let (x, y) = (f64::from(at.x), f64::from(at.y));
        let broad = 0.26 * noise(x, y, 460.0, 701) as f32 + 0.2 * noise(x, y, 130.0, 702) as f32;
        let own = (mixed(i * 2 + half as i32, j, 703) % 1000) as f32 / 500.0 - 1.0;
        // The slope toward the light along the ground, drawn steeper than it is.
        let along = LIGHT.ground() * (1.0 / LIGHT.ground().length());
        // On bright sand more so: [`eased_to_white`] takes from it.
        let drawn = if kind == Kind::Sand { 1.0 + 0.6 * smooth(main - 3.0) } else { 1.0 };
        let toward = held(-rises.dot(along) * 2.3 * drawn, 0.85 * drawn);
        let (near, far) = self.over(i, j);
        let shape = held(near * 0.05, 0.4) + held(far * 0.016, 0.3);
        let edge = self.edge[n];
        let varied = strong * (broad + toward + shape + own * (0.055 + 0.1 * edge + if kind == Kind::Weed { 0.2 } else { 0.0 }));
        // Two kinds come near one another in value where they meet, and the
        // foot of what stands there is dark. The darker of the two counts, and
        // a little of the other, or a corner between two rocks would be mud.
        let meets = edge * match kind {
            Kind::Sand => 0.5,
            Kind::Rock => -0.2,
            Kind::Weed => -0.35,
            Kind::Crust => 0.0,
        };
        let foot = self.dark[n * 2 + half] * strong.min(1.25);
        let dark = foot.max(meets) + 0.3 * foot.min(meets);
        // The beach is bright.
        let beach = if kind == Kind::Sand { smooth((self.top(i, j) + 34.0) / 30.0) * 0.5 } else { 0.0 };
        // However many things darken a place, it stays the color it is.
        let off = varied + beach - dark;
        let level = (main + if off < 0.0 { held(off, 1.25 * strong) } else { off }).max(0.12);
        if kind == Kind::Sand { eased_to_white(level) } else { level }
    }

    /// The place on its key's ramp that a class of ground is drawn at.
    pub fn level_of(&self, class: Class, tri: (i32, i32, usize), at: Vec2, rises: Vec2) -> f32 {
        let of = |class| self.level(self.key_of(class, (tri.0, tri.1)), tri, at, rises);
        match class {
            // The middle tone.
            Class::Thin => (of(Class::Sand) + of(Class::Weed)) * 0.5,
            // No lighter than the floor it is on, or it would shine.
            Class::Stain => of(class) - 0.35,
            _ => of(class),
        }
    }

    /// The band of the dark a triangle of the open floor is in, by its middle.
    pub fn band(&self, (i, j, half): (i32, i32, usize)) -> u8 {
        if self.apart(i, j) { 0 } else { self.patches.shade(centre(i, j, half)) }
    }

    /// The sun of a triangle of the floor.
    pub fn sun(&self, (i, j, half): (i32, i32, usize)) -> u16 {
        let key = self.keys[(j * COLUMNS + i) as usize];
        let lowered = SHADES[self.band((i, j, half)) as usize];
        self.sun_of(key, (i, j, half), lowered, |i, j| self.corner(i, j).0 as f32)
    }

    /// The sun of a triangle of a cell of a key, `lowered` so many steps, on
    /// ground of these heights.
    pub fn sun_of(&self, key: char, (i, j, half): (i32, i32, usize), lowered: f32, height: impl Fn(i32, i32) -> f32) -> u16 {
        let place = |(a, b): (i32, i32)| vec3(((i + a) * CELL) as f32, ((j + b) * CELL) as f32, height(i + a, j + b));
        let rises = rises(HALVES[half].map(place));
        sun_for(key, rises, self.level(key, (i, j, half), centre(i, j, half), rises) - lowered)
    }

    /// The lines of `baked.txt` for the floor's pieces.
    pub fn baked_land(&self) -> String {
        const PIECE: i32 = self::PIECE as i32;
        let (across, down) = ((COLUMNS + PIECE - 1) / PIECE, (ROWS + PIECE - 1) / PIECE);
        let mut text = String::new();
        for (row, column) in (0..down).flat_map(|row| (0..across).map(move |column| (row, column))) {
            let mut suns = Vec::new();
            for j in row * PIECE..(row * PIECE + PIECE).min(ROWS) {
                for i in column * PIECE..(column * PIECE + PIECE).min(COLUMNS) {
                    // Nobody comes behind the crater's crest.
                    let (x, y) = seabed::middle(i, j);
                    let seen = from_shore(f64::from(x), f64::from(y)) > -40.0;
                    suns.extend([0, 1].map(|half| if seen { self.sun((i, j, half)) } else { WHOLE }));
                }
            }
            baked_line(&mut text, &format!("sea.{column}.{row}"), &suns);
        }
        text
    }
}

impl Default for Ground {
    fn default() -> Self {
        Ground::new()
    }
}

/// A `sun` line of `baked.txt`, unless all of it is whole.
pub fn baked_line(text: &mut String, name: &str, suns: &[u16]) {
    if suns.iter().any(|&sun| sun < WHOLE) {
        let _ = write!(text, "{name} sun");
        for sun in suns {
            let _ = write!(text, " {sun}");
        }
        text.push('\n');
    }
}

/// The middle of a triangle of a cell, seen from above.
fn centre(i: i32, j: i32, half: usize) -> Vec2 {
    let sum = HALVES[half].iter().fold((0, 0), |sum, (a, b)| (sum.0 + a, sum.1 + b));
    vec2(i as f32 + sum.0 as f32 / 3.0, j as f32 + sum.1 as f32 / 3.0) * CELL as f32
}

/// How much a triangle's plane rises a unit along x and along y.
pub fn rises(at: [Vec3; 3]) -> Vec2 {
    let (one, two) = (at[1] - at[0], at[2] - at[0]);
    let across = one.x * two.y - two.x * one.y;
    vec2((one.z * two.y - two.z * one.y) / across, (two.z * one.x - one.z * two.x) / across)
}

// What lies on the floor for show: drawn round the eye, met by nothing.

/// Everything here that comes in more than one color, by the key of the ground
/// it lies on: the bank of ground against the foot of a thing, two of them; the
/// light the waves throw, in three shapes; and a low hump of it.
struct Lies {
    /// The key and the turn of its hue.
    on: (char, i32),
    banks: [&'static str; 2],
    glims: [&'static str; 3],
    low: &'static str,
}

const THICK: i32 = hue(Class::Weed);
const THINLY: i32 = hue(Class::Thin);

const BROWN: i32 = hue(Class::Stain);

const LIES: [Lies; 11] = [
    lies(('b', THICK), ["bank_b_0", "bank_b_1"], ["glim_b_0", "glim_b_1", "glim_b_2"], "low_b"),
    lies(('c', 0), ["bank_c_0", "bank_c_1"], ["glim_c_0", "glim_c_1", "glim_c_2"], "low_c"),
    lies(('c', THINLY), ["bank_ct_0", "bank_ct_1"], ["glim_ct_0", "glim_ct_1", "glim_ct_2"], "low_ct"),
    lies(('d', 0), ["bank_d_0", "bank_d_1"], ["glim_d_0", "glim_d_1", "glim_d_2"], "low_d"),
    lies(('d', THINLY), ["bank_dt_0", "bank_dt_1"], ["glim_dt_0", "glim_dt_1", "glim_dt_2"], "low_dt"),
    lies(('e', 0), ["bank_e_0", "bank_e_1"], ["glim_e_0", "glim_e_1", "glim_e_2"], "low_e"),
    lies(('L', 0), ["bank_l_0", "bank_l_1"], ["glim_l_0", "glim_l_1", "glim_l_2"], "low_l"),
    lies(('M', 0), ["bank_m_0", "bank_m_1"], ["glim_m_0", "glim_m_1", "glim_m_2"], "low_m"),
    lies(('M', BROWN), ["bank_ms_0", "bank_ms_1"], ["glim_ms_0", "glim_ms_1", "glim_ms_2"], "low_ms"),
    lies(('N', 0), ["bank_n_0", "bank_n_1"], ["glim_n_0", "glim_n_1", "glim_n_2"], "low_n"),
    lies(('p', 0), ["bank_p_0", "bank_p_1"], ["glim_p_0", "glim_p_1", "glim_p_2"], "low_p"),
];

const fn lies(on: (char, i32), banks: [&'static str; 2], glims: [&'static str; 3], low: &'static str) -> Lies {
    Lies { on, banks, glims, low }
}

fn lying(tone: &Tone) -> Option<&'static Lies> {
    LIES.iter().find(|lies| lies.on == (tone.key, tone.hue))
}

/// Loose stones, one, two or three, for pale ground, for most and for the
/// darkest, so that they are never what one sees first; and short tufts of
/// weed.
const PALE: [&str; 3] = ["stones_pale_0", "stones_pale_1", "stones_pale_2"];
const STONES: [&str; 3] = ["stones_0", "stones_1", "stones_2"];
const DARK: [&str; 3] = ["stones_dark_0", "stones_dark_1", "stones_dark_2"];
const TUFTS: [&str; 2] = ["tuft_0", "tuft_1"];

/// How many sides a bank has.
const SIDES: i32 = 9;

/// A corner of one of the two banks, `out` of its size from its middle.
fn bank_ring(which: i32, k: i32, out: f32, z: f32, salt: u32) -> Vec3 {
    let (sin, cos) = trig::sin_cos((k % SIDES) as f32 / SIDES as f32 * std::f32::consts::TAU);
    let share = (mixed(k % SIDES + which * 20, 5, salt) % 1000) as f32 / 1000.0;
    let out = out * (0.82 + (1.14 - 0.82) * share);
    vec3(cos * out, sin * out, z)
}

/// The same of its rim, which is under the ground.
fn bank_rim(which: i32, k: i32) -> Vec3 {
    bank_ring(which, k, 1.0, -0.1, 710)
}

/// A corner of a low hump's rim, which has six.
fn hump_rim(k: i32) -> Vec3 {
    let (sin, cos) = trig::sin_cos((k % 6) as f32 / 6.0 * std::f32::consts::TAU);
    let out = 3.6 + (6.4 - 3.6) * (mixed(k % 6, 5, 721) % 1000) as f32 / 1000.0;
    vec3(cos * out, sin * out, -0.12)
}

/// How far what is laid at a place has to be lowered so that no part of its
/// rim is over the floor: it is flat, and the ground under it may bend away.
fn sunk(at: Vec3, scale: f32, turn: Turn3, sides: i32, rim: impl Fn(i32) -> Vec3) -> f32 {
    let over = |own: Vec3| {
        let place = at + turn.apply(own * scale);
        place.z - seabed::floor_height(place.x, place.y)
    };
    let most = (0..sides).flat_map(|k| [over(rim(k)), over((rim(k) + rim(k + 1)) * 0.5)]).fold(f32::MIN, f32::max);
    (most + 0.05).max(0.0)
}

/// `floor.mesh`: the solids of [`LIES`], the stones and the tufts.
pub fn floor_mesh() -> String {
    let mut text = String::from(
        "# What lies on Abyss Miner's floor for show, written by\n\
         # `cargo run -q --release --example seabed` from `abyss::ground::floor_mesh`.\n\
         # A test fails when this file is not that.\n",
    );
    let part = |n: i32, salt: u32, low: f32, high: f32| low + (high - low) * (mixed(n, 5, salt) % 1000) as f32 / 1000.0;
    for lies in &LIES {
        let key = lies.on;
        for (which, name) in (0..).zip(lies.banks) {
            // A low ring heaped against what stands in it, higher on one side,
            // its rim under the ground so that the two meet in a line.
            let ring = |k, out, z, salt| bank_ring(which, k, out, z, salt);
            let mut faces = Vec::new();
            for k in 0..SIDES {
                let heap = |k: i32| 0.13 + 0.07 * trig::sin((k % SIDES) as f32 * 0.7 + which as f32);
                let (a, b) = (bank_rim(which, k), bank_rim(which, k + 1));
                let (c, d) = (ring(k, 0.6, heap(k), 711), ring(k + 1, 0.6, heap(k + 1), 711));
                faces.extend([([a, b, d], key), ([a, d, c], key), ([c, d, vec3(0.0, 0.0, 0.16)], key)]);
            }
            solid(&mut text, name, &faces);
        }
        for (which, name) in (0..).zip(lies.glims) {
            solid(&mut text, name, &glim_faces(which, key));
        }
        let mut faces = Vec::new();
        // A low hump of six sides, which breaks a wide face up.
        faces.extend((0..6).map(|k| ([hump_rim(k), hump_rim(k + 1), vec3(0.9, 0.5, 0.75)], key)));
        solid(&mut text, lies.low, &faces);
    }
    for (names, key) in [(PALE, ('N', 0)), (STONES, ('M', 0)), (DARK, ('L', 0))] {
        for (which, name) in (0..).zip(names) {
            let mut faces = Vec::new();
            for n in 0..=which {
                let at = vec3(part(n + which * 4, 715, -2.6, 2.6), part(n + which * 4, 716, -2.6, 2.6), 0.0);
                let wide = part(n + which * 4, 717, 0.7, 1.7);
                faces.extend(slab(n + which * 4, at, wide, wide * 0.8, key));
            }
            solid(&mut text, name, &faces);
        }
    }
    // What a stone on a slope stands on, down past the ground on its lower side.
    let mut faces = Vec::new();
    for k in 0..8 {
        let ring = |k: i32, out: f32, z: f32| {
            let (sin, cos) = trig::sin_cos((k % 8) as f32 / 8.0 * std::f32::consts::TAU);
            let out = out * part(k % 8, 722, 0.86, 1.02);
            vec3(cos * out, sin * out, z)
        };
        let (a, b) = (ring(k, 1.0, 0.0), ring(k + 1, 1.0, 0.0));
        let (c, d) = (ring(k, 0.82, -1.5), ring(k + 1, 0.82, -1.5));
        faces.extend([([a, b, d], ('M', 0)), ([a, d, c], ('M', 0))]);
    }
    solid(&mut text, "plinth", &faces);
    for (which, name) in (0..).zip(TUFTS) {
        let mut faces = Vec::new();
        for n in 0..5 + which * 2 {
            let (sin, cos) = trig::sin_cos(n as f32 * 2.4 + which as f32);
            let (out, high) = (part(n + which * 9, 718, 0.2, 1.4), part(n + which * 9, 719, 2.2, 4.4));
            let foot = vec3(cos * out, sin * out, -0.3);
            let side = vec3(-sin * 0.4, cos * 0.4, 0.0);
            let tip = foot + vec3(cos * high * 0.4, sin * high * 0.4, high);
            // Folded along its middle, so that it is a blade from every side: a
            // flat one seen edge on was a line of dots that came and went.
            let fold = foot + vec3(cos * 0.5, sin * 0.5, 0.0);
            let key = if n % 3 == 0 { ('h', 0) } else { ('g', 0) };
            faces.extend([([foot - side, fold, tip], key), ([fold, foot + side, tip], key)]);
        }
        solid(&mut text, name, &faces);
    }
    text
}

/// Faces, each with its key and the turn of its hue.
type Faces = Vec<([Vec3; 3], (char, i32))>;

/// A flat shape with no dents, as faces.
fn fan(round: &[Vec3], key: (char, i32)) -> Faces {
    round[1..].windows(2).map(|two| ([round[0], two[0], two[1]], key)).collect()
}

/// A stone with a flat top, five sided, its foot under the ground.
fn slab(n: i32, at: Vec3, wide: f32, high: f32, key: (char, i32)) -> Faces {
    let ring = |k: i32, share: f32, z: f32| {
        let (sin, cos) = trig::sin_cos((k % 5) as f32 / 5.0 * std::f32::consts::TAU + n as f32);
        let out = wide * share * (0.75 + 0.35 * (mixed(k % 5, n, 720) % 1000) as f32 / 1000.0);
        at + vec3(cos * out, sin * out, z)
    };
    let mut faces = Vec::new();
    for k in 0..5 {
        let (a, b) = (ring(k, 1.0, -0.4), ring(k + 1, 1.0, -0.4));
        let (c, d) = (ring(k, 0.72, high), ring(k + 1, 0.72, high));
        faces.extend([([a, b, d], key), ([a, d, c], key)]);
    }
    let top: Vec<Vec3> = (0..5).map(|k| ring(k, 0.72, high)).collect();
    faces.extend(fan(&top, key));
    faces
}

/// A solid of a mesh file.
fn solid(text: &mut String, name: &str, faces: &[([Vec3; 3], (char, i32))]) {
    let _ = writeln!(text, "\nsolid {name}");
    let mut places: Vec<String> = Vec::new();
    let mut rows = String::new();
    for (corners, key) in faces {
        rows.push_str("triangle");
        for at in corners {
            let [x, y, z] = [at.x, at.y, at.z].map(|v| (v * 1000.0).round() / 1000.0 + 0.0);
            let place = format!("{x} {y} {z}");
            let index = places.iter().position(|known| *known == place).unwrap_or_else(|| {
                let _ = writeln!(text, "corner c{} {place}", places.len());
                places.push(place);
                places.len() - 1
            });
            let _ = write!(rows, " c{index}");
        }
        let (key, hue) = key;
        let _ = match hue {
            0 => writeln!(rows, " {key}"),
            hue => writeln!(rows, " {key} nudge {hue} 0"),
        };
    }
    text.push_str(&rows);
}

/// The ground at a place, as it is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub key: char,
    /// How far its hue is turned from its key's.
    pub hue: i32,
    pub sun: u16,
    /// How much it rises a unit along x and along y.
    pub rises: Vec2,
}

/// The ground under a place of the open floor, from the files it is drawn of.
pub fn tone_at(at: Vec2) -> Option<Tone> {
    let (x, y) = (at.x / CELL as f32, at.y / CELL as f32);
    let (i, j) = (x as u32, y as u32);
    let sea = seabed::sea();
    let key = sea.key(i, j)?;
    let half = usize::from(y - y.floor() > x - x.floor());
    let corner = |(a, b): (i32, i32)| {
        let (i, j) = (i as i32 + a, j as i32 + b);
        vec3((i * CELL) as f32, (j * CELL) as f32, sea.height(i as u32, j as u32).unwrap_or(0) as f32)
    };
    let rises = rises(HALVES[half].map(corner));
    // What is laid there hides the land.
    let laid = seabed::laid_on(i, j).find_map(|(name, origin, face)| {
        let mesh = seabed::assets().mesh(name)?;
        let facet = mesh.triangles().get(face)?;
        let [a, b, c] = facet.corners.map(|corner| {
            let corner = &mesh.corners()[corner];
            origin.ground() + vec2(corner.x, corner.y)
        });
        let side = |a: Vec2, b: Vec2| (b.x - a.x) * (at.y - a.y) - (b.y - a.y) * (at.x - a.x);
        let (one, two, three) = (side(a, b), side(b, c), side(c, a));
        let inside = (one >= 0.0 && two >= 0.0 && three >= 0.0) || (one <= 0.0 && two <= 0.0 && three <= 0.0);
        inside.then(|| Tone {
            key: facet.key,
            hue: facet.nudge.map_or(0, |nudge| nudge.hue),
            sun: mesh.sun().map_or(WHOLE, |sun| sun[face]),
            rises,
        })
    });
    if laid.is_some() {
        return laid;
    }
    let piece = sea.piece(i / PIECE, j / PIECE)?;
    let sun = seabed::assets().mesh(piece.name).and_then(|mesh| mesh.sun()).map_or(WHOLE, |sun| {
        sun[((j % PIECE * piece.cells.0 + i % PIECE) * 2) as usize + half]
    });
    Some(Tone { key, hue: 0, sun, rises })
}

/// Whether the ground is of one kind at a place and `reach` from it each way.
fn is_even(tone: &Tone, at: Vec2, reach: f32) -> bool {
    [vec2(reach, 0.0), vec2(-reach, 0.0), vec2(0.0, reach), vec2(0.0, -reach)]
        .into_iter()
        .all(|off| tone_at(at + off).is_some_and(|there| (there.key, there.hue) == (tone.key, tone.hue)))
}

/// The turn that lays a thing's own up along the ground's, `share` of the way.
pub fn laid(rises: Vec2, share: f32) -> Turn3 {
    let steep = rises.length();
    if steep * share < 0.01 {
        return Turn3::NONE;
    }
    Turn3::about(vec3(rises.y / steep, -rises.x / steep, 0.0), trig::atan(steep) * share)
}

/// How far off the banks and what is scattered are drawn: over the last third
/// of the way they shrink into the ground, so none comes or goes in one frame.
const LIES_TO: f32 = 150.0;

/// The same of the tufts, whose blades are thinner than a pixel before that.
const TUFTS_TO: f32 = 112.0;

/// How much of its size what is drawn as far as `to` keeps so far off.
fn sized(off: f32, to: f32) -> f32 {
    smooth((to - off) / (to * 0.33))
}

/// The bank of ground against the foot of a thing `wide` from its middle to
/// where it stands, and the stones that gather by it.
pub fn draw_bank(d: &mut DrawList, at: Vec3, wide: f32, off: f32, salt: (i32, i32)) {
    // A wide one from farther, or it would be seen to spread.
    let size = sized(off, LIES_TO.max(wide * 16.0));
    if size < 0.05 || wide < 0.8 {
        return;
    }
    let Some(tone) = tone_at(at.ground()) else {
        return;
    };
    let Some(lies) = lying(&tone) else {
        return;
    };
    let turn = laid(tone.rises, 1.0) * Turn3::about_z((mixed(salt.0, salt.1, 730) % 64) as f32 * 0.1);
    let reach = wide * 1.35 + 2.6;
    // Not across the line where two kinds of ground meet.
    if !is_even(&tone, at.ground(), reach * 0.8) {
        return;
    }
    // Lowered till no part of its rim is over the ground, and left out where
    // that would bury most of it. By its whole size, so none goes as one nears.
    let which = mixed(salt.0, salt.1, 731) as usize % 2;
    let sunk = sunk(at, reach, turn, SIDES, |k| bank_rim(which as i32, k));
    if sunk > reach * 0.07 {
        return;
    }
    d.solid(lies.banks[which], at - vec3(0.0, 0.0, sunk * size))
        .scale(reach * size)
        .orient(turn)
        .sun(tone.sun)
        .no_shadow()
        .tag("bank", 0);
    for n in 0..if off < LIES_TO { mixed(salt.0, salt.1, 732) % 3 } else { 0 } {
        let (sin, cos) = trig::sin_cos((mixed(salt.0, salt.1, 733 + n) % 64) as f32 * 0.1);
        let out = reach * (0.8 + (mixed(salt.0, salt.1, 736 + n) % 10) as f32 * 0.05);
        let place = seabed::floor_under(at.ground() + vec2(cos, sin) * out);
        // By what stands on the rock over a tunnel there is no floor.
        if (place.z - at.z).abs() < 9.0 {
            stones(d, place, sized(off, LIES_TO) * (0.7 + (mixed(salt.0, salt.1, 739 + n) % 10) as f32 * 0.06), tone, salt.0 + n as i32);
        }
    }
}

fn stones(d: &mut DrawList, at: Vec3, size: f32, tone: Tone, salt: i32) {
    let names = match tone.key {
        'd' | 'e' | 'N' => PALE,
        'p' | 'L' => DARK,
        _ => STONES,
    };
    d.solid(names[mixed(salt, 3, 740) as usize % 3], at)
        .scale(size)
        .turn((mixed(salt, 4, 741) % 64) as f32 * 0.1)
        .sun(tone.sun)
        .no_shadow()
        .tag("litter", 0);
}

/// The squares what is scattered lies in, one to a square at most.
const LITTER: f32 = 13.0;

/// What is scattered on the floor round an eye: little on open ground, and
/// more where two kinds of ground meet.
pub fn draw_litter(d: &mut DrawList, eye: Vec3, hides: &dyn Fn(Vec3, f32) -> bool) {
    let span = (LIES_TO / LITTER) as i32 + 1;
    let (ci, cj) = ((eye.x / LITTER).floor() as i32, (eye.y / LITTER).floor() as i32);
    for (i, j) in (cj - span..=cj + span).flat_map(|j| (ci - span..=ci + span).map(move |i| (i, j))) {
        let draw = |salt: u32, of: u32| mixed(i, j, 750 + salt) % of;
        let spread = |salt: u32| (draw(salt, 100) as f32 / 100.0 + 0.5) * 0.9 - 0.45;
        let at = vec2(i as f32 + spread(0), j as f32 + spread(1)) * LITTER;
        if (at - eye.ground()).length() > LIES_TO || at.x.min(at.y) < 60.0 || at.x > seabed::EAST - 60.0 || at.y > seabed::SOUTH - 60.0 {
            continue;
        }
        let place = seabed::floor_under(at);
        if hides(place, 4.0) {
            continue;
        }
        let Some(tone) = tone_at(at) else {
            continue;
        };
        // The kind of ground a cell off, if it is another.
        let other = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
            .iter()
            .map(|&(x, y)| at + vec2(x, y) * (CELL as f32 * 0.8))
            .filter_map(tone_at)
            .find(|beside| kind(beside.key) != kind(tone.key));
        let chance = draw(2, 100);
        let steep = tone.rises.length();
        let green = kind(tone.key) == Kind::Weed || tone.hue == THINLY;
        let most = match (kind(tone.key), other) {
            // Along the edge of a bed, which they hide, and few inside it.
            _ if green && !is_even(&tone, at, 5.0) => 84,
            _ if green => 18,
            (_, Some(_)) => 30,
            // The dark floor of the deep has little else to look at.
            _ if tone.key == 'M' => 17,
            _ => 9,
        };
        if chance >= most || steep > 0.9 {
            continue;
        }
        let size = sized((place - eye).length(), LIES_TO);
        if size < 0.05 || place.z > -11.0 {
            continue;
        }
        let what = draw(3, 100);
        let along = green && most == 84;
        let big = (0.7 + draw(4, 60) as f32 * 0.01) * if along { 1.35 } else { 1.0 };
        let turned = Turn3::about_z(draw(5, 64) as f32 * 0.1);
        let own = kind(tone.key);
        let weedy = own == Kind::Weed || tone.hue == THINLY || other.is_some_and(|other| kind(other.key) == Kind::Weed);
        match (own, what) {
            (_, 12..) if weedy => {
                let size = sized((place - eye).length(), TUFTS_TO);
                if size < 0.05 {
                    continue;
                }
                d.solid(TUFTS[draw(6, 2) as usize], place)
                    .scale(big * size)
                    .turn(draw(5, 64) as f32 * 0.1)
                    .sun(tone.sun)
                    .no_shadow()
                    .tag("litter", 0);
            }
            (Kind::Rock | Kind::Crust, 0..=69) if is_even(&tone, at, 6.0) => {
                let turn = laid(tone.rises, 1.0) * turned;
                // The largest whose rim is all under the ground, or none.
                let fits = |scale: &f32| sunk(place, *scale, turn, 6, hump_rim) == 0.0;
                let scale = [1.3, 1.0, 0.7].map(|scale| scale * big).into_iter().find(fits);
                if let (Some(lies), Some(scale)) = (lying(&tone), scale) {
                    d.solid(lies.low, place)
                        .scale(scale * size)
                        .orient(turn)
                        .sun(tone.sun)
                        .no_shadow()
                        .tag("litter", 0);
                }
            }
            _ => stones(d, place, big * 0.9 * size, tone, i * 31 + j),
        }
    }
}

/// How far a knot of the waves' light reaches from its middle.
pub const GLIM_LONG: f32 = 7.0;

/// The three arms of a knot: the way each goes, about, and how long it is, of the
/// longest. The first two lie much along x, one each way.
pub const GLIM_ARMS: [(f32, f32); 3] = [(0.15, 1.0), (3.0, 0.9), (4.6, 0.62)];

/// The faces of one of the three knots of the waves' light: three bent arms from
/// one place, wide there and thinned out to nothing, as the light under waves is
/// a net that is brightest where its lines meet.
fn glim_faces(which: i32, key: (char, i32)) -> Faces {
    const PARTS: i32 = 4;
    let part = |n: i32, salt: u32, low: f32, high: f32| low + (high - low) * (mixed(n, which, salt) % 100) as f32 / 100.0;
    let mut faces = Vec::new();
    for (arm, (heading, long)) in (0..).zip(GLIM_ARMS) {
        let heading = heading + part(arm, 742, -0.3, 0.3);
        let long = GLIM_LONG * long;
        let bend = part(arm, 743, 0.12, 0.3) * if (arm + which) % 2 == 0 { 1.0 } else { -1.0 };
        let (sin, cos) = trig::sin_cos(heading);
        let ring = |k: i32, side: f32| {
            let t = k as f32 / PARTS as f32;
            let half = 0.62 * (1.0 - t) * (1.0 - t * 0.35);
            let (x, y) = (t * long, bend * long * t * t + half * side);
            vec3(x * cos - y * sin, x * sin + y * cos, 0.0)
        };
        for k in 0..PARTS {
            let (a, b, c, d) = (ring(k, -1.0), ring(k + 1, -1.0), ring(k + 1, 1.0), ring(k, 1.0));
            faces.push(([a, b, d], key));
            if k + 1 < PARTS {
                faces.push(([b, c, d], key));
            }
        }
    }
    faces
}

/// The solid of the light the waves throw on ground, one of three, and the sun it has there: `share` of the most it is lighter by.
pub fn glim(tone: Tone, which: usize, share: f32) -> Option<(&'static str, u16)> {
    const LIGHTER: f32 = 0.34;
    let lies = lying(&tone)?;
    let more = LIGHTER * share / STEPS * f32::from(WHOLE);
    Some((lies.glims[which.min(2)], (f32::from(tone.sun) + more).min(f32::from(WHOLE)) as u16))
}
