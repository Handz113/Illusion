//! Symbolic score representation: tempo, time signature, durations, notes, beats, and measures.

use super::{FretPosition, MidiNote, MusicError, Tuning};

/// Tempo in beats per minute (`1..=999`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bpm(u16);

impl Bpm {
    /// Minimum allowed BPM.
    pub const MIN_VALUE: u16 = 1;
    /// Maximum allowed BPM.
    pub const MAX_VALUE: u16 = 999;

    /// Creates a validated `Bpm`.
    ///
    /// # Errors
    ///
    /// Returns [`MusicError::InvalidBpm`] if `value` is outside `1..=999`.
    pub const fn new(value: u16) -> Result<Self, MusicError> {
        if value >= Self::MIN_VALUE && value <= Self::MAX_VALUE {
            Ok(Self(value))
        } else {
            Err(MusicError::InvalidBpm(value))
        }
    }

    /// Returns the raw BPM value.
    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }

    /// Duration of a single quarter-note beat in seconds.
    #[must_use]
    pub fn quarter_note_duration_secs(self) -> f64 {
        60.0 / f64::from(self.0)
    }
}

impl TryFrom<u16> for Bpm {
    type Error = MusicError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

/// Musical meter expressed as `numerator / denominator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeSignature {
    numerator: u8,
    denominator: u8,
}

impl TimeSignature {
    /// Common time (`4/4`).
    pub const FOUR_FOUR: Self = Self {
        numerator: 4,
        denominator: 4,
    };

    /// Waltz time (`3/4`).
    pub const THREE_FOUR: Self = Self {
        numerator: 3,
        denominator: 4,
    };

    /// Creates a validated `TimeSignature`.
    ///
    /// `numerator` must be `>= 1`, and `denominator` must be a power of two within `1..=32`.
    ///
    /// # Errors
    ///
    /// Returns [`MusicError::InvalidTimeSignature`] if either constraint is violated.
    pub const fn new(numerator: u8, denominator: u8) -> Result<Self, MusicError> {
        let valid_denominator = denominator >= 1 && denominator <= 32 && denominator.is_power_of_two();
        if numerator >= 1 && valid_denominator {
            Ok(Self {
                numerator,
                denominator,
            })
        } else {
            Err(MusicError::InvalidTimeSignature {
                numerator,
                denominator,
            })
        }
    }

    /// Beats per measure.
    #[must_use]
    pub const fn numerator(self) -> u8 {
        self.numerator
    }

    /// Note value representing one beat (`1`, `2`, `4`, `8`, `16`, or `32`).
    #[must_use]
    pub const fn denominator(self) -> u8 {
        self.denominator
    }

    /// Total capacity of one measure in 64th-note ticks (whole note = `64`).
    #[must_use]
    pub const fn measure_ticks_64th(&self) -> u16 {
        let beat_ticks = 64 / (self.denominator as u16);
        (self.numerator as u16).saturating_mul(beat_ticks)
    }
}

/// Standard rhythmic note values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoteValue {
    /// Whole note (`1`).
    Whole,
    /// Half note (`2`).
    Half,
    /// Quarter note (`4`).
    Quarter,
    /// Eighth note (`8`).
    Eighth,
    /// Sixteenth note (`16`).
    Sixteenth,
    /// Thirty-second note (`32`).
    ThirtySecond,
}

impl NoteValue {
    /// Returns the rhythmic denominator (`1`, `2`, `4`, `8`, `16`, or `32`).
    #[must_use]
    pub const fn denominator(self) -> u8 {
        match self {
            Self::Whole => 1,
            Self::Half => 2,
            Self::Quarter => 4,
            Self::Eighth => 8,
            Self::Sixteenth => 16,
            Self::ThirtySecond => 32,
        }
    }
}

/// Rhythmic duration consisting of a base [`NoteValue`] and an optional augmentation dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Duration {
    /// Base rhythmic figure.
    pub value: NoteValue,
    /// When `true`, multiplies the duration by `1.5`.
    pub dotted: bool,
}

impl Duration {
    /// Creates a `Duration` with the given note value and dot flag.
    #[must_use]
    pub const fn new(value: NoteValue, dotted: bool) -> Self {
        Self { value, dotted }
    }

    /// Undotted whole note.
    #[must_use]
    pub const fn whole() -> Self {
        Self::new(NoteValue::Whole, false)
    }

    /// Undotted half note.
    #[must_use]
    pub const fn half() -> Self {
        Self::new(NoteValue::Half, false)
    }

    /// Undotted quarter note.
    #[must_use]
    pub const fn quarter() -> Self {
        Self::new(NoteValue::Quarter, false)
    }

    /// Undotted eighth note.
    #[must_use]
    pub const fn eighth() -> Self {
        Self::new(NoteValue::Eighth, false)
    }

    /// Undotted sixteenth note.
    #[must_use]
    pub const fn sixteenth() -> Self {
        Self::new(NoteValue::Sixteenth, false)
    }

    /// Undotted thirty-second note.
    #[must_use]
    pub const fn thirty_second() -> Self {
        Self::new(NoteValue::ThirtySecond, false)
    }

