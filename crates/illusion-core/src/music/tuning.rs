//! String numbering, fret positions, and instrument tunings.

use super::{MidiNote, MusicError};

/// 1-based string index (`1` = highest-pitched string, matching `AlphaTex` convention).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StringNumber(u8);

impl StringNumber {
    /// Creates a 1-based `StringNumber`.
    ///
    /// # Errors
    ///
    /// Returns [`MusicError::InvalidStringNumber`] if `number == 0`.
    pub const fn new(number: u8) -> Result<Self, MusicError> {
        if number >= 1 {
            Ok(Self(number))
        } else {
            Err(MusicError::InvalidStringNumber(number))
        }
    }

    /// Returns the raw 1-based string number.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for StringNumber {
    type Error = MusicError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

/// Fret index on a string (`0` = open string).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fret(u8);

impl Fret {
    /// Open string (`fret 0`).
    pub const OPEN: Self = Self(0);

    /// Wraps a raw fret number. Upper bounds are validated against [`Tuning::max_fret`].
    #[must_use]
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns the raw fret number.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Returns `true` if this represents an open string (`0`).
    #[must_use]
    pub const fn is_open(self) -> bool {
        self.0 == 0
    }
}

impl From<u8> for Fret {
    fn from(value: u8) -> Self {
        Self::new(value)
    }
}

/// A physical `(string, fret)` position on the fretboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FretPosition {
    /// 1-based string number (`1` = highest-pitched string).
    pub string: StringNumber,
    /// Fret number (`0` = open string).
    pub fret: Fret,
}

impl FretPosition {
    /// Creates a new `FretPosition`.
    #[must_use]
    pub const fn new(string: StringNumber, fret: Fret) -> Self {
        Self { string, fret }
    }
}

/// Instrument tuning and fretboard range configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tuning {
    name: String,
    /// Ordered from String 1 (highest-pitched) to String N (lowest-pitched).
    open_strings: Vec<MidiNote>,
    max_fret: u8,
}

impl Tuning {
    /// Default maximum fret for standard guitars and basses.
    pub const DEFAULT_MAX_FRET: u8 = 24;

    /// Creates a tuning from open-string pitches ordered 1-based (`index 0` = String 1, highest).
    ///
    /// # Errors
    ///
    /// Returns:
    /// - [`MusicError::EmptyTuning`] if `open_strings` is empty.
    /// - [`MusicError::TooManyStrings`] if `open_strings.len() > u8::MAX as usize`.
    /// - [`MusicError::TuningExceedsMidiRange`] if any `open_note + max_fret > 127`.
    pub fn new(
        name: impl Into<String>,
        open_strings: Vec<MidiNote>,
        max_fret: u8,
    ) -> Result<Self, MusicError> {
        if open_strings.is_empty() {
            return Err(MusicError::EmptyTuning);
        }
        if open_strings.len() > usize::from(u8::MAX) {
            return Err(MusicError::TooManyStrings(open_strings.len()));
        }

        for (index, &open_note) in open_strings.iter().enumerate() {
            let string_num = u8::try_from(index + 1)
                .map_err(|_| MusicError::TooManyStrings(open_strings.len()))?;
            let string = StringNumber::new(string_num)?;
            if open_note.checked_add_semitones(max_fret).is_err() {
                return Err(MusicError::TuningExceedsMidiRange {
                    string,
                    open_note,
                    max_fret,
                });
            }
        }

        Ok(Self {
            name: name.into(),
            open_strings,
            max_fret,
        })
    }

    /// Returns a copy of this tuning with a custom `max_fret`.
    ///
    /// # Errors
    ///
    /// Returns [`MusicError::TuningExceedsMidiRange`] if any open string plus `max_fret` exceeds `127`.
    pub fn with_max_fret(self, max_fret: u8) -> Result<Self, MusicError> {
        Self::new(self.name, self.open_strings, max_fret)
    }

    /// Standard 6-string guitar tuning (`E4, B3, G3, D3, A2, E2`), 24 frets.
    #[must_use]
    pub fn guitar_standard() -> Self {
        Self::from_midi_slice(
            "Guitar Standard (E)",
            &[64, 59, 55, 50, 45, 40],
            Self::DEFAULT_MAX_FRET,
        )
    }

