// measure.rs
use crate::model::Beat;
use serde::{Deserialize, Serialize};

use super::TimeSig;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measure {
    pub time_sig: Option<TimeSig>,
    pub tempo: Option<u16>,
    pub marker: Option<String>,
    pub repeat_open: bool,
    pub repeat_close: Option<u8>,
    pub alt_ending: Option<u8>,
    pub beats: Vec<Beat>,
}

impl Measure {
    pub fn rest_measure(time_sig: TimeSig, lane_count: usize) -> Self {
        Self {
            time_sig: None,
            tempo: None,
            marker: None,
            repeat_open: false,
            repeat_close: None,
            alt_ending: None,
            beats: Beat::rest_measure_beats(time_sig, lane_count),
        }
    }
}
