//! What is drawn over the scene, all of it from the state: the ore's glints
//! through the water, the node the laser would cut, the hunters round the
//! sub, the cross in the middle, the sub's gauges and what the buttons do.

use engine::prelude::*;

use crate::seabed::{Ore, Zone, floor_between};
use crate::sub::wrapped;
use crate::{CANVAS_SIZE, World};

const INK: Color = Color::hex(0xcf_f6_ee);
const DIM: Color = Color::hex(0x7f_b8_c0);
const WARN: Color = Color::hex(0xff_5a_4a);
const AMBER: Color = Color::hex(0xff_c8_5a);
const GOOD: Color = Color::hex(0x6a_e0_a0);
const BACK: Color = Color::rgba(4, 14, 24, 150);

/// How far off an ore glints through the water, and how far round the
/// middle of the picture the hunters' marks stand.
const GLINT_REACH: f32 = 300.0;
const RING: f32 = 64.0;

/// The line of what the buttons do, along the bottom.
pub const BAR: HintBar = HintBar {
    actions: World::ACTIONS,
    ..HintBar::new(Rect::new(0.0, 349.0, 640.0, 11.0))
};

/// What the buttons do now.
pub fn hints(world: &World) -> Vec<Hint> {
    let mut hints = Vec::new();
    if !world.sub.alive() {
        hints.push(Hint::note("hull lost: a new sub is on its way"));
        return BAR.fit(hints);
    }
    hints.push(Hint::note("mouse steers"));
    hints.push(Hint::key("{fire}", "torpedo"));
    if world.mining.target(&world.sub, &world.tuning.laser).is_some() {
        if world.held() < world.tuning.sub.hold {
            hints.push(Hint::key("hold {mine}", "cut ore"));
        } else {
            hints.push(Hint::note("hold full: bank it at the dock"));
        }
    } else {
        hints.push(Hint::key("{mine}", "laser, at ore"));
    }
    hints.push(Hint::key(buttons::A, "rise"));
    hints.push(Hint::key(buttons::B, "sink"));
    BAR.fit(hints)
}

fn on_canvas(at: Vec2) -> bool {
    at.x >= 0.0 && at.y >= 0.0 && at.x < CANVAS_SIZE.0 as f32 && at.y < CANVAS_SIZE.1 as f32
}

/// A bar of a gauge: its frame, and its share filled.
fn gauge(d: &mut DrawList, at: Vec2, wide: f32, share: f32, color: Color) {
    d.rect(Rect::new(at.x, at.y, wide, 7.0), BACK).tag("hud", 0);
    let filled = ((wide - 2.0) * share.clamp(0.0, 1.0)).round();
    if filled > 0.0 {
        d.rect(Rect::new(at.x + 1.0, at.y + 1.0, filled, 5.0), color)
            .tag("hud", 0);
    }
    d.rect_outline(Rect::new(at.x, at.y, wide, 7.0), DIM).tag("hud", 0);
}