    /// 6-string guitar Drop D tuning (`E4, B3, G3, D3, A2, D2`), 24 frets.
    #[must_use]
    pub fn guitar_drop_d() -> Self {
        Self::from_midi_slice(
            "Guitar Drop D",
            &[64, 59, 55, 50, 45, 38],
            Self::DEFAULT_MAX_FRET,
        )
    }

    /// Standard 4-string bass tuning (`G2, D2, A1, E1`), 24 frets.
    #[must_use]
    pub fn bass_4_standard() -> Self {
        Self::from_midi_slice(
            "Bass 4-String Standard",
            &[43, 38, 33, 28],
            Self::DEFAULT_MAX_FRET,
        )
    }

    /// Standard 5-string bass tuning (`G2, D2, A1, E1, B0`), 24 frets.
    #[must_use]
    pub fn bass_5_standard() -> Self {
        Self::from_midi_slice(
            "Bass 5-String Standard",
            &[43, 38, 33, 28, 23],
            Self::DEFAULT_MAX_FRET,
        )
    }

    fn from_midi_slice(name: &str, notes: &[u8], max_fret: u8) -> Self {
        let open_strings = notes
            .iter()
            .map(|&n| MidiNote::new(n).expect("preset open string MIDI note must be valid"))
            .collect();
        Self::new(name, open_strings, max_fret).expect("preset tuning must be valid")
    }

    /// Tuning display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Number of strings in this tuning.
    #[must_use]
    pub fn string_count(&self) -> u8 {
        u8::try_from(self.open_strings.len()).unwrap_or(u8::MAX)
    }

    /// Maximum playable fret (`0..=max_fret`).
    #[must_use]
    pub const fn max_fret(&self) -> u8 {
        self.max_fret
    }

    /// Open-string pitches ordered from String 1 (highest) to String N (lowest).
    #[must_use]
    pub fn open_strings(&self) -> &[MidiNote] {
        &self.open_strings
    }

    /// Returns the open-string [`MidiNote`] for a 1-based `string`.
    ///
    /// # Errors
    ///
    /// Returns [`MusicError::StringOutOfRange`] if `string` exceeds `self.string_count()`.
    pub fn open_string_note(&self, string: StringNumber) -> Result<MidiNote, MusicError> {
        let index = usize::from(string.value() - 1);
        self.open_strings
            .get(index)
            .copied()
            .ok_or(MusicError::StringOutOfRange {
                string,
                string_count: self.string_count(),
            })
    }

    /// Resolves the [`MidiNote`] sounded at `position`.
    ///
    /// # Errors
    ///
    /// Returns:
    /// - [`MusicError::StringOutOfRange`] if `position.string` exceeds `self.string_count()`.
    /// - [`MusicError::FretOutOfRange`] if `position.fret` exceeds `self.max_fret()`.
    pub fn note_at(&self, position: FretPosition) -> Result<MidiNote, MusicError> {
        let open_note = self.open_string_note(position.string)?;
        if position.fret.value() > self.max_fret {
            return Err(MusicError::FretOutOfRange {
                fret: position.fret,
                max_fret: self.max_fret,
            });
        }
        open_note.checked_add_semitones(position.fret.value())
    }

