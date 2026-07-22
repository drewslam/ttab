// note.rs
// Note, NoteEffects, BendCurve, BendPoint, SlideKind, HarmonicKind

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum HarmonicKind {
    Natural,
    Artificial { pitch_offset: u8 },
    Tapped,
    Pinch,
    Semi,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SlideKind {
    Legato,
    Shift,
    IntoFromBelow,
    IntoFromAbove,
    OutDownward,
    OutUpward,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct BendPoint {
    pub position: f32, // 0.0-1.0 through note duration
    pub value: f32,    // quarter-tones above fretted pitch
    pub vibrato: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BendCurve {
    pub points: Vec<BendPoint>, // up to 60 control points
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct NoteEffects {
    pub bend: Option<BendCurve>,
    pub vibrato: bool,
    pub slide: Option<SlideKind>,
    pub hammer_on: bool,
    pub pull_off: bool,
    pub harmonic: Option<HarmonicKind>,
    pub palm_mute: bool,
    pub accent: bool,
    pub staccato: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Note {
    pub fret: u8,
    pub tied: bool,
    pub ghost: bool,
    pub effects: NoteEffects,
}

