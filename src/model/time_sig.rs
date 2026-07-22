// time_sig.rs

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TimeSig {
    pub numerator: u8,
    pub denominator: u8,
}

impl Default for TimeSig {
    fn default() -> Self {
        TimeSig {
            numerator: 4,
            denominator: 4,
        }
    }
}
