//! The water: its color by depth, and what drifts in it for show.
//!
//! The deeper the camera, the darker the water and the nearer its murk
//! closes in: the scene's haze and sky are worked from the camera's depth on
//! every frame. Specks that sink and bubbles are drawn from the game's count of
//! steps; only the bubbles are in the state, and
//! nothing reads them.

use engine::{AddedScene, Lens};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::base::Base;
use crate::ground::STEPS;
use crate::hulls::Hull;
use crate::seabed::{self, CEILING, DEEPEST, Zone, floor_height, in_cave, mixed};
use crate::night::{self, NightTuning};
use crate::shoals;
use crate::surface::{self, SEEN_BELOW, daylight, mix, sky_at};
use crate::ways::unit;
use crate::CANVAS_SIZE;

/// The water's numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterTuning {
    /// Units from the eye where the murk starts, and where it hides
    /// everything, at the surface and at the trench's floor.
    pub murk_from: f32,
    pub murk_full_shallow: f32,
    pub murk_full_deep: f32,
    /// Units each way of what the camera looks at that shadows are cast in,
    /// and the steps down its ramp a pixel in shadow moves.
    pub shadow_reach: f32,
    pub shadow_steps: i32,
    /// The light the waves throw by day: how strong its net on the floor is and
    /// its shafts in the water, each of 1 and none at 0, how wide a mesh of the
    /// one and a shaft of the other are, how deep either is seen, and how far
    /// from the eye.
    #[serde(default = "since::net")]
    pub net: f32,
    #[serde(default = "since::net_size")]
    pub net_size: f32,
    #[serde(default = "since::shafts")]
    pub shafts: f32,
    #[serde(default = "since::shafts_size")]
    pub shafts_size: f32,
    #[serde(default = "since::light_deep")]
    pub light_deep: f32,
    #[serde(default = "since::light_far")]
    pub light_far: f32,
    /// Soft shadows, dark corners and light that is thrown on.
    #[serde(default = "since::soft")]
    pub soft: SoftTuning,
    /// How dark it is where no day comes down, in the sea and for an eye in rooms.
    #[serde(default = "since::dark")]
    pub dark: DarkTuning,
    #[serde(default = "since::rooms")]
    pub rooms: DarkTuning,
    /// How the upper water looks by the moon.
    #[serde(default = "since::moon")]
    pub moon: NightTuning,
}

/// Today's numbers for what a shared world made before v0.3 or v0.4 lacks.
mod since {
    use super::{DarkTuning, NightTuning, SoftTuning};
    use crate::Tuning;

    macro_rules! today {
        ($($field:ident: $of:ty),*) => {
            $(pub fn $field() -> $of { Tuning::default().water.$field })*
        };
    }
    // v0.3, the light of the waves.
    today!(net: f32, net_size: f32, shafts: f32, shafts_size: f32, light_deep: f32, light_far: f32);
    // v0.4, the dark between lamps.
    today!(dark: DarkTuning, rooms: DarkTuning);
    // v0.9, moonlight in the water.
    today!(moon: NightTuning);
    // v0.12, soft light.
    today!(soft: SoftTuning);
}

/// The engine's soft light (its A227). With all at 0 a frame is as it was without.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoftTuning {
    /// How far a shadow's edge goes to each side for each unit it falls.
    pub spread: f32,
    /// How dark the most closed in corner is, of 255, in the sea, over it and for an
    /// eye in rooms, where a lamp on a wall would have a dark ring if it were strong.
    pub corner: u8,
    pub corner_over: u8,
    pub corner_rooms: u8,
    /// How near what closes a corner in stands, in units, and the same in rooms.
    pub reach: f32,
    pub reach_rooms: f32,
    /// How much of its light a thing throws on what is by it.
    pub bounce: f32,
    /// The same in rooms, whose walls are pale: what they throw is more than so weak a
    /// corner takes, and would make it the lighter place.
    pub bounce_rooms: f32,
}

impl SoftTuning {
    /// Puts the dark corners and the thrown light in a scene: toward `color`, `dark`
    /// of 255 at the most.
    fn corners(&self, scene: AddedScene<'_>, color: Color, dark: u8) {
        Self::put(scene, color.with_alpha(dark), self.reach, self.bounce);
    }

