//! Where the lines are. A healthy FPGA card on a good USB 3 port lands well above GOOD on both tests.

use crate::speed::SpeedResult;
use crate::throughput::ThroughputResult;

const READS_GOOD: f64 = 4_000.0;
const READS_OK: f64 = 2_000.0;
const MB_GOOD: f64 = 150.0;
const MB_OK: f64 = 80.0;
/// More than 1 in 100 reads failing means a bad link, however fast the rest was.
const FAILED_MAX: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Good,
    Ok,
    Bad,
}

impl Grade {
    pub fn speed(result: &SpeedResult) -> Grade {
        grade(result.per_second(), READS_GOOD, READS_OK, result.failed_share())
    }

    pub fn throughput(result: &ThroughputResult) -> Grade {
        grade(result.mb_per_second(), MB_GOOD, MB_OK, result.failed_share())
    }

    pub fn label(self) -> &'static str {
        match self {
            Grade::Good => "GOOD",
            Grade::Ok => "OK",
            Grade::Bad => "BAD",
        }
    }
}

fn grade(value: f64, good: f64, ok: f64, failed: f64) -> Grade {
    if failed > FAILED_MAX || value < ok {
        Grade::Bad
    } else if value < good {
        Grade::Ok
    } else {
        Grade::Good
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        assert_eq!(grade(5_671.0, READS_GOOD, READS_OK, 0.0), Grade::Good);
        assert_eq!(grade(3_000.0, READS_GOOD, READS_OK, 0.0), Grade::Ok);
        assert_eq!(grade(1_000.0, READS_GOOD, READS_OK, 0.0), Grade::Bad);
        assert_eq!(grade(186.0, MB_GOOD, MB_OK, 0.02), Grade::Bad);
    }
}
