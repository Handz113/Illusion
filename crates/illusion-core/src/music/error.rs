//! Error types for the musical domain module.

use std::fmt;

use super::{Fret, MidiNote, StringNumber};

/// Errors produced when constructing or validating musical domain types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MusicError {
    /// A MIDI note number was outside the valid `0..=127` range.
    InvalidMidiNote(u8),
    /// A 1-based string number was `0`.
    InvalidStringNumber(u8),
    /// A tuning was constructed with zero strings.
    EmptyTuning,
    /// A tuning had more than `u8::MAX` strings.
    TooManyStrings(usize),
    /// Adding `max_fret` semitones to an open string would exceed MIDI note `127`.
    TuningExceedsMidiRange {
        /// 1-based string index where the overflow occurred.
        string: StringNumber,
        /// Open-string pitch.
        open_note: MidiNote,
        /// Maximum fret configured for the instrument.
        max_fret: u8,
    },
    /// A string index exceeded the tuning's number of strings.
    StringOutOfRange {
        /// Requested 1-based string index.
        string: StringNumber,
        /// Total strings available in the tuning.
        string_count: u8,
    },
    /// A fret index exceeded the tuning's `max_fret`.
    FretOutOfRange {
        /// Requested fret number.
        fret: Fret,
        /// Maximum fret allowed by the tuning.
        max_fret: u8,
    },
    /// A tempo value was outside the valid BPM range.
    InvalidBpm(u16),
    /// A time signature had a zero numerator or an unsupported denominator.
    InvalidTimeSignature {
        /// Beats per measure.
        numerator: u8,
        /// Beat unit denominator (must be a power of two in `1..=32`).
        denominator: u8,
    },
}

impl fmt::Display for MusicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMidiNote(value) => {
                write!(f, "MIDI note {value} is out of range (expected 0..=127)")
            }
            Self::InvalidStringNumber(value) => {
                write!(f, "string number {value} is invalid (must be >= 1)")
            }
            Self::EmptyTuning => write!(f, "tuning must contain at least one string"),
            Self::TooManyStrings(count) => {
                write!(
                    f,
                    "tuning has {count} strings, exceeding maximum of {}",
                    u8::MAX
                )
            }
            Self::TuningExceedsMidiRange {
                string,
                open_note,
                max_fret,
            } => write!(
                f,
                "string {} ({open_note}) plus {max_fret} frets exceeds MIDI note 127",
                string.value()
            ),
            Self::StringOutOfRange {
                string,
                string_count,
            } => write!(
                f,
                "string {} is out of range for a {string_count}-string tuning",
                string.value()
            ),
            Self::FretOutOfRange { fret, max_fret } => {
                write!(f, "fret {} exceeds max fret {max_fret}", fret.value())
            }
            Self::InvalidBpm(bpm) => {
                write!(f, "BPM {bpm} is invalid (must be within 1..=999)")
            }
            Self::InvalidTimeSignature {
                numerator,
                denominator,
            } => write!(
                f,
                "time signature {numerator}/{denominator} is invalid (numerator >= 1, denominator power of 2 in 1..=32)"
            ),
        }
    }
}

impl std::error::Error for MusicError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_messages_are_human_readable() {
        let err = MusicError::InvalidMidiNote(128);
        assert_eq!(
            err.to_string(),
            "MIDI note 128 is out of range (expected 0..=127)"
        );

        let err = MusicError::InvalidStringNumber(0);
        assert_eq!(
            err.to_string(),
            "string number 0 is invalid (must be >= 1)"
        );

        let err = MusicError::EmptyTuning;
        assert_eq!(err.to_string(), "tuning must contain at least one string");

        let err = MusicError::TooManyStrings(300);
        assert!(err.to_string().contains("300"));

        let err = MusicError::InvalidTimeSignature {
            numerator: 4,
            denominator: 6,
        };
        assert!(err.to_string().contains("4/6"));
    }

    #[test]
    fn music_error_implements_std_error() {
        fn assert_std_error<E: std::error::Error>(_err: &E) {}
        let err = MusicError::InvalidBpm(0);
        assert_std_error(&err);
    }
}