    fn put(scene: AddedScene<'_>, color: Color, reach: f32, bounce: f32) {
        if color.a > 0 || bounce > 0.0 {
            scene.corners(color, reach).bounce(bounce);
        }
    }

    /// The same for an eye in rooms.
    fn rooms(&self, scene: AddedScene<'_>) {
        Self::put(scene, CORNER_ROOMS.with_alpha(self.corner_rooms), self.reach_rooms, self.bounce_rooms);
    }
}

/// What a corner sinks to that light does not get into: under the water, over it
/// and for an eye in rooms.
const CORNER: Color = Color::rgb(6, 34, 66);
const CORNER_OVER: Color = Color::rgb(34, 34, 58);
const CORNER_ROOMS: Color = Color::rgb(8, 14, 30);

/// How dark it is where the gloom is whole.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DarkTuning {
    /// The share of the dark that shows with no lamp, and what of it a lamp that
    /// reaches [`LAMP_WHOLE`] takes off everything in sight. What a lamp lights is
    /// lit by [`crate::lamps`]; rooms have none of those, so there this is large. At
    /// night near the surface it is `night`: the pale sand would burn out in lamps as
    /// strong as the deep's, so they are weak there and this does the more.
    pub most: f32,
    pub lift: f32,
    pub night: f32,
    /// The color the light and the shade sink to, and how strongly each is laid on.
    pub color: [u8; 3],
    pub lit: f32,
    pub shade: f32,
    /// The share of the way to the murk's end that is clear water: the more, the
    /// better what is far off stands out from the murk behind it.
    pub clear: f32,
    /// How much darker the water itself is than by day, of 1.
    pub water: f32,
}

/// What the waves' light adds to the floor, and the color of a shaft of it.
const NET: Color = Color::rgb(160, 208, 160);
const SHAFTS: Color = Color::rgb(190, 245, 238);
/// The same of the moon's.
const MOON_NET: Color = Color::rgb(96, 160, 210);
const MOON_SHAFTS: Color = Color::rgb(110, 176, 226);

/// The light of the waves over an eye under them at `tick`, with `day` of the
/// sun and the rest of it the moon's.
fn waves(tick: u32, day: f32, tuning: &WaterTuning) -> Waves {
    let of = |sun: Color, moon: Color, most: f32, least: f32| {
        mix(moon, sun, day).with_alpha(((most * day + least * (1.0 - day)) * 255.0).round() as u8)
    };
    Waves::new(0.0, tick)
        .reach(tuning.light_deep, tuning.light_far)
        .net(of(NET, MOON_NET, tuning.net, tuning.moon.net), tuning.net_size)
        .rays(of(SHAFTS, MOON_SHAFTS, tuning.shafts, tuning.moon.shafts), tuning.shafts_size)
}

/// The way the light lies: from above, a little from the north-west. Its
/// length is the steps a face straight toward it gains under the soft light.
pub const LIGHT: Vec3 = vec3(-0.45, -0.3, 1.25);

/// The light's own color where it falls under the water and the shade's where
/// it does not, each with the most of it as its alpha.
pub const LIT: Color = Color::rgba(190, 255, 235, 34);
pub const SHADE: Color = Color::rgba(12, 40, 110, 72);
/// The same over the water.
const LIT_OVER: Color = Color::rgba(255, 236, 190, 40);
const SHADE_OVER: Color = Color::rgba(60, 90, 160, 56);

/// The water far off and overhead, just under the surface and at the
/// trench's floor.
const FAR_SHALLOW: Color = Color::rgb(34, 142, 176);
const FAR_DEEP: Color = Color::rgb(6, 26, 48);
const UP_SHALLOW: Color = Color::rgb(150, 226, 232);
const UP_DEEP: Color = Color::rgb(10, 44, 72);

