//! One finished test, as kept in history and exported.

use serde::{Deserialize, Serialize};

use crate::benchmark::SizeResult;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub id: String,
    /// Unix time in milliseconds
    pub started_at: u64,
    pub device: String,
    pub ram_bytes: u64,
    pub seconds_per_size: u32,
    /// Stopped by the member: the sizes it holds finished, later ones never ran
    pub stopped: bool,
    pub results: Vec<SizeResult>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
