// track.rs
// Track, TrackKind
use crate::model::Measure;
use crate::model::Pitch;
use serde::{Deserialize, Serialize};

use crate::model::TimeSig;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackKind {
    Fretted { tuning: Vec<Pitch>, capo: u8 },
    Percussion { lane_count: u8 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub name: String,
    pub kind: TrackKind,
    pub midi_channel: u8,
    pub midi_program: u8,
    pub volume: u8,
    measures: Vec<Measure>,
}

impl TrackKind {
    pub fn lane_count(&self) -> usize {
        match self {
            TrackKind::Fretted { tuning, .. } => tuning.len(),
            TrackKind::Percussion { lane_count } => *lane_count as usize,
        }
    }
}

impl Track {
    pub fn new(
        name: String,
        kind: TrackKind,
        midi_channel: u8,
        midi_program: u8,
        volume: u8,
        measure_count: usize,
        time_sig: TimeSig,
    ) -> Self {
        assert!(measure_count > 0);
        let lane_count = kind.lane_count();
        let measures = (0..measure_count)
            .map(|_| Measure::rest_measure(time_sig, lane_count))
            .collect();
        Self {
            name,
            kind,
            midi_channel,
            midi_program,
            volume,
            measures,
        }
    }
    pub fn insert_measure(&mut self, idx: usize, measure: Measure) {
        self.measures.insert(idx, measure);
    }
    pub fn remove_measure(&mut self, idx: usize) -> Measure {
        let removed = self.measures.remove(idx);
        removed
    }
    pub fn measures(&self) -> &[Measure] {
        &self.measures
    }
    pub fn measure_count(&self) -> usize {
        self.measures.len()
    }
}

#[cfg(test)]
impl Track {
    pub(crate) fn test_with_measures(
        name: String,
        kind: TrackKind,
        measures: Vec<Measure>,
    ) -> Self {
        Self {
            name,
            kind,
            midi_channel: 0,
            midi_program: 0,
            volume: 100,
            measures,
        }
    }
}
