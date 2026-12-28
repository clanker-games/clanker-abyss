//! Building: where the part in a builder's hands would go, whether it may,
//! and taking a piece away.
//!
//! The builder looks and a [`Ghost`] stands at the place nearest their line
//! of sight, already lined up: no turning, no nudging. When it may not go
//! there, [`Why`] is a line that says so. What stands outside and holds nothing up, a
//! turbine, a sentry, a rig, may stand by itself on the ground near a base, [`alone`],
//! or on the base's own cells for who looks right at one.

use engine::prelude::*;

use super::parts::{Goes, Part};
use super::plan::{self, SIDES};
use super::{Base, BaseTuning, CELL, LEVEL, Piece, cell_at};
use crate::craft::deck::Frame;
use crate::craft::hull::Hull;
use crate::craft::look::Paint;
use crate::crew::FIGURE;
use crate::giants;
use crate::seabed;
use crate::sub::wrapped;
use crate::supply::uplink;

/// Why a part may not go where the ghost stands, or a piece not come away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Nothing within reach to build on.
    Nowhere,
    /// By a base, but not beside a piece of it.
    TooNear,
    /// In the floor or a rock.
    Ground,
    /// Past what its legs span.
    TooHigh,
    /// At the surface.
    Surface,
    /// The base would not bear the depth with it.
    TooDeep,
    /// The most pieces, the most bases, or as far as a base goes.
    Full,
    NeedsHotGround,
    /// A sub has no way in from below.
    NoWayBelow,
    /// Something in that wall is in the way of the join.
    WallTaken,
    /// A diver could not swim to it: something stands before that wall, or
    /// would stand before one.
    HatchShut,
    /// A diver or a sub is there.
    Occupied,
    /// It holds things up, or holds the base together.
    Holds,
    /// Parts in its walls and corners come out first.
    NotEmpty,
    /// An extractor or a rig with no ore to cut, and a node that has one.
    NeedsOre,
    HasOne,
    /// As many as the crew may have out.
    Enough,
    /// Rock over it, where its cable would go up.
    Roofed,
    HasUplink,
    /// It belongs to a base, and there is none.
    NeedsBase,
    /// The nearest base is farther than it may stand from one.
    TooFar,
    /// The ground is steep there, or a rock stands on it.
    Rough,
}

impl Why {
    pub const fn title(self) -> &'static str {
        match self {
            Why::Nowhere => "nothing to build on here",
            Why::TooNear => "too near a base: build on to that one",
            Why::Ground => "the ground is in the way: raise it",
            Why::TooHigh => "too high for its legs: lower it",
            Why::Surface => "too near the surface",
            Why::TooDeep => "too deep: add braces or foundations",
            Why::Full => "the base is as big as it gets",
            Why::NeedsHotGround => "it needs hot ground, by a vent",
            Why::NoWayBelow => "a sub must fit in from below",
            Why::WallTaken => "a hatch or window is in that wall",
            Why::HatchShut => "a hatch wants open water before it",
            Why::Occupied => "something is in the way",
            Why::Holds => "the base hangs on it",
            Why::NotEmpty => "take out what is in it first",
            Why::NeedsOre => "it needs ore that stands: a crystal",
            Why::HasOne => "that ore has one on it",
            Why::Enough => "you have as many out as you may",
            Why::Roofed => "its cable wants open water over it",
            Why::HasUplink => "this base has an uplink",
            Why::NeedsBase => "it needs a base: set a foundation first",
            Why::TooFar => "too far from a base: come nearer to one",
            Why::Rough => "it wants level ground with no rock on it",
        }
    }
}

/// The part in a builder's hands, stood where it would go.
#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    /// The base it would join, by its id. None starts a new one.
    pub base: Option<u32>,
    /// The frame it stands in: the base's, or the new one's.
    pub frame: Frame,
    pub part: Part,
    pub cell: [i8; 3],
    pub side: u8,
    /// Where it would stand by itself, as [`Piece::alone`] has it.
    pub alone: Option<[i16; 3]>,
    pub ok: Result<(), Why>,
}

impl Ghost {
    /// Whether it would start a base, and so may be lifted over the ground.
    pub fn starts(&self) -> bool {
        self.base.is_none() && self.alone.is_none() && self.part.goes() != Goes::Ground
    }

