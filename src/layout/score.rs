// score.rs
// ScoreLayout
use crate::model::{Beat, HarmonicKind, Note, Song, Track};
use std::ops::Range;

use super::reflow::{measure_width, pack_systems};

const SYSTEM_GAP: usize = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct OnsetColumn {
    pub tick: u32,      // position within the measure
    pub local_x: usize, // offset within the measure's own width
    pub width: usize,   // this column's width
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeasureGrid {
    pub columns: Vec<OnsetColumn>, // sorted by tick
    pub width: usize,
}

// WrappedScoreLayout, WrappedSystem prior implementation -- Unuused in this version

#[derive(Debug, Clone, PartialEq)]
pub struct WrappedScoreLayout {
    pub systems: Vec<WrappedSystem>,
    pub track_heights: Vec<usize>,
    pub system_gap: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WrappedSystem {
    pub measures: Range<usize>,
    pub measure_widths: Vec<usize>,
    pub detail_rows: Vec<bool>,
    pub y_offset: usize,
    pub height: usize,
}

impl WrappedScoreLayout {
    /// Computes a full score layout for `song` at the given terminal width.
    /// Pure function of model + dimensions — never mutates `song`, never
    /// touches the terminal directly.
    pub fn compute(song: &Song, terminal_width: u16) -> Self {
        let track_heights: Vec<usize> = song.tracks().iter().map(|t| t.kind.lane_count()).collect();
        let separator_rows = song.tracks().len().saturating_sub(1);

        let mut systems = Vec::new();
        let mut y_offset = 0;

        for measures in pack_systems(song, terminal_width) {
            let measure_widths = measures
                .clone()
                .map(|idx| measure_width(song, idx))
                .collect();

            let detail_rows: Vec<bool> = song
                .tracks()
                .iter()
                .map(|track| Self::track_needs_detail_row(track, measures.clone()))
                .collect();

            let height = track_heights.iter().sum::<usize>()
                + detail_rows.iter().filter(|&&needed| needed).count()
                + separator_rows;

            systems.push(WrappedSystem {
                measures,
                measure_widths,
                detail_rows,
                y_offset,
                height,
            });

            y_offset += height + SYSTEM_GAP;
        }

        Self {
            systems,
            track_heights,
            system_gap: SYSTEM_GAP,
        }
    }

    fn track_needs_detail_row(track: &Track, measures: Range<usize>) -> bool {
        track.measures()[measures]
            .iter()
            .flat_map(|m| &m.beats)
            .any(Self::beat_needs_detail_row)
    }

    fn beat_needs_detail_row(beat: &Beat) -> bool {
        beat.effects.whammy.is_some()
            || beat.notes.iter().flatten().any(Self::has_detail_row_effect)
    }

    fn has_detail_row_effect(note: &Note) -> bool {
        note.effects.bend.is_some()
            || matches!(note.effects.harmonic, Some(HarmonicKind::Artificial { .. }))
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{
        Beat, BeatEffects, BendCurve, BendPoint, Duration, Measure, NoteEffects, Pitch, TimeSig,
        TrackKind,
    };

    use super::*;

    fn plain_beat(fret: u8, lane_count: usize) -> Beat {
        let mut notes = vec![None; lane_count];
        notes[0] = Some(Note {
            fret,
            tied: false,
            ghost: false,
            effects: NoteEffects::default(),
        });
        Beat {
            duration: Duration::Quarter,
            dotted: false,
            tuplet: None,
            chord: None,
            text: None,
            effects: BeatEffects {
                stroke: None,
                whammy: None,
            },
            notes,
        }
    }

    fn bent_beat(fret: u8, lane_count: usize) -> Beat {
        let mut notes = vec![None; lane_count];
        let effects = NoteEffects {
            bend: Some(BendCurve {
                points: vec![BendPoint {
                    position: 0.5,
                    value: 2.0,
                    vibrato: false,
                }],
            }),
            ..Default::default()
        };
        notes[0] = Some(Note {
            fret,
            tied: false,
            ghost: false,
            effects,
        });
        Beat {
            duration: Duration::Quarter,
            dotted: false,
            tuplet: None,
            chord: None,
            text: None,
            effects: BeatEffects {
                stroke: None,
                whammy: None,
            },
            notes,
        }
    }

    fn measure_with(beat: Beat) -> Measure {
        Measure {
            time_sig: None,
            tempo: None,
            marker: None,
            repeat_open: false,
            repeat_close: None,
            alt_ending: None,
            beats: vec![beat],
        }
    }

    #[test]
    fn detail_rows_are_system_local() {
        let tuning = vec![
            Pitch(64),
            Pitch(59),
            Pitch(55),
            Pitch(50),
            Pitch(45),
            Pitch(40),
        ];
        let measures = vec![
            measure_with(plain_beat(3, 6)),
            measure_with(plain_beat(3, 6)),
            measure_with(plain_beat(3, 6)),
            measure_with(bent_beat(3, 6)),
        ];
        let track = Track::test_with_measures(
            "Lead".into(),
            TrackKind::Fretted { tuning, capo: 0 },
            measures,
        );

        let mut song = Song::new("Test".into(), "".into(), "".into(), 120, TimeSig::default());
        assert!(song.add_track(track));

        let layout = WrappedScoreLayout::compute(&song, 9);

        assert_eq!(layout.systems.len(), 2);
        assert_eq!(layout.systems[0].measures, 0..2);
        assert_eq!(layout.systems[0].detail_rows, vec![false]);
        assert_eq!(layout.systems[1].measures, 2..4);
        assert_eq!(layout.systems[1].detail_rows, vec![true]);
    }

    #[test]
    fn vertical_arithmetic_matches_spec() {
        let tuning = vec![
            Pitch(64),
            Pitch(59),
            Pitch(55),
            Pitch(50),
            Pitch(45),
            Pitch(40),
        ];
        let track0 = Track::test_with_measures(
            "lead".into(),
            TrackKind::Fretted { tuning, capo: 0 },
            vec![
                measure_with(bent_beat(3, 6)),
                measure_with(plain_beat(3, 6)),
            ],
        );
        let track1 = Track::test_with_measures(
            "drums".into(),
            TrackKind::Percussion { lane_count: 4 },
            vec![
                measure_with(plain_beat(36, 4)),
                measure_with(plain_beat(38, 4)),
            ],
        );

        let mut song = Song::new("test".into(), "".into(), "".into(), 120, TimeSig::default());
        assert!(song.add_track(track0));
        assert!(song.add_track(track1));

        let layout = WrappedScoreLayout::compute(&song, 4);

        assert_eq!(layout.track_heights, vec![6, 4]);
        assert_eq!(layout.systems.len(), 2);

        assert_eq!(layout.systems[0].detail_rows, vec![true, false]);
        assert_eq!(layout.systems[0].height, 12);
        assert_eq!(layout.systems[0].y_offset, 0);

        assert_eq!(layout.systems[1].detail_rows, vec![false, false]);
        assert_eq!(layout.systems[1].height, 11);
        assert_eq!(layout.systems[1].y_offset, 13);
    }
}
