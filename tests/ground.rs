//! How the floor looks: that no kind of ground is one flat color, that what
//! lies on it lies on it, and that the light of the waves stays in the shallows.

use abyss::ground::{Kind, WHOLE, kind, tone_at};
use abyss::ground::{GLIM_LONG, hue, laid};
use abyss::patches::Class;
use abyss::seabed::{BASE_SITE, CELL, Zone, all_spots, floor_height, sea};
use abyss::World;
use abyss::water::Hidden;
use engine::assets::Assets;
use engine::prelude::*;

/// The middle nine tenths of the suns of each zone's main ground.
#[test]
fn each_zone_s_main_ground_has_tones() {
    for zone in Zone::ALL {
        let mut suns = Vec::new();
        for n in 40 * 384..344 * 384 {
            let at = vec2((n % 384) as f32 + 0.6, (n / 384) as f32 + 0.3) * CELL as f32;
            if (640.0..5500.0).contains(&at.x) && Zone::at(at) == zone && floor_height(at.x, at.y) < -11.0 {
                suns.extend(tone_at(at).map(|tone| tone.sun));
            }
        }
        suns.sort_unstable();
        let (low, high) = (suns[suns.len() / 20], suns[suns.len() * 19 / 20]);
        println!("{zone:?}: {low} to {high} of {WHOLE}");
        assert!(high - low > 50, "{zone:?} is one tone, {low} to {high}");
    }
}

#[test]
fn what_is_scattered_lies_on_the_floor_and_is_no_more_than_a_frame_can_draw() {
    for eye in [vec3(3130.0, 4290.0, -30.0), vec3(4100.0, 5200.0, -80.0), vec3(1500.0, 2350.0, -480.0), vec3(3072.0, 1100.0, -970.0)] {
        let mut d = DrawList::new();
        d.scene(Camera3::look(eye, eye + vec3(50.0, 0.0, -20.0)));
        abyss::seabed::draw(&mut d, eye, 300.0, 60, Hidden::NOTHING);
        d.end_scene();
        let mut count = 0;
        for command in d.tagged("litter") {
            let Op::Solid { pos, .. } = command.op else { continue };
            assert!((pos.z - floor_height(pos.x, pos.y)).abs() < 0.01, "{pos:?} is off the floor");
            count += 1;
        }
        println!("{count} lie round {eye:?}");
        assert!((8..320).contains(&count), "{count} lie round {eye:?}");
    }
}

#[test]
fn rock_is_where_the_ground_is_steep() {
    let (mut steep, mut rock) = (0, 0);
    for (i, j) in (60..324).flat_map(|j| (60..324).map(move |i| (i, j))) {
        let at = |a: u32, b: u32| sea().height(i + a, j + b).expect("a corner");
        let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
        let (low, high) = (four.iter().min().expect("four"), four.iter().max().expect("four"));
        if high - low > 24 && *low < 0 {
            steep += 1;
            rock += i32::from(kind(sea().key(i, j).expect("a cell")) == Kind::Rock);
        }
    }
    println!("{rock} of {steep}");
    assert!(rock * 100 >= steep * 97);
}

/// The level top of a mound was a sheet of rock with ruled edges.
#[test]
fn level_ground_of_the_reef_is_not_rock() {
    let (mut level, mut rock) = (0, 0);
    for (i, j) in (40..344).flat_map(|j| (40..344).map(move |i| (i, j))) {
        let at = vec2(i as f32 + 0.6, j as f32 + 0.3) * CELL as f32;
        let height = |a: u32, b: u32| sea().height(i + a, j + b).expect("a corner");
        let four = [height(0, 0), height(1, 0), height(0, 1), height(1, 1)];
        let (low, high) = (four.iter().min().expect("four"), four.iter().max().expect("four"));
        if Zone::at(at) == Zone::Reef && high - low < 4 && *high < -11 {
            level += 1;
            rock += i32::from(tone_at(at).is_some_and(|tone| kind(tone.key) == Kind::Rock));
        }
    }
    println!("{rock} of {level}");
    assert!(level > 2000 && rock * 100 < level * 10, "{rock} of {level}");
}