    /// The piece it would be, by an id.
    pub fn piece(&self, id: u32) -> Piece {
        Piece { id, part: self.part, cell: self.cell, side: self.side, alone: self.alone }
    }

    /// Its middle, in the frame it stands in.
    pub fn place(&self) -> Vec3 {
        match self.alone {
            Some(_) => self.piece(0).place(),
            None => place_of(self.part, self.cell, self.side),
        }
    }

    /// Its middle, in the sea.
    pub fn middle(&self) -> Vec3 {
        self.frame.to_world(self.place())
    }
}

impl Piece {
    /// The middle of what it is, in the base's own frame.
    pub fn place(&self) -> Vec3 {
        match self.alone {
            Some(_) => self.foot() + vec3(0.0, 0.0, plan::HIGH / 2.0),
            None => place_of(self.part, self.cell, self.side),
        }
    }

    /// Whether it, standing outside, and a box on a base's frame, by its middle, its
    /// half and its foot and top, are in one place. `at` is its foot in that frame.
    fn meets(&self, at: Vec3, middle: Vec2, half: f32, (foot, top): (f32, f32)) -> bool {
        let (wide, tall) = self.part.stands();
        let off = at.ground() - middle;
        off.x.abs() < half + wide && off.y.abs() < half + wide && at.z < top && at.z + tall > foot
    }
}

/// The builder's line of sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub eye: Vec3,
    /// Of length 1.
    pub way: Vec3,
    /// The base and the room the builder is inside, if any.
    pub room: Option<(u32, [i8; 3])>,
    /// How many metres over the ground a first piece is held, past the least.
    pub lift: u8,
}

/// How far a place is off the line of sight, less for one nearer. None past
/// `reach` or behind.
pub fn off_sight(sight: &Sight, at: Vec3, reach: f32) -> Option<f32> {
    let to = at - sight.eye;
    let along = to.dot(sight.way);
    if along < 1.0 || to.length() > reach {
        return None;
    }
    let aside = (to - sight.way * along).length();
    Some(aside / (along + 20.0) + to.length() * 0.0005)
}

/// The middle of what a part is, in the base's own frame.
pub fn place_of(part: Part, cell: [i8; 3], side: u8) -> Vec3 {
    let up = vec3(0.0, 0.0, plan::HIGH / 2.0);
    match part.goes() {
        Goes::Cell | Goes::Yard => plan::middle(part, cell) + up,
        Goes::Wall => {
            let (_, way) = SIDES[side as usize % 4];
            cell_at(cell) + up + vec3(f32::from(way[0]), f32::from(way[1]), 0.0) * plan::ROOM_HALF
        }
        Goes::Corner => plan::corner(cell_at(cell), side) + vec3(0.0, 0.0, 6.0),
        Goes::Ground => vec3(0.0, 0.0, if matches!(part, Part::Turret) { 9.0 } else { 17.0 }),
    }
}

