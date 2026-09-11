// song.rs
// Song, MAX_TRACKS
use crate::model::Measure;
use crate::model::Pitch;
use crate::model::TimeSig;
use crate::model::Track;
use crate::model::TrackKind;
use serde::{Deserialize, Serialize};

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
        time_sig: TimeSig,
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
        let effective = self.effective_time_sig(idx);
        for track in &mut self.tracks {
            let lane_count = track.kind.lane_count();
            track.insert_measure(idx, Measure::rest_measure(effective, lane_count));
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

        if !self.tracks.is_empty() && track.measure_count() != self.measure_count() {
            return false;
        }

        self.tracks.push(track);
        true
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn measure_count(&self) -> usize {
        self.tracks.first().map(|t| t.measure_count()).unwrap_or(0)
    }

    fn effective_time_sig(&self, idx: usize) -> TimeSig {
        let compute_for = |track: &Track| -> TimeSig {
            track.measures()[..idx.min(track.measure_count())]
                .iter()
                .rev()
                .find_map(|m| m.time_sig)
                .unwrap_or(self.time_sig)
        };

        let effective = self
            .tracks
            .first()
            .map(compute_for)
            .unwrap_or(self.time_sig);

        debug_assert!(
            self.tracks.iter().all(|t| compute_for(t) == effective),
            "tracks disagree on effective time signature at measure {idx}"
        );

        effective
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    pub(crate) fn make_test_track(time_sig: TimeSig, measures: usize) -> Track {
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
            time_sig,
        )
    }

    pub(crate) fn make_test_song(track_count: usize, measure_count: usize) -> Song {
        let mut song = Song::new("Test".into(), "".into(), "".into(), 120, TimeSig::default());

        for _ in 0..track_count {
            assert!(song.add_track(make_test_track(TimeSig::default(), measure_count)));
        }

        song
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use crate::model::{MAX_TRACKS, TimeSig};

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
        let extra = make_test_track(song.time_sig, 1);
        assert!(!song.add_track(extra));
        assert_eq!(song.tracks().len(), MAX_TRACKS);
    }

    #[test]
    fn add_track_rejects_measure_count_mismatch() {
        let mut song = make_test_song(1, 4);
        let mismatched = make_test_track(song.time_sig, 2);
        assert!(!song.add_track(mismatched));
        assert_eq!(song.tracks().len(), 1);
    }

    #[test]
    #[should_panic(expected = "cannot remove the last measure")]
    fn cannot_remove_last_measure() {
        let mut song = make_test_song(1, 1);
        song.remove_measure(0);
    }

    #[test]
    #[should_panic]
    fn track_new_rejects_zero_measures() {
        let _ = make_test_track(TimeSig::default(), 0);
    }
}