/// Everything over the scene.
pub fn draw(world: &World, camera: &Camera3, eye: Vec3, d: &mut DrawList) {
    let (sub, tuning) = (&world.sub, &world.tuning);
    let middle = vec2(CANVAS_SIZE.0 as f32 / 2.0, CANVAS_SIZE.1 as f32 / 2.0);

    // Ore glints through the water, so it is found from a way off.
    for node in &world.mining.nodes {
        let heart = node.heart();
        let far = (heart - eye).length();
        if node.left == 0 || far > GLINT_REACH || floor_between(eye, heart) {
            continue;
        }
        let Some(at) = camera.project(heart, CANVAS_SIZE).filter(|at| on_canvas(*at)) else {
            continue;
        };
        let near = 1.0 - far / GLINT_REACH;
        let pulse = if (world.tick / 8 + node.id).is_multiple_of(4) { 1.5 } else { 0.0 };
        let glint = node.ore.glint();
        let size = 1.5 + 3.0 * near + pulse;
        d.ellipse(at, size * 2.0, size * 2.0, Color::rgba(glint.r, glint.g, glint.b, 40))
            .tag("glint", node.id);
        d.ellipse(at, size, size, Color::rgba(glint.r, glint.g, glint.b, 150))
            .tag("glint", node.id);
    }

    // The node the laser would cut, boxed and named.
    if let Some(node) = (world.mining.target(sub, &tuning.laser)).filter(|_| sub.alive())
        && let Some(at) = camera.project(node.heart(), CANVAS_SIZE)
    {
        let cutting = world.mining.cutting == Some(node.id);
        let color = if cutting { AMBER } else { INK };
        d.rect_outline(Rect::new(at.x - 14.0, at.y - 14.0, 28.0, 28.0), color)
            .tag("target", node.id);
        let label = format!("{} x{}", node.ore.title(), node.left);
        d.text(vec2(at.x - 14.0, at.y - 25.0), &label, color)
            .tag("target", node.id);
        if cutting {
            let share = node.cut as f32 / tuning.laser.shard_steps.max(1) as f32;
            gauge(d, vec2(at.x - 14.0, at.y + 17.0), 28.0, share, AMBER);
        }
    }

    // Each hunter: a mark over it where it shows, and a mark on a ring round
    // the middle by where it is from the sub, ahead at the top, so one behind
    // is known too.
    for creature in &world.life.creatures {
        if !creature.hunting() || !sub.alive() {
            continue;
        }
        let over = creature.pos + vec3(0.0, 0.0, tuning.life.breed(creature.kind).radius + 4.0);
        if let Some(at) = camera.project(over, CANVAS_SIZE).filter(|at| on_canvas(*at)) {
            d.triangle(
                vec2(at.x - 4.0, at.y - 7.0),
                vec2(at.x + 4.0, at.y - 7.0),
                vec2(at.x, at.y),
                WARN,
            )
            .tag("threat", creature.id);
        }
        let to = creature.pos - sub.pos;
        let bearing = wrapped(trig::atan2(to.y, to.x) - sub.heading);
        let (sin, cos) = trig::sin_cos(bearing);
        let at = middle + vec2(sin * RING, -cos * RING * 0.8);
        let size = if to.length() < 90.0 { 4.0 } else { 2.5 };
        d.triangle(
            at + vec2(sin, -cos * 0.8) * (size * 1.6),
            at + vec2(cos, sin) * size,
            at - vec2(cos, sin) * size,
            WARN,
        )
        .tag("bearing", creature.id);
    }

    // The cross in the middle, where the sub's line and the picture's meet.
    if sub.alive() {
        for (dx, dy, wide, high) in [(-7.0, -0.5, 5.0, 1.0), (2.0, -0.5, 5.0, 1.0), (-0.5, -7.0, 1.0, 5.0), (-0.5, 2.0, 1.0, 5.0)] {
            d.rect(Rect::new(middle.x + dx, middle.y + dy, wide, high), INK)
                .tag("cross", 0);
        }
    }

    // The gauges, top left: depth, hull, torpedoes, the hold and the bank.
    d.rect(Rect::new(6.0, 6.0, 178.0, 62.0), BACK).tag("hud", 0);
    let zone = Zone::at(sub.pos.ground());
    let depth = format!("DEPTH {:>3}  {}", sub.depth() as i32, zone.title());
    d.text(vec2(12.0, 11.0), &depth, INK).tag("hud", 0);
    d.text(vec2(12.0, 23.0), "HULL", DIM).tag("hud", 0);
    let share = sub.hull as f32 / tuning.sub.hull.max(1) as f32;
    let color = if share > 0.5 {
        GOOD
    } else if share > 0.25 {
        AMBER
    } else {
        WARN
    };
    gauge(d, vec2(52.0, 23.0), 124.0, share, color);
    let torpedoes = format!("TORPEDOES {:>2}", sub.torpedoes);
    let low = sub.torpedoes == 0;
    d.text(vec2(12.0, 35.0), &torpedoes, if low { WARN } else { INK })
        .tag("hud", 0);
    let hold = format!(
        "HOLD {}/{}  CU {} CO {} LU {}",
        world.held(),
        tuning.sub.hold,
        world.hold[Ore::Copper.index()],
        world.hold[Ore::Cobalt.index()],
        world.hold[Ore::Lumen.index()],
    );
    let full = world.held() >= tuning.sub.hold;
    d.text(vec2(12.0, 47.0), &hold, if full { AMBER } else { INK })
        .tag("hud", 0);
    let banked = format!("BANKED {}", world.credits);
    d.text(vec2(12.0, 57.0), &banked, DIM).tag("hud", 0);

    // Top right: how loud the cutting is, and who hunts.
    d.rect(Rect::new(486.0, 6.0, 148.0, 32.0), BACK).tag("hud", 0);
    d.text(vec2(492.0, 11.0), "NOISE", DIM).tag("hud", 0);
    let noise = world.mining.noise;
    gauge(d, vec2(540.0, 11.0), 88.0, noise, if noise > 0.6 { WARN } else { AMBER });
    let hunters = world.life.hunters();
    if hunters > 0 && sub.alive() {
        let said = format!("HUNTED BY {hunters}");
        d.text(vec2(492.0, 24.0), &said, WARN).tag("hud", 0);
    } else {
        d.text(vec2(492.0, 24.0), "ALL QUIET", DIM).tag("hud", 0);
    }

    // A line under the middle for what must not be missed.
    let said = if !sub.alive() {
        Some(("HULL LOST", WARN))
    } else if world.docked {
        Some(("DOCKED: HULL MENDED, TUBES LOADED, ORE BANKED", GOOD))
    } else if world.hold_full {
        Some(("HOLD FULL: BANK IT AT THE DOCK", AMBER))
    } else if share <= 0.25 {
        Some(("HULL CRITICAL", WARN))
    } else {
        None
    };
    if let Some((text, color)) = said {
        let wide = text.len() as f32 * 8.0;
        d.rect(Rect::new(middle.x - wide / 2.0 - 4.0, 300.0, wide + 8.0, 12.0), BACK)
            .tag("hud", 0);
        d.text(vec2(middle.x - wide / 2.0, 302.0), text, color)
            .tag("hud", 0);
    }

    BAR.draw(&hints(world), d);
}