/// What a zone does to the water's color far off, how much of it at the most,
/// and how far one sees there, of the usual.
const fn cast(zone: Zone) -> (Color, f32, f32) {
    match zone {
        Zone::Reef => (Color::rgb(52, 178, 196), 0.45, 1.1),
        // Greener and paler, as over white sand.
        Zone::Lantern => (Color::rgb(78, 200, 190), 0.55, 1.12),
        Zone::Flats => (Color::rgb(40, 150, 178), 0.2, 1.0),
        Zone::Kelp => (Color::rgb(46, 118, 84), 0.62, 0.7),
        Zone::Graveyard => (Color::rgb(58, 92, 96), 0.5, 0.85),
        Zone::BlueHole => (Color::rgb(14, 58, 140), 0.6, 1.0),
        Zone::Wall => (Color::rgb(16, 74, 132), 0.35, 1.1),
        Zone::Hollows => (Color::rgb(58, 48, 120), 0.5, 0.9),
        Zone::Vents => (Color::rgb(150, 62, 40), 0.66, 0.85),
        Zone::Trench => (Color::rgb(8, 36, 76), 0.5, 0.95),
    }
}

/// How the water looks from one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The color far things fade into, whole at `full` units from the eye,
    /// which is as far as anything need be drawn.
    pub far: Color,
    /// The color straight overhead.
    pub up: Color,
    pub from: f32,
    pub full: f32,
}

/// How far what goes by sight reaches for one so deep, of how far at the surface:
/// less as the murk closes in, but not as fast as [`look`] has it, for a lamp
/// pushes that back. The dens awake go by it, so none wakes in sight, which a test
/// holds them to.
pub fn closes_in(depth: f32) -> f32 {
    1.0 - 0.28 * (depth / DEEPEST).clamp(0.0, 1.0).sqrt()
}

/// How much less far one sees in the upper water at night, of 1.
const NIGHT_CLOSER: f32 = 0.2;

/// How far round the eye the water takes its color from the zones.
const CAST_REACH: f32 = 150.0;

/// The water's look for an eye under it, at a step of the game.
pub fn look(eye: Vec3, tick: u32, tuning: &WaterTuning) -> Look {
    let depth = -eye.z;
    let share = (depth / DEEPEST).clamp(0.0, 1.0);
    // The dark closes in faster near the surface than it does far down.
    let dark = 1.0 - (1.0 - share) * (1.0 - share);
    let mut far = mix(FAR_SHALLOW, FAR_DEEP, dark);
    let mut full = tuning.murk_full_shallow
        + (tuning.murk_full_deep - tuning.murk_full_shallow) * share.sqrt();
    // The zones round the eye each lend their color, so it shifts as one goes.
    let (mut cast_r, mut cast_g, mut cast_b, mut most, mut sight) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let round = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.6, 0.6), (-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6)];
    let part = 1.0 / round.len() as f32;
    let (mut roofed, mut walls) = (0.0, 0.0);
    for (x, y) in round {
        let (color, much, sees) = cast(Zone::at(eye.ground() + vec2(x, y) * CAST_REACH));
        cast_r += f32::from(color.r) * part;
        cast_g += f32::from(color.g) * part;
        cast_b += f32::from(color.b) * part;
        most += much * part;
        sight += sees * part;
        if in_cave(eye + vec3(x, y, 0.0) * 40.0) {
            roofed += part;
        }
        walls += part;
    }
    let bright = 1.0 - dark * 0.75;
    let color = Color::rgb((cast_r * bright) as u8, (cast_g * bright) as u8, (cast_b * bright) as u8);
    far = mix(far, color, most);
    full *= sight;
    let mut up = mix(mix(UP_SHALLOW, UP_DEEP, dark), far, 0.25);
    // Under a tunnel's roof no light comes down.
    let roofed = roofed / walls;
    far = mix(far, Color::rgb(6, 8, 22), roofed * 0.72);
    up = mix(up, Color::rgb(4, 6, 16), roofed * 0.9);
    full += (tuning.murk_full_deep - full) * roofed * 0.8;
    // At night the upper water is dark too.
    let (day, _) = daylight(tick);
    let night = (1.0 - day) * (1.0 - share) * 0.68;
    full *= 1.0 - NIGHT_CLOSER * (1.0 - day) * (1.0 - share);
    Look {
        far: mix(far, tone(tuning.moon.far), night),
        up: mix(up, Color::rgb(10, 20, 52), night),
        from: tuning.murk_from,
        full,
    }
}

/// The depth from which a swimmer with no lamp sees less and less of what is
/// near, and over how many units more; and the reach of a lamp that makes up
/// for all of it.
const GLOOM_FROM: f32 = 170.0;
const GLOOM_OVER: f32 = 280.0;
const LAMP_WHOLE: f32 = 260.0;

