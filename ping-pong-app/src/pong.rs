use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

// return pong + ctr, increase counter on request
pub fn pong() -> String {
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("pong {count}")
}
