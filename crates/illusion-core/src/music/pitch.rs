//! Pitch representation via validated MIDI note numbers.

use std::fmt;

use super::MusicError;

const PITCH_CLASSES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// A validated MIDI note number in the `0..=127` range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MidiNote(u8);

impl MidiNote {
    /// Lowest valid MIDI note (`C-1`).
    pub const MIN_VALUE: u8 = 0;
    /// Highest valid MIDI note (`G9`).
    pub const MAX_VALUE: u8 = 127;
    /// Concert pitch reference `A4` (MIDI `69`, `440.0 Hz`).
    pub const A4: Self = Self(69);

    /// Creates a `MidiNote` if `value` is within `0..=127`.
    ///
    /// # Errors
    ///
    /// Returns [`MusicError::InvalidMidiNote`] if `value > 127`.
    pub const fn new(value: u8) -> Result<Self, MusicError> {
        if value <= Self::MAX_VALUE {
            Ok(Self(value))
        } else {
            Err(MusicError::InvalidMidiNote(value))
        }
    }

    /// Returns the raw MIDI note number (`0..=127`).
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Transposes this note upward by `semitones`.
    ///
    /// # Errors
    ///
    /// Returns [`MusicError::InvalidMidiNote`] if the resulting value exceeds `127`.
    pub fn checked_add_semitones(self, semitones: u8) -> Result<Self, MusicError> {
        let sum = self.0.saturating_add(semitones);
        Self::new(sum)
    }

    /// Computes frequency in Hertz using 12-tone equal temperament (`A4 = 440.0 Hz`).
    #[must_use]
    pub fn frequency_hz(self) -> f64 {
        let semitone_offset = f64::from(self.0) - f64::from(Self::A4.0);
        440.0 * (semitone_offset / 12.0).exp2()
    }

    /// Returns the sharp-based pitch class name (e.g., `"C"`, `"C#"`).
    #[must_use]
    pub const fn pitch_class_name(self) -> &'static str {
        PITCH_CLASSES[(self.0 % 12) as usize]
    }

    /// Returns the scientific pitch octave (`-1..=9`), where `C4` (MIDI `60`) is `4`.
    #[must_use]
    pub const fn octave(self) -> i8 {
        (self.0 / 12).cast_signed() - 1
    }
}

impl TryFrom<u8> for MidiNote {
    type Error = MusicError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl fmt::Display for MidiNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.pitch_class_name(), self.octave())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_midi_note_boundaries() {
        let min = MidiNote::try_from(0).expect("0 is valid");
        let max = MidiNote::try_from(127).expect("127 is valid");

        assert_eq!(min.value(), 0);
        assert_eq!(min.to_string(), "C-1");
        assert_eq!(max.value(), 127);
        assert_eq!(max.to_string(), "G9");
    }

    #[test]
    fn rejects_values_above_127() {
        assert_eq!(MidiNote::new(128), Err(MusicError::InvalidMidiNote(128)));
        assert_eq!(
            MidiNote::try_from(255),
            Err(MusicError::InvalidMidiNote(255))
        );
    }

    #[test]
    fn frequency_conversion_follows_a4_440_hz() {
        let a3 = MidiNote::new(57).expect("A3 is valid");
        let a4 = MidiNote::A4;
        let a5 = MidiNote::new(81).expect("A5 is valid");

        assert!((a3.frequency_hz() - 220.0).abs() < 1e-9);
        assert!((a4.frequency_hz() - 440.0).abs() < 1e-9);
        assert!((a5.frequency_hz() - 880.0).abs() < 1e-9);
    }

    #[test]
    fn scientific_pitch_formatting() {
        assert_eq!(MidiNote::new(23).expect("B0").to_string(), "B0");
        assert_eq!(MidiNote::new(40).expect("E2").to_string(), "E2");
        assert_eq!(MidiNote::new(60).expect("C4").to_string(), "C4");
        assert_eq!(MidiNote::new(61).expect("C#4").to_string(), "C#4");
        assert_eq!(MidiNote::A4.to_string(), "A4");
    }

    #[test]
    fn checked_add_semitones_enforces_upper_bound() {
        let c4 = MidiNote::new(60).expect("C4");
        let g4 = c4.checked_add_semitones(7).expect("G4");
        assert_eq!(g4.value(), 67);

        let near_top = MidiNote::new(120).expect("120");
        assert_eq!(
            near_top.checked_add_semitones(8),
            Err(MusicError::InvalidMidiNote(128))
        );
        assert_eq!(
            MidiNote::new(127)
                .expect("127")
                .checked_add_semitones(200),
            Err(MusicError::InvalidMidiNote(255))
        );
    }
}
