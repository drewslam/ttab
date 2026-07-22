// song.rs
// Song, MAX_TRACKS, TrackLimitError
use serde::{Deserialize, Serialize};
use crate::model::Pitch;
use crate::model::Measure;
use crate::model::Track;
use crate::model::TrackKind;
use crate::model::TimeSig;

pub const MAX_TRACKS: usize = 8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub tempo: u16,
    pub time_sig: TimeSig,
    tracks: Vec<Track>,
}

impl Song {
    pub fn new(
        title: String,
        artist: String,
        album: String,
        tempo: u16,
        time_sig: TimeSig
    ) -> Self {
        Self {
            title,
            artist,
            album,
            tempo,
            time_sig,
            tracks: Vec::new(),
        }
    }

    pub fn insert_measure(&mut self, idx: usize) {
        for track in &mut self.tracks {
            track.insert_measure(idx, Measure::default());
        }
    }

    pub fn remove_measure(&mut self, idx: usize) {
        assert!(self.measure_count() > 1, "cannot remove the last measure");
        for track in &mut self.tracks {
            let _removed = track.remove_measure(idx);
        }
    }

    pub fn add_track(&mut self, track: Track) -> bool {
        if self.tracks.len() >= MAX_TRACKS {
            return false;
        }

        if !self.tracks.is_empty() {
            debug_assert_eq!(track.measure_count(), self.measure_count());
        }

        self.tracks.push(track);
        true
    }

    pub fn tracks(&self) -> &[Track] { &self.tracks }

    pub fn measure_count(&self) -> usize {
        self.tracks.first().map(|t| t.measure_count()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_track(measures: usize) -> Track {
        Track::new(
            "Track".into(),
            TrackKind::Fretted {
                tuning: vec![
                    Pitch(64),
                    Pitch(59),
                    Pitch(55),
                    Pitch(50),
                    Pitch(45),
                    Pitch(40),
                ],
                capo: 0,
            },
            0,
            24,
            100,
            measures,
        )
    }

    fn make_test_song(track_count: usize, measure_count: usize) -> Song {
        let mut song = Song::new(
            "Test".into(),
            "".into(),
            "".into(),
            120,
            TimeSig::default(),
        );

        for _ in 0..track_count {
            assert!(song.add_track(make_test_track(measure_count)));
        }

        song
    }

    #[test]
    fn insert_measure_keeps_tracks_synchronized() {
        let mut song = make_test_song(2, 1);

        song.insert_measure(1);

        assert_eq!(song.measure_count(), 2);

        for track in song.tracks() {
            assert_eq!(track.measure_count(), 2);
        }
    }

    #[test]
    fn remove_measure_keeps_tracks_synchronized() {
        let mut song = make_test_song(3, 4);

        song.remove_measure(1);

        assert_eq!(song.measure_count(), 3);

        for track in song.tracks() {
            assert_eq!(track.measure_count(), 3);
        }
    }

    #[test]
    fn add_track_rejects_past_max_tracks() {
        let mut song = make_test_song(MAX_TRACKS, 1);

        let extra = make_test_track(1);

        assert!(!song.add_track(extra));
        assert_eq!(song.tracks().len(), MAX_TRACKS);
    }

    #[test]
    #[should_panic(expected = "cannot remove the last measure")]
    fn cannot_remove_last_measure() {
        let mut song = make_test_song(1, 1);

        song.remove_measure(0);
    }
}