/// Where the part in a builder's hands would go. `busy` says whether a box of
/// the sea, its middle and half its sides, has a diver or a craft in it, and
/// `hot` whether the ground at a place is.
pub fn aim(
    bases: &[Base],
    part: Part,
    sight: &Sight,
    tuning: &BaseTuning,
    busy: &dyn Fn(Vec3, Vec3) -> bool,
    hot: &dyn Fn(Vec2) -> bool,
) -> Option<Ghost> {
    let mut best: Option<(f32, u32, [i8; 3], u8)> = None;
    let mut offer = |base: &Base, cell: [i8; 3], side: u8| {
        let at = base.frame.to_world(place_of(part, cell, side));
        if let Some(off) = off_sight(sight, at, tuning.reach)
            && best.is_none_or(|(least, ..)| off < least)
        {
            best = Some((off, base.id, cell, side));
        }
    };
    for base in bases {
        match part.goes() {
            Goes::Cell | Goes::Yard => {
                for piece in &base.pieces {
                    for cell in beside(part, piece) {
                        if base.at(cell).is_none() {
                            offer(base, cell, 0);
                        }
                    }
                }
            }
            Goes::Wall | Goes::Corner => {
                for piece in &base.pieces {
                    let takes = match piece.part {
                        Part::Room => true,
                        Part::Dome => part.goes() == Goes::Corner,
                        // Its corners are its own.
                        Part::SuitBay => part.goes() == Goes::Wall,
                        _ => false,
                    };
                    // From inside, only the room one stands in; what goes in
                    // a corner only from inside.
                    let here = match sight.room {
                        Some(room) => room == (base.id, piece.cell),
                        None => part.goes() == Goes::Wall,
                    };
                    if !takes || !here {
                        continue;
                    }
                    for side in 0..4 {
                        let free = !base.pieces.iter().any(|held| {
                            held.part.goes() == part.goes()
                                && (held.cell, held.side) == (piece.cell, side)
                        });
                        let open = part.goes() == Goes::Corner || !base.joined(piece, side as usize);
                        let hatch = Piece { id: 0, part, cell: piece.cell, side, alone: None };
                        // A hatch goes to a wall one can swim to.
                        if free && open && !(part == Part::Hatch && shut(base, &hatch)) {
                            offer(base, piece.cell, side);
                        }
                    }
                }
            }
            // `World::aim_works`.
            Goes::Ground => {}
        }
    }
    let joined = best.and_then(|(off, id, cell, side)| {
        let base = bases.iter().find(|base| base.id == id)?;
        let mut ghost = Ghost {
            base: Some(id),
            frame: base.frame,
            part,
            cell,
            side,
            alone: None,
            ok: Ok(()),
        };
        ghost.ok = may_place(Some(base), &ghost, tuning, busy, hot).and_then(|()| clear_of_those_alone(bases, &ghost));
        Some((off, ghost))
    });
    if part.stands_alone() && sight.room.is_none() {
        // On the base for who looks right at a place of it, else where they look.
        let on_it = |least: f32| joined.as_ref().filter(|(off, ghost)| *off < least && ghost.ok.is_ok()).map(|(_, ghost)| ghost.clone());
        let by_itself = || alone(bases, part, sight, tuning, busy, hot);
        return on_it(RIGHT_AT).or_else(|| match by_itself() {
            Some(ghost) if ghost.ok.is_err() => on_it(BY_IT).or(Some(ghost)),
            ghost => ghost,
        }).or(joined.map(|(_, ghost)| ghost));
    }
    joined.map(|(_, ghost)| ghost).or_else(|| begin(bases, part, sight, tuning, busy, hot))
}

/// How far off the line of sight, as [`off_sight`] has it, a place on a base is that is
/// looked right at, and one that is meant where the ground there will not do.
const RIGHT_AT: f32 = 0.14;
const BY_IT: f32 = 0.22;

/// How far the ground under what stands alone rises or falls at the most.
const LEVEL_BY: f32 = 14.0;

/// How far before a hatch, and how far down under a pool, nothing is set.
const BEFORE_A_HATCH: f32 = 18.0;
const UNDER_A_POOL: f32 = 80.0;

/// A part that stands by itself on the ground the builder looks at, on the frame of the
/// nearest base. None where they look at no ground in reach.
fn alone(
    bases: &[Base],
    part: Part,
    sight: &Sight,
    tuning: &BaseTuning,
    busy: &dyn Fn(Vec3, Vec3) -> bool,
    hot: &dyn Fn(Vec2) -> bool,
) -> Option<Ghost> {
    let steps = (tuning.reach / 4.0) as i32;
    let ground = (1..=steps).map(|step| sight.eye + sight.way * (step as f32 * 4.0)).find(|at| {
        at.z <= seabed::floor_height(at.x, at.y)
    })?;
    let far = |base: &Base| base.nearest(base.frame.to_local(ground)).map_or(f32::MAX, |(_, far)| far);
    let base = bases.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
    let frame = base.map_or(Frame::new(ground, trig::atan2(sight.way.y, sight.way.x)), |base| base.frame);
    // On the highest ground under it: its legs go down to the rest.
    let wide = part.stands().0 * 0.8;
    let under = [(0.0, 0.0), (wide, wide), (wide, -wide), (-wide, wide), (-wide, -wide)].map(|(x, y)| {
        let at = frame.to_world(frame.to_local(ground) + vec3(x, y, 0.0));
        seabed::floor_height(at.x, at.y)
    });
    let (low, high) = under.iter().fold((f32::MAX, f32::MIN), |(low, high), z| (low.min(*z), high.max(*z)));
    let foot = frame.to_local(ground.ground().at_height(high));
    let whole = |v: f32| v.round().clamp(-30000.0, 30000.0) as i16;
    let mut ghost = Ghost {
        base: base.map(|base| base.id),
        frame,
        part,
        cell: [0; 3],
        side: 0,
        alone: Some([whole(foot.x), whole(foot.y), foot.z.ceil() as i16]),
        ok: Ok(()),
    };
    ghost.ok = match base {
        None => Err(Why::NeedsBase),
        Some(base) if far(base) > tuning.near => Err(Why::TooFar),
        Some(_) if high - low > LEVEL_BY => Err(Why::Rough),
        Some(base) => may_stand(bases, base, &ghost, tuning, busy, hot),
    };
    Some(ghost)
}