    /// Returns a dotted copy of this duration.
    #[must_use]
    pub const fn with_dot(self) -> Self {
        Self {
            value: self.value,
            dotted: true,
        }
    }

    /// Exact duration in 64th-note ticks (whole note = `64`, dotted 32nd = `3`).
    #[must_use]
    pub const fn ticks_64th(self) -> u16 {
        let base = 64 / (self.value.denominator() as u16);
        if self.dotted {
            base + base / 2
        } else {
            base
        }
    }
}

/// A single pitched note inside a [`Beat`], with an optional fretboard assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Note {
    /// Musical pitch of the note.
    pub pitch: MidiNote,
    /// Assigned `(string, fret)` position, populated by the fingering solver.
    pub position: Option<FretPosition>,
}

impl Note {
    /// Creates a note without a fretboard position yet (`position: None`).
    #[must_use]
    pub const fn unfretted(pitch: MidiNote) -> Self {
        Self {
            pitch,
            position: None,
        }
    }

    /// Creates a note with an explicit fretboard position.
    #[must_use]
    pub const fn fretted(pitch: MidiNote, position: FretPosition) -> Self {
        Self {
            pitch,
            position: Some(position),
        }
    }
}

/// A rhythmic event within a measure: rest (`0` notes), single note (`1`), or chord (`2+`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beat {
    notes: Vec<Note>,
    duration: Duration,
}

impl Beat {
    /// Creates a rest of the given duration.
    #[must_use]
    pub const fn rest(duration: Duration) -> Self {
        Self {
            notes: Vec::new(),
            duration,
        }
    }

    /// Creates a single-note beat.
    #[must_use]
    pub fn single(note: Note, duration: Duration) -> Self {
        Self {
            notes: vec![note],
            duration,
        }
    }

    /// Creates a beat from multiple simultaneous notes (or a rest if `notes` is empty).
    #[must_use]
    pub const fn chord(notes: Vec<Note>, duration: Duration) -> Self {
        Self { notes, duration }
    }

    /// Returns `true` if this beat contains no notes.
    #[must_use]
    pub fn is_rest(&self) -> bool {
        self.notes.is_empty()
    }

    /// Returns `true` if this beat contains two or more simultaneous notes.
    #[must_use]
    pub fn is_chord(&self) -> bool {
        self.notes.len() >= 2
    }

    /// Rhythmic duration of this beat.
    #[must_use]
    pub const fn duration(&self) -> Duration {
        self.duration
    }

    /// Read-only slice of notes sounding in this beat.
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    /// Mutable slice of notes, allowing fingering solvers to populate [`Note::position`].
    pub fn notes_mut(&mut self) -> &mut [Note] {
        &mut self.notes
    }
}

/// A single bar containing an ordered sequence of [`Beat`]s.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Measure {
    beats: Vec<Beat>,
}

impl Measure {
    /// Creates an empty measure.
    #[must_use]
    pub const fn new() -> Self {
        Self { beats: Vec::new() }
    }

    /// Creates a measure initialized with `beats`.
    #[must_use]
    pub const fn with_beats(beats: Vec<Beat>) -> Self {
        Self { beats }
    }

    /// Appends a beat to the end of this measure.
    pub fn push_beat(&mut self, beat: Beat) {
        self.beats.push(beat);
    }

    /// Read-only slice of beats in this measure.
    #[must_use]
    pub fn beats(&self) -> &[Beat] {
        &self.beats
    }

    /// Mutable slice of beats in this measure.
    pub fn beats_mut(&mut self) -> &mut [Beat] {
        &mut self.beats
    }

    /// Sum of all beat durations in 64th-note ticks, using saturating addition.
    #[must_use]
    pub fn total_ticks_64th(&self) -> u16 {
        self.beats
            .iter()
            .fold(0_u16, |acc, beat| acc.saturating_add(beat.duration().ticks_64th()))
    }
}

/// Single symbolic representation for a single-instrument guitar or bass score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    tuning: Tuning,
    tempo: Bpm,
    time_signature: TimeSignature,
    measures: Vec<Measure>,
}

impl Score {
    /// Creates an empty `Score` with the given tuning, tempo, and time signature.
    #[must_use]
    pub const fn new(tuning: Tuning, tempo: Bpm, time_signature: TimeSignature) -> Self {
        Self {
            tuning,
            tempo,
            time_signature,
            measures: Vec::new(),
        }
    }

    /// Creates a `Score` populated with `measures`.
    #[must_use]
    pub const fn with_measures(
        tuning: Tuning,
        tempo: Bpm,
        time_signature: TimeSignature,
        measures: Vec<Measure>,
    ) -> Self {
        Self {
            tuning,
            tempo,
            time_signature,
            measures,
        }
    }

    /// Instrument tuning for this score.
    #[must_use]
    pub const fn tuning(&self) -> &Tuning {
        &self.tuning
    }

    /// Master tempo.
    #[must_use]
    pub const fn tempo(&self) -> Bpm {
        self.tempo
    }

