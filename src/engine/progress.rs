// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use serde_json::{json, Value};
use std::time::Instant;

pub(super) fn transfer(received: u64, total: u64, started: Instant) -> Value {
    let speed = received as f64 / started.elapsed().as_secs_f64().max(0.001);
    let percent = if total > 0 {
        (100.0 * received as f64 / total as f64).min(100.0)
    } else {
        0.0
    };
    let eta = if total > 0 && speed > 0.0 {
        let seconds = (total.saturating_sub(received) as f64 / speed) as u64;
        format!("{}:{:02}", seconds / 60, seconds % 60)
    } else {
        String::new()
    };
    json!({"phase":"downloading","detail":"กำลังดาวน์โหลด","progress_known":total > 0,
        "downloaded_bytes":received,"total_bytes":total,"percent":percent,
        "speed":format!("{:.1} MB/s", speed / 1_048_576.0),"eta":eta})
}
