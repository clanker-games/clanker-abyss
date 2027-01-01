//! What is drawn of the large sub, the docks and the bases: the rooms round
//! an eye inside them, what lies outside, and the lines over the scene for
//! whoever is aboard, at a post, or building.

use engine::prelude::*;

use super::hands::Page;
use crate::base;
use crate::base::build::Why;
use crate::base::parts::{Goes, Part};
use crate::craft::deck::Frame;
use crate::craft::drive::ORDERS;
use crate::craft::fit::{Fitting, Stats};
use crate::craft::gear::{self, Found, in_shock};
use crate::craft::interior::{self, Inside};
use crate::craft::mender::{self, Mends};
use crate::craft::sight::Sight;
use crate::craft::{Aboard, Craft, CraftKind, grampus};
use crate::crew::{At, Diver};
use crate::mining::Node;
use crate::supply::craft::recipe_of;
use crate::supply::gauges::FITTED_Y;
use crate::supply::goods::Good;
use crate::work::{draw_breaches, draw_mender};
use crate::{CANVAS_SIZE, World, hud, keys, seabed, water};

/// How far off a way in is marked.
const MARKED: f32 = 420.0;

const INK: Color = Color::hex(0xcf_f6_ee);
const DIM: Color = Color::hex(0x7f_b8_c0);
const WARN: Color = Color::hex(0xff_5a_4a);
const HARMLESS: Color = Color::hex(0x7f_e0_8a);
const AMBER: Color = Color::hex(0xff_c8_5a);
const GOOD: Color = Color::hex(0x6a_e0_a0);
const BACK: Color = Color::rgba(4, 14, 24, 150);

/// Do something with the large sub's rooms, as they are drawn.
/// `doors` is how far open each door is, as `World::room_doors` has them, and
/// `wheel` how the helm's is held.
fn rooms_of<T>(craft: &Craft, tick: u32, doors: &[f32], wheel: Vec2, work: impl FnOnce(&Inside) -> T) -> Option<T> {
    let deck = craft.deck()?;
    let lit = !craft.hull.dark() && !craft.dead;
    Some(work(&Inside {
        frame: craft.frame(),
        deck: &deck,
        windows: &grampus::WINDOWS,
        whats: grampus::whats(&craft.fits),
        water: &craft.hull.water,
        shut: craft.hull.shut,
        doors,
        lids: &[],
        wheel,
        lit,
        skin: base::draw::skin(craft.look.trim.color(), lit),
        tag: craft.id,
        tick,
        ways: interior::HERE,
    }))
}

impl World {
    /// Whether an eye is in rooms where nothing of the sea can show.
    pub(crate) fn blind(&self, eye: Vec3) -> bool {
        let Some(aboard) = self.crafts.within(eye).and_then(|id| self.crafts.aboard(id)) else {
            return false;
        };
        // By the holes there are, whether or not their doors are drawn open:
        // the whole light of the room goes by it.
        let sees = match aboard {
            Aboard::Craft(craft) => {
                let local = craft.frame().to_local(eye);
                rooms_of(craft, self.tick, &[], Vec2::ZERO, |inside| inside.sees_out(local)).unwrap_or(true)
            }
            Aboard::Base(base) => base::draw::with_rooms(base, self.tick, &[], |inside| {
                inside.sees_out(base.frame.to_local(eye))
            }),
        };
        !sees
    }

    /// Whether an eye in rooms may see a diver whose feet are at a place there,
    /// in the rooms' own frame.
    pub(crate) fn rooms_show(&self, aboard: &Aboard, eye: Vec3, feet: Vec3) -> bool {
        match aboard {
            Aboard::Craft(craft) => {
                let eye = craft.frame().to_local(eye);
                rooms_of(craft, self.tick, &self.room_doors(craft.id), Vec2::ZERO, |inside| inside.shows(eye, feet)).unwrap_or(true)
            }
            Aboard::Base(base) => {
                let eye = base.frame.to_local(eye);
                base::draw::with_rooms(base, self.tick, &self.room_doors(base.id), |inside| inside.shows(eye, feet))
            }
        }
    }

