//! Goods counted: a diver's pack, the crew's stores, what is in a pod.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::goods::Good;

/// How many of each good. A good there is none of has no line.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Stock(BTreeMap<Good, u32>);

impl Stock {
    pub fn new() -> Stock {
        Stock::default()
    }

    pub fn of(lines: &[(Good, u32)]) -> Stock {
        let mut stock = Stock::new();
        for &(good, count) in lines {
            stock.add(good, count);
        }
        stock
    }

    pub fn count(&self, good: Good) -> u32 {
        self.0.get(&good).copied().unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Every line, in the order of the goods.
    pub fn lines(&self) -> impl Iterator<Item = (Good, u32)> + '_ {
        self.0.iter().map(|(good, count)| (*good, *count))
    }

    /// The places of a pack it all takes.
    pub fn bulk(&self) -> u32 {
        self.lines().map(|(good, count)| good.bulk() * count).sum()
    }

    pub fn add(&mut self, good: Good, count: u32) {
        if count > 0 {
            let have = self.0.entry(good).or_insert(0);
            *have = have.saturating_add(count);
        }
    }

    /// Take `count` out, all or none: whether there were enough.
    pub fn take(&mut self, good: Good, count: u32) -> bool {
        let have = self.count(good);
        if have < count {
            return false;
        }
        if have == count {
            self.0.remove(&good);
        } else {
            self.0.insert(good, have - count);
        }
        true
    }

    /// Whether every line of `wanted` is here.
    pub fn has(&self, wanted: &[(Good, u32)]) -> bool {
        wanted.iter().all(|&(good, count)| self.count(good) >= count)
    }

    /// Take every line of `wanted`, all or none.
    pub fn take_all(&mut self, wanted: &[(Good, u32)]) -> bool {
        if !self.has(wanted) {
            return false;
        }
        for &(good, count) in wanted {
            self.take(good, count);
        }
        true
    }

    /// Move what fits of `from` into this one, no more than `room` places:
    /// how many pieces moved.
    pub fn fill_from(&mut self, from: &mut Stock, mut room: u32) -> u32 {
        let mut moved = 0;
        for (good, count) in from.lines().collect::<Vec<_>>() {
            let fits = match good.bulk() {
                0 => 0,
                bulk => count.min(room / bulk),
            };
            if fits > 0 && from.take(good, fits) {
                self.add(good, fits);
                room -= fits * good.bulk();
                moved += fits;
            }
        }
        moved
    }
}
