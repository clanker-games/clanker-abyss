//! The boxes an earlier crew left on their way down: two in every zone, put
//! there by hand, and in the east those of the light's keeper, each with something of use in it and a line or two of what
//! became of them. A box is opened once, by whoever comes to it first, and
//! the whole crew reads what is in its lid.
//!
//! Where they are is in no state, only which are open: `World::finds`, a bit
//! a box.

use std::sync::OnceLock;

use engine::prelude::*;

use crate::seabed::{Zone, floor_between, floor_height};
use crate::supply::goods::Good;
use crate::supply::stock::Stock;
use crate::water::{self, Hides};
use crate::ways::facing;
use crate::{CANVAS_SIZE, Event, World, pieces};

/// How near a diver opens a box, how far off its lamp is seen near the surface, and how long
/// the lines in its lid show, in steps.
const HAND: f32 = 22.0;
const SEEN: f32 = 640.0;
const SHOWS: u32 = 60 * 9;

/// The lamp on a box nobody has opened.
const LAMP: Color = Color::rgb(255, 214, 110);

/// What stands round a box: a solid, its place from the box, the way it is
/// turned and its size.
type Prop = (&'static str, (f32, f32), f32, f32);

/// A box and what is round it.
pub struct Find {
    pub zone: Zone,
    pub title: &'static str,
    /// Its place on the ground.
    pub at: (f32, f32),
    pub goods: &'static [(Good, u32)],
    /// What is written in its lid.
    pub lines: [&'static str; 2],
    props: &'static [Prop],
}

const fn find(
    zone: Zone,
    title: &'static str,
    at: (f32, f32),
    goods: &'static [(Good, u32)],
    lines: [&'static str; 2],
    props: &'static [Prop],
) -> Find {
    Find {
        zone,
        title,
        at,
        goods,
        lines,
        props,
    }
}

/// Every box, in the order its crew left them. A save keeps which are open
/// by their places here: a new one goes at the end.
pub const FINDS: [Find; 25] = [
    find(
        Zone::Reef,
        "The mooring",
        (3034.0, 4478.0),
        &[(Good::Flare, 2), (Good::Patch, 1)],
        ["Four of us, one boat, good water.", "We leave a box wherever we stop."],
        &[("barrel", (-14.0, 8.0), 0.4, 0.9), ("shell_spiral", (9.0, -8.0), 1.0, 1.0)],
    ),
    find(
        Zone::Reef,
        "Under the cay",
        (3560.0, 4210.0),
        &[(Good::Fins, 1)],
        ["Tove swam to the cay and back.", "The fins are for whoever is slower."],
        &[("clam", (-16.0, 6.0), 0.8, 1.2), ("wreck_plate", (20.0, 18.0), 2.0, 0.5)],
    ),
    find(
        Zone::Flats,
        "Survey stakes",
        (2902.0, 5132.0),
        &[(Good::HandLamp, 1), (Good::Glass, 2)],
        ["Level ground, all the way south.", "If we stay, we build here."],
        &[
            ("marker", (40.0, 0.0), 0.0, 1.4),
            ("marker", (-40.0, 0.0), 0.0, 1.4),
            ("marker", (0.0, 40.0), 0.0, 1.4),
            ("marker", (0.0, -40.0), 0.0, 1.4),
        ],
    ),
    find(
        Zone::Flats,
        "The drums",
        (4080.0, 4860.0),
        &[(Good::Medgel, 2), (Good::Cell, 1)],
        ["Han counts the drums every night.", "One fewer today. Nobody took it."],
        &[
            ("barrel", (14.0, 6.0), 0.3, 1.0),
            ("barrel", (24.0, 2.0), 1.7, 1.0),
            ("barrel", (18.0, 16.0), 3.1, 1.0),
            ("barrel", (-26.0, -20.0), 4.4, 1.0),
        ],
    ),
    find(
        Zone::Kelp,
        "The kelp cutters",
        (1400.0, 4300.0),
        &[(Good::Satchel, 1), (Good::Weave, 3)],
        ["You can hear the small ones coming.", "The long one makes no sound at all."],
        &[("locker", (-14.0, 4.0), 0.2, 1.0), ("crate", (12.0, 14.0), 0.9, 0.8)],
    ),
    find(
        Zone::Kelp,
        "The drowned buoy",
        (1690.0, 3790.0),
        &[(Good::AirFlask, 3), (Good::Wire, 2)],
        ["The buoy went under in the night.", "Something pulled. We cut the line."],
        &[("beacon", (16.0, 4.0), 0.0, 1.6), ("boat_anchor", (-18.0, 10.0), 0.6, 1.2)],
    ),
    find(
        Zone::Graveyard,
        "The purser's box",
        (4852.0, 3999.0),
        &[(Good::Cell, 2), (Good::Plate, 3)],
        ["Her holds were open when we came.", "Open from the inside."],
        &[],
    ),
    find(
        Zone::Graveyard,
        "The blue container",
        (5190.0, 4170.0),
        &[(Good::BoltGun, 1), (Good::Alloy, 1)],
        ["We are not the first to dig here.", "The first left their guns behind."],
        &[("container_open", (-46.0, 0.0), 0.0, 1.0), ("wreck_pipe", (18.0, 22.0), 1.1, 1.0)],
    ),
    find(
        Zone::BlueHole,
        "The bottom step",
        (2640.0, 4470.0),
        &[(Good::ArcLamp, 1)],
        ["It goes down past our lamps.", "So we left the big one at the bottom."],
        &[("crystal_blue", (-20.0, 10.0), 0.4, 1.0), ("rock_b", (26.0, -14.0), 1.2, 0.8)],
    ),
    find(
        Zone::BlueHole,
        "The throat",
        (2550.0, 4174.0),
        &[(Good::Cobalt, 4), (Good::Cell, 1)],
        ["There is a way through to the wall.", "Warm water comes up it at night."],
        &[("marker", (10.0, 8.0), 0.5, 1.4)],
    ),
    find(
        Zone::Wall,
        "The pod that missed",
        (3360.0, 3126.0),
        &[(Good::Alloy, 2), (Good::Torpedo, 2)],
        ["Orbit dropped this one over the edge.", "Nobody goes down for it. We did."],
        &[("pod_open", (-24.0, 6.0), 0.4, 1.2), ("wreck_plate", (22.0, -20.0), 0.9, 0.6)],
    ),
    find(
        Zone::Wall,
        "Rope's end",
        (1792.0, 2864.0),
        &[(Good::Alloy, 2), (Good::Medgel, 3)],
        ["The rope ends here. Mirre did not.", "Mirre says there is light below."],
        &[("rock_c", (-26.0, 0.0), 0.7, 1.0), ("crate", (14.0, 12.0), 2.2, 0.8)],
    ),
    find(
        Zone::Hollows,
        "The dry camp",
        (4425.0, 2520.0),
        &[(Good::ShockLance, 1)],
        ["Dry enough to sleep in turns, once.", "Sound carries. We talk with our hands."],
        &[
            ("bench", (-22.0, 0.0), 0.0, 1.0),
            ("locker", (-10.0, 22.0), -1.5, 1.0),
            ("crate_b", (16.0, 14.0), 0.7, 1.2),
        ],
    ),
    find(
        Zone::Hollows,
        "The crack",
        (4760.0, 2640.0),
        &[(Good::JetFins, 1)],
        ["Tove found a crack to hide in.", "It could not reach. It waited two days."],
        &[("crystal_rose", (16.0, 12.0), 0.3, 0.9), ("stalagmite", (-22.0, 10.0), 0.0, 1.0)],
    ),
    find(
        Zone::Vents,
        "The drill",
        (1628.0, 1866.0),
        &[(Good::Alloy, 3), (Good::Cell, 3)],
        ["The drill ran for an hour.", "An hour is all they need to find you."],
        &[
            ("lifter", (-20.0, 6.0), 0.0, 2.2),
            ("wreck_pipe", (18.0, 16.0), 0.5, 1.0),
            ("ember_rock", (30.0, -20.0), 1.0, 1.0),
        ],
    ),
    find(
        Zone::Vents,
        "The warm place",
        (966.0, 1828.0),
        &[(Good::Core, 1), (Good::Sulfur, 4)],
        ["Han will not leave the warm.", "Three of us go on."],
        &[("tube_worms", (-18.0, 8.0), 0.2, 1.1), ("tube_worms", (20.0, 14.0), 1.9, 0.9)],
    ),
    find(
        Zone::Trench,
        "Inside the ribs",
        (2860.0, 560.0),
        &[(Good::Core, 2)],
        ["It died where it stood. What does that?", "Mirre sat inside it and laughed."],
        &[("glow_cap", (-20.0, 12.0), 0.4, 1.0)],
    ),
    find(
        Zone::Trench,
        "The last lamp",
        (2354.0, 810.0),
        &[(Good::RailSpear, 1), (Good::Core, 1)],
        ["One lamp left, and I leave it lit.", "If you read this, do not cut here."],
        &[("lantern_stalk", (-22.0, 10.0), 0.4, 1.0), ("crate_b", (12.0, 12.0), 0.7, 1.2)],
    ),
    // The keeper of the light, who was there before the four and saw them pass.
    find(
        Zone::Lantern,
        "The keeper's locker",
        (7392.0, 4312.0),
        &[(Good::SteelTank, 1), (Good::Flare, 2)],
        ["If my light is on, you are welcome.", "Take the tank. I have gills by now."],
        &[("locker", (-16.0, 6.0), 0.4, 1.0), ("life_ring", (15.0, -8.0), 1.1, 1.0)],
    ),
    find(
        Zone::Lantern,
        "The keyhole",
        (7626.0, 4925.0),
        &[(Good::Garnet, 6), (Good::Medgel, 2)],
        ["The turtles sleep here in a blow.", "I count them out in the morning."],
        &[("shell_spiral", (12.0, -8.0), 0.4, 1.2)],
    ),
    find(
        Zone::Flats,
        "The keeper's garden",
        (7196.0, 5404.0),
        &[(Good::Plate, 4), (Good::Glass, 2)],
        ["Flat as a table. I grew grass on it.", "Build here if you come to stay."],
        &[("marker", (26.0, 0.0), 0.0, 1.4), ("barrel", (-20.0, 14.0), 1.2, 1.0)],
    ),
    find(
        Zone::Kelp,
        "The drying line",
        (8520.0, 4690.0),
        &[(Good::Weave, 4), (Good::AirFlask, 2)],
        ["Amber kelp keeps better than green.", "The coiler thinks so too."],
        &[("crate", (14.0, 10.0), 0.4, 0.9), ("beacon", (-16.0, 8.0), 0.0, 1.4)],
    ),
    find(
        Zone::Graveyard,
        "The bargeman's box",
        (7066.0, 3330.0),
        &[(Good::Cell, 2), (Good::Alloy, 2)],
        ["Two barges, one night, my light out.", "I have not let it go out since."],
        &[("container", (-44.0, 14.0), 0.9, 1.0), ("wreck_pipe", (24.0, 18.0), 2.1, 1.0)],
    ),
    find(
        Zone::Wall,
        "The long line",
        (7236.0, 2790.0),
        &[(Good::Torpedo, 3), (Good::Alloy, 2)],
        ["Four divers went by, heading west.", "I flashed. Only one of them waved."],
        &[("rock_c", (-26.0, 0.0), 0.7, 1.0), ("boat_anchor", (18.0, 8.0), 0.6, 1.2)],
    ),
    find(
        Zone::Hollows,
        "The blue rooms",
        (7950.0, 2262.0),
        &[(Good::Cobalt, 6), (Good::Core, 1)],
        ["You can hear the sea turn over here.", "I came down once. Once was enough."],
        &[("crystal_blue", (-20.0, 10.0), 0.4, 1.0), ("bench", (18.0, 14.0), 0.8, 1.0)],
    ),
];

/// Where each lies, worked once.
pub fn places() -> &'static [Vec3] {
    static PLACES: OnceLock<Vec<Vec3>> = OnceLock::new();
    PLACES.get_or_init(|| {
        FINDS.iter().map(|find| vec3(find.at.0, find.at.1, floor_height(find.at.0, find.at.1))).collect()
    })
}

/// Whether a place on the ground is one of theirs: nothing grows there.
pub fn taken(at: Vec2, room: f32) -> bool {
    FINDS.iter().any(|find| (at - vec2(find.at.0, find.at.1)).length() < 34.0 + room)
}

/// The middle of a box, where a hand goes and its lamp is.
fn heart(index: usize) -> Vec3 {
    places()[index] + vec3(0.0, 0.0, 6.0)
}

impl World {
    pub fn opened(&self, find: usize) -> bool {
        self.finds >> find & 1 == 1
    }

    /// The box a swimmer at `from` can open, looking along `way`.
    pub(crate) fn find_in_hand(&self, from: Vec3, way: Vec3) -> Option<usize> {
        (0..FINDS.len()).filter(|&find| !self.opened(find)).find(|&find| {
            let to = heart(find) - from;
            let far = to.length();
            far < HAND && (far < 10.0 || to.dot(way) > far * 0.4)
        })
    }

    /// Open a box: what fits goes in the diver's pack and the rest floats by
    /// it, and all of the crew reads its lid.
    pub(crate) fn open_find(&mut self, member: u8, find: usize, events: &mut Vec<Event>) {
        if self.opened(find) {
            return;
        }
        self.finds |= 1 << find;
        let (what, at) = (&FINDS[find], heart(find));
        let mut left = Stock::default();
        let kit = &mut self.crew.get_mut(member).kit;
        for &(good, count) in what.goods {
            let fits = kit.gather(good, count, &self.tuning.supply);
            if fits > 0 {
                kit.note_goods(good, fits);
            }
            if fits < count {
                left.add(good, count - fits);
            }
        }
        let beside = at + vec3(0.0, 0.0, 6.0);
        self.supply.hands.leave(&mut self.ids, beside, left, self.tick, true);
        let head = format!("{}, {} of {}", what.title, self.finds.count_ones(), FINDS.len());
        for diver in self.crew.divers.iter_mut().filter(|diver| diver.here()) {
            for line in [head.as_str(), what.lines[0], what.lines[1]] {
                diver.kit.note_for(line, SHOWS);
            }
        }
        events.push(Event::Found {
            member,
            find: find as u32,
            at: at.into(),
        });
    }

    /// The boxes and what stands round them.
    pub(crate) fn draw_finds(&self, d: &mut DrawList, eye: Vec3, reach: f32, hides: Hides) {
        for (index, (find, &at)) in FINDS.iter().zip(places()).enumerate() {
            if (at - eye).ground().length() > reach + 60.0 || hides(at, 90.0) {
                continue;
            }
            let id = index as u32;
            for &(name, (x, y), turn, size) in find.props {
                let (x, y) = (at.x + x, at.y + y);
                let stands = vec3(x, y, floor_height(x, y));
                pieces::solid(d, name, stands, water::shine(stands, eye, reach))
                    .turn(turn)
                    .scale(size)
                    .no_shadow()
                    .tag("find_prop", id);
            }
            let turn = index as f32 * 1.3;
            if self.opened(index) {
                d.solid("crate", at).turn(turn).scale(0.7).no_shadow().tag("find", id);
            } else {
                d.solid("crate_c", at).turn(turn).scale(1.4).tag("find", id);
                pieces::solid(d, "marker", at + (facing(turn, 0.0) * 8.0), water::shine(at, eye, reach)).scale(1.3).no_shadow().tag("find", id);
            }
        }
    }

    /// The lamps of the boxes nobody has opened, over the scene: they blink,
    /// two short and a wait, so that they are not taken for ore.
    pub(crate) fn draw_find_lamps(&self, camera: &Camera3, eye: Vec3, d: &mut DrawList) {
        if eye.z >= 0.0 {
            return;
        }
        let seen = SEEN * water::closes_in(-eye.z);
        for index in (0..FINDS.len()).filter(|&find| !self.opened(find)) {
            let at = heart(index) + vec3(0.0, 0.0, 6.0);
            let far = (at - eye).length();
            let beat = (self.tick + index as u32 * 31) % 120;
            if far > seen || !(beat < 14 || (24..38).contains(&beat)) || floor_between(eye, at) || self.crafts.between(eye, at, self.tick) {
                continue;
            }
            if let Some(on) = camera.project(at, CANVAS_SIZE) {
                let size = 2.0 + 4.0 * (1.0 - far / seen);
                d.ellipse(on, size * 2.6, size * 2.6, LAMP.with_alpha(50)).tag("find_lamp", index as u32);
                d.ellipse(on, size, size, LAMP.with_alpha(220)).tag("find_lamp", index as u32);
            }
        }
    }
}
