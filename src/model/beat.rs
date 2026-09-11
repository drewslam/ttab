// beat.rs
// Beat, BeatEffects, StrokeDirection, Duration, Tuplet, Beat::ticks
use crate::model::Note;
use serde::{Deserialize, Serialize};

use super::TimeSig;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Duration {
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
    ThirtySecond,
    SixtyFourth,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum StrokeDirection {
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tuplet {
    pub num: u8,
    pub den: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeatEffects {
    pub stroke: Option<StrokeDirection>,
    pub whammy: Option<i8>,
}

// Duration, dotted, value in 64th note units
// Dotted = value * 1.5
const DURATION_TABLE: &[(Duration, bool, u32)] = &[
    (Duration::Whole, true, 96),
    (Duration::Whole, false, 64),
    (Duration::Half, true, 48),
    (Duration::Half, false, 32),
    (Duration::Quarter, true, 24),
    (Duration::Quarter, false, 16),
    (Duration::Eighth, true, 12),
    (Duration::Eighth, false, 8),
    (Duration::Sixteenth, true, 6),
    (Duration::Sixteenth, false, 4),
    (Duration::ThirtySecond, true, 3),
    (Duration::ThirtySecond, false, 2),
    (Duration::SixtyFourth, false, 1), // Dotted 64th is non-integer
];

fn decompose_rest_ticks(mut remaining: u32) -> Vec<(Duration, bool)> {
    let mut result = Vec::new();
    for &(duration, dotted, value) in DURATION_TABLE {
        while remaining >= value {
            result.push((duration, dotted));
            remaining -= value;
        }
    }
    result
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Beat {
    pub duration: Duration,
    pub dotted: bool,
    pub tuplet: Option<Tuplet>,
    pub chord: Option<String>,
    pub text: Option<String>,
    pub effects: BeatEffects,
    pub notes: Vec<Option<Note>>, // indexed by string/lane; len = track string count
}

impl Beat {
    fn rest(duration: Duration, dotted: bool, lane_count: usize) -> Self {
        Self {
            duration,
            dotted,
            tuplet: None,
            chord: None,
            text: None,
            effects: BeatEffects {
                stroke: None,
                whammy: None,
            },
            notes: vec![None; lane_count],
        }
    }

    pub fn rest_measure_beats(time_sig: TimeSig, lane_count: usize) -> Vec<Beat> {
        debug_assert!(
            64 % time_sig.denominator as u32 == 0,
            "unsupported time signature denominator: {}",
            time_sig.denominator
        );
        let target = time_sig.numerator as u32 * (64 / time_sig.denominator as u32);
        decompose_rest_ticks(target)
            .into_iter()
            .map(|(duration, dotted)| Beat::rest(duration, dotted, lane_count))
            .collect()
    }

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
        Beat {
            duration,
            dotted,
            tuplet,
            chord: None,
            text: None,
            effects: BeatEffects {
                stroke: None,
                whammy: None,
            },
            notes: vec![],
        }
    }

    #[test]
    fn whole_note() {
        assert_eq!(beat(Duration::Whole, false, None).ticks(960), 3840);
    }

    #[test]
    fn half_note() {
        assert_eq!(beat(Duration::Half, false, None).ticks(960), 1920);
    }

    #[test]
    fn quarter_note() {
        assert_eq!(beat(Duration::Quarter, false, None).ticks(960), 960);
    }

    #[test]
    fn eighth_note() {
        assert_eq!(beat(Duration::Eighth, false, None).ticks(960), 480);
    }

    #[test]
    fn sixteenth_note() {
        assert_eq!(beat(Duration::Sixteenth, false, None).ticks(960), 240);
    }

    #[test]
    fn thirtysecond_note() {
        assert_eq!(beat(Duration::ThirtySecond, false, None).ticks(960), 120);
    }

    #[test]
    fn sixtyfourth_note() {
        assert_eq!(beat(Duration::SixtyFourth, false, None).ticks(960), 60);
    }

    #[test]
    fn dotted_quarter() {
        assert_eq!(beat(Duration::Quarter, true, None).ticks(960), 1440);
    }

    #[test]
    fn eighth_triplet() {
        // 3 eighth-note triplets fit in the space of 2 eighth notes
        assert_eq!(
            beat(Duration::Eighth, false, Some(Tuplet { num: 3, den: 2 })).ticks(960),
            320
        );
    }

    #[test]
    fn dotted_triplet() {
        // dotted eighth = 720, * 2/3 = 480
        assert_eq!(
            beat(Duration::Eighth, true, Some(Tuplet { num: 3, den: 2 })).ticks(960),
            480
        );
    }

    fn ts(numerator: u8, denominator: u8) -> TimeSig {
        TimeSig {
            numerator,
            denominator,
        }
    }

    fn durations(beats: &[Beat]) -> Vec<(Duration, bool)> {
        beats.iter().map(|b| (b.duration, b.dotted)).collect()
    }

    #[test]
    fn decompose_examples() {
        assert_eq!(decompose_rest_ticks(64), vec![(Duration::Whole, false)]);
        assert_eq!(decompose_rest_ticks(48), vec![(Duration::Half, true)]);
        assert_eq!(
            decompose_rest_ticks(80),
            vec![(Duration::Whole, false), (Duration::Quarter, false)]
        )
    }

    #[test]
    fn four_four_is_single_whole_rest() {
        assert_eq!(
            durations(&Beat::rest_measure_beats(ts(4, 4), 6)),
            vec![(Duration::Whole, false)]
        );
    }

    #[test]
    fn three_four_is_dotted_half_rest() {
        assert_eq!(
            durations(&Beat::rest_measure_beats(ts(3, 4), 6)),
            vec![(Duration::Half, true)]
        );
    }

    #[test]
    fn five_four_is_whole_plus_quarter() {
        assert_eq!(
            durations(&Beat::rest_measure_beats(ts(5, 4), 6)),
            vec![(Duration::Whole, false), (Duration::Quarter, false)]
        );
    }

    #[test]
    fn seven_eight_is_dotted_half_plus_eighth() {
        assert_eq!(
            durations(&Beat::rest_measure_beats(ts(7, 8), 6)),
            vec![(Duration::Half, true), (Duration::Eighth, false)]
        );
    }

    #[test]
    fn one_sixty_fourth_time_sig_hits_smallest_unit() {
        assert_eq!(
            durations(&Beat::rest_measure_beats(ts(1, 64), 6)),
            vec![(Duration::SixtyFourth, false)]
        );
    }

    #[test]
    fn every_rest_beat_matches_lane_count() {
        for (num, den) in [(4, 4), (3, 4), (5, 4), (6, 8), (7, 8), (5, 8), (9, 8)] {
            let beats = Beat::rest_measure_beats(ts(num, den), 6);
            assert!(beats.iter().all(|b| b.notes.len() == 6));
            assert!(beats.iter().all(|b| b.notes.iter().all(Option::is_none)));
        }
    }
}
