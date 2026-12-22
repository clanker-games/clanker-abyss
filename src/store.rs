//! What the crew owns together: its credits and the ore in the boat's store.

use serde::{Deserialize, Serialize};

use crate::seabed::Ore;

/// The crew's store. It is saved whole, so a new field takes
/// `#[serde(default)]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Store {
    pub credits: u32,
    /// The pieces of ore put in, each by [`Ore::index`].
    pub ore: [u32; 3],
}

impl Store {
    /// Put pieces of ore in and be paid for them. What was paid.
    pub fn take(&mut self, ore: &mut [u32; 3]) -> u32 {
        let paid = Ore::ALL.iter().map(|kind| ore[kind.index()] * kind.worth()).sum();
        for kind in Ore::ALL {
            self.ore[kind.index()] += ore[kind.index()];
        }
        self.credits += paid;
        *ore = [0; 3];
        paid
    }
}
