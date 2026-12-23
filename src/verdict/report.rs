//! Both results with their grades and the overall verdict.

use std::time::Duration;

use super::Grade;
use crate::speed::SpeedResult;
use crate::throughput::ThroughputResult;

pub struct Report {
    pub speed: SpeedResult,
    pub speed_grade: Grade,
    pub throughput: ThroughputResult,
    pub throughput_grade: Grade,
    pub took: Duration,
}

impl Report {
    pub fn new(speed: SpeedResult, throughput: ThroughputResult, took: Duration) -> Report {
        let speed_grade = Grade::speed(&speed);
        let throughput_grade = Grade::throughput(&throughput);
        Report { speed, speed_grade, throughput, throughput_grade, took }
    }

    pub fn passed(&self) -> bool {
        self.speed_grade != Grade::Bad && self.throughput_grade != Grade::Bad
    }
}
