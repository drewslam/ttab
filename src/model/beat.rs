// beat.rs
// Beat, BeatEffects, StrokeDirection, Duration, Tuplet, Beat::ticks
use serde::{Deserialize, Serialize};
use crate::model::Note;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Duration {
    Whole, Half, Quarter, Eighth,
    Sixteenth, ThirtySecond, SixtyFourth,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum StrokeDirection { Up, Down }

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tuplet { pub num: u8, pub den: u8 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeatEffects {
    pub stroke: Option<StrokeDirection>,
    pub whammy: Option<i8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Beat {
    pub duration: Duration,
    pub dotted:   bool,
    pub tuplet:   Option<Tuplet>,
    pub chord:    Option<String>,
    pub text:     Option<String>,
    pub effects:  BeatEffects,
    pub notes:    Vec<Option<Note>>,  // indexed by string/lane; len = track string count
}

impl Beat {
    // returns the duration of this beat in ticks at the given PPQN resolution.
    // handles dotted notes and tuplets. integer safe.
    pub fn ticks(&self, ppqn: u32) -> u32 {
        let base = match self.duration {
            Duration::Whole => ppqn * 4,
            Duration::Half => ppqn * 2,
            Duration::Quarter => ppqn,
            Duration::Eighth => ppqn / 2,
            Duration::Sixteenth => ppqn / 4,
            Duration::ThirtySecond => ppqn / 8,
            Duration::SixtyFourth => ppqn / 16,
        };
        let dotted = if self.dotted { base + base / 2 } else { base };
        match self.tuplet {
            None => dotted,
            Some(Tuplet { num, den }) => dotted * den as u32 / num as u32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beat(duration: Duration, dotted: bool, tuplet: Option<Tuplet>) -> Beat {
        Beat { duration, dotted, tuplet, chord: None, text: None,
               effects: BeatEffects { stroke: None, whammy: None }, notes: vec![] }
    }

    #[test]
    fn quarter_note() {
        assert_eq!(beat(Duration::Quarter, false, None).ticks(960), 960);
    }

    #[test]
    fn dotted_quarter() {
        assert_eq!(beat(Duration::Quarter, true, None).ticks(960), 1440);
    }

    #[test]
    fn eighth_triplet() {
        // 3 eighth-note triplets fit in the space of 2 eighth notes
        assert_eq!(beat(Duration::Eighth, false, Some(Tuplet { num: 3, den: 2 })).ticks(960), 320);
    }

    #[test]
    fn dotted_triplet() {
        // dotted eighth = 720, * 2/3 = 480
        assert_eq!(beat(Duration::Eighth, true, Some(Tuplet { num: 3, den: 2 })).ticks(960), 480);
    }
}