    /// What an eye in rooms sees of the sea, with the frame it is told in.
    /// None for an eye in the water.
    pub(crate) fn sight_out(&self, eye: Vec3) -> Option<(Frame, Sight)> {
        match self.crafts.within(eye).and_then(|id| self.crafts.aboard(id))? {
            Aboard::Craft(craft) => {
                let frame = craft.frame();
                let doors = self.room_doors(craft.id);
                Some((frame, rooms_of(craft, self.tick, &doors, Vec2::ZERO, |inside| inside.sight(frame.to_local(eye)))?))
            }
            Aboard::Base(base) => {
                let doors = self.room_doors(base.id);
                let sight = base::draw::with_rooms(base, self.tick, &doors, |inside| inside.sight(base.frame.to_local(eye)));
                Some((base.frame, sight))
            }
        }
    }

    /// How far open the grating over the well of each ladder in some rooms is, in the
    /// order of their deck's: by where who climbs there is seen to be.
    fn lids(&self, id: u32) -> Vec<f32> {
        let climbers = self.crew.divers.iter().filter(|diver| diver.here() && self.figure_aboard(diver.member) == Some(id));
        let feet: Vec<Vec3> = climbers.map(|diver| self.figure_feet(diver.member)).collect();
        let lids = self.crafts.aboard(id).and_then(|aboard| {
            aboard.rooms(|deck, _, _| {
                let open = |ladder| {
                    let climbs = feet.iter().filter(|feet| deck.on_ladder(**feet) == Some(ladder));
                    climbs.filter_map(|feet| deck.climbed(*feet)).map(|(up, high)| interior::lid_for(up, high)).fold(0.0, f32::max)
                };
                deck.ladders.iter().map(open).collect()
            })
        });
        lids.unwrap_or_default()
    }

    /// The bases, the decoys, the rooms the eye is in, and a builder's ghost:
    /// their part of a scene under the water.
    pub(crate) fn draw_vessels(&self, d: &mut DrawList, eye: Vec3, reach: f32) {
        let within = self.crafts.within(eye);
        let doors = self.doors();
        base::draw::draw(d, &self.crafts.bases, eye, reach, within, self.tick, &doors);
        base::sentry::draw(d, &self.crafts.bases, &self.crafts.bolts, eye, reach, self.tick);
        gear::draw_decoys(d, &self.crafts.decoys, eye, reach, self.tick);
        // A shock is outside her, so whoever is in her rooms sees it by the windows.
        for craft in self.crafts.list.iter().filter(|craft| craft.gear.arc.is_some() && (craft.pos - eye).length() < reach + 200.0) {
            let shine = if within == Some(craft.id) { 1.0 } else { water::shine(craft.pos, eye, reach) };
            gear::draw_arc(d, &craft.frame(), &grampus::BALLS, &craft.gear, self.tick, shine);
        }
        if let Some((id, aboard)) = within.and_then(|id| Some((id, self.crafts.aboard(id)?))) {
            let (between, lids) = (self.room_doors(id), self.lids(id));
            match aboard {
                Aboard::Craft(craft) => {
                    let local = craft.frame().to_local(eye);
                    let _ = rooms_of(craft, self.tick, &between, self.wheel_of(id), |inside| Inside { lids: &lids, ..*inside }.draw(d, local));
                }
                Aboard::Base(base) => base::draw::draw_inside(d, base, eye, self.tick, &doors, (&between, &lids)),
            }
            draw_breaches(d, &aboard, self.tick, self.tuning.vessels.hull.weld);
            if let Aboard::Craft(craft) = aboard
                && let Some(Mends::Welds(breach)) = self.mends(craft)
            {
                draw_mender(d, &aboard, breach, self.tick, self.tuning.vessels.hull.weld);
            }
            self.draw_rigs(d, id, &aboard, eye);
        }
        for diver in self.crew.divers.iter().filter(|diver| diver.here() && diver.build.is_some()) {
            if let Some(ghost) = self.ghost(diver.member) {
                base::draw::draw_ghost(d, &ghost, self.tick);
                // With the cable it would have.
                if let Some(base) = ghost.base.filter(|_| ghost.alone.is_some() && ghost.ok.is_ok()).and_then(|id| self.crafts.base(id)) {
                    let line = base::draw::cable(base, ghost.piece(0).foot());
                    base::draw::draw_cable(d, &line, (eye, reach), GOOD, ("ghost", 1));
                }
            }
        }
    }

