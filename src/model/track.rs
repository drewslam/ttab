// track.rs
// Track, TrackKind
use serde::{Deserialize, Serialize};
use crate::model::Pitch;
use crate::model::Measure;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackKind {
    Fretted {
        tuning: Vec<Pitch>,
        capo: u8,
    },
    Percussion {
        lane_count: u8,
    },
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

impl Track {
    pub fn new(
        name: String,
        kind: TrackKind,
        midi_channel: u8,
        midi_program: u8,
        volume: u8,
        measure_count: usize,
    ) -> Self {
        assert!(measure_count > 0);

        Self {
            name,
            kind,
            midi_channel,
            midi_program,
            volume,
            measures: vec![Measure::default(); measure_count],
        }
    }
    pub fn insert_measure(&mut self, idx: usize, measure: Measure) {
        self.measures.insert(idx, measure);
    }
    pub fn remove_measure(&mut self, idx: usize) -> Measure {
        let removed = self.measures.remove(idx);
        removed
    }
    pub fn measures(&self) -> &[Measure] { &self.measures }
    pub fn measure_count(&self) -> usize { self.measures.len() }
}
