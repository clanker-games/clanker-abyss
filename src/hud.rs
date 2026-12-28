//! What is drawn over the scene, all of it from the state: the ore's glints
//! through the water, the node the laser would cut, the hunters round the
//! sub, the cross in the middle, the sub's gauges and what the buttons do. A
//! diver's own gauges, their pack and the contract are `supply::gauges`.

use engine::prelude::*;

use crate::craft::CraftKind;
use crate::life::Kind;
use crate::seabed::{ATOLL, Ore, Zone, floor_between};
use crate::crew::{At, COLORS, Prompt};
use crate::supply::gauges::{self, Vitals};
use crate::supply::goods::Good;
use crate::supply::turn::HEAL_HOLD;
use crate::ways::{facing, wrapped};
use crate::water;
use crate::craft::fit::Fitting;
use crate::{CANVAS_SIZE, World, compass, shore, sub as pike, thrown};

pub(crate) const INK: Color = Color::hex(0xcf_f6_ee);
pub(crate) const DIM: Color = Color::hex(0x7f_b8_c0);
pub(crate) const WARN: Color = Color::hex(0xff_5a_4a);
pub(crate) const AMBER: Color = Color::hex(0xff_c8_5a);
pub(crate) const GOOD: Color = Color::hex(0x6a_e0_a0);
pub const BACK: Color = Color::rgba(4, 14, 24, 150);

/// How far off an ore glints through the water, near the surface, and how far round the
/// middle of the picture the hunters' marks stand.
const GLINT_REACH: f32 = 420.0;
const RING: f32 = 64.0;
/// The steps of air left in a tank at which its diver breathes from a spare lung.
const ON_SPARE: u32 = 4;

/// The line of what the buttons do, along the bottom.
pub const BAR: HintBar = HintBar {
    actions: World::ACTIONS,
    // What a diver has long known goes first where a line is too long.
    spare: &[buttons::B, buttons::A, "{lamp}", "{tablet}"],
    ..HintBar::new(Rect::new(0.0, 349.0, 640.0, 11.0))
};

/// How many glyphs `text` shows, the game's own buttons named: the same on
/// every device, since each stands in a field as wide as its longest name.
pub fn shown_len(text: &str) -> usize {
    buttons::Names::begin(World::ACTIONS, Device::Keyboard).shown_len(text)
}

/// Name the buttons of a frame as the window does for whoever plays. A
/// picture made without `sim` or `play` calls this before it is drawn, or it
/// shows `{fire}` for the button.
pub fn name_buttons(d: &mut DrawList, device: Device) {
    d.name_marks(&buttons::Names::begin(World::ACTIONS, device));
}