    /// What the buttons do for a diver at a console, at a post of a MARLIN or building:
    /// there they have other work than elsewhere. None for one who does none of that.
    pub(crate) fn vessel_hints(&self, member: u8) -> Option<Vec<Hint>> {
        let diver = self.crew.get(member);
        if let Some(open) = diver.panel {
            return Some(match open.page {
                Page::Chart => vec![
                    Hint::note("mouse or arrows point"),
                    Hint::key("{fire}", "pin on or off"),
                    Hint::key("{mine}", "next sign"),
                    Hint::key("{use}", "leave"),
                ],
                _ => vec![Hint::note("arrows choose"), Hint::key(buttons::A, "do it"), Hint::key("{use}", "leave")],
            });
        }
        if diver.build.is_some() {
            // Setting it down and lifting it are in the lines on the part.
            return Some(vec![Hint::key("{use}", "all parts"), Hint::key("{mine}", "take away"), Hint::key("{build}", "stop building")]);
        }
        self.deck_lines(member).filter(|_| matches!(diver.at, At::Mount { .. })).map(|lines| lines.hints)
    }

    /// What a craft's self-repair does now, if it is fitted with one.
    pub fn mends<'a>(&self, craft: &'a Craft) -> Option<Mends<'a>> {
        let has = craft.fits.has(Fitting::SelfRepair) && craft.whole();
        has.then(|| mender::now(&craft.hull, -craft.pos.z, &craft.stats(&self.tuning), &self.tuning.vessels.mender))
    }

    /// Whether somebody is at a large sub's guns.
    pub(crate) fn gunned(&self, craft: u32) -> bool {
        self.crew.divers.iter().any(|mate| mate.here() && mate.at == At::Guns { craft })
    }

    /// What a ping marks: creatures in red, but in green those that harm nobody, and ore in
    /// its own color.
    fn found(&self, eye: Vec3, reach: f32) -> Vec<Found> {
        let creatures = self.life.creatures.iter().map(|creature| Found {
            id: creature.id,
            at: creature.pos,
            color: if self.tuning.life.breed(creature.kind).damage > 0 { WARN } else { HARMLESS },
            size: 11.0,
        });
        let nodes = self.mining.near(eye.ground(), reach).filter(Node::is_cut).map(|node| Found {
            id: node.spot,
            at: node.heart(),
            color: node.ore().glint(),
            size: 7.0,
        });
        creatures.chain(nodes).filter(|found| (found.at - eye).length() < reach).collect()
    }

    /// The lines over the scene for a diver with a part of this: the sonar's
    /// marks, the helm's gauges, a room's worries, a builder's part.
    pub(crate) fn draw_vessel_lines(&self, member: u8, camera: &Camera3, eye: Vec3, d: &mut DrawList) {
        let diver = self.crew.get(member);
        let tuning = &self.tuning.vessels.gear;
        let craft = diver.helm().or(diver.guns()).and_then(|id| self.crafts.get(id));
        if let Some(ping) = craft.and_then(|craft| craft.gear.ping) {
            let found = self.found(ping.at, ping.reach);
            gear::draw_ping(d, &ping, (camera, CANVAS_SIZE), &found, self.tick, tuning);
        }
        // And those of an echo mask, for its wearer.
        if let Some(ping) = diver.kit.rig.ping.filter(|_| diver.at == At::Water) {
            let found = self.found(ping.at, ping.reach);
            gear::draw_ping(d, &ping, (camera, CANVAS_SIZE), &found, self.tick, tuning);
        }
        self.draw_ways_in(member, camera, eye, d);
        // Over the gauges, and over what a suit bay has fitted to one in the water.
        let fitted = matches!(diver.at, At::Water | At::Ashore) && !diver.kit.working(&self.tuning.supply).is_empty();
        let foot = if fitted { FITTED_Y - 4.0 } else { 282.0 };
        if diver.build.is_some() {
            if diver.kit.screen.is_open() {
                // The page of parts tells what each is.
                return;
            }
            self.draw_builder(member, d, foot);
            return;
        }
        let works = self.works_lines(member);
        let Some(aboard) = diver.aboard().and_then(|id| self.crafts.aboard(id)) else {
            if !works.is_empty() {
                strip(d, &works, foot);
            }
            return;
        };
        // The shock's light comes in by every window, once and gone.
        if let Aboard::Craft(craft) = &aboard
            && let Some(born) = craft.gear.arc.filter(|_| !craft.gear.arcs.is_empty())
        {
            let left = 1.0 - self.tick.wrapping_sub(born) as f32 / 14.0;
            if left > 0.0 {
                let color = Color::rgba(184, 255, 242, (left * left * 70.0) as u8);
                d.rect(Rect::new(0.0, 0.0, CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32), color).tag("shock", 0);
            }
        }
        if !aboard.roomy() {
            if let Some(lines) = self.deck_lines(member) {
                strip(d, &lines.strip, foot);
                return;
            }
            let mut lines = works;
            if let Some(craft) = craft {
                let stats = craft.stats(&self.tuning);
                if craft.kind.small() {
                    lines.extend(power_and_depth(craft, &stats));
                }
                lines.extend(self.gear_lines(diver, craft, &stats));
            }
            if !lines.is_empty() && diver.panel.is_none() {
                strip(d, &lines, foot);
            }
            return;
        }
        if diver.panel.is_some() {
            return;
        }
        // Each breach, through the walls, so that whoever is to weld it finds
        // the room.
        if !matches!(diver.at, At::Guns { .. }) {
            let pose = aboard.pose(self.tick);
            let weld = self.tuning.vessels.hull.weld.max(1) as f32;
            let _ = aboard.rooms(|_, _, hull| {
                for breach in &hull.breaches {
                    let place = camera.project(pose.to_world(breach.at), CANVAS_SIZE);
                    let Some(at) = place.filter(|at| at.y > 54.0 && at.y < 280.0) else {
                        continue;
                    };
                    let shown = if self.tick % 40 < 28 { WARN } else { AMBER };
                    d.triangle(at + vec2(0.0, -7.0), at + vec2(7.0, 6.0), at + vec2(-7.0, 6.0), shown)
                        .tag("leak", breach.id);
                    if breach.welded > 0 {
                        d.rect(Rect::new(at.x - 15.0, at.y + 9.0, 30.0, 4.0), BACK).tag("leak", breach.id);
                        let done = 30.0 * breach.welded as f32 / weld;
                        d.rect(Rect::new(at.x - 15.0, at.y + 9.0, done, 4.0), GOOD).tag("leak", breach.id);
                    }
                }
            });
        }
        match aboard {
            Aboard::Craft(craft) => {
                let stats = craft.stats(&self.tuning);
                let mut lines = vec![(craft.look.name(), INK)];
                let speed = craft.vel.length() / 8.0;
                let order = ORDERS[usize::from(craft.order)].0;
                lines.push((format!("{order}  {speed:.1} M/S"), if craft.order == 1 { DIM } else { GOOD }));
                lines.extend(power_and_depth(craft, &stats));
                lines.push(share("HULL", craft.hull.points as f32 / stats.hull.max(1) as f32));
                let wet = craft.deck().map_or(0.0, |deck| craft.hull.flooded(&deck));
                if wet > 0.0 || !craft.hull.breaches.is_empty() {
                    let said = format!("WATER {:.0}%  BREACHES {}", wet * 100.0, craft.hull.breaches.len());
                    lines.push((said, WARN));
                }
                if let Some(mends) = self.mends(craft).filter(|mends| *mends != Mends::Rests) {
                    let (said, worry) = mends.said();
                    lines.push((said.into(), if worry { WARN } else { GOOD }));
                }
                lines.extend(self.gear_lines(diver, craft, &stats));
                if craft.dead {
                    lines = vec![(craft.look.name(), INK), ("DEAD: PATCH HER FROM OUTSIDE".into(), WARN)];
                }
                lines.splice(0..0, works);
                strip(d, &lines, foot);
                if matches!(diver.at, At::Helm { .. } | At::Guns { .. }) {
                    cross(d);
                }
            }
            Aboard::Base(base) => {
                let sum = base.sum(&self.tuning.base);
                let stats = base.stats(&self.tuning.base);
                let deep = base.depth();
                let mut lines = vec![
                    ("BASE".to_string(), INK),
                    share("AIR", base.air),
                    share("POWER", base.hull.power / stats.power.max(1.0)),
                    (format!("MAKES {:.1} TAKES {:.1}", sum.makes, sum.takes), if sum.makes < sum.takes { AMBER } else { DIM }),
                    (
                        format!("DEPTH {:.0}M OF {:.0}M", deep / 8.0, stats.rated / 8.0),
                        if deep > stats.rated { WARN } else { INK },
                    ),
                ];
                if !base.hull.breaches.is_empty() {
                    lines.push((format!("BREACHES {}", base.hull.breaches.len()), WARN));
                }
                lines.splice(0..0, works);
                strip(d, &lines, foot);
            }
        }
    }

    /// What a craft is fitted with that has a button at its posts, each with
    /// how ready it is.
    fn gear_lines(&self, diver: &Diver, craft: &Craft, stats: &Stats) -> Vec<(String, Color)> {
        let mut lines = Vec::new();
        let large = craft.kind == CraftKind::Grampus;
        if !matches!(diver.at, At::Helm { .. } | At::Guns { .. }) {
            return lines;
        }
        let ready = |wait: u32| if wait == 0 { INK } else { DIM };
        if let Some((said, may)) = self.eye_line_of_guns(diver.member) {
            lines.push((said, if may { INK } else { DIM }));
        }
        if craft.fits.has(Fitting::RivetGun) {
            let dry = craft.hull.power <= stats.power * self.tuning.arms.rivet_low;
            lines.push(if dry { ("RIVET GUN: NO POWER".into(), WARN) } else { ("{fire} RIVET GUN".into(), INK) });
        }
        if large && stats.torpedoes > 0 {
            let color = if craft.torpedoes == 0 { WARN } else { ready(craft.fire_wait) };
            lines.push((format!("{{fire}} TORPEDOES {}", craft.torpedoes), color));
        }
        if large && craft.fits.has(Fitting::ArcRing) {
            // Whether it is ready, and how many it would strike now: a press with
            // none near does nothing.
            let numbers = &self.tuning.vessels.gear;
            let near = in_shock((&craft.frame(), &grampus::BALLS), &self.life, numbers).count();
            lines.push(match (craft.gear.arc_wait, craft.hull.power < numbers.arc_uses, near) {
                (_, true, _) => ("ARC RING: NO POWER".into(), WARN),
                (wait @ 31.., ..) => (format!("ARC RING: {} S", wait.div_ceil(60)), DIM),
                (_, _, 0) => (format!("{{mine}} ARC RING: NONE IN {:.0}M", numbers.arc_reach / 8.0), DIM),
                (_, _, near) => (format!("{{mine}} ARC RING: {near} IN REACH"), if self.tick % 30 < 20 { AMBER } else { INK }),
            });
        }
        if craft.fits.has(Fitting::Launcher) {
            let color = if craft.torpedoes == 0 { WARN } else { ready(craft.fire_wait) };
            lines.push((format!("{{build}} LAUNCHER {}", craft.torpedoes), color));
        }
        if stats.sonar > 0.0 {
            lines.push(("{ping} SONAR".into(), ready(craft.gear.ping_wait)));
        }
        if craft.fits.has(Fitting::Decoys) {
            lines.push(("{decoy} DECOY".into(), ready(craft.gear.decoy_wait)));
        }
        lines
    }

    /// A mark at each way in near a swimmer and at a jetski that waits for
    /// them, at each free berth near a small sub's pilot, and at the boat's
    /// hook for who rides a jetski.
    fn draw_ways_in(&self, member: u8, camera: &Camera3, eye: Vec3, d: &mut DrawList) {
        let diver = self.crew.get(member);
        let craft = diver.helm().and_then(|id| self.crafts.get(id));
        let mut ways: Vec<(Vec3, &str)> = Vec::new();
        if diver.at == At::Water && diver.awake() {
            for craft in self.crafts.list.iter().filter(|craft| craft.kind == CraftKind::Grampus) {
                let frame = craft.frame();
                let ways_in = grampus::WAYS_OUT.iter().map(|way| frame.to_world(*way));
                let nearest = ways_in.min_by(|a, b| (*a - diver.pos).length().total_cmp(&(*b - diver.pos).length()));
                ways.extend(nearest.map(|at| (at, "HATCH")));
            }
            for base in &self.crafts.bases {
                let hatches = base.pieces.iter().filter(|piece| piece.part == Part::Hatch);
                ways.extend(hatches.map(|hatch| (base.frame.to_world(base::plan::hatch_out(hatch)), "HATCH")));
            }
            let waits = |craft: &&Craft| craft.docked.is_none() && self.may_ride(craft);
            ways.extend(self.crafts.list.iter().filter(waits).map(|craft| (craft.pos, "JETSKI")));
        } else if diver.helm().and_then(|id| self.crafts.get(id)).is_some_and(|c| c.kind.small() && c.docked.is_none()) {
            let taken = self.crafts.taken();
            let kind = craft.map_or(CraftKind::Pike, |craft| craft.kind);
            let free = self.crafts.berths(self.tick).into_iter().filter(|berth| berth.free_for(kind, &taken));
            ways.extend(free.map(|berth| (berth.drop, "DOCK")));
        } else if let Some(at) = self.free_hook(member) {
            ways.push((at, "HOOK"));
        }
        for (index, (at, name)) in ways.into_iter().enumerate() {
            let far = (at - self.body(member)).length();
            if !(20.0..MARKED).contains(&far) || seabed::floor_between(eye, at) {
                continue;
            }
            let on = |at: &Vec2| at.x > 20.0 && at.y > 54.0 && at.x < 620.0 && at.y < 280.0;
            if let Some(at) = camera.project(at, CANVAS_SIZE).filter(on) {
                let id = index as u32;
                d.rect_outline(Rect::centered(at, 9.0, 9.0), GOOD).tag("way", id);
                d.rect(Rect::centered(at, 3.0, 3.0), GOOD).tag("way", id);
                let said = format!("{name} {}M", (far / 8.0) as i32);
                // On a dark back: on a hull or bright water it cannot be read.
                let wide = crate::letters::width(&said) + 6.0;
                d.round_rect(Rect::new(at.x + 7.0, at.y - 7.0, wide, 13.0), 3.0, hud::BACK).tag("way", id);
                d.text(vec2(at.x + 10.0, at.y - 4.0), said, GOOD).tag("way", id);
            }
        }
    }

    fn draw_builder(&self, member: u8, d: &mut DrawList, foot: f32) {
        let Some(part) = self.crew.get(member).build else {
            return;
        };
        let good = Good::of_part(part);
        let left = good.map_or(0, |good| self.stored(good));
        let ghost = self.ghost(member);
        let has = self.has_part(part);
        let made = good.filter(|_| left == 0).and_then(recipe_of).map(|recipe| {
            let each: Vec<String> = recipe.from.iter().map(|(good, count)| format!("{count} {}", good.title().to_uppercase())).collect();
            format!("{}: {}", part.title(), each.join(", "))
        });
        let mut lines = vec![
            (made.unwrap_or_else(|| format!("{} x{left}", part.title())), if has { INK } else { WARN }),
            (part.note().to_uppercase(), DIM),
        ];
        if let Some(ghost) = &ghost
            && let Some(said) = self.would_cut(ghost)
        {
            lines.push((said, INK));
        }
        match ghost.as_ref().map(|ghost| ghost.ok) {
            Some(Ok(())) if !has => lines.push(("THE STORES ARE SHORT FOR ONE".into(), WARN)),
            Some(Ok(())) => lines.push(("{fire} SET IT HERE".into(), GOOD)),
            Some(Err(Why::TooFar)) => {
                let near = self.tuning.base.near / 8.0;
                lines.push((format!("TOO FAR: WITHIN {near:.0}M OF THE BASE"), WARN));
            }
            Some(Err(why)) => lines.push((why.title().to_uppercase(), WARN)),
            None if part.goes() == Goes::Ground => lines.push(("LOOK AT THE GROUND NEAR YOU".into(), AMBER)),
            None if self.crafts.bases.is_empty() => lines.push(("LOOK AT THE GROUND: NEARLY ANY WILL DO".into(), AMBER)),
            None => lines.push(("LOOK AT THE GROUND OR THE BASE".into(), AMBER)),
        }
        if ghost.as_ref().is_some_and(|ghost| ghost.starts()) {
            let lift = self.crew.get(member).lift;
            lines.push((format!("{{ping}} HIGHER {{decoy}} LOWER: {lift}M UP"), if lift > 0 { INK } else { DIM }));
        }
        if let Some(ghost) = &ghost
            && ghost.alone.is_some()
        {
            // It bears nothing of the base's depth: how far its cable goes.
            let base = ghost.base.and_then(|id| self.crafts.base(id));
            if let Some((_, far)) = base.and_then(|base| base.nearest(ghost.piece(0).foot())) {
                lines.push((format!("BY ITSELF, {:.0}M FROM THE BASE", far / 8.0), DIM));
            }
        } else if let Some(ghost) = &ghost
            && part != Part::Foundation
            && part.goes() != Goes::Ground
        {
            // How the base would bear the depth with it.
            let mut after = match ghost.base.and_then(|id| self.crafts.base(id)) {
                Some(base) => base.clone(),
                None => base::build::found(0, ghost.frame, &self.tuning.base),
            };
            after.pieces.push(ghost.piece(0));
            let (deep, rated) = (after.depth(), after.stats(&self.tuning.base).rated);
            let said = format!("BEARS {:.0}M, LIES AT {:.0}M", rated / 8.0, deep / 8.0);
            lines.push((said, if deep > rated { WARN } else { DIM }));
        }
        strip(d, &lines, foot);
    }

    /// The console a diver has open, over everything.
    pub(crate) fn draw_panel(&self, member: u8, d: &mut DrawList) {
        let Some(open) = self.crew.get(member).panel else {
            return;
        };
        match open.page {
            Page::Chart => self.draw_chart(member, d),
            Page::Refit => {
                let Some(craft) = self.crafts.get(open.on) else {
                    return;
                };
                let have = |fitting| self.spare(fitting);
                let now = craft.stats(&self.tuning);
                let then = self.tuning.vessels.stats(&open.panel.would_be(&craft.fits, &have));
                open.panel.draw_refit(d, &craft.fits, &craft.look, (&now, &then), &have);
                if !self.may_refit(craft) {
                    d.text(vec2(60.0, 296.0), super::hands::NOT_HERE, AMBER).tag("hud", 0);
                }
                let yard = self.yard(open.at);
                if yard.len() > 1 {
                    let said = format!("{{build}} NEXT CRAFT ({})", yard.len());
                    keys::line(d, vec2(380.0, 312.0), &said, AMBER, ("hud", 0));
                }
            }
            Page::Damage => {
                let Some(aboard) = self.crafts.aboard(open.at) else {
                    return;
                };
                let (name, lines) = match aboard {
                    Aboard::Craft(craft) => {
                        let stats = craft.stats(&self.tuning);
                        let patches = craft.hull.points < stats.hull;
                        let say = if !craft.hull.breaches.is_empty() {
                            (format!("WELD {} BREACHES FIRST", craft.hull.breaches.len()), true)
                        } else if patches {
                            ("PATCHING THE HULL".to_string(), false)
                        } else {
                            ("HULL SOUND".to_string(), false)
                        };
                        let mut lines = vec![
                            (format!("HULL {} OF {}", craft.hull.points, stats.hull), craft.hull.points * 3 < stats.hull),
                            say,
                            (format!("POWER {:.0} OF {:.0}", craft.hull.power, stats.power), craft.hull.power < stats.power * 0.2),
                        ];
                        if let Some(mends) = self.mends(craft) {
                            let (said, worry) = mends.said();
                            lines.push((said.into(), worry));
                        }
                        (craft.look.name(), lines)
                    }
                    Aboard::Base(base) => {
                        let sum = base.sum(&self.tuning.base);
                        let stats = base.stats(&self.tuning.base);
                        let lines = vec![
                            (format!("STRENGTH {:.1} OF {:.1}", sum.load, sum.bears), base.depth() > stats.rated),
                            (format!("AIR {:.0}%", base.air * 100.0), base.air < 0.25),
                            (format!("POWER {:.0} OF {:.0}", base.hull.power, stats.power), base.hull.power < stats.power * 0.2),
                            (format!("MAKES {:.1} TAKES {:.1}", sum.makes, sum.takes), sum.makes < sum.takes),
                        ];
                        ("BASE".to_string(), lines)
                    }
                };
                let _ = aboard.rooms(|deck, _, hull| open.panel.draw_damage(d, &name, hull, deck, &lines));
            }
        }
    }
}