/// How dark it is at a place, from 0 where the day is whole to 1: by the hour, and
/// by the depth. Night is only near the surface, for the deep has none of the day
/// either way.
pub fn gloom(at: Vec3, tick: u32) -> (f32, f32) {
    let (day, _) = daylight(tick);
    let night = (1.0 - day) * (1.0 + at.z / 420.0).clamp(0.0, 1.0);
    (night, ((-at.z - GLOOM_FROM) / GLOOM_OVER).clamp(0.0, 1.0))
}

/// How strongly a thing at `at` that gives light shines for an eye that sees
/// `reach`: whole near by, and less over the last part of the way, since the
/// murk hides only half of a light and nothing is drawn past the reach.
pub fn shine(at: Vec3, eye: Vec3, reach: f32) -> f32 {
    ((1.0 - (at - eye).length() / reach) / FADES).clamp(0.0, 1.0)
}

/// The share of the reach over which lights go out.
const FADES: f32 = 0.45;

/// What is round the eye of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    /// The sea, or the air over it.
    Open,
    /// Dry rooms that see out to the sea.
    Windows,
    /// Dry rooms, and nothing else to see.
    Walls,
}

/// How a frame is finished for an eye: its colors by the depth, and the halo
/// round what gives light.
pub fn finish(d: &mut DrawList, eye: Vec3, tick: u32, round: Round) {
    d.finish().glow(GLOW_WIDE, glow(eye, tick, round)).graded(grade(eye, round));
}

/// How far a halo reaches, of the engine's five sizes.
const GLOW_WIDE: u32 = 3;

/// How strong the halos are at noon by the surface, in the dark, and in rooms,
/// where the lamps are near and many: with a window it is between the two, for
/// the lights out in the sea.
const GLOW_BY_DAY: f32 = 0.45;
const GLOW_IN_DARK: f32 = 1.1;
const GLOW_WINDOWS: f32 = 0.4;
const GLOW_WALLS: f32 = 0.25;
/// The depth at which it is as dark for them as it gets.
const GLOW_WHOLE: f32 = 320.0;

/// How strong the halo of a light is.
pub fn glow(eye: Vec3, tick: u32, round: Round) -> f32 {
    match round {
        Round::Open => {}
        Round::Windows => return GLOW_WINDOWS,
        Round::Walls => return GLOW_WALLS,
    }
    let (day, _) = daylight(tick);
    let deep = (-eye.z / GLOW_WHOLE).clamp(0.0, 1.0);
    let dark = 1.0 - day.clamp(0.0, 1.0) * (1.0 - deep);
    GLOW_BY_DAY + (GLOW_IN_DARK - GLOW_BY_DAY) * dark
}

/// The colors of a frame over the water and just under it, and at the trench's
/// floor: a little more contrast and color, a pale green on what is light and a
/// deep blue on what is dark, and more of the green the deeper. The contrast
/// goes the other way, and the blue hardly grows: both sink what is dark at the
/// edge of sight, and in the deep that is most of what there is to see.
const GRADE_TOP: Grade = Grade {
    contrast: 1.1,
    saturation: 1.12,
    light: Color::rgba(170, 255, 240, 24),
    dark: Color::rgba(0, 18, 60, 48),
};
const GRADE_DEEP: Grade = Grade {
    contrast: 1.03,
    saturation: 1.16,
    light: Color::rgba(170, 255, 240, 40),
    dark: Color::rgba(0, 18, 60, 50),
};

/// How far under the surface the sea's green is whole. In the air there is
/// none, over the water or in dry rooms, so white paint stays white.
const GREEN_WHOLE: f32 = 40.0;

