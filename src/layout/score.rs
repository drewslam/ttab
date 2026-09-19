// score.rs
// ScoreLayout, System
use crate::model::Song;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreLayout {
    pub systems: Vec<System>,
    pub track_heights: Vec<usize>,
    pub system_gap: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct System {
    pub measures: Range<usize>,
    pub measure_widths: Vec<usize>,
    pub y_offset: usize,
    pub height: usize,
}

impl ScoreLayout {
    /// Computes a full score layout for `song` at the given terminal width.
    /// Pure function of model + dimensions — never mutates `song`, never
    /// touches the terminal directly.
    pub fn compute(song: &Song, terminal_width: u16) -> Self {
        todo!()
    }
}
