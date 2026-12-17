// layout/reflow.rs
// system-break / measure-packing algorithm

use std::collections::BTreeMap;

use crate::model::{Beat, NoteEffects, Song};

use super::score::{MeasureGrid, OnsetColumn};

const PADDING: usize = 1;
const PPQN: u32 = 960;
const HORIZONTAL_MARGIN: usize = 4;

fn collect_onset_widths(song: &Song, measure_idx: usize) -> BTreeMap<u32, usize> {
    let mut beat_onset_widths: BTreeMap<u32, usize> = BTreeMap::new();

    for track in song.tracks() {
        let mut tick: u32 = 0;

        for beat in &track.measures()[measure_idx].beats {
            let width = beat_display_width(beat);

            beat_onset_widths
                .entry(tick)
                .and_modify(|w| *w = (*w).max(width))
                .or_insert(width);

            tick += beat.ticks(PPQN);
        }
    }

    beat_onset_widths
}

/// Ticks determine order. Only the preceding columns consume horizontal space.
fn build_measure_grid(onset_widths: BTreeMap<u32, usize>) -> MeasureGrid {
    let mut columns = Vec::with_capacity(onset_widths.len());
    let mut local_x = 0;

    for (tick, width) in onset_widths {
        columns.push(OnsetColumn {
            tick,
            local_x,
            width,
        });
        local_x += width;
    }

    MeasureGrid {
        columns,
        width: local_x,
    }
}

fn beat_cell_width(value: u8) -> usize {
    match value {
        0..=9 => 1,
        10..=99 => 2,
        _ => 3,
    }
}

fn minimum_rest_cell_width(beat: &Beat) -> usize {
    (beat.ticks(PPQN) / PPQN).max(1) as usize
}

fn has_inline_marker(effects: &NoteEffects) -> bool {
    effects.bend.is_some()
        || effects.vibrato
        || effects.slide.is_some()
        || effects.hammer_on
        || effects.pull_off
        || effects.harmonic.is_some()
        || effects.palm_mute
        || effects.accent
        || effects.staccato
}

/// Width in terminal columns of a single beat's display column.
/// Independent of string count — governed purely by fret digit width.
pub fn beat_display_width(beat: &crate::model::Beat) -> usize {
    let has_notes = beat.notes.iter().any(Option::is_some);
    if !has_notes {
        return minimum_rest_cell_width(beat);
    }

    let max_digits = beat
        .notes
        .iter()
        .flatten()
        .map(|note| beat_cell_width(note.fret))
        .max()
        .unwrap_or_else(|| minimum_rest_cell_width(beat));

    let needs_marker = beat
        .notes
        .iter()
        .flatten()
        .any(|note| has_inline_marker(&note.effects));

    max_digits + usize::from(needs_marker) + PADDING
}

/// Width in terminal columns of a measure, shared across all tracks.
pub(super) fn measure_grid(song: &Song, measure_idx: usize) -> MeasureGrid {
    build_measure_grid(collect_onset_widths(song, measure_idx))
}

pub fn measure_width(song: &Song, measure_idx: usize) -> usize {
    song.tracks()
        .iter()
        .map(|track| {
            track.measures()[measure_idx]
                .beats
                .iter()
                .map(beat_display_width)
                .sum::<usize>()
        })
        .max()
        .unwrap_or(0)
}

/// Greedily packs measures left-to-right into systems until the terminal
/// width budget is exceeded. Returns measure index ranges per system.
pub fn pack_systems(song: &Song, terminal_width: u16) -> Vec<std::ops::Range<usize>> {
    if song.measure_count() == 0 {
        return Vec::new();
    }

    let mut systems = Vec::new();

    let available_width = usize::from(terminal_width).saturating_sub(HORIZONTAL_MARGIN);
    let mut current_width = 0;

    let mut start_measure: usize = 0;

    for measure_idx in 0..song.measure_count() {
        let width = measure_width(song, measure_idx);

        if current_width + width > available_width && start_measure != measure_idx {
            systems.push(start_measure..measure_idx);
            start_measure = measure_idx;
            current_width = 0;
        }
        current_width += width;
    }

    systems.push(start_measure..song.measure_count());

    systems
}

