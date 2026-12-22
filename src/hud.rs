//! What is drawn over the scene, all of it from the state: the ore's glints
//! through the water, the node the laser would cut, the hunters round the
//! sub, the cross in the middle, the sub's gauges and what the buttons do.

use engine::prelude::*;

use crate::seabed::{Ore, Zone, floor_between};
use crate::crew::{At, COLORS};
use crate::ways::wrapped;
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

/// What the buttons do now for a diver.
pub fn hints(world: &World, member: u8) -> Vec<Hint> {
    let diver = world.crew.get(member);
    let mut hints = Vec::new();
    if diver.out > 0 {
        hints.push(Hint::note("out cold: a friend can revive you, or you wake aboard"));
        return BAR.fit(hints);
    }
    if diver.screen.is_some() {
        hints.push(Hint::key(buttons::A, "choose"));
        hints.push(Hint::key("{use}", "close"));
        return BAR.fit(hints);
    }
    if let Some(hints) = world.vessel_hints(member) {
        return BAR.fit(hints);
    }
    let sub = diver.helm().and_then(|id| world.crafts.get(id)).filter(|c| !c.kind.walked());
    match diver.at {
        At::Helm { .. } if sub.is_none() => {
            hints.push(Hint::note("up and down: throttle, left and right: rudder"));
        }
        At::Deck { .. } => hints.push(Hint::key(buttons::A, "jump")),
        _ => {
            hints.push(Hint::key("{fire}", if sub.is_some() { "torpedo" } else { "dart" }));
            let cutter = world.cutter(member);
            if cutter.is_some_and(|cutter| world.mining.target(&cutter, &world.tuning.laser).is_some()) {
                if world.room(member) > 0 {
                    hints.push(Hint::key("hold {mine}", "cut ore"));
                } else {
                    hints.push(Hint::note("full: stow it aboard"));
                }
            }
            hints.push(Hint::key(buttons::A, "rise"));
            hints.push(Hint::key(buttons::B, "sink"));
        }
    }
    if let Some(prompt) = world.prompt(member) {
        hints.push(Hint::key("{use}", prompt.words()));
    }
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

/// Everything over the scene, for the diver a seat plays.
pub fn draw(world: &World, member: u8, camera: &Camera3, eye: Vec3, d: &mut DrawList) {
    let (diver, tuning) = (world.crew.get(member), &world.tuning);
    let middle = vec2(CANVAS_SIZE.0 as f32 / 2.0, CANVAS_SIZE.1 as f32 / 2.0);
    let body = world.body(member);
    let (heading, _) = world.view_of(member);
    let sub = diver.helm().and_then(|id| world.crafts.get(id)).filter(|c| !c.kind.walked());
    let wet = diver.at == At::Water || sub.is_some();

    // Ore glints through the water, so it is found from a way off.
    let glints = if eye.z < 0.0 { GLINT_REACH } else { 0.0 };
    for node in world.mining.near(eye.ground(), glints).filter(|node| node.ore() != Ore::Kelp) {
        let heart = node.heart();
        let far = (heart - eye).length();
        if far > GLINT_REACH || floor_between(eye, heart) {
            continue;
        }
        let Some(at) = camera.project(heart, CANVAS_SIZE).filter(|at| on_canvas(*at)) else {
            continue;
        };
        let near = 1.0 - far / GLINT_REACH;
        let pulse = if (world.tick / 8 + node.spot).is_multiple_of(4) { 1.5 } else { 0.0 };
        let glint = node.ore().glint();
        let size = 1.5 + 3.0 * near + pulse;
        d.ellipse(at, size * 2.0, size * 2.0, Color::rgba(glint.r, glint.g, glint.b, 40))
            .tag("glint", node.spot);
        d.ellipse(at, size, size, Color::rgba(glint.r, glint.g, glint.b, 150))
            .tag("glint", node.spot);
    }

    // The node the cutter would cut, boxed and named.
    let cutter = world.cutter(member).filter(|_| diver.free());
    if let Some(node) = cutter.and_then(|cutter| world.mining.target(&cutter, &tuning.laser))
        && let Some(at) = camera.project(node.heart(), CANVAS_SIZE)
    {
        let cutting = world.mining.beams.iter().any(|beam| beam.node == node.spot);
        let color = if cutting { AMBER } else { INK };
        d.rect_outline(Rect::new(at.x - 14.0, at.y - 14.0, 28.0, 28.0), color)
            .tag("target", node.spot);
        let label = format!("{} x{}", node.ore().title(), node.left);
        d.text(vec2(at.x - 14.0, at.y - 25.0), &label, color)
            .tag("target", node.spot);
        if cutting {
            let share = node.cut as f32 / (tuning.laser.shard_steps.max(1) * 10) as f32;
            gauge(d, vec2(at.x - 14.0, at.y + 17.0), 28.0, share, AMBER);
        }
    }

    // Each hunter: a mark over it where it shows, and a mark on a ring round
    // the middle by where it is from the diver, ahead at the top, so one
    // behind is known too.
    for creature in &world.life.creatures {
        if !creature.hunting() || !wet || (creature.pos - body).length() > 500.0 {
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
        let to = creature.pos - body;
        let bearing = wrapped(trig::atan2(to.y, to.x) - heading);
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

    // The rest of the crew, each a tag in their color, and the way home.
    for mate in world.crew.divers.iter().filter(|mate| mate.here() && mate.member != member) {
        let over = world.body(mate.member) + vec3(0.0, 0.0, 14.0);
        if let Some(at) = camera.project(over, CANVAS_SIZE).filter(|at| on_canvas(*at)) {
            let color = COLORS[usize::from(mate.member) - 1];
            let far = (over - eye).length() / 8.0;
            let said = if mate.out > 0 { "HELP".to_string() } else { format!("{}m", far as i32) };
            d.triangle(at + vec2(-3.0, -5.0), at + vec2(3.0, -5.0), at, color)
                .tag("mate", u32::from(mate.member));
            d.text(vec2(at.x - said.len() as f32 * 4.0, at.y - 15.0), said, color)
                .tag("mate", u32::from(mate.member));
        }
    }
    let home = world.crafts.home();
    let away = (home.pos - body).length();
    if diver.aboard() != Some(home.id) && away > 60.0 {
        let to = home.pos - body;
        let bearing = wrapped(trig::atan2(to.y, to.x) - heading);
        // On the canvas's edge line along the top, by how far round it is.
        let x = middle.x + (bearing / 1.2).clamp(-1.0, 1.0) * 70.0;
        d.triangle(vec2(x - 4.0, 8.0), vec2(x + 4.0, 8.0), vec2(x, 15.0), GOOD).tag("home", 0);
        let said = format!("BOAT {}m", (away / 8.0) as i32);
        d.text(vec2(x - said.len() as f32 * 4.0, 18.0), said, GOOD).tag("home", 0);
    }

    // The cross in the middle.
    if diver.free() && wet {
        for (dx, dy, wide, high) in [(-7.0, -0.5, 5.0, 1.0), (2.0, -0.5, 5.0, 1.0), (-0.5, -7.0, 1.0, 5.0), (-0.5, 2.0, 1.0, 5.0)] {
            d.rect(Rect::new(middle.x + dx, middle.y + dy, wide, high), INK)
                .tag("cross", 0);
        }
    }

    // The gauges, top left: depth, air, health, what is carried, the store.
    let gear = diver.gear(&tuning.diver);
    let line = |row: usize| 11.0 + row as f32 * 12.0;
    let rows = if sub.is_some() { 7 } else { 5 };
    d.rect(Rect::new(6.0, 6.0, 204.0, 6.0 + rows as f32 * 12.0), BACK).tag("hud", 0);
    let depth = (-body.z).max(0.0);
    let zone = Zone::at(body.ground());
    let place = if wet { zone.title() } else { "ABOARD" };
    let said = format!("DEPTH {:>3}m  {}", (depth / 8.0) as i32, place);
    d.text(vec2(12.0, line(0)), &said, INK).tag("hud", 0);
    let meter = |d: &mut DrawList, row: usize, name: &str, share: f32| {
        let color = if share > 0.5 {
            GOOD
        } else if share > 0.25 {
            AMBER
        } else {
            WARN
        };
        d.text(vec2(12.0, line(row)), name, DIM).tag("hud", 0);
        gauge(d, vec2(68.0, line(row)), 136.0, share, color);
    };
    let air = diver.air as f32 / gear.air.max(1) as f32;
    meter(d, 1, "AIR", air);
    let health = diver.health as f32 / gear.health.max(1) as f32;
    meter(d, 2, "HEALTH", health);
    let (ore, room) = match sub {
        Some(craft) => (craft.hold, craft.stats(tuning).hold),
        None => (diver.pack, gear.carry),
    };
    let held: u32 = ore.iter().sum();
    let pack = format!(
        "{} {}/{}  CU {} CO {} LU {}",
        if sub.is_some() { "HOLD" } else { "PACK" },
        held,
        room,
        ore[Ore::Copper.index()],
        ore[Ore::Cobalt.index()],
        ore[Ore::Lumen.index()],
    );
    d.text(vec2(12.0, line(3)), &pack, if held >= room { AMBER } else { INK })
        .tag("hud", 0);
    d.text(vec2(12.0, line(4)), format!("CREDITS {}", world.store.credits), DIM).tag("hud", 0);
    if let Some(craft) = sub {
        meter(d, 5, "HULL", craft.hull.points as f32 / craft.stats(tuning).hull.max(1) as f32);
        let low = craft.torpedoes == 0;
        d.text(vec2(12.0, line(6)), format!("TORPEDOES {:>2}", craft.torpedoes), if low { WARN } else { INK })
            .tag("hud", 0);
    }

    // Top right: how loud the cutting is, and who hunts.
    if wet {
        d.rect(Rect::new(486.0, 6.0, 148.0, 32.0), BACK).tag("hud", 0);
        d.text(vec2(492.0, 11.0), "NOISE", DIM).tag("hud", 0);
        let noise = world.mining.noise;
        gauge(d, vec2(540.0, 11.0), 88.0, noise, if noise > 0.6 { WARN } else { AMBER });
        let hunters = world.life.hunters();
        if hunters > 0 {
            let said = format!("HUNTED BY {hunters}");
            d.text(vec2(492.0, 24.0), &said, WARN).tag("hud", 0);
        } else {
            d.text(vec2(492.0, 24.0), "ALL QUIET", DIM).tag("hud", 0);
        }
    }

    // A line under the middle for what must not be missed.
    let said = if diver.out > 0 {
        Some((format!("OUT COLD  {}", diver.out / 60 + 1), WARN))
    } else if diver.at == At::Water && diver.air == 0 {
        Some(("NO AIR: GET TO THE SURFACE".into(), WARN))
    } else if diver.at == At::Water && air <= 0.25 {
        Some(("AIR LOW".into(), AMBER))
    } else if sub.is_some_and(|craft| world.serviced(craft)) {
        Some(("BY THE BOAT: HULL MENDED, TUBES LOADED, HOLD EMPTIED".into(), GOOD))
    } else if diver.full {
        Some(("NO ROOM: STOW IT ABOARD THE BOAT".into(), AMBER))
    } else {
        world.prompt(member).map(|prompt| (format!("{{use}} {}", prompt.words()), INK))
    };
    if let Some((text, color)) = said.filter(|_| diver.screen.is_none()) {
        let wide = buttons::shown_len(&text) as f32 * 8.0;
        d.rect(Rect::new(middle.x - wide / 2.0 - 4.0, 300.0, wide + 8.0, 12.0), BACK)
            .tag("hud", 0);
        d.text(vec2(middle.x - wide / 2.0, 302.0), text, color)
            .tag("hud", 0);
    }

    BAR.draw(&hints(world, member), d);
}