/// What the buttons do now for a diver.
pub fn hints(world: &World, member: u8) -> Vec<Hint> {
    let diver = world.crew.get(member);
    let mut hints = Vec::new();
    if diver.out > 0 {
        hints.push(Hint::note("out cold: a friend can revive you, or you wake aboard"));
        return BAR.fit(hints);
    }
    if diver.kit.screen.is_open() {
        hints.push(Hint::note("the mouse or the arrows point"));
        hints.push(Hint::key("{fire}", "press"));
        hints.push(Hint::key("{use}", "close"));
        return BAR.fit(hints);
    }
    if let Some(hints) = world.vessel_hints(member) {
        return BAR.fit(hints);
    }
    let sub = diver.helm().and_then(|id| world.crafts.get(id)).filter(|c| c.kind.closed());
    if let Some(craft) = sub.filter(|craft| craft.docked.is_some()) {
        hints.push(Hint::note(if world.lets_down(craft) { "the crane lets her down" } else { "no water under her: the crane holds her" }));
        hints.push(Hint::key("{use}", Prompt::LeaveHelm { craft: craft.id }.words()));
        return BAR.fit(hints);
    }
    match diver.at {
        At::Helm { .. } if sub.is_none() => {
            let rides = world.rides(member).is_some();
            hints.push(Hint::note(if rides { "up and down: go, left and right: steer" } else { "up and down: throttle, left and right: rudder" }));
        }
        At::Deck { .. } | At::Ashore => hints.push(Hint::key(buttons::A, "jump")),
        _ => {
            let walks = sub.is_some_and(|craft| craft.kind == CraftKind::Walker);
            let gun = sub.is_some_and(|craft| craft.fits.has(Fitting::RivetGun));
            hints.push(Hint::key("{fire}", if walks { "punch" } else if gun { "rivet gun" } else if sub.is_some() { "torpedo" } else { "strike" }));
            if gun {
                hints.push(Hint::key("{build}", "torpedo"));
            }
            let cutter = world.cutter(member);
            if cutter.is_some_and(|cutter| world.mining.target(&cutter, &world.tuning.laser).is_some()) {
                if world.room(member) > 0 {
                    hints.push(Hint::key("hold {mine}", if walks { "drill" } else { "cut ore" }));
                } else {
                    hints.push(Hint::note("full: stow it aboard"));
                }
            }
            // A sub on the water is as high as it goes.
            if let Some(craft) = sub.filter(|_| walks) {
                hints.push(Hint::key("hold {a}", "jets"));
                hints.push(Hint::key("hold {b}", if craft.legs.stands { "brace" } else { "drop hard" }));
            } else if sub.is_some_and(pike::up) {
                hints.push(Hint::key(buttons::B, "dive"));
            } else {
                hints.push(Hint::key(buttons::A, "rise"));
                hints.push(Hint::key(buttons::B, "sink"));
            }
        }
    }
    if let Some((what, _)) = world.in_throwing_hand(member) {
        hints.push(Hint::key("{decoy}", what.words()));
        if thrown::may_pick(diver) && !world.listens(member) {
            hints.push(Hint::key("{ping}", "next to throw"));
        }
    }
    if let Some(prompt) = world.prompt(member) {
        hints.push(Hint::key("{use}", prompt.words()));
    } else if hurt(world, member) && diver.kit.pack.count(Good::Medgel) > 0 {
        hints.push(Hint::key("hold {use}", "medgel"));
    }
    if diver.at == At::Water {
        for (good, key, words) in [(Good::Booster, "{boost}", "boost"), (Good::EchoMask, "{ping}", "listen")] {
            if diver.kit.works(good, &world.tuning.supply) && (good != Good::EchoMask || world.listens(member)) {
                hints.push(Hint::key(key, words));
            }
        }
    }
    if diver.at == At::Water && !world.kits().is_empty() {
        hints.push(Hint::key("{build}", "build"));
    }
    if sub.is_none() {
        hints.push(Hint::key("{tablet}", "your pack"));
        if matches!(diver.at, At::Water | At::Ashore) && diver.kit.lit(&world.tuning.supply) > 0.0 {
            hints.push(Hint::key("{lamp}", "lamp"));
        }
    }
    BAR.fit(hints)
}

/// Whether a diver's hand is by something loose that their pack has no room
/// for.
fn no_room_for(world: &World, member: u8) -> bool {
    let diver = world.crew.get(member);
    let way = facing(diver.heading, diver.tilt);
    world.room(member) == 0 && world.mining.in_hand(world.body(member), way).is_some()
}

/// Whether a diver has a wound worth a medgel.
fn hurt(world: &World, member: u8) -> bool {
    let diver = world.crew.get(member);
    diver.health * 10 < diver.gear(&world.tuning).health * 7
}

/// What a diver would throw now, beside their pack.
fn draw_throw(world: &World, member: u8, d: &mut DrawList) {
    let Some((what, count)) = world.in_throwing_hand(member) else {
        return;
    };
    let said = format!("{{decoy}} {} x{count}", what.title());
    let wide = shown_len(&said) as f32 * 8.0 + 34.0;
    let (x, y) = (478.0 - wide, 320.0);
    d.round_rect(Rect::new(x, y, wide, 22.0), 5.0, BACK).tag("throw", 0);
    d.sprite("icon", vec2(x + 5.0, y + 3.0)).frame(what.good() as u32).tag("throw", 0);
    let waits = world.crew.get(member).kit.throw_wait > 0;
    d.text(vec2(x + 26.0, y + 8.0), said, if waits { DIM } else { INK }).tag("throw", 0);
}