/// Whether a part may stand by itself where its ghost does, on ground that is level.
fn may_stand(
    bases: &[Base],
    base: &Base,
    ghost: &Ghost,
    tuning: &BaseTuning,
    busy: &dyn Fn(Vec3, Vec3) -> bool,
    hot: &dyn Fn(Vec2) -> bool,
) -> Result<(), Why> {
    let piece = ghost.piece(0);
    let (wide, tall) = piece.part.stands();
    let foot = base.frame.to_world(piece.foot());
    let heart = foot + vec3(0.0, 0.0, tall / 2.0);
    if base.pieces.len() >= tuning.pieces {
        return Err(Why::Full);
    }
    if foot.z + tall.max(LEVEL) > -24.0 {
        return Err(Why::Surface);
    }
    if giants::in_giant(heart, wide.max(10.0)) || seabed::blocked(foot + vec3(0.0, 0.0, wide.min(9.0) + 4.0), wide.min(9.0)) {
        return Err(Why::Rough);
    }
    if busy(heart, vec3(wide, wide, tall / 2.0)) {
        return Err(Why::Occupied);
    }
    for base in bases {
        for held in &base.pieces {
            clear_of(held, &piece, base.frame.to_local(foot))?;
        }
    }
    if piece.part == Part::HeatTap && !hot(foot.ground()) {
        return Err(Why::NeedsHotGround);
    }
    let was = base.stats(tuning).rated;
    let mut after = base.clone();
    after.pieces.push(piece);
    let rated = after.stats(tuning).rated;
    if after.depth() > rated && rated < was {
        return Err(Why::TooDeep);
    }
    Ok(())
}

/// Whether what stands alone, its foot at `at` in a base's frame, is clear of a piece of
/// that base: not in it, nor before its hatch or in the way in to its pool.
fn clear_of(held: &Piece, piece: &Piece, at: Vec3) -> Result<(), Why> {
    if held.alone.is_some() {
        let foot = held.foot();
        let (wide, tall) = held.part.stands();
        return if piece.meets(at, foot.ground(), wide, (foot.z, foot.z + tall)) { Err(Why::Occupied) } else { Ok(()) };
    }
    for cell in held.cells() {
        let middle = cell_at(cell);
        if piece.meets(at, middle.ground(), CELL / 2.0, (middle.z - 4.0, middle.z + LEVEL)) {
            return Err(Why::Occupied);
        }
        let under = held.part == Part::DockPool && piece.meets(at, middle.ground(), CELL / 2.0, (middle.z - UNDER_A_POOL, middle.z));
        if under {
            return Err(Why::NoWayBelow);
        }
    }
    if held.part == Part::Hatch {
        let out = plan::hatch_out(held);
        if piece.meets(at, out.ground(), BEFORE_A_HATCH, (out.z - 12.0, out.z + LEVEL)) {
            return Err(Why::HatchShut);
        }
    }
    Ok(())
}

/// Whether a piece for a base's lattice is clear of all that stands alone.
fn clear_of_those_alone(bases: &[Base], ghost: &Ghost) -> Result<(), Why> {
    let set = ghost.piece(0);
    for base in bases {
        for piece in base.pieces.iter().filter(|piece| piece.alone.is_some()) {
            let at = ghost.frame.to_local(base.frame.to_world(piece.foot()));
            clear_of(&set, piece, at)?;
        }
    }
    Ok(())
}