    /// Returns all playable [`FretPosition`]s for `note`, ordered from String 1 to String N.
    #[must_use]
    pub fn positions_for_note(&self, note: MidiNote) -> Vec<FretPosition> {
        let mut positions = Vec::new();
        for (index, &open_note) in self.open_strings.iter().enumerate() {
            if note.value() < open_note.value() {
                continue;
            }
            let fret_offset = note.value() - open_note.value();
            if fret_offset <= self.max_fret
                && let Ok(string_num) = u8::try_from(index + 1)
                && let Ok(string) = StringNumber::new(string_num)
            {
                positions.push(FretPosition::new(string, Fret::new(fret_offset)));
            }
        }
        positions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(n: u8) -> StringNumber {
        StringNumber::new(n).expect("test string number must be >= 1")
    }

    fn pos(string: u8, fret: u8) -> FretPosition {
        FretPosition::new(s(string), Fret::new(fret))
    }

    #[test]
    fn string_number_is_one_based() {
        assert_eq!(
            StringNumber::try_from(0),
            Err(MusicError::InvalidStringNumber(0))
        );
        assert_eq!(StringNumber::try_from(1).expect("1 is valid").value(), 1);
        assert_eq!(StringNumber::try_from(6).expect("6 is valid").value(), 6);
    }

    #[test]
    fn rejects_empty_and_oversized_tunings() {
        assert_eq!(
            Tuning::new("Empty", vec![], 24),
            Err(MusicError::EmptyTuning)
        );

        let too_many = vec![MidiNote::new(40).expect("E2"); 256];
        assert_eq!(
            Tuning::new("Too Many", too_many, 24),
            Err(MusicError::TooManyStrings(256))
        );

        let too_high = vec![MidiNote::new(110).expect("110")];
        assert_eq!(
            Tuning::new("Overflow", too_high, 24),
            Err(MusicError::TuningExceedsMidiRange {
                string: s(1),
                open_note: MidiNote::new(110).expect("110"),
                max_fret: 24,
            })
        );
    }

    #[test]
    fn standard_presets_have_expected_open_notes() {
        let std_guitar = Tuning::guitar_standard();
        assert_eq!(std_guitar.string_count(), 6);
        assert_eq!(std_guitar.max_fret(), 24);
        assert_eq!(
            std_guitar
                .open_strings()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec!["E4", "B3", "G3", "D3", "A2", "E2"]
        );

        let drop_d = Tuning::guitar_drop_d();
        assert_eq!(
            drop_d.open_string_note(s(6)).expect("string 6").to_string(),
            "D2"
        );

        let bass4 = Tuning::bass_4_standard();
        assert_eq!(bass4.string_count(), 4);
        assert_eq!(
            bass4
                .open_strings()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec!["G2", "D2", "A1", "E1"]
        );

        let bass5 = Tuning::bass_5_standard();
        assert_eq!(bass5.string_count(), 5);
        assert_eq!(
            bass5.open_string_note(s(5)).expect("string 5").to_string(),
            "B0"
        );
    }

    #[test]
    fn note_at_resolves_pitch_and_validates_bounds() {
        let guitar = Tuning::guitar_standard();

        // String 6, fret 0 -> E2 (40); string 6, fret 5 -> A2 (45); string 1, fret 24 -> E6 (88)
        assert_eq!(
            guitar.note_at(pos(6, 0)).expect("open E2").to_string(),
            "E2"
        );
        assert_eq!(guitar.note_at(pos(6, 5)).expect("A2").value(), 45);
        assert_eq!(guitar.note_at(pos(1, 24)).expect("E6").value(), 88);

        assert_eq!(
            guitar.note_at(pos(7, 0)),
            Err(MusicError::StringOutOfRange {
                string: s(7),
                string_count: 6,
            })
        );
        assert_eq!(
            guitar.note_at(pos(1, 25)),
            Err(MusicError::FretOutOfRange {
                fret: Fret::new(25),
                max_fret: 24,
            })
        );
    }

    #[test]
    fn positions_for_note_respects_inclusive_max_fret_boundary() {
        let e4 = MidiNote::new(64).expect("E4");

        let guitar_24 = Tuning::guitar_standard();
        assert_eq!(
            guitar_24.positions_for_note(e4),
            vec![
                pos(1, 0),
                pos(2, 5),
                pos(3, 9),
                pos(4, 14),
                pos(5, 19),
                pos(6, 24),
            ]
        );

        let guitar_22 = Tuning::guitar_standard()
            .with_max_fret(22)
            .expect("22 frets is valid");
        assert_eq!(
            guitar_22.positions_for_note(e4),
            vec![pos(1, 0), pos(2, 5), pos(3, 9), pos(4, 14), pos(5, 19)]
        );
    }

    #[test]
    fn positions_for_note_returns_empty_when_unplayable() {
        let bass4 = Tuning::bass_4_standard();
        let too_low = MidiNote::new(27).expect("D#1");
        let too_high = MidiNote::new(80).expect("G#5");

        assert_eq!(bass4.positions_for_note(too_low), Vec::new());
        assert_eq!(bass4.positions_for_note(too_high), Vec::new());
    }
}
