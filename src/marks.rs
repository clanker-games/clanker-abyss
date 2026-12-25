//! The mark a diver sets on what they look at, for the whole crew to see:
//! ore, a creature, a craft, or a place on the ground. One a member, for a
//! while; set on the same thing again, it goes.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::compass::over_or_under;
use crate::crew::COLORS;
use crate::seabed::floor_height;
use crate::ways::facing;
use crate::{CANVAS_SIZE, World};

/// What a mark's words stand on, darker than the HUD's own back: they have the
/// color of whose mark it is, which is lost on ore that a lamp lights.
pub const WORDS_ON: Color = Color::rgba(4, 14, 24, 225);

/// Steps a mark stands, how far one reaches, and how near two are the same.
const LASTS: u32 = 60 * 25;
const REACH: f32 = 960.0;
const SAME: f32 = 12.0;

/// How far off the line of the eye a thing may be and still be what is meant.
const AIM: f32 = 9.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    /// Whose it is.
    pub member: u8,
    pub at: Vec3,
    pub on: On,
    /// Steps until it goes.
    pub left: u32,
}

/// What a mark is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum On {
    Ore(u32),
    /// A creature, which the mark follows.
    Creature(u32),
    Craft(u32),
    Ground,
}

impl World {
    /// What a member looks at, and where it is: the nearest along the line of
    /// their eyes, or none for open water.
    pub fn looked_at(&self, member: u8) -> Option<(On, Vec3)> {
        let from = self.head(member);
        let (heading, tilt) = self.view_of(member);
        let way = facing(heading, tilt);
        let own = self.crew.get(member).aboard();
        // How far along the line the ground is.
        let mut ground = None;
        for step in 1..=(REACH / 4.0) as i32 {
            let at = from + way * (step as f32 * 4.0);
            if at.z <= floor_height(at.x, at.y) {
                ground = Some((step as f32 * 4.0, On::Ground, at));
                break;
            }
        }
        let limit = ground.map_or(REACH, |(far, ..)| far + 8.0);
        let on_line = |at: Vec3, round: f32| {
            let along = (at - from).dot(way);
            let off = (at - from - way * along).length();
            (along > 0.0 && along <= limit && off <= round + along * 0.02).then_some(along)
        };
        let ore = self.mining.near(from.ground(), REACH).filter(|node| node.left > 0).filter_map(|node| {
            Some((on_line(node.heart(), AIM)?, On::Ore(node.spot), node.heart()))
        });
        let life = self.life.creatures.iter().filter_map(|creature| {
            let balls = creature.balls(self.tuning.life.breed(creature.kind).radius);
            let along = balls.filter_map(|(at, wide)| on_line(at, wide.max(AIM))).min_by(f32::total_cmp);
            Some((along?, On::Creature(creature.id), creature.pos))
        });
        let crafts = (self.crafts.list.iter())
            .filter(|craft| own != Some(craft.id))
            .filter_map(|craft| Some((on_line(craft.pos, 24.0)?, On::Craft(craft.id), craft.pos)));
        ore.chain(life)
            .chain(crafts)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .or(ground)
            .map(|(_, on, at)| (on, at))
    }

    /// Set a member's mark on what they look at, or take it off the thing it
    /// is on already. Where it was set.
    pub(crate) fn set_mark(&mut self, member: u8) -> Option<Vec3> {
        let (on, at) = self.looked_at(member)?;
        let had = self.marks.iter().position(|mark| mark.member == member);
        let old = had.map(|index| self.marks.remove(index));
        let same = |old: &Mark| match on {
            On::Ground => old.on == on && (old.at - at).length() < SAME,
            _ => old.on == on,
        };
        if old.as_ref().is_some_and(same) {
            return None;
        }
        self.marks.push(Mark { member, at, on, left: LASTS });
        Some(at)
    }

    /// One step of every mark: it follows what it is on, and goes with it,
    /// with whose it is, or in its time.
    pub(crate) fn step_marks(&mut self) {
        let mut marks = std::mem::take(&mut self.marks);
        marks.retain_mut(|mark| {
            mark.left = mark.left.saturating_sub(1);
            let there = match mark.on {
                On::Ground => Some(mark.at),
                On::Ore(spot) => (self.mining.at(spot).left > 0).then_some(mark.at),
                On::Craft(id) => self.crafts.get(id).map(|craft| craft.pos),
                On::Creature(id) => {
                    self.life.creatures.iter().find(|creature| creature.id == id).map(|creature| creature.pos)
                }
            };
            mark.at = there.unwrap_or(mark.at);
            mark.left > 0 && there.is_some() && self.crew.get(mark.member).here()
        });
        self.marks = marks;
    }
}

/// The crew's marks as one diver sees them: a frame in the color of whose it
/// is, what it is on, and how far.
pub fn draw(world: &World, member: u8, camera: &Camera3, d: &mut DrawList) {
    let body = world.body(member);
    for mark in &world.marks {
        let shown = camera.project(mark.at, CANVAS_SIZE);
        let Some(at) = shown.filter(|at| at.x > 8.0 && at.x < 632.0 && at.y > 24.0 && at.y < 330.0)
        else {
            continue;
        };
        let color = COLORS[usize::from(mark.member) - 1];
        let tag = u32::from(mark.member);
        let at = vec2(at.x.floor(), at.y.floor());
        // It opens as it is set, so the eye goes to it.
        let new = (LASTS - mark.left).min(12) as f32;
        let wide = 8.0 + (12.0 - new);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = at + vec2(x * wide, y * wide);
            let left = corner.x.min(corner.x - x * 5.0);
            let top = corner.y.min(corner.y - y * 5.0);
            d.rect(Rect::new(left, corner.y, 5.0, 1.0), color).tag("mark", tag);
            d.rect(Rect::new(corner.x, top, 1.0, 5.0), color).tag("mark", tag);
        }
        // One with it under their cross has it named by the cutter's box.
        let middle = vec2(CANVAS_SIZE.0 as f32 / 2.0, CANVAS_SIZE.1 as f32 / 2.0);
        if matches!(mark.on, On::Ore(_)) && (at - middle).length() < 24.0 {
            continue;
        }
        let what = match mark.on {
            On::Ore(spot) => world.mining.at(spot).ore().title(),
            On::Creature(id) => {
                let it = world.life.creatures.iter().find(|creature| creature.id == id);
                it.map_or("DANGER", |it| it.kind.title())
            }
            On::Craft(id) => world.crafts.get(id).map_or("", |craft| craft.kind.title()),
            On::Ground => "HERE",
        };
        let far = ((mark.at - body).length() / 8.0) as i32;
        let said = format!("{what} {far}m");
        let long = said.len() as f32 * 8.0 + 6.0;
        let plate = over_or_under(Rect::new(at.x - long * 0.5, at.y - wide - 14.0, long, 13.0), at.y + wide + 3.0);
        d.round_rect(plate, 3.0, WORDS_ON).tag("mark", tag);
        d.text(vec2(at.x - said.len() as f32 * 4.0, plate.y + 3.0), said, color).tag("mark", tag);
    }
}
