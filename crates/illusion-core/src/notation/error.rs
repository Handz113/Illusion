//! Error types for symbolic notation serialization.

use std::fmt;

use crate::music::MidiNote;

/// Errors produced when exporting a [`Score`](crate::music::Score) to notation text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotationError {
    /// The score contains zero measures.
    EmptyScore,
    /// A measure contains zero beats.
    EmptyMeasure {
        /// Zero-based index of the empty measure.
        measure_index: usize,
    },
    /// A note does not have a fretboard `(string, fret)` position assigned yet.
    UnfrettedNote {
        /// Zero-based measure index.
        measure_index: usize,
        /// Zero-based beat index within the measure.
        beat_index: usize,
        /// Zero-based note index within the beat.
        note_index: usize,
        /// Pitch of the unfretted note.
        pitch: MidiNote,
    },
}

impl fmt::Display for NotationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyScore => write!(f, "cannot export an empty score with zero measures"),
            Self::EmptyMeasure { measure_index } => {
                write!(f, "measure {measure_index} contains zero beats")
            }
            Self::UnfrettedNote {
                measure_index,
                beat_index,
                note_index,
                pitch,
            } => write!(
                f,
                "note {pitch} at measure {measure_index}, beat {beat_index}, note {note_index} has no fretboard position assigned"
            ),
        }
    }
}

impl std::error::Error for NotationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_messages_are_descriptive() {
        assert_eq!(
            NotationError::EmptyScore.to_string(),
            "cannot export an empty score with zero measures"
        );
        assert_eq!(
            NotationError::EmptyMeasure { measure_index: 2 }.to_string(),
            "measure 2 contains zero beats"
        );

        let unfretted = NotationError::UnfrettedNote {
            measure_index: 0,
            beat_index: 1,
            note_index: 0,
            pitch: MidiNote::new(40).expect("E2"),
        };
        assert!(unfretted.to_string().contains("E2"));
        assert!(unfretted.to_string().contains("measure 0, beat 1, note 0"));
    }

    #[test]
    fn notation_error_implements_std_error() {
        fn assert_std_error<E: std::error::Error>(_err: &E) {}
        assert_std_error(&NotationError::EmptyScore);
    }
}