/// The grade of a frame seen from `eye`. It goes with the depth, so nothing
/// jumps at the edge of a zone.
pub fn grade(eye: Vec3, round: Round) -> Grade {
    let green = if round == Round::Open { (-eye.z / GREEN_WHOLE).clamp(0.0, 1.0) } else { 0.0 };
    let share = 1.0 - (-eye.z / DEEPEST).clamp(0.0, 1.0);
    let share = 1.0 - share * share;
    let between = |top: f32, deep: f32| top + (deep - top) * share;
    let wash = |top: Color, deep: Color, whole: f32| {
        Color::rgba(deep.r, deep.g, deep.b, (between(f32::from(top.a), f32::from(deep.a)) * whole).round() as u8)
    };
    Grade {
        contrast: between(GRADE_TOP.contrast, GRADE_DEEP.contrast),
        saturation: between(GRADE_TOP.saturation, GRADE_DEEP.saturation),
        light: wash(GRADE_TOP.light, GRADE_DEEP.light, green),
        dark: wash(GRADE_TOP.dark, GRADE_DEEP.dark, 1.0),
    }
}

/// How far ahead of the eye the middle of the shadows is.
const SHADES_AT: f32 = 75.0;

/// How far round it they are cast over the water at most: past what stands on a deck,
/// whose shadows are the finer for it.
const SHADES_OVER: f32 = 280.0;

/// How deep the sun still casts shadows.
const SUNLESS: f32 = 420.0;

/// Which side of the water's surface things are drawn for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// What is under the water: the seabed, creatures, divers and subs.
    Under,
    /// What floats on it or is over it: boats, pods and those on deck.
    Over,
}

/// The whole of a frame's scene: the sky and the waves or the murk, and
/// between them what `things` draws of each side, none of it farther from the
/// eye than the reach it is given. An eye over the water sees down into it.
/// Whether a ball, by its middle and how far it reaches from it, is out of the
/// eye's sight and so left out of a scene.
pub type Hides<'a> = &'a dyn Fn(Vec3, f32) -> bool;

/// What an eye has before it: a round cone that holds the corners of the canvas.
#[derive(Clone, Copy, Debug)]
pub struct Cone {
    from: Vec3,
    ahead: Vec3,
    /// How wide it is a unit ahead, and how long a unit of its side is then.
    wide: f32,
    side: f32,
}

/// How far out of the cone the shadow of what is there may still fall into it, by
/// the way the light lies: what is that near it is drawn.
const SHADES_IN: f32 = 48.0;

/// How far round the eye all is drawn, whichever way it looks.
const BY_EYE: f32 = 100.0;

impl Cone {
    /// The cone of a camera with perspective, or none.
    pub fn of(camera: &Camera3) -> Option<Cone> {
        let Lens::Angle(angle) = camera.lens else { return None };
        let (sin, cos) = trig::sin_cos(angle / 2.0);
        let across = CANVAS_SIZE.0 as f32 / CANVAS_SIZE.1 as f32;
        let wide = sin / cos * (1.0 + across * across).sqrt();
        Some(Cone { from: camera.from, ahead: unit(camera.at - camera.from), wide, side: (1.0 + wide * wide).sqrt() })
    }

    /// How far a place is out of it: 0 or less in it.
    pub fn off(&self, at: Vec3) -> f32 {
        let to = at - self.from;
        let along = to.dot(self.ahead);
        let aside = (to.dot(to) - along * along).max(0.0).sqrt();
        (aside - along * self.wide) / self.side
    }

    /// Whether nothing of a ball, nor of the shadow it casts, is in view, and it is
    /// not by the eye: a scene leaves it out. The engine passes by what is out of view
    /// too, but only once it is in the list, and most of what is round an eye is.
    pub fn past(&self, at: Vec3, round: f32) -> bool {
        self.off(at) > round + SHADES_IN && (at - self.from).length() > round + BY_EYE
    }
}

/// What is left out of a scene.
#[derive(Clone, Copy)]
pub struct Hidden<'a> {
    /// What the walls round the eye hide.
    pub unseen: Hides<'a>,
    /// That, and what may not stand where it does.
    pub stands: Hides<'a>,
    /// Whether the growth right by the eye folds out of its way
    /// ([`seabed::unfolded`]): not for one that looks out of a window.
    pub folds: bool,
    /// The hulls that growth gives way to ([`crate::hulls::given`]).
    pub hulls: &'a [Hull],
    /// The bases, whose rooms no garden grows into ([`Base::reached`]).
    pub bases: &'a [Base],
    /// Whether the eye is in rooms, where no lamp of the sea shines and the dark is
    /// [`WaterTuning::rooms`]: what [`crate::World::lamps`] asks too. `stands` says yes
    /// under a base as well, which is the sea.
    pub rooms: bool,
    /// What the fish give way to, [`crate::World::scares`].
    pub scares: &'a [shoals::Scare],
}