/// The corners round the hunter that a torpedo fired now would turn after.
fn draw_lock(world: &World, member: u8, camera: &Camera3, d: &mut DrawList) {
    let Some(creature) = world.torpedo_would_track(member) else {
        return;
    };
    let Some(at) = camera.project(creature.pos, CANVAS_SIZE).filter(|at| on_canvas(*at)) else {
        return;
    };
    let radius = world.tuning.life.breed(creature.kind).radius;
    let far = (creature.pos - camera.from).length().max(1.0);
    let half = (radius * 330.0 / far).clamp(9.0, 46.0);
    let box_ = compass::clear_of(Rect::centered(at, half * 2.0, half * 2.0));
    let long = (half * 0.5).round();
    for (x, sx) in [(box_.x, 1.0), (box_.right(), -1.0)] {
        for (y, sy) in [(box_.y, 1.0), (box_.bottom(), -1.0)] {
            let (left, top) = (if sx > 0.0 { x } else { x - long }, if sy > 0.0 { y } else { y - long });
            d.rect(Rect::new(left, if sy > 0.0 { y } else { y - 1.0 }, long, 1.0), AMBER).tag("lock", creature.id);
            d.rect(Rect::new(if sx > 0.0 { x } else { x - 1.0 }, top, 1.0, long), AMBER).tag("lock", creature.id);
        }
    }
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
    let (heading, tilt) = world.view_of(member);
    let sub = diver.helm().and_then(|id| world.crafts.get(id)).filter(|c| c.kind.closed());
    let rides = world.rides(member);
    let wet = diver.at == At::Water || sub.is_some() || rides.is_some();
    // From the deck of a MARLIN they fight as those in the water do.
    let (aims, fights) = (world.aims_from_deck(member), world.fights_on_deck(member));

    // Ore glints through the water, so it is found from a way off.
    let glints = if eye.z < 0.0 { GLINT_REACH * water::closes_in(-eye.z) } else { 0.0 };
    for node in world.mining.near(eye.ground(), glints).filter(|node| node.ore() != Ore::Kelp) {
        let heart = node.heart();
        let far = (heart - eye).length();
        if far > glints {
            continue;
        }
        let Some(at) = camera.project(heart, CANVAS_SIZE).filter(|at| on_canvas(*at)) else {
            continue;
        };
        if floor_between(eye, heart) {
            continue;
        }
        // Not through the walls of a room or a hull.
        if world.crafts.between(eye, heart, world.tick) {
            continue;
        }
        let near = 1.0 - far / glints;
        let pulse = if (world.tick / 8 + node.spot).is_multiple_of(4) { 1.5 } else { 0.0 };
        let glint = node.ore().glint();
        let size = 1.5 + 3.0 * near + pulse;
        d.ellipse(at, size * 2.0, size * 2.0, Color::rgba(glint.r, glint.g, glint.b, 40))
            .tag("glint", node.spot);
        d.ellipse(at, size, size, Color::rgba(glint.r, glint.g, glint.b, 150))
            .tag("glint", node.spot);
    }

    world.draw_find_lamps(camera, eye, d);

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
        // On a dark back: over ore that shines, or that a lamp lights, it cannot be read.
        d.round_rect(Rect::new(at.x - 18.0, at.y - 28.0, label.len() as f32 * 8.0 + 7.0, 13.0), 3.0, BACK)
            .tag("target", node.spot);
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
        if !creature.hunting() || !(wet || fights) || (creature.pos - body).length() > 500.0 {
            continue;
        }
        let over = creature.pos + vec3(0.0, 0.0, tuning.life.breed(creature.kind).radius + 4.0);
        // None through rock: it would look to be in it.
        let shows = |at: &Vec2| on_canvas(*at) && !floor_between(eye, creature.pos);
        if let Some(at) = camera.project(over, CANVAS_SIZE).filter(shows) {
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

    // The rest of the crew, each a tag in their color.
    for mate in world.crew.divers.iter().filter(|mate| mate.here() && mate.member != member) {
        let over = world.body(mate.member) + world.figure_behind(mate.member) + vec3(0.0, 0.0, 14.0);
        // None of one who stands right at the eye, as beside a gun of a deck.
        let far = (over - eye).length() / 8.0;
        if let Some(at) = camera.project(over, CANVAS_SIZE).filter(|at| on_canvas(*at) && far >= 1.5) {
            let color = COLORS[usize::from(mate.member) - 1];
            let said = if mate.out > 0 { "HELP".to_string() } else { format!("{}m", far as i32) };
            let wide = said.len() as f32 * 8.0 + 6.0;
            let plate = compass::over_or_under(Rect::new(at.x - wide * 0.5, at.y - 18.0, wide, 13.0), at.y + 2.0);
            d.round_rect(plate, 3.0, BACK).tag("mate", u32::from(mate.member));
            d.triangle(at + vec2(-3.0, -5.0), at + vec2(3.0, -5.0), at, color)
                .tag("mate", u32::from(mate.member));
            d.text(vec2(at.x - said.len() as f32 * 4.0, plate.y + 3.0), said, color)
                .tag("mate", u32::from(mate.member));
        }
    }
    if diver.kit.screen.is_open() || diver.panel.is_some() {
        BAR.draw(&hints(world, member), d);
        return;
    }
    compass::draw(world, member, d);

    // The cross in the middle, red while what is in hand would strike something.
    if diver.free() && (wet || aims) && rides.is_none() {
        let color = if world.would_strike(member) { WARN } else { INK };
        for (dx, dy, wide, high) in [(-7.0, -0.5, 5.0, 1.0), (2.0, -0.5, 5.0, 1.0), (-0.5, -7.0, 1.0, 5.0), (-0.5, 2.0, 1.0, 5.0)] {
            d.rect(Rect::new(middle.x + dx, middle.y + dy, wide, high), color)
                .tag("cross", 0);
        }
    }
    draw_lock(world, member, camera, d);

    // What has hold of them, and how one gets loose.
    if let Some(holder) = world.held_by(member) {
        let words = match diver.at {
            At::Water => "HELD: STRIKE, OR PULL LOOSE WITH {a}",
            _ if world.on_marlin(member) => "IT HAS HER: SHOOT IT LOOSE",
            _ => "IT HAS THE HULL: STRIKE IT OR SHOCK IT",
        };
        let wide = shown_len(words) as f32 * 8.0 + 14.0;
        let plate = Rect::new(middle.x - wide * 0.5, 64.0, wide, 15.0);
        d.round_rect(plate, 4.0, BACK).tag("held", holder.id);
        d.text(vec2(plate.x + 7.0, plate.y + 4.0), words, WARN).tag("held", holder.id);
        if diver.at == At::Water {
            let frees = if holder.kind == Kind::Coiler { tuning.life.grip.coil_frees } else { tuning.life.grip.frees };
            let share = holder.grip.as_ref().map_or(0.0, |grip| grip.hurt as f32 / frees.max(1) as f32);
            gauge(d, vec2(middle.x - 40.0, plate.y + 19.0), 80.0, share.min(1.0), AMBER);
        }
    }

    // Top left: where this is, how loud the cutting is, and who hunts.
    let depth = (-body.z).max(0.0);
    let hunters = world.life.hunters();
    let high = if wet { 44.0 } else { 18.0 };
    d.round_rect(Rect::new(8.0, 6.0, 148.0, high), 5.0, BACK).tag("hud", 0);
    let place = match diver.at {
        At::Ashore if shore::by_camp(diver.pos.ground()) && diver.pos.x > ATOLL.x - 1000.0 => "THE KEEPER'S HUT",
        At::Ashore if shore::by_camp(diver.pos.ground()) => "THE OLD CAMP",
        At::Ashore if diver.pos.z < -1.5 => "WADING",
        At::Ashore => "ASHORE",
        _ if wet || world.on_marlin(member) => Zone::title_at(body.ground()),
        _ => "ABOARD",
    };
    d.text(vec2(15.0, 12.0), place, INK).tag("hud", 0);
    if wet {
        d.text(vec2(15.0, 24.0), "NOISE", DIM).tag("hud", 0);
        // A muffler on them is seen to do its part.
        let noise = world.mining.noise * if sub.is_some() { 1.0 } else { diver.kit.quiet(&tuning.supply) };
        gauge(d, vec2(62.0, 24.0), 86.0, noise, if noise > 0.6 { WARN } else { AMBER });
        let (said, color) = match hunters {
            0 => ("ALL QUIET".to_string(), DIM),
            count => (format!("HUNTED BY {count}"), WARN),
        };
        let (said, color) = world.hunted_by(body).map_or((said, color), |named| (named.trim_start_matches("THE ").to_string(), WARN));
        d.text(vec2(15.0, 37.0), said, color).tag("hud", 0);
    }

    // The diver's own, and the sub's in place of the pack at its helm.
    let supply = &tuning.supply;
    let stats = diver.kit.stats(supply);
    let vitals = Vitals {
        // Ashore it shows until the tank is full again.
        air: (diver.at == At::Water || (diver.at == At::Ashore && diver.air < stats.air)).then_some(diver.air as f32),
        health: diver.health as f32,
        health_most: tuning.diver.health as f32,
        depth,
        spare: if diver.at == At::Water && diver.air <= ON_SPARE { diver.kit.spare(supply) as f32 } else { 0.0 },
        strain: stats.strain(if diver.at == At::Water { depth } else { 0.0 }, &supply.gear),
    };
    gauges::draw_contract(d, &world.supply, &diver.kit);
    gauges::draw_notes(d, &diver.kit);
    gauges::draw_vitals(d, &vitals, &stats, world.tick);
    if matches!(diver.at, At::Water | At::Ashore) {
        gauges::draw_fitted(d, &diver.kit.ready(supply, world.tick));
    }
    match sub.or(rides) {
        None => {
            gauges::draw_pack(d, &diver.kit, &stats);
            draw_throw(world, member, d);
        }
        Some(craft) => {
            let (x, y) = (489.0, 288.0);
            d.round_rect(Rect::new(x - 7.0, y, 150.0, 54.0), 5.0, BACK).tag("hud", 0);
            let has = craft.stats(tuning);
            let hull = craft.hull.points as f32 / has.hull.max(1) as f32;
            d.text(vec2(x, y + 7.0), "HULL", DIM).tag("hud", 0);
            let color = if hull > 0.5 { GOOD } else if hull > 0.25 { AMBER } else { WARN };
            gauge(d, vec2(x + 54.0, y + 7.0), 82.0, hull, color);
            let mut row = |y: f32, name: &str, count: String, color: Color| {
                d.text(vec2(x, y), name, DIM).tag("hud", 0);
                d.text(vec2(x + 136.0 - count.len() as f32 * 8.0, y), count, color).tag("hud", 0);
            };
            if rides.is_some() {
                let speed = format!("{:.0} M/S", craft.vel.length() / 8.0);
                row(y + 22.0, "SPEED", speed, INK);
                let (held, room) = (diver.kit.pack.bulk(), stats.pack);
                row(y + 38.0, "PACK", format!("{held}/{room}"), if held >= room { AMBER } else { INK });
            } else if craft.kind == CraftKind::Walker {
                // The pressure in its jets, in place of torpedoes it has none of.
                let (held, room) = (craft.held(), has.hold);
                row(y + 38.0, "HOLD", format!("{held}/{room}"), if held >= room { AMBER } else { INK });
                row(y + 22.0, "JETS", String::new(), INK);
                gauge(d, vec2(x + 54.0, y + 22.0), 82.0, craft.legs.fuel, if craft.legs.fuel > 0.25 { GOOD } else { AMBER });
            } else {
                let low = if craft.torpedoes == 0 { WARN } else { INK };
                row(y + 22.0, "TORPEDOES", craft.torpedoes.to_string(), low);
                let (held, room) = (craft.held(), has.hold);
                let full = if held >= room { AMBER } else { INK };
                row(y + 38.0, "HOLD", format!("{held}/{room}"), full);
            }
        }
    }
    let seen = (camera, eye, facing(heading, tilt));
    gauges::draw_drop_marks(d, &world.supply, seen, CANVAS_SIZE, world.tick, &supply.drop);
    let air = diver.air as f32 / stats.air.max(1) as f32;

    // A line under the middle for what must not be missed.
    let said = if diver.out > 0 {
        Some((format!("OUT COLD  {}", diver.out / 60 + 1), WARN))
    } else if diver.at == At::Water && diver.air == 0 {
        Some(("NO AIR: GET TO THE SURFACE".into(), WARN))
    } else if diver.at == At::Water && stats.depth < depth {
        Some(("TOO DEEP FOR THIS SUIT: GO UP".into(), WARN))
    } else if diver.at == At::Water && air <= 0.25 {
        Some(("AIR LOW".into(), AMBER))
    } else if sub.is_some_and(|craft| craft.docked.is_some() && !world.lets_down(craft)) || world.kept_up_for(member) {
        Some(("NO WATER UNDER HER TO GO DOWN ON".into(), AMBER))
    } else if sub.is_some_and(|craft| world.serviced(craft)) {
        Some(("BY THE BOAT: MENDING AND LOADING".into(), GOOD))
    } else if diver.kit.heal_held > 8 && diver.kit.heal_held < HEAL_HOLD && diver.kit.pack.count(Good::Medgel) > 0 {
        Some(("USING A MEDGEL".into(), GOOD))
    } else if diver.full || (matches!(diver.at, At::Water | At::Ashore) && no_room_for(world, member)) {
        Some(("NO ROOM: STOW IT ABOARD THE BOAT".into(), AMBER))
    } else {
        // Who rides past sees where they go: the bar says how to get off.
        let quick = world.rides(member).is_some_and(|craft| craft.vel.length() > 16.0);
        // Nor is it in the way of who aims a gun.
        let prompt = world.prompt(member).filter(|prompt| !quick || !matches!(prompt, Prompt::Slip { .. }));
        let prompt = prompt.filter(|prompt| !matches!(prompt, Prompt::LeaveMount { .. }) && !(aims && matches!(prompt, Prompt::LeaveHelm { .. })));
        prompt.map(|prompt| (format!("{{use}} {}", prompt.words()), INK))
    };
    if let Some((text, color)) = said.filter(|_| !diver.kit.screen.is_open()) {
        let wide = shown_len(&text) as f32 * 8.0;
        d.rect(Rect::new(middle.x - wide / 2.0 - 4.0, 300.0, wide + 8.0, 12.0), BACK)
            .tag("hud", 0);
        d.text(vec2(middle.x - wide / 2.0, 302.0), text, color)
            .tag("hud", 0);
    }

    BAR.draw(&hints(world, member), d);
}