/// The cells a part could fill beside a piece: to its sides, and for a shaft
/// or a foundation's load, over and under it.
fn beside(part: Part, piece: &Piece) -> Vec<[i8; 3]> {
    let mut cells = Vec::new();
    let across = part.across();
    for [x, y, level] in piece.cells() {
        // One that fills more cells may stand to a side by any of them.
        for back in 0..across {
            cells.extend([
                [x + 1, y - back, level],
                [x - across, y - back, level],
                [x - back, y + 1, level],
                [x - back, y - across, level],
            ]);
        }
        let (over, under) = stacks(part, piece.part);
        for (there, level) in [(over, level + 1), (under, level - 1)] {
            for (i, j) in (0..across).flat_map(|i| (0..across).map(move |j| (i, j))).filter(|_| there) {
                cells.push([x - i, y - j, level]);
            }
        }
    }
    cells
}

/// Whether a part may stand on a piece, and whether it may go under it.
const fn stacks(part: Part, piece: Part) -> (bool, bool) {
    match (part, piece) {
        // On a platform stands anything; and a platform goes under what has air.
        (Part::Foundation, under) => (false, matches!(under.goes(), Goes::Cell)),
        (_, Part::Foundation) => (true, false),
        // What has air stands on what has air, with a ladder between: but a pool
        // wants open water under it.
        (Part::DockPool, _) => (false, false),
        (over, Part::DockPool) => (matches!(over.goes(), Goes::Cell | Goes::Yard), false),
        (over, _) if matches!(over.goes(), Goes::Cell) => {
            let on = matches!(piece.goes(), Goes::Cell);
            (on, on)
        }
        // A gun, a lamp or a turbine stands on a roof, but not on one of glass, nor
        // on a passage's.
        (over, Part::Room) => (matches!(over, Part::Lamp | Part::Sentry | Part::Turbine), false),
        _ => (false, false),
    }
}

/// How far over the ground a first piece's floor is at the least, and how much more
/// each metre a builder lifts it is.
const LEAST: f32 = 5.0;
pub const METRE: f32 = 8.0;

/// The first piece of a new base, on the ground the builder looks at, or as far over
/// it as they lift it.
fn begin(
    bases: &[Base],
    part: Part,
    sight: &Sight,
    tuning: &BaseTuning,
    busy: &dyn Fn(Vec3, Vec3) -> bool,
    hot: &dyn Fn(Vec2) -> bool,
) -> Option<Ghost> {
    if !matches!(part, Part::Foundation | Part::Room | Part::Dome | Part::DockPool) || sight.room.is_some() {
        return None;
    }
    let steps = (tuning.reach / 4.0) as i32;
    let ground = (1..=steps).map(|step| sight.eye + sight.way * (step as f32 * 4.0)).find(|at| {
        at.z <= seabed::floor_height(at.x, at.y)
    })?;
    // Squared to the eighth of a turn the builder faces.
    let eighth = std::f32::consts::FRAC_PI_4;
    let heading = wrapped((trig::atan2(sight.way.y, sight.way.x) / eighth).round() * eighth);
    let mut frame = Frame::new(ground, heading);
    // Its floor clears the highest ground under it.
    let under = |x: f32, y: f32| {
        let at = frame.to_world(vec3(x, y, 0.0));
        seabed::floor_height(at.x, at.y)
    };
    let half = CELL / 2.0;
    let top = [(0.0, 0.0), (half, half), (half, -half), (-half, half), (-half, -half)]
        .into_iter()
        .map(|(x, y)| under(x, y))
        .fold(f32::MIN, f32::max);
    frame.pos.z = top + LEAST + f32::from(sight.lift) * METRE;
    let mut ghost = Ghost {
        base: None,
        frame,
        part,
        cell: [0, 0, 0],
        side: 0,
        alone: None,
        ok: Ok(()),
    };
    ghost.ok = if bases.len() >= tuning.most {
        Err(Why::Full)
    } else if (bases.iter()).any(|base| (base.frame.pos - frame.pos).length() < tuning.apart) {
        Err(Why::TooNear)
    } else {
        may_place(None, &ghost, tuning, busy, hot).and_then(|()| clear_of_those_alone(bases, &ghost))
    };
    Some(ghost)
}