impl Hidden<'_> {
    pub const NOTHING: Hidden<'static> = Hidden { unseen: &|_, _| false, stands: &|_, _| false, folds: false, hulls: &[], bases: &[], rooms: false, scares: &[] };
}

/// What stands or drifts where `hidden` says is left out: under a base's floor
/// and in dry rooms. `lamp` is how far the light the eye's diver or vessel has
/// lit reaches, 0 for none: where it is dark it pushes the murk back.
#[allow(clippy::too_many_arguments)]
pub fn draw_scene(
    d: &mut DrawList,
    camera: Camera3,
    eye: Vec3,
    tick: u32,
    tuning: &WaterTuning,
    hidden: Hidden,
    lamp: f32,
    things: &dyn Fn(&mut DrawList, Side, f32),
) {
    let (day, _) = daylight(tick);
    // What is out of view is left out too.
    let cone = Cone::of(&camera);
    let past = |at: Vec3, round: f32| cone.is_some_and(|cone| cone.past(at, round));
    let hidden = Hidden {
        unseen: &|at, round| past(at, round) || (hidden.unseen)(at, round),
        stands: &|at, round| past(at, round) || (hidden.stands)(at, round),
        ..hidden
    };
    // The same view with its mark brought near: the shadows are worked out
    // round it, and it is what is near that shows them.
    let way = camera.at - eye;
    let camera = Camera3 {
        at: eye + way * (SHADES_AT / way.length().max(SHADES_AT)),
        ..camera
    };
    if over_water(eye, tick) {
        let sky = sky_at(tick);
        let light = LIGHT * (0.45 + 0.55 * day);
        let by_moon = by_moon(&tuning.rooms, &tuning.moon, 1.0);
        let (lit, shade) = tints(LIT, SHADE, 1.0 - day, &by_moon);
        let (lit_over, shade_over) = tints(LIT_OVER, SHADE_OVER, 1.0 - day, &tuning.rooms);
        surface::sky(d, camera, eye, &sky, light, (lit_over, shade_over), tick);
        let scene = d
            .scene(camera)
            .light(light)
            .soft()
            .baked(STEPS)
            .tint(lit, shade)
            .haze(sky.water, 0.0, SEEN_BELOW + (tuning.moon.seen - SEEN_BELOW) * (1.0 - day));
        tuning.soft.corners(scene, mix(CORNER, Color::BLACK, 0.7 * (1.0 - day)), tuning.soft.corner);
        surface::draw_dark(d, eye, sky.water);
        seabed::draw(d, eye, SEEN_BELOW, tick, hidden);
        shoals::draw(d, eye, SEEN_BELOW, tick, hidden.scares, (hidden.unseen, hidden.stands));
        things(d, Side::Under, SEEN_BELOW);
        d.end_scene();
        let mut scene = d
            .scene(camera)
            .light(light)
            .soft()
            .tint(lit_over, shade_over)
            .haze(mix(sky.sea, sky.horizon, 0.35), 300.0, 2600.0);
        if tuning.shadow_steps > 0 {
            scene = scene.shadows(tuning.shadow_reach.min(SHADES_OVER)).shadow_steps(tuning.shadow_steps).shadow_spread(tuning.soft.spread);
        }
        tuning.soft.corners(scene, mix(CORNER_OVER, Color::BLACK, 0.7 * (1.0 - day)), tuning.soft.corner_over);
        surface::draw_over(d, &camera, eye, tick);
        things(d, Side::Over, 2600.0);
        d.end_scene();
        return;
    }
    let mut look = look(eye, tick, tuning);
    let (night, deep) = gloom(eye, tick);
    let gloom = night.max(deep);
    let lit_up = (lamp / LAMP_WHOLE).clamp(0.0, 1.0);
    // What of the dark is the night's, which the moon colors, and not the deep's.
    let moonlit = night / (night + deep).max(f32::MIN_POSITIVE);
    let dark = &by_moon(if hidden.rooms { &tuning.rooms } else { &tuning.dark }, &tuning.moon, moonlit);
    look.full += lamp * 0.55 * gloom;
    look.from += (tuning.moon.from - look.from) * night;
    look.from += lamp * 0.14 * gloom;
    look.from += (look.full * dark.clear - look.from).max(0.0) * gloom;
    look.far = mix(look.far, Color::BLACK, dark.water * gloom);
    look.up = mix(look.up, Color::BLACK, dark.water * gloom);
    let lift = dark.lift + (dark.night - dark.lift) * moonlit;
    let (lit, shade) = tints(LIT, SHADE, gloom * (dark.most - lift * lit_up), dark);
    d.clear(look.far);
    let mut scene = d
        .scene(camera)
        .light(LIGHT)
        .soft()
        .baked(STEPS)
        .tint(lit, shade)
        .haze(look.far, look.from, look.full)
        .sky(look.up, look.far);
    // No sun comes down to cast a shadow in a tunnel or in the deep, nor light
    // from the waves, and none comes into a room.
    if eye.z > -SUNLESS && !in_cave(eye) && !(hidden.stands)(eye, 0.0) {
        scene = scene.waves(waves(tick, day, tuning));
        if tuning.shadow_steps > 0 {
            scene = scene.shadows(tuning.shadow_reach).shadow_steps(tuning.shadow_steps).shadow_spread(tuning.soft.spread);
        }
    }
    if hidden.rooms {
        tuning.soft.rooms(scene);
    } else {
        // A corner sinks with the dark round it, or it would be the lighter of the two.
        tuning.soft.corners(scene, mix(CORNER, Color::BLACK, 0.7 * gloom), tuning.soft.corner);
    }
    seabed::draw(d, eye, look.full, tick, hidden);
    surface::draw_under(d, eye, look.full, tick, hidden.unseen);
    night::draw_moon_under(d, eye, tick, night * (1.0 + eye.z / look.full).clamp(0.0, 1.0), hidden.unseen);
    things(d, Side::Under, look.full);
    things(d, Side::Over, look.full);
    shoals::draw(d, eye, look.full, tick, hidden.scares, (hidden.unseen, hidden.stands));
    draw_specks(d, eye, tick, gloom, hidden.stands);
    d.end_scene();
}

