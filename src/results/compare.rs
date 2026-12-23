//! Throughput change per size against the newest earlier run that measured the same size.

use std::collections::HashMap;

use crate::history::Run;

pub fn changes(run: &Run, history: &[Run]) -> HashMap<u32, f64> {
    let earlier: Vec<&Run> = history.iter().filter(|other| other.started_at < run.started_at).collect();
    run.results
        .iter()
        .filter_map(|now| {
            let before = earlier.iter().find_map(|other| other.results.iter().find(|r| r.size == now.size))?;
            (before.mib_per_s > 0.0).then(|| (now.size, now.mib_per_s / before.mib_per_s - 1.0))
        })
        .collect()
}
