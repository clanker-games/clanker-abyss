//! Panels: what fills a diver's view when they use a station, such as the
//! order console.
//!
//! A diver with a panel open stands still and does nothing else: their input
//! goes to [`step`] and nowhere else. The panel is in the state, by diver, so
//! each player has their own and the rest of the crew plays on. `up` and
//! `down` choose a row, `a` takes it, and `use` or `b` closes the panel; the
//! mouse is the view's, so no panel needs it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, USE, World};

/// Which panel, and the row it is on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "panel", rename_all = "snake_case")]
pub enum Screen {
    /// What can be ordered from orbit.
    Orders { row: u32 },
}

/// One step of the panel that `member` has open.
pub fn step(world: &mut World, member: u8, events: &mut Vec<Event>) {
    let _ = &events;
    let diver = world.crew.get_mut(member);
    let pressed = diver.input.newly_pressed(&diver.prev);
    if pressed.held(USE) || pressed.b {
        diver.screen = None;
        return;
    }
    match &mut diver.screen {
        Some(Screen::Orders { row }) => {
            if pressed.down {
                *row = (*row + 1).min(0);
            }
            if pressed.up {
                *row = row.saturating_sub(1);
            }
        }
        None => {}
    }
}

/// The panel over the scene.
pub fn draw(world: &World, member: u8, d: &mut DrawList) {
    let Some(Screen::Orders { .. }) = world.crew.get(member).screen else {
        return;
    };
    let ink = Color::hex(0xcf_f6_ee);
    d.rect(Rect::new(120.0, 60.0, 400.0, 220.0), Color::rgba(4, 14, 24, 225)).tag("screen", 0);
    d.rect_outline(Rect::new(120.0, 60.0, 400.0, 220.0), Color::hex(0x7f_b8_c0)).tag("screen", 0);
    d.text_scaled(vec2(136.0, 74.0), "ORBITAL ORDERS", 2, ink).tag("screen", 0);
    d.text(vec2(136.0, 102.0), format!("CREDITS {}", world.store.credits), ink).tag("screen", 0);
    d.text(vec2(136.0, 122.0), "The link to orbit is not up yet.", ink).tag("screen", 0);
}