/// Lit sand is bright, and none of it at the end of its ramp, where every slope
/// would be one color.
#[test]
fn the_sand_of_the_shallows_is_sunny_and_not_one_color() {
    for zone in [Zone::Reef, Zone::Flats] {
        let mut suns: Vec<u16> = (40 * 384..344 * 384)
            .map(|n| vec2((n % 384) as f32 + 0.6, (n / 384) as f32 + 0.3) * CELL as f32)
            .filter(|at| Zone::at(*at) == zone && floor_height(at.x, at.y) < -11.0)
            .filter_map(tone_at)
            .filter(|tone| kind(tone.key) == Kind::Sand && tone.hue == 0)
            .map(|tone| tone.sun)
            .collect();
        suns.sort_unstable();
        let whole = suns.iter().filter(|&&sun| sun == WHOLE).count();
        let (low, middle) = (suns[suns.len() / 20], suns[suns.len() / 2]);
        println!("{zone:?}: {low} and {middle} of {WHOLE}, {whole} of {} whole", suns.len());
        assert!(middle > 220 && middle - low > 25 && whole * 20 < suns.len(), "{zone:?}");
    }
}

#[test]
fn no_wave_light_reaches_a_deep_floor() {
    let eye = vec3(4620.0, 4260.0, -130.0);
    let mut d = DrawList::new();
    d.scene(Camera3::look(eye, eye + vec3(50.0, 0.0, -20.0)));
    abyss::seabed::draw(&mut d, eye, 300.0, 60, Hidden::NOTHING);
    d.end_scene();
    assert_eq!(d.tagged("light").count(), 0);
}

/// What stops a player or is aimed at is drawn where it is: upright, and no more
/// than bedded in.
#[test]
fn what_a_player_meets_is_drawn_where_they_meet_it() {
    let assets = engine::assets::Assets::of::<abyss::World>().expect("the assets load");
    let (mut most, mut count) = (0.0_f32, 0);
    for spot in all_spots().iter().filter(|spot| spot.stands.is_met()) {
        let (lean, sunk) = spot.seat();
        for corner in assets.mesh(spot.name()).expect("its solid").corners() {
            let own = vec3(corner.x, corner.y, corner.height) * spot.scale();
            most = most.max((lean.apply(own) - vec3(0.0, 0.0, sunk) - own).length());
        }
        count += 1;
    }
    println!("{count} of them, {most} off at the most");
    assert!(count > 2000 && most <= 1.01, "{most}");
}

/// Weed is a color near the sand's, and the flats are sand with beds in it.
#[test]
fn the_flats_are_sand_with_weed_here_and_there() {
    let (mut all, mut weed, mut thin) = (0, 0, 0);
    for n in (40 * 384..344 * 384).step_by(3) {
        let at = vec2((n % 384) as f32 + 0.6, (n / 384) as f32 + 0.3) * CELL as f32;
        if (640.0..5500.0).contains(&at.x) && Zone::at(at) == Zone::Flats && floor_height(at.x, at.y) < -11.0 {
            let tone = tone_at(at).expect("a tone");
            all += 1;
            weed += i32::from(kind(tone.key) == Kind::Weed);
            thin += i32::from(tone.hue == hue(Class::Thin));
        }
    }
    println!("weed {weed} and thin weed {thin} of {all}");
    assert!(weed * 100 > all * 3 && weed * 100 < all * 15 && thin * 100 < all * 22, "{weed} and {thin} of {all}");
}