/// A frame's scene in a room with no window: only what `things` draws.
pub fn draw_dry(d: &mut DrawList, camera: Camera3, tuning: &WaterTuning, things: &dyn Fn(&mut DrawList)) {
    d.clear(Color::rgb(10, 14, 24));
    let scene = d.scene(camera).light(LIGHT).soft().tint(LIT, SHADE);
    tuning.soft.rooms(scene);
    things(d);
    d.end_scene();
}

fn tone([r, g, b]: [u8; 3]) -> Color {
    Color::rgb(r, g, b)
}

/// The dark where `share` of it is the night's: blue by the moon, with murk from
/// near by, since clear dark water looks like air.
fn by_moon(dark: &DarkTuning, moon: &NightTuning, share: f32) -> DarkTuning {
    let between = |deep: f32, night: f32| deep + (night - deep) * share;
    let color = mix(tone(dark.color), tone(moon.color), share);
    DarkTuning {
        color: [color.r, color.g, color.b],
        lit: between(dark.lit, moon.lit),
        shade: between(dark.shade, moon.shade),
        clear: between(dark.clear, 0.0),
        water: between(dark.water, 0.0),
        ..dark.clone()
    }
}

/// A light's two tints as they are by day, sunk toward the night's blue by
/// `night`, from 0 to 1: the only thing that dims what is near.
fn tints(lit: Color, shade: Color, night: f32, dark: &DarkTuning) -> (Color, Color) {
    let [r, g, b] = dark.color;
    let sunk = |by_day: Color, most: f32| {
        let color = mix(by_day, Color::rgb(r, g, b), night);
        let alpha = f32::from(by_day.a) + (most - f32::from(by_day.a)) * night;
        Color::rgba(color.r, color.g, color.b, alpha as u8)
    };
    (sunk(lit, dark.lit), sunk(shade, dark.shade))
}

/// Whether an eye is over the water, on the waves of a step.
pub fn over_water(eye: Vec3, tick: u32) -> bool {
    eye.z > surface::swell(eye.ground(), tick)
}