    /// Master time signature.
    #[must_use]
    pub const fn time_signature(&self) -> TimeSignature {
        self.time_signature
    }

    /// Read-only slice of measures.
    #[must_use]
    pub fn measures(&self) -> &[Measure] {
        &self.measures
    }

    /// Mutable slice of measures.
    pub fn measures_mut(&mut self) -> &mut [Measure] {
        &mut self.measures
    }

    /// Appends a measure to the score.
    pub fn push_measure(&mut self, measure: Measure) {
        self.measures.push(measure);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::{Fret, StringNumber};

    #[test]
    fn bpm_validates_bounds_and_computes_beat_duration() {
        assert_eq!(Bpm::try_from(0), Err(MusicError::InvalidBpm(0)));
        assert_eq!(Bpm::try_from(1000), Err(MusicError::InvalidBpm(1000)));

        let bpm = Bpm::try_from(120).expect("120 BPM is valid");
        assert_eq!(bpm.value(), 120);
        assert!((bpm.quarter_note_duration_secs() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn time_signature_validates_and_computes_measure_ticks() {
        assert_eq!(TimeSignature::FOUR_FOUR.measure_ticks_64th(), 64);
        assert_eq!(TimeSignature::THREE_FOUR.measure_ticks_64th(), 48);

        let six_eight = TimeSignature::new(6, 8).expect("6/8 is valid");
        assert_eq!(six_eight.numerator(), 6);
        assert_eq!(six_eight.denominator(), 8);
        assert_eq!(six_eight.measure_ticks_64th(), 48);

        assert_eq!(
            TimeSignature::new(0, 4),
            Err(MusicError::InvalidTimeSignature {
                numerator: 0,
                denominator: 4,
            })
        );
        assert_eq!(
            TimeSignature::new(4, 3),
            Err(MusicError::InvalidTimeSignature {
                numerator: 4,
                denominator: 3,
            })
        );
        assert_eq!(
            TimeSignature::new(4, 64),
            Err(MusicError::InvalidTimeSignature {
                numerator: 4,
                denominator: 64,
            })
        );
    }

    #[test]
    fn duration_ticks_cover_undotted_and_dotted_values() {
        assert_eq!(Duration::whole().ticks_64th(), 64);
        assert_eq!(Duration::half().ticks_64th(), 32);
        assert_eq!(Duration::quarter().ticks_64th(), 16);
        assert_eq!(Duration::quarter().with_dot().ticks_64th(), 24);
        assert_eq!(Duration::eighth().ticks_64th(), 8);
        assert_eq!(Duration::eighth().with_dot().ticks_64th(), 12);
        assert_eq!(Duration::sixteenth().ticks_64th(), 4);
        assert_eq!(Duration::thirty_second().ticks_64th(), 2);
        assert_eq!(Duration::thirty_second().with_dot().ticks_64th(), 3);
    }

    #[test]
    fn beats_support_rests_single_notes_and_chords() {
        let e2 = MidiNote::new(40).expect("E2");
        let b2 = MidiNote::new(47).expect("B2");

        let rest = Beat::rest(Duration::quarter());
        assert!(rest.is_rest());
        assert!(!rest.is_chord());
        assert_eq!(rest.notes(), []);

        let mut single = Beat::single(Note::unfretted(e2), Duration::eighth());
        assert!(!single.is_rest());
        assert!(!single.is_chord());
        assert_eq!(single.notes()[0].position, None);

        let pos = FretPosition::new(
            StringNumber::new(6).expect("string 6"),
            Fret::OPEN,
        );
        single.notes_mut()[0].position = Some(pos);
        assert_eq!(single.notes()[0].position, Some(pos));

        let power_chord = Beat::chord(
            vec![Note::unfretted(e2), Note::unfretted(b2)],
            Duration::quarter(),
        );
        assert!(!power_chord.is_rest());
        assert!(power_chord.is_chord());
        assert_eq!(power_chord.notes().len(), 2);
    }

    #[test]
    fn measure_and_score_aggregate_beats_and_ticks() {
        let mut measure = Measure::new();
        measure.push_beat(Beat::single(
            Note::unfretted(MidiNote::new(40).expect("E2")),
            Duration::quarter().with_dot(),
        ));
        measure.push_beat(Beat::rest(Duration::eighth()));
        measure.push_beat(Beat::single(
            Note::unfretted(MidiNote::new(43).expect("G2")),
            Duration::half(),
        ));

        assert_eq!(
            measure.total_ticks_64th(),
            TimeSignature::FOUR_FOUR.measure_ticks_64th()
        );

        let mut score = Score::new(
            Tuning::guitar_standard(),
            Bpm::try_from(120).expect("120"),
            TimeSignature::FOUR_FOUR,
        );
        score.push_measure(measure);

        assert_eq!(score.measures().len(), 1);
        assert_eq!(score.tuning().string_count(), 6);
        assert_eq!(score.tempo().value(), 120);
        assert_eq!(score.time_signature(), TimeSignature::FOUR_FOUR);
    }
}
