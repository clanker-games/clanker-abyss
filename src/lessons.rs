//! What a new crew is asked to do next, one thing at a time.
//!
//! The list is the crew's, not a player's: whoever does a thing does it for
//! all, and a friend who comes in late sees what the crew is at. A step is
//! done when the world shows it done, so nobody who knows the way is held
//! back. The words are over the line of what `use` does, with a mark where to
//! go and how far.
//!
//! To add a step, give [`FIRST_DAY`] one where it belongs, or [`LESSONS`] a
//! lesson of its own, and say in [`place`] where it points, if it does.

use engine::prelude::*;

use crate::craft::{Craft, Does};
use crate::crew::At;
use crate::ways::wrapped;
use crate::{CANVAS_SIZE, World};

type Step = LessonStep<World>;

/// From the deck to the first ore paid for.
const FIRST_DAY: Lesson<World> = Lesson::new(
    "first_day",
    |w| w.mined == 0 && !w.crew.here().is_empty(),
    &[
        Step::new("first_dive", "Dive off the side of the boat", |w| {
            w.crew.divers.iter().any(|diver| diver.here() && diver.at == At::Water)
        }),
        Step::new("first_cut", "Hold {mine} on ore to cut it loose", |w| w.mined > 0),
        Step::new("first_stow", "Stow the ore in the locker aboard", World::has_banked),
    ],
);

pub const LESSONS: &[Lesson<World>] = &[FIRST_DAY];

/// Where a step's mark points for a diver at `body`, if it points anywhere.
fn place(world: &World, step: &str, body: Vec3) -> Option<Vec3> {
    let home = world.crafts.home();
    match step {
        "first_cut" => world
            .mining
            .near(body.ground(), 700.0)
            .filter(crate::mining::Node::is_cut)
            .map(|node| node.heart())
            .min_by(|a, b| (*a - body).length().total_cmp(&(*b - body).length())),
        "first_stow" => station(home, Does::Store, world.tick),
        _ => None,
    }
}

/// Where a craft's station of a kind is in the world.
fn station(craft: &Craft, does: Does, tick: u32) -> Option<Vec3> {
    let station = craft.kind.stations().iter().find(|station| station.does == does)?;
    Some(craft.pose(tick).to_world(station.at + vec3(0.0, 0.0, 14.0)))
}

/// The line of what is next and its mark, for one diver.
pub fn draw(world: &World, member: u8, camera: &Camera3, d: &mut DrawList) {
    let diver = world.crew.get(member);
    let Some(now) = world.lessons.now(LESSONS).filter(|_| diver.awake() && diver.screen.is_none())
    else {
        return;
    };
    let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    let body = world.body(member);
    let to = place(world, now.step.name, body);
    let mut said = now.step.text.to_string();
    if let Some(to) = to {
        said = format!("{said}  {}m", ((to - body).length() / 8.0) as i32);
    }
    let long = buttons::shown_len(&said) as f32 * 8.0;
    let x = (wide / 2.0 - long / 2.0).floor();
    d.rect(Rect::new(x - 5.0, 281.0, long + 10.0, 13.0), BACK).tag("lesson", 0);
    d.text(vec2(x, 284.0), said, LINE).tag("lesson", 0);

    let Some(to) = to else { return };
    let lift = bob(now.age);
    let shows = |at: &Vec2| at.x > 12.0 && at.x < wide - 12.0 && at.y > 60.0 && at.y < high - 70.0;
    if let Some(at) = camera.project(to, CANVAS_SIZE).filter(shows) {
        let tip = vec2(at.x.floor(), at.y.floor() - 6.0 - lift);
        d.triangle(tip + vec2(-5.0, -8.0), tip + vec2(5.0, -8.0), tip, LINE)
            .tag("lesson", 1);
    } else {
        // At the side it is on, for a place out of view.
        let (heading, _) = world.view_of(member);
        let way = to - body;
        let bearing = wrapped(trig::atan2(way.y, way.x) - heading);
        let side = if bearing < 0.0 { -1.0 } else { 1.0 };
        let tip = vec2(wide / 2.0 + side * (wide / 2.0 - 14.0 + lift), high / 2.0);
        d.triangle(tip + vec2(-8.0 * side, -5.0), tip + vec2(-8.0 * side, 5.0), tip, LINE)
            .tag("lesson", 1);
    }
}

const LINE: Color = Color::hex(0xff_e0_8a);
const BACK: Color = Color::rgba(4, 16, 30, 190);

/// How far the mark is lifted at this age of its step.
fn bob(age: u32) -> f32 {
    [0.0, 1.0, 2.0, 1.0][(age / 8 % 4) as usize]
}