/// The side of the cube of water that holds a speck.
const SPECK_CELL: i32 = 44;

/// Specks that sink slowly, one in each cube of water round the eye: they
/// are what shows the sub moving where there is nothing else to see. Where it is
/// dark, `gloom` of 1, there are as many again, larger, and all sway with the water:
/// what a lamp catches of them says that it shines in water and not in air.
pub fn draw_specks(d: &mut DrawList, eye: Vec3, tick: u32, gloom: f32, hides: Hides) {
    let cell = SPECK_CELL as f32;
    let sunk = (tick % 1760) as f32 * 0.025;
    let (cx, cy, cz) = (
        (eye.x / cell).floor() as i32,
        (eye.y / cell).floor() as i32,
        (eye.z / cell).floor() as i32,
    );
    let mut id = 0;
    for k in -1..=1 {
        for j in -2..=2 {
            for i in -2..=2 {
                let (gx, gy, gz) = (cx + i, cy + j, cz + k);
                for more in 0..if gloom > 0.0 { 3 } else { 1 } {
                    let salt = (gz as u32 & 0xff) + more * 2000;
                    let part = |n: u32| (mixed(gx, gy, n + salt) % 100) as f32 / 100.0;
                    let round = (part(1200) + (tick % 540) as f32 / 540.0) * std::f32::consts::TAU;
                    let (sin, cos) = trig::sin_cos(round);
                    let at = vec3(
                        (gx as f32 + part(40)) * cell + sin * 2.4 * gloom,
                        (gy as f32 + part(300)) * cell + cos * 1.6 * gloom,
                        gz as f32 * cell + (part(600) * cell - sunk).rem_euclid(cell),
                    );
                    id += 1;
                    let off = (at - eye).length();
                    if off < 14.0 || at.z > CEILING || at.z < floor_height(at.x, at.y) + 1.0 || hides(at, 1.0) {
                        continue;
                    }
                    // No two of a size, and smaller by the eye, or it is in the way.
                    let whole = if more == 0 { 1.0 } else { gloom };
                    let size = (0.2 + part(900) * 0.2) * (1.0 + 0.35 * gloom) * whole;
                    d.solid("speck", at)
                        .scale(size * (off / 55.0).min(1.0))
                        .turn(id as f32)
                        .no_shadow()
                        .tag("speck", id);
                }
            }
        }
    }
}

/// The steps a bubble lives, the units a second it rises, and the most kept.
pub const BUBBLE_STEPS: u32 = 80;
const BUBBLE_RISE: f32 = 16.0;
pub const MAX_BUBBLES: usize = 96;

/// A bubble, where it was let go and on which step. It only shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bubble {
    pub pos: Vec3,
    pub born: u32,
}

/// Let a bubble go at `at`, the oldest forgotten for it when there are the
/// most.
pub fn bubble(bubbles: &mut Vec<Bubble>, at: Vec3, tick: u32) {
    if bubbles.len() >= MAX_BUBBLES {
        bubbles.remove(0);
    }
    bubbles.push(Bubble {
        pos: at,
        born: tick,
    });
}

/// Forget the bubbles that have burst.
pub fn step_bubbles(bubbles: &mut Vec<Bubble>, tick: u32) {
    bubbles.retain(|bubble| tick.wrapping_sub(bubble.born) < BUBBLE_STEPS);
}

/// How much of what is behind it a bubble hides.
pub const BUBBLE: f32 = 0.7;

/// The bubbles, each risen by its age and wobbling.
pub fn draw_bubbles(d: &mut DrawList, bubbles: &[Bubble], tick: u32) {
    for (id, bubble) in bubbles.iter().enumerate() {
        let age = tick.wrapping_sub(bubble.born);
        let (wobble, _) = trig::sin_cos((age + bubble.born % 16) as f32 * 0.3);
        let at = bubble.pos + vec3(wobble * 1.2, 0.0, age as f32 * BUBBLE_RISE * DT);
        if at.z > CEILING + 8.0 {
            continue;
        }
        d.solid("bubble", at)
            .scale(0.35 + (bubble.born % 5) as f32 * 0.12)
            .glass(BUBBLE)
            .no_shadow()
            .tag("bubble", id as u32);
    }
}