/// The waves' light lies on the ground, and none of it reaches over onto
/// ground of another kind, where it would be a scrap of the wrong color.
#[test]
fn the_waves_light_lies_on_one_kind_of_ground() {
    let mut count = 0;
    for eye in [vec3(3130.0, 4290.0, -30.0), vec3(3072.0, 4352.0, -14.0), vec3(3000.0, 3600.0, -60.0)] {
        let mut d = DrawList::new();
        d.scene(Camera3::look(eye, eye + vec3(50.0, 0.0, -20.0)));
        abyss::seabed::draw(&mut d, eye, 300.0, 60, Hidden::NOTHING);
        d.end_scene();
        for command in d.tagged("light") {
            let Op::Solid { pos, scale, orient, .. } = &command.op else { continue };
            let tone = tone_at(pos.ground()).expect("ground");
            let way = orient.expect("it is laid on the ground").apply(vec3(1.0, 0.0, 0.0));
            for out in [-0.6, 0.6] {
                let at = *pos + way * (GLIM_LONG * *scale * out);
                let there = tone_at(at.ground()).expect("ground");
                assert_eq!((there.key, there.hue), (tone.key, tone.hue), "at {at:?}");
                assert!((at.z - floor_height(at.x, at.y)).abs() < 1.4, "{at:?} is off the floor");
            }
            count += 1;
        }
    }
    println!("{count} patches of light");
    assert!(count > 60, "{count}");
}

/// The banks against the feet of things and the low humps of rock are flat and
/// the ground is not: none has its rim over the ground, where it would hang
/// there like an awning.
#[test]
fn nothing_laid_on_the_floor_hangs_over_it() {
    let assets = Assets::load(World::ASSETS).expect("the assets");
    let mut counts = [0, 0];
    for n in 0..24 * 24 {
        let at = vec2(900.0 + (n % 24) as f32 * 190.0, 900.0 + (n / 24) as f32 * 190.0);
        let eye = at.at_height((floor_height(at.x, at.y) + 20.0).min(-3.0));
        let mut d = DrawList::new();
        d.scene(Camera3::look(eye, eye + vec3(50.0, 0.0, -20.0)));
        abyss::seabed::draw(&mut d, eye, 110.0, 60, Hidden::NOTHING);
        d.end_scene();
        for command in d.tagged("bank").chain(d.tagged("litter")) {
            let Op::Solid { name, pos, scale, orient, .. } = &command.op else { continue };
            // Past that they shrink.
            if !(name.starts_with("bank_") || name.starts_with("low_")) || (*pos - eye).length() > 95.0 {
                continue;
            }
            let turn = orient.unwrap_or(Turn3::NONE);
            for corner in assets.mesh(name).expect("it").corners().iter().filter(|corner| corner.height < -0.05) {
                let rim = *pos + turn.apply(vec3(corner.x, corner.y, corner.height) * *scale);
                let over = rim.z - floor_height(rim.x, rim.y);
                assert!(over < 0.1, "{name} at {pos:?} hangs {over} over the floor at {rim:?}");
            }
            counts[usize::from(name.starts_with("low_"))] += 1;
        }
    }
    println!("{counts:?} banks and humps");
    assert!(counts[0] > 800 && counts[1] > 800, "{counts:?}");
}

/// A tone is that of what is laid on the land, not of the land under it.
#[test]
fn the_ground_s_tone_has_the_hue_of_a_bed_of_weed() {
    let bed = (0..384 * 384)
        .map(|n| vec2((n % 384) as f32 + 0.6, (n / 384) as f32 + 0.3) * CELL as f32)
        .filter(|at| Zone::at(*at) == Zone::Kelp)
        .filter_map(tone_at)
        .filter(|tone| kind(tone.key) == Kind::Weed);
    let (all, green) = bed.fold((0, 0), |(all, green), tone| (all + 1, green + i32::from(tone.hue == hue(Class::Weed))));
    println!("{green} of {all}");
    assert!(all > 500 && green * 100 >= all * 98);
    assert_eq!(tone_at(BASE_SITE.ground()).map(|tone| laid(tone.rises, 1.0)), Some(Turn3::NONE));
}