#[cfg(test)]
mod tests {
    use crate::model::{
        Beat, BeatEffects, Duration, Measure, Note, NoteEffects, Pitch, Track, TrackKind,
    };
    use crate::model::{TimeSig, test_support::*};

    use super::*;

    fn plain_note(fret: u8) -> Note {
        Note {
            fret,
            tied: false,
            ghost: false,
            effects: NoteEffects::default(),
        }
    }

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

    fn beat_with(notes: Vec<Option<Note>>) -> Beat {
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

    fn beat_with_duration(fret: u8, lane_count: usize, duration: Duration, dotted: bool) -> Beat {
        let mut notes = vec![None; lane_count];
        notes[0] = Some(Note {
            fret,
            tied: false,
            ghost: false,
            effects: NoteEffects::default(),
        });
        Beat {
            duration,
            dotted,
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

    fn measure_with_beats(beats: Vec<Beat>) -> Measure {
        Measure {
            time_sig: None,
            tempo: None,
            marker: None,
            repeat_open: false,
            repeat_close: None,
            alt_ending: None,
            beats: beats,
        }
    }

    #[test]
    fn collect_onsets_unions_across_tracks_with_different_subdivisions() {
        let tuning = vec![
            Pitch(64),
            Pitch(59),
            Pitch(55),
            Pitch(50),
            Pitch(45),
            Pitch(40),
        ];

        let track_a = Track::test_with_measures(
            "A".into(),
            TrackKind::Fretted {
                tuning: tuning.clone(),
                capo: 0,
            },
            vec![measure_with_beats(vec![
                beat_with_duration(3, 6, Duration::Quarter, true),
                beat_with_duration(3, 6, Duration::Quarter, true),
                beat_with_duration(3, 6, Duration::Quarter, false),
            ])],
        );

        let track_b = Track::test_with_measures(
            "B".into(),
            TrackKind::Fretted { tuning, capo: 0 },
            vec![measure_with_beats(vec![
                plain_beat(12, 6),
                plain_beat(3, 6),
                plain_beat(3, 6),
                plain_beat(3, 6),
            ])],
        );

        let mut song = Song::new("test".into(), "".into(), "".into(), 120, TimeSig::default());
        assert!(song.add_track(track_a));
        assert!(song.add_track(track_b));

        let onsets = collect_onset_widths(&song, 0);
        assert_eq!(
            onsets,
            BTreeMap::from([(0, 3), (960, 2), (1440, 2), (1920, 2), (2880, 2)])
        );
    }

    #[test]
    fn build_measure_grid_packs_columns_in_tick_order_without_time_gaps() {
        let grid = build_measure_grid(BTreeMap::from([(2880, 2), (0, 3), (480, 1)]));
        let positions: Vec<_> = grid
            .columns
            .iter()
            .map(|column| (column.tick, column.local_x, column.width))
            .collect();
        assert_eq!(positions, [(0, 0, 3), (480, 3, 1), (2880, 4, 2)]);
        assert_eq!(grid.width, 6);
    }

    #[test]
    fn build_measure_grid_without_onsets_has_zero_width() {
        let grid = build_measure_grid(BTreeMap::new());
        assert!(grid.columns.is_empty());
        assert_eq!(grid.width, 0);
    }

    #[test]
    fn single_digit_fret_no_effects() {
        let beat = beat_with(vec![Some(plain_note(3))]);
        assert_eq!(beat_display_width(&beat), 2); // 1 digit + 1 padding
    }

    #[test]
    fn double_digit_fret_forces_width() {
        let beat = beat_with(vec![Some(plain_note(3)), Some(plain_note(12))]);
        assert_eq!(beat_display_width(&beat), 3); // 2 digits + 1 padding
    }

    #[test]
    fn effect_reserves_marker_column() {
        let mut note = plain_note(3);
        note.effects.hammer_on = true;
        let beat = beat_with(vec![Some(note)]);
        assert_eq!(beat_display_width(&beat), 3); // 1 digit + 1 marker + 1 padding
    }

    #[test]
    fn empty_beat_is_rest_width_only() {
        let beat = beat_with(vec![None, None]);
        assert_eq!(beat_display_width(&beat), 1); // quarter rest, no padding added separately
    }

    #[test]
    fn beat_cell_single_double() {
        assert_eq!(beat_cell_width(0), 1);
        assert_eq!(beat_cell_width(9), 1);
        assert_eq!(beat_cell_width(10), 2);
        assert_eq!(beat_cell_width(24), 2);
    }

    #[test]
    fn measure_width_empty_measure() {
        let song = make_test_song(2, 1);
        assert_eq!(measure_width(&song, 0), 4);
    }

    fn single_note_measure(fret: u8, lane_count: usize) -> Measure {
        let mut notes = vec![None; lane_count];
        notes[0] = Some(Note {
            fret,
            tied: false,
            ghost: false,
            effects: NoteEffects::default(),
        });
        Measure {
            time_sig: None,
            tempo: None,
            marker: None,
            repeat_open: false,
            repeat_close: None,
            alt_ending: None,
            beats: vec![Beat {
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
            }],
        }
    }

    fn fretted_track(name: &str, fret: u8) -> Track {
        let tuning = vec![
            Pitch(64),
            Pitch(59),
            Pitch(55),
            Pitch(50),
            Pitch(45),
            Pitch(40),
        ];
        let lane_count = tuning.len();
        Track::test_with_measures(
            name.into(),
            TrackKind::Fretted { tuning, capo: 0 },
            vec![single_note_measure(fret, lane_count)],
        )
    }

    #[test]
    fn measure_width_takes_max_across_tracks() {
        let mut song = make_test_song(0, 4);
        // track 0 alone: 1 digit + 1 padding = 2
        assert!(song.add_track(fretted_track("Lead", 3))); // 1-digit fret
        // track 1 alone: 2 digits + 1 padding = 3
        assert!(song.add_track(fretted_track("Bass", 12))); // 2-digit fret
        // measure_width must reflect the wider track, not the first one
        assert_eq!(measure_width(&song, 0), 3);
    }

    #[test]
    fn pack_systems_partitions_by_width() {
        let song = make_test_song(1, 5); // 5 measures, width 4 each
        let systems = pack_systems(&song, 14); // available_width = 14 - 4 = 10

        assert_eq!(systems, vec![0..2, 2..4, 4..5]);
    }

    #[test]
    fn pack_systems_empty_song_returns_empty_vector() {
        let song = make_test_song(0, 0);
        let systems = pack_systems(&song, 16);

        assert_eq!(systems, vec![]);
    }

    #[test]
    fn pack_systems_one_measure_returns_one_range() {
        let song = make_test_song(1, 1);
        let systems = pack_systems(&song, 16);

        assert_eq!(systems, vec![0..1]);
    }

    #[test]
    fn pack_systems_all_measures_fit_returns_one_range() {
        let song = make_test_song(4, 3);
        let systems = pack_systems(&song, 16);

        assert_eq!(systems, vec![0..3])
    }

    #[test]
    fn pack_systems_exact_fit() {
        let song = make_test_song(1, 2);
        let systems = pack_systems(&song, 12);

        assert_eq!(systems, vec![0..2]);
    }

    #[test]
    fn pack_systems_oversized_measure_gets_own_system() {
        let song = make_test_song(1, 3);
        let systems = pack_systems(&song, 10);

        assert_eq!(systems, vec![0..1, 1..2, 2..3]);
    }

    #[test]
    fn pack_systems_zero_available_width() {
        let song = make_test_song(1, 3);
        let systems = pack_systems(&song, 4);

        assert_eq!(systems, vec![0..1, 1..2, 2..3]);
    }

    #[test]
    fn measure_width_sums_beats_within_a_measure() {
        let tuning = vec![
            Pitch(64),
            Pitch(59),
            Pitch(55),
            Pitch(50),
            Pitch(45),
            Pitch(40),
        ];
        let beats: Vec<Beat> = (0..4).map(|_| plain_beat(3, 6)).collect(); // 4 quarter-note beats
        let measure = Measure {
            time_sig: None,
            tempo: None,
            marker: None,
            repeat_open: false,
            repeat_close: None,
            alt_ending: None,
            beats,
        };
        let track = Track::test_with_measures(
            "Lead".into(),
            TrackKind::Fretted { tuning, capo: 0 },
            vec![measure],
        );
        let mut song = Song::new("Test".into(), "".into(), "".into(), 120, TimeSig::default());
        assert!(song.add_track(track));

        assert_eq!(measure_width(&song, 0), 8); // 2+2+2+2, not max(2,2,2,2) = 2
    }
}
