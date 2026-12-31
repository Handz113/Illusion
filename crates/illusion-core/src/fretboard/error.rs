//! Error types for fretboard fingering assignment.

use std::fmt;

use crate::music::MidiNote;

/// Errors produced when assigning `(string, fret)` positions to notes or scores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FretboardError {
    /// A note has no playable `(string, fret)` candidate in the target tuning.
    NoteOutOfRange {
        /// Zero-based index of the note within the monophonic sequence.
        note_index: usize,
        /// Unplayable MIDI pitch.
        note: MidiNote,
    },
    /// The monophonic solver encountered a beat containing two or more simultaneous notes.
    PolyphonicBeatUnsupported {
        /// Zero-based measure index in the score.
        measure_index: usize,
        /// Zero-based beat index within the measure.
        beat_index: usize,
        /// Number of simultaneous notes in the beat.
        note_count: usize,
    },
}

impl fmt::Display for FretboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoteOutOfRange { note_index, note } => write!(
                f,
                "note {note} at index {note_index} has no playable position in the current tuning"
            ),
            Self::PolyphonicBeatUnsupported {
                measure_index,
                beat_index,
                note_count,
            } => write!(
                f,
                "polyphonic beat with {note_count} notes at measure {measure_index}, beat {beat_index} is unsupported by the monophonic solver"
            ),
        }
    }
}

impl std::error::Error for FretboardError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_messages_describe_error_context() {
        let out_of_range = FretboardError::NoteOutOfRange {
            note_index: 3,
            note: MidiNote::new(20).expect("20 is valid"),
        };
        assert!(out_of_range.to_string().contains("index 3"));
        assert!(out_of_range.to_string().contains("G#0"));

        let poly = FretboardError::PolyphonicBeatUnsupported {
            measure_index: 1,
            beat_index: 2,
            note_count: 3,
        };
        assert!(poly.to_string().contains("3 notes"));
        assert!(poly.to_string().contains("measure 1, beat 2"));
    }

    #[test]
    fn fretboard_error_implements_std_error() {
        fn assert_std_error<E: std::error::Error>(_err: &E) {}
        let err = FretboardError::NoteOutOfRange {
            note_index: 0,
            note: MidiNote::A4,
        };
        assert_std_error(&err);
    }
}
