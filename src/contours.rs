//! The ground of the chart as flat shapes, one inside another as the lines of a map are,
//! so a window of any size draws it sharp. `src/chart.txt` has them: a line for a shape,
//! its color and the places round it in 16ths of a pixel, the largest first, and last of
//! all the slopes that lie to the light and away from it. `cargo run -q --release
//! --example seabed` writes it from the shape of the sea.

use std::sync::OnceLock;

use engine::prelude::*;

/// The steps of a pixel a place is written in.
const STEPS: f32 = 16.0;
/// The most places of a shape, under the most the engine takes.
const MOST: usize = 1000;
/// The smallest shape that is kept, and the smallest slope, in pixels of its area.
const LEAST: f32 = 3.0;
const LEAST_SLOPE: f32 = 9.0;
/// The smallest at the water's line: a rock that stands out of the sea is no water.
const LEAST_LAND: f32 = 0.5;
/// What lies past the edge: lower than any ground.
const PAST: f32 = -1e9;
/// A slope to the light and one away from it, by what it rises in two pixels to the
/// south-east.
const SLOPE: f32 = 9.0;
const LIT: Color = Color::rgba(140, 205, 225, 28);
const SHADED: Color = Color::rgba(4, 16, 34, 44);

/// The places and the colors of `src/chart.txt`.
pub(crate) fn shapes() -> &'static [(Vec<Vec2>, Color)] {
    static SHAPES: OnceLock<Vec<(Vec<Vec2>, Color)>> = OnceLock::new();
    SHAPES.get_or_init(|| include_str!("chart.txt").lines().filter_map(crate::icons::shape).map(|(color, places)| (places.iter().map(|at| *at * (1.0 / STEPS)).collect(), color)).collect())
}

/// Heights over a grid of `size`, with the ring of what is past the edge round it.
struct Grid {
    size: (usize, usize),
    of: Vec<f32>,
}

impl Grid {
    fn new(size: (usize, usize), at: impl Fn(usize, usize) -> f32) -> Grid {
        let (wide, high) = (size.0 + 2, size.1 + 2);
        let inner = |n: usize, side: usize| (1..=side).contains(&n);
        let of = (0..wide * high).map(|n| (n % wide, n / wide)).map(|(x, y)| if inner(x, size.0) && inner(y, size.1) { at(x - 1, y - 1) } else { PAST }).collect();
        Grid { size: (wide, high), of }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        self.of[y * self.size.0 + x]
    }

    /// The closed lines at a level. One with what is higher inside it goes round so that
    /// its area is over 0, and one with what is lower so that it is under 0.
    fn lines(&self, level: f32) -> Vec<Vec<Vec2>> {
        let (wide, high) = self.size;
        // An edge of the grid by the node it begins at, and whether it goes down.
        let id = |x: usize, y: usize, down: usize| (y * wide + x) * 2 + down;
        let mut next = vec![usize::MAX; wide * high * 2];
        for (x, y) in (0..high - 1).flat_map(|y| (0..wide - 1).map(move |x| (x, y))) {
            let over = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)].map(|(x, y)| self.at(x, y) >= level);
            let edges = [id(x, y, 0), id(x + 1, y, 1), id(x, y + 1, 0), id(x, y, 1)];
            // Round the cell: from where it goes out of what is higher to where it is next in it.
            for n in (0..4).filter(|n| over[*n] && !over[(n + 1) % 4]) {
                let back = (1..4).map(|by| (n + by) % 4).find(|n| !over[*n] && over[(n + 1) % 4]).expect("what goes out comes in");
                next[edges[n]] = edges[back];
            }
        }
        let place = |edge: usize| {
            let (x, y, down) = (edge / 2 % wide, edge / 2 / wide, edge % 2);
            let (a, b) = (self.at(x, y), self.at(x + 1 - down, y + down));
            let share = ((level - a) / (b - a)).clamp(0.0, 1.0);
            let at = vec2(x as f32, y as f32) + if down == 1 { vec2(0.0, share) } else { vec2(share, 0.0) };
            at - vec2(1.0, 1.0)
        };
        let mut lines = Vec::new();
        for start in 0..next.len() {
            let (mut edge, mut line) = (start, Vec::new());
            while next[edge] != usize::MAX {
                line.push(place(edge));
                edge = std::mem::replace(&mut next[edge], usize::MAX);
            }
            if line.len() > 2 {
                lines.push(line);
            }
        }
        lines
    }
}

fn area(line: &[Vec2]) -> f32 {
    let ends = line.iter().zip(line.iter().cycle().skip(1));
    ends.map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f32>() * 0.5
}

/// A closed line with no more places than it needs: none that it leaves is farther from it
/// than a share of a pixel, and a little more where it would have too many.
fn simpler(line: &[Vec2]) -> Vec<Vec2> {
    let half = (0..line.len()).max_by(|a, b| (line[*a] - line[0]).length().total_cmp(&(line[*b] - line[0]).length())).unwrap_or(0);
    let round: Vec<Vec2> = line.iter().copied().chain([line[0]]).collect();
    let mut off = 0.16;
    loop {
        let mut kept = vec![false; round.len()];
        (kept[0], kept[half]) = (true, true);
        let mut left = vec![(0, half), (half, round.len() - 1)];
        while let Some((a, b)) = left.pop() {
            let (from, way) = (round[a], round[b] - round[a]);
            let long = way.length();
            let far = |n: usize| {
                let to = round[n] - from;
                if long < 1e-3 { to.length() } else { (to.x * way.y - to.y * way.x).abs() / long }
            };
            if let Some(n) = (a + 1..b).max_by(|m, n| far(*m).total_cmp(&far(*n))).filter(|n| far(*n) > off) {
                kept[n] = true;
                left.extend([(a, n), (n, b)]);
            }
        }
        // The last is the first again.
        let few: Vec<Vec2> = round.iter().zip(&kept).take(line.len()).filter(|(_, kept)| **kept).map(|(at, _)| *at).collect();
        if few.len() <= MOST {
            return few;
        }
        off *= 1.3;
    }
}