/// Whether a ghost may become a piece.
pub fn may_place(
    base: Option<&Base>,
    ghost: &Ghost,
    tuning: &BaseTuning,
    busy: &dyn Fn(Vec3, Vec3) -> bool,
    hot: &dyn Fn(Vec2) -> bool,
) -> Result<(), Why> {
    let piece = ghost.piece(0);
    if let Some(base) = base {
        if base.pieces.len() >= tuning.pieces {
            return Err(Why::Full);
        }
        if piece.cells().any(|cell| base.at(cell).is_some()) {
            return Err(Why::Occupied);
        }
        for cell in piece.cells() {
            let [x, y, level] = cell;
            if x.abs() > tuning.wide || y.abs() > tuning.wide || level.abs() > tuning.tall
            {
                return Err(Why::Full);
            }
        }
        // A join opens a wall: nothing may be in it.
        if piece.airy() && walls_toward(base, &piece) {
            return Err(Why::WallTaken);
        }
        // A hatch opens on water a diver can swim in, and it stays so.
        if piece.part == Part::Hatch {
            if shut(base, &piece) {
                return Err(Why::HatchShut);
            }
        } else if piece.part.goes() == Goes::Yard {
            let shuts = |held: &Piece| held.part == Part::Hatch && piece.cells().any(|cell| cell == before(held));
            if base.pieces.iter().any(shuts) {
                return Err(Why::HatchShut);
            }
        }
        // What hangs under a pool room is a sub's way in.
        let under_pool = |cell: [i8; 3]| {
            base.at([cell[0], cell[1], cell[2] + 1])
                .is_some_and(|over| over.part == Part::DockPool)
        };
        if piece.cells().any(under_pool) {
            return Err(Why::NoWayBelow);
        }
    }
    for cell in piece.cells() {
        // What stands on another piece has no legs of its own.
        let stood = base.is_some_and(|base| base.at([cell[0], cell[1], cell[2] - 1]).is_some());
        clear_of_ground(&ghost.frame, cell, ghost.part, stood, tuning)?;
        let at = ghost.frame.to_world(cell_at(cell) + vec3(0.0, 0.0, LEVEL / 2.0));
        if busy(at, vec3(CELL / 2.0, CELL / 2.0, LEVEL / 2.0)) {
            return Err(Why::Occupied);
        }
    }
    if ghost.part == Part::DockPool {
        let middle = plan::middle(Part::DockPool, ghost.cell);
        for (x, y) in [(0.0, 0.0), (24.0, 14.0), (24.0, -14.0), (-24.0, 14.0), (-24.0, -14.0)] {
            let at = ghost.frame.to_world(middle + vec3(x, y, plan::DROP - 10.0));
            if seabed::blocked(at, 2.0) {
                return Err(Why::NoWayBelow);
            }
        }
        let below = |cell: [i8; 3]| {
            base.is_some_and(|base| base.at([cell[0], cell[1], cell[2] - 1]).is_some())
        };
        if piece.cells().any(below) {
            return Err(Why::NoWayBelow);
        }
    }
    if ghost.part == Part::Uplink {
        uplink::may_stand(base, &ghost.frame, ghost.cell, ghost.side)?;
    }
    if ghost.part == Part::HeatTap && !hot(ghost.middle().ground()) {
        return Err(Why::NeedsHotGround);
    }
    // The base as it would be must bear the depth.
    let mut after = match base {
        Some(base) => base.clone(),
        None => found(0, ghost.frame, tuning),
    };
    let was = after.stats(tuning).rated;
    after.pieces.push(piece);
    let rated = after.stats(tuning).rated;
    if after.depth() > rated && rated < was {
        return Err(Why::TooDeep);
    }
    Ok(())
}

/// The cell before the wall that a piece is in.
fn before(piece: &Piece) -> [i8; 3] {
    let (_, way) = SIDES[piece.side as usize % 4];
    [piece.cell[0] + way[0], piece.cell[1] + way[1], piece.cell[2]]
}

/// Whether a hatch would open on a piece, the ground or a rock.
fn shut(base: &Base, hatch: &Piece) -> bool {
    let out = base.frame.to_world(plan::hatch_out(hatch));
    base.at(before(hatch)).is_some() || seabed::blocked(out, FIGURE.radius + 1.0)
}

