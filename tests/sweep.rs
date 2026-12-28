//! A sweep over many starts, ways or seeds, over all the threads.

use std::sync::atomic::{AtomicUsize, Ordering};

/// `check` on each of `items`, over all the threads: for items that have nothing to
/// do with each other. One that panics fails the test, with its own message.
pub fn each<T: Sync>(items: &[T], check: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |threads| threads.get()).min(items.len());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    check(item);
                }
            });
        }
    });
}