fn holds(line: &[Vec2], at: Vec2) -> bool {
    let ends = line.iter().zip(line.iter().cycle().skip(1));
    ends.filter(|(a, b)| (a.y > at.y) != (b.y > at.y) && at.x < (b.x - a.x) * (at.y - a.y) / (b.y - a.y) + a.x).count() % 2 == 1
}

/// The shapes of what is over a level, each with the holes in it joined to its edge.
fn regions(grid: &Grid, level: f32) -> Vec<Vec<Vec2>> {
    let lines = grid.lines(level).into_iter().filter(|line| area(line).abs() >= LEAST_SLOPE);
    let (outer, holes): (Vec<_>, Vec<_>) = lines.partition(|line| area(line) > 0.0);
    let mut outer: Vec<Vec<Vec2>> = outer.iter().map(|line| simpler(line)).collect();
    outer.sort_by(|a, b| area(a).total_cmp(&area(b)));
    let whole = outer.clone();
    for hole in holes {
        let hole = simpler(&hole);
        // The smallest that holds it is the one it is in.
        let Some(n) = whole.iter().position(|line| holds(line, hole[0])) else { continue };
        if outer[n].len() + hole.len() + 2 > MOST {
            continue;
        }
        let pairs = (0..outer[n].len()).flat_map(|a| (0..hole.len()).map(move |b| (a, b)));
        let near = |&(a, b): &(usize, usize)| (outer[n][a] - hole[b]).length();
        let Some((a, b)) = pairs.min_by(|one, other| near(one).total_cmp(&near(other))) else { continue };
        let there: Vec<Vec2> = hole[b..].iter().chain(&hole[..=b]).copied().chain([outer[n][a]]).collect();
        outer[n].splice(a + 1..a + 1, there);
    }
    outer
}

/// What is in `src/chart.txt`: the shapes of heights over a grid of `size`, by the levels
/// between `colors`, the highest first.
pub(crate) fn drawing(size: (usize, usize), heights: &[f32], levels: &[f32], colors: &[Color]) -> String {
    // Dry ground and what is beside it is never lower than it is, or a small islet would be
    // drawn as water.
    let by_land = |n: usize| {
        let (x, y) = (n % size.0, n / size.0);
        (y.saturating_sub(1)..(y + 2).min(size.1)).any(|y| (x.saturating_sub(1)..(x + 2).min(size.0)).any(|x| heights[y * size.0 + x] >= 0.0))
    };
    let soft: Vec<f32> = softened(size, heights).into_iter().enumerate().map(|(n, soft)| if by_land(n) { soft.max(heights[n]) } else { soft }).collect();
    let of = |x: usize, y: usize| soft[y.min(size.1 - 1) * size.0 + x.min(size.0 - 1)];
    let grid = Grid::new(size, of);
    let mut shapes: Vec<((i64, i32), Vec<Vec2>, Color)> = Vec::new();
    for (n, level) in levels.iter().enumerate() {
        for line in grid.lines(*level) {
            let area = area(&line);
            if area.abs() >= if *level == 0.0 { LEAST_LAND } else { LEAST } {
                // Of two of one size, as those round all of the map, the one that is in the
                // other comes later: the higher of two hills, the deeper of two holes.
                let (color, later) = if area > 0.0 { (n, -(n as i32)) } else { (n + 1, n as i32) };
                shapes.push(((-area.abs().round() as i64, later), simpler(&line), colors[color]));
            }
        }
    }
    shapes.sort_by_key(|shape| shape.0);
    let rise = |x: usize, y: usize| of(x + 1, y + 1) - of(x.saturating_sub(1), y.saturating_sub(1));
    for (sign, color) in [(1.0, LIT), (-1.0, SHADED)] {
        let slopes = Grid::new(size, |x, y| rise(x, y) * sign);
        shapes.extend(regions(&slopes, SLOPE).into_iter().map(|line| ((0, 0), line, color)));
    }
    let (right, low) = (size.0 as f32 - 1.0, size.1 as f32 - 1.0);
    let whole = vec![vec2(0.0, 0.0), vec2(right, 0.0), vec2(right, low), vec2(0.0, low)];
    let mut text = String::new();
    for (line, color) in [(whole, colors[colors.len() - 1])].into_iter().chain(shapes.into_iter().map(|(_, line, color)| (line, color))) {
        text += &format!("{:02x}{:02x}{:02x}{:02x}", color.r, color.g, color.b, color.a);
        for at in line {
            text += &format!(" {},{}", (at.x * STEPS).round(), (at.y * STEPS).round());
        }
        text.push('\n');
    }
    text
}

/// The heights with each a little of those beside it, or a map has a speck for each stone.
fn softened(size: (usize, usize), heights: &[f32]) -> Vec<f32> {
    let mut all = heights.to_vec();
    for by in [1, size.0, 1, size.0] {
        let was = all.clone();
        for (n, one) in all.iter_mut().enumerate() {
            let (at, most) = if by == 1 { (n % size.0, size.0) } else { (n / size.0, size.1) };
            let before = if at == 0 { was[n] } else { was[n - by] };
            let after = if at + 1 == most { was[n] } else { was[n + by] };
            *one = (before + was[n] * 2.0 + after) * 0.25;
        }
    }
    all
}