/// Whether a hatch or a window is in a wall a new piece would join.
fn walls_toward(base: &Base, piece: &Piece) -> bool {
    piece.cells().any(|[x, y, level]| {
        SIDES.iter().enumerate().any(|(side, (_, way))| {
            let beside = [x + way[0], y + way[1], level];
            let toward = (side as u8 + 2) % 4;
            base.pieces.iter().any(|held| {
                held.part.goes() == Goes::Wall && held.cell == beside && held.side == toward
            })
        })
    })
}

/// Whether a cell stands over the ground, within its legs' reach, and under
/// the surface.
fn clear_of_ground(
    frame: &Frame,
    cell: [i8; 3],
    part: Part,
    stood: bool,
    tuning: &BaseTuning,
) -> Result<(), Why> {
    let middle = cell_at(cell);
    let half = CELL / 2.0 - 1.0;
    let mut lowest = f32::MAX;
    for (x, y) in [(0.0, 0.0), (half, half), (half, -half), (-half, half), (-half, -half)] {
        let at = frame.to_world(middle + vec3(x, y, 0.0));
        let floor = seabed::floor_height(at.x, at.y);
        // A platform may bed into a rise a little; a room may not.
        let bedded = if part == Part::Foundation { 14.0 } else { 0.5 };
        if at.z + bedded < floor {
            return Err(Why::Ground);
        }
        lowest = lowest.min(floor);
        if at.z + LEVEL > -24.0 {
            return Err(Why::Surface);
        }
    }
    let heart = frame.to_world(middle + vec3(0.0, 0.0, LEVEL / 2.0));
    // A platform goes over rocks, but not through what is giant.
    if giants::in_giant(heart, 20.0) || part != Part::Foundation && seabed::blocked(heart, 9.0) {
        return Err(Why::Ground);
    }
    let level_down = f32::from(cell[2]) * LEVEL;
    if !stood && frame.pos.z + level_down - lowest > tuning.legs {
        return Err(Why::TooHigh);
    }
    Ok(())
}

/// A base with nothing built yet.
pub fn found(id: u32, frame: Frame, tuning: &BaseTuning) -> Base {
    let mut base = Base {
        id,
        frame,
        pieces: Vec::new(),
        hull: Hull {
            points: tuning.points,
            power: 0.0,
            water: Vec::new(),
            breaches: Vec::new(),
            shut: 0,
            strain: 0,
            pumps: true,
            out: false,
        },
        air: 1.0,
        trim: Paint::Amber,
    };
    base.hull.power = base.stats(tuning).power * 0.5;
    base
}

/// Set a ghost that may be placed in its place. The new piece's id, and the
/// base's.
pub fn place(bases: &mut Vec<Base>, ghost: &Ghost, ids: &mut Ids, tuning: &BaseTuning) -> (u32, u32) {
    let base = match ghost.base {
        Some(id) => bases.iter().position(|base| base.id == id),
        None => None,
    };
    let base = match base {
        Some(at) => &mut bases[at],
        None => {
            let id = ids.next_id();
            bases.push(found(id, ghost.frame, tuning));
            bases.last_mut().expect("just pushed")
        }
    };
    let id = ids.next_id();
    let piece = ghost.piece(id);
    let doors = shut_joins(base);
    base.pieces.push(piece);
    if piece.airy() {
        base.hull.water.push(0.0);
    }
    shut_again(base, &doors);
    (base.id, id)
}

/// The piece a builder looks at, by its base's place in the list and its id.
pub fn pointed(bases: &[Base], sight: &Sight, tuning: &BaseTuning) -> Option<(usize, u32)> {
    let mut best: Option<(f32, usize, u32)> = None;
    for (index, base) in bases.iter().enumerate() {
        for piece in &base.pieces {
            // From inside, what is in this room; the room itself from outside.
            let here = match sight.room {
                Some(room) => {
                    room == (base.id, piece.cell)
                        && matches!(piece.part.goes(), Goes::Wall | Goes::Corner)
                }
                None => piece.part.goes() != Goes::Corner,
            };
            let at = base.frame.to_world(piece.place());
            if here
                && let Some(off) = off_sight(sight, at, tuning.reach)
                && off < 0.45
                && best.is_none_or(|(least, ..)| off < least)
            {
                best = Some((off, index, piece.id));
            }
        }
    }
    best.map(|(_, index, id)| (index, id))
}