fn share(name: &str, share: f32) -> (String, Color) {
    let color = if share > 0.5 {
        INK
    } else if share > 0.25 {
        AMBER
    } else {
        WARN
    };
    (format!("{name} {:.0}%", share.clamp(0.0, 1.0) * 100.0), color)
}

fn power_and_depth(craft: &Craft, stats: &Stats) -> Vec<(String, Color)> {
    let deep = (-craft.pos.z).max(0.0);
    let color = if deep > stats.rated {
        WARN
    } else if deep > stats.rated * 0.85 {
        AMBER
    } else {
        INK
    };
    vec![
        share("POWER", craft.hull.power / stats.power.max(1.0)),
        (format!("DEPTH {:.0}M OF {:.0}M", deep / 8.0, stats.rated / 8.0), color),
    ]
}

/// Lines in the lower left corner, over the bar of what the buttons do.
fn strip(d: &mut DrawList, lines: &[(String, Color)], foot: f32) {
    let wide = lines.iter().map(|(line, _)| crate::letters::width(line)).fold(0.0, f32::max);
    let high = lines.len() as f32 * 12.0 + 6.0;
    let top = foot - high;
    d.round_rect(Rect::new(8.0, top, wide + 14.0, high), 5.0, BACK).tag("hud", 0);
    // The buttons of them in one column, all as wide.
    let marks = lines.iter().filter_map(|(line, _)| line.starts_with('{').then(|| line.split_once("} ")).flatten());
    let column = marks.map(|(mark, _)| crate::letters::room(&format!("{mark}}}"))).fold(0.0, f32::max);
    for (at, (line, color)) in lines.iter().enumerate() {
        let at = vec2(15.0, top + 5.0 + at as f32 * 12.0);
        // Those with one button to begin with have what it does in line.
        match line.split_once("} ").filter(|(mark, rest)| mark.starts_with('{') && !rest.contains('{')) {
            Some((mark, does)) => {
                let names = at + vec2(column + 4.0, 0.0);
                keys::under(d, names - vec2(4.0, 0.0), column, &format!("{mark}}}"), *color != DIM, ("hud", 0));
                d.text(names, does, *color).tag("hud", 0);
            }
            None => keys::line(d, at, line, *color, ("hud", 0)),
        }
    }
}

fn cross(d: &mut DrawList) {
    let middle = vec2(CANVAS_SIZE.0 as f32 / 2.0, CANVAS_SIZE.1 as f32 / 2.0);
    for (x, y, wide, high) in [(-7.0, -0.5, 5.0, 1.0), (2.0, -0.5, 5.0, 1.0), (-0.5, -7.0, 1.0, 5.0), (-0.5, 2.0, 1.0, 5.0)] {
        d.rect(Rect::new(middle.x + x, middle.y + y, wide, high), INK).tag("cross", 0);
    }
}
