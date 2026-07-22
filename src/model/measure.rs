// measure.rs
use crate::model::Beat;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Measure {
    pub beats: Vec<Beat>,
}