/// Whether a piece may be taken away. `near` is how far from the rest what stands alone
/// may be, and `busy` is as in [`aim`].
pub fn may_take(base: &Base, id: u32, near: f32, busy: &dyn Fn(Vec3, Vec3) -> bool) -> Result<(), Why> {
    let Some(piece) = base.pieces.iter().find(|piece| piece.id == id) else {
        return Err(Why::Nowhere);
    };
    if matches!(piece.part.goes(), Goes::Wall | Goes::Corner) {
        return Ok(());
    }
    let inside = |held: &&Piece| {
        matches!(held.part.goes(), Goes::Wall | Goes::Corner) && piece.fills(held.cell)
    };
    if piece.airy() && base.pieces.iter().any(|held| inside(&held)) {
        return Err(Why::NotEmpty);
    }
    for cell in piece.cells() {
        let at = base.frame.to_world(cell_at(cell) + vec3(0.0, 0.0, LEVEL / 2.0));
        if piece.airy() && busy(at, vec3(CELL / 2.0, CELL / 2.0, LEVEL / 2.0)) {
            return Err(Why::Occupied);
        }
    }
    // What stands alone stands by some other piece, too.
    let by_another = |held: &Piece| {
        let rest = base.pieces.iter().filter(|own| own.id != id && own.cells().next().is_some());
        rest.into_iter().any(|own| (own.foot() - held.foot()).length() <= near)
    };
    let left_alone = piece.alone.is_none() && base.pieces.iter().filter(|held| held.alone.is_some()).any(|held| !by_another(held));
    if left_alone || !holds_without(base, id) {
        return Err(Why::Holds);
    }
    Ok(())
}

/// Whether a base is still one, cell beside cell, without a piece.
fn holds_without(base: &Base, id: u32) -> bool {
    let cells: Vec<[i8; 3]> = (base.pieces.iter())
        .filter(|piece| piece.id != id)
        .flat_map(Piece::cells)
        .collect();
    let Some(first) = cells.first() else {
        return true;
    };
    let mut reached = vec![*first];
    let mut at = 0;
    while at < reached.len() {
        let from = reached[at];
        at += 1;
        for cell in &cells {
            let apart: i32 = (0..3).map(|i| i32::from((cell[i] - from[i]).abs())).sum();
            if apart == 1 && !reached.contains(cell) {
                reached.push(*cell);
            }
        }
    }
    reached.len() == cells.len()
}

/// Take a piece that [`may_take`] allows away. Its part, to go back to the
/// stores. A base with no piece left is gone from the list.
pub fn take(bases: &mut Vec<Base>, index: usize, id: u32) -> Option<Part> {
    let base = bases.get_mut(index)?;
    let at = base.pieces.iter().position(|piece| piece.id == id)?;
    let doors = shut_joins(base);
    let piece = base.pieces[at];
    if piece.airy() {
        let room = base.airy().position(|own| own.id == id)?;
        base.hull.water.remove(room);
        base.hull.breaches.retain(|breach| breach.room as usize != room);
        for breach in &mut base.hull.breaches {
            breach.room -= u8::from(breach.room as usize > room);
        }
    }
    base.pieces.remove(at);
    shut_again(base, &doors);
    if base.pieces.is_empty() {
        bases.remove(index);
    }
    Some(piece.part)
}

/// The shut doors of a base by the pieces they join: a door's place in the
/// deck's list changes when a piece comes or goes, the pieces' ids do not.
fn shut_joins(base: &Base) -> Vec<(u32, u32)> {
    let ids: Vec<u32> = base.airy().map(|piece| piece.id).collect();
    let inside = plan::inside(base);
    (inside.doors.iter().enumerate())
        .filter(|(index, _)| crate::craft::deck::is_shut(base.hull.shut, *index))
        .map(|(_, door)| (ids[door.rooms.0], ids[door.rooms.1]))
        .collect()
}

fn shut_again(base: &mut Base, joins: &[(u32, u32)]) {
    let ids: Vec<u32> = base.airy().map(|piece| piece.id).collect();
    let inside = plan::inside(base);
    base.hull.shut = 0;
    for (index, door) in inside.doors.iter().enumerate().take(64) {
        if joins.contains(&(ids[door.rooms.0], ids[door.rooms.1])) {
            base.hull.shut |= 1 << index;
        }
    }
}
