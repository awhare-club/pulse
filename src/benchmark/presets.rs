//! Ready-made plans and every size a plan can toggle.

use super::plan::Plan;

const KIB: u32 = 1024;
const MIB: u32 = 1024 * KIB;

/// Smallest first; three rows of three in the plan panel.
pub const SIZE_OPTIONS: [u32; 9] = [64, 256, KIB, 4 * KIB, 16 * KIB, 64 * KIB, 256 * KIB, MIB, 4 * MIB];

pub struct Preset {
    pub label: &'static str,
    pub plan: fn() -> Plan,
}

pub const PRESETS: [Preset; 3] = [
    Preset { label: "Quick", plan: || Plan { sizes: vec![4 * KIB, 64 * KIB, MIB], seconds_per_size: 3 } },
    Preset {
        label: "Standard",
        plan: || Plan { sizes: vec![4 * KIB, 16 * KIB, 64 * KIB, 256 * KIB, MIB], seconds_per_size: 6 },
    },
    Preset { label: "Thorough", plan: || Plan { sizes: SIZE_OPTIONS.to_vec(), seconds_per_size: 15 } },
];

pub fn default_plan() -> Plan {
    (PRESETS[1].plan)()
}
