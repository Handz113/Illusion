//! `AlphaTex` serializer for fretted [`Score`] values.

use std::fmt::Write as _;

use crate::music::{Beat, Note, Score};

use super::NotationError;

/// Serializes a fretted [`Score`] into `AlphaTex` plaintext suitable for rendering
/// synchronized tablature and standard notation in `alphaTab`.
///
/// # Errors
///
/// Returns:
/// - [`NotationError::EmptyScore`] if `score.measures()` is empty.
/// - [`NotationError::EmptyMeasure`] if any measure contains zero beats.
/// - [`NotationError::UnfrettedNote`] if any note has `position: None`.
pub fn to_alphatex(score: &Score) -> Result<String, NotationError> {
    if score.measures().is_empty() {
        return Err(NotationError::EmptyScore);
    }

    let mut out = String::new();
    write_header(&mut out, score);

    for (measure_index, measure) in score.measures().iter().enumerate() {
        if measure.beats().is_empty() {
            return Err(NotationError::EmptyMeasure { measure_index });
        }

        if measure_index == 0 {
            let ts = score.time_signature();
            let _ = write!(out, "\\ts {} {} ", ts.numerator(), ts.denominator());
        } else {
            out.push_str(" |\n");
        }

        for (beat_index, beat) in measure.beats().iter().enumerate() {
            if beat_index > 0 {
                out.push(' ');
            }
            write_beat(&mut out, beat, measure_index, beat_index)?;
        }
    }

    Ok(out)
}

fn write_header(out: &mut String, score: &Score) {
    let _ = writeln!(out, "\\tempo {}", score.tempo().value());

    out.push_str("\\tuning");
    for open_note in score.tuning().open_strings() {
        let _ = write!(out, " {open_note}");
    }
    out.push_str("\n.\n");
}

fn write_beat(
    out: &mut String,
    beat: &Beat,
    measure_index: usize,
    beat_index: usize,
) -> Result<(), NotationError> {
    let duration = beat.duration();
    let dur_den = duration.value.denominator();

    match beat.notes() {
        [] => {
            let _ = write!(out, "r.{dur_den}");
        }
        [note] => {
            let pos = require_position(*note, measure_index, beat_index, 0)?;
            let _ = write!(out, "{}.{}.{dur_den}", pos.fret.value(), pos.string.value());
        }
        notes => {
            out.push('(');
            for (note_index, &note) in notes.iter().enumerate() {
                if note_index > 0 {
                    out.push(' ');
                }
                let pos = require_position(note, measure_index, beat_index, note_index)?;
                let _ = write!(out, "{}.{}", pos.fret.value(), pos.string.value());
            }
            let _ = write!(out, ").{dur_den}");
        }
    }

    if duration.dotted {
        out.push_str(" { d }");
    }

    Ok(())
}

const fn require_position(
    note: Note,
    measure_index: usize,
    beat_index: usize,
    note_index: usize,
) -> Result<crate::music::FretPosition, NotationError> {
    match note.position {
        Some(pos) => Ok(pos),
        None => Err(NotationError::UnfrettedNote {
            measure_index,
            beat_index,
            note_index,
            pitch: note.pitch,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fretboard::{CostConfig, assign_monophonic_positions};
    use crate::music::{
        Bpm, Duration, Fret, FretPosition, Measure, MidiNote, StringNumber, TimeSignature, Tuning,
    };

    fn midi(value: u8) -> MidiNote {
        MidiNote::new(value).expect("valid MIDI note")
    }

    fn pos(string: u8, fret: u8) -> FretPosition {
        FretPosition::new(
            StringNumber::new(string).expect("string >= 1"),
            Fret::new(fret),
        )
    }

    #[test]
    fn rejects_empty_score_and_empty_measure() {
        let empty_score = Score::new(
            Tuning::guitar_standard(),
            Bpm::try_from(120).expect("120"),
            TimeSignature::FOUR_FOUR,
        );
        assert_eq!(to_alphatex(&empty_score), Err(NotationError::EmptyScore));

        let mut score_with_empty_bar = empty_score;
        score_with_empty_bar.push_measure(Measure::new());
        assert_eq!(
            to_alphatex(&score_with_empty_bar),
            Err(NotationError::EmptyMeasure { measure_index: 0 })
        );
    }

    #[test]
    fn rejects_unfretted_note_with_exact_location() {
        let mut measure = Measure::new();
        measure.push_beat(Beat::single(
            Note::fretted(midi(40), pos(6, 0)),
            Duration::quarter(),
        ));
        measure.push_beat(Beat::chord(
            vec![
                Note::fretted(midi(40), pos(6, 0)),
                Note::unfretted(midi(47)),
            ],
            Duration::quarter(),
        ));

        let score = Score::with_measures(
            Tuning::guitar_standard(),
            Bpm::try_from(120).expect("120"),
            TimeSignature::FOUR_FOUR,
            vec![measure],
        );

        assert_eq!(
            to_alphatex(&score),
            Err(NotationError::UnfrettedNote {
                measure_index: 0,
                beat_index: 1,
                note_index: 1,
                pitch: midi(47),
            })
        );
    }

    #[test]
    fn serializes_chords_rests_dotted_beats_and_multiple_measures() {
        let mut m1 = Measure::new();
        m1.push_beat(Beat::chord(
            vec![
                Note::fretted(midi(40), pos(6, 0)),
                Note::fretted(midi(47), pos(5, 2)),
            ],
            Duration::quarter().with_dot(),
        ));
        m1.push_beat(Beat::rest(Duration::eighth()));
        m1.push_beat(Beat::single(
            Note::fretted(midi(40), pos(6, 0)),
            Duration::half(),
        ));

        let mut m2 = Measure::new();
        m2.push_beat(Beat::single(
            Note::fretted(midi(43), pos(6, 3)),
            Duration::quarter(),
        ));
        m2.push_beat(Beat::single(
            Note::fretted(midi(45), pos(6, 5)),
            Duration::quarter(),
        ));
        m2.push_beat(Beat::rest(Duration::half().with_dot()));

        let score = Score::with_measures(
            Tuning::guitar_standard(),
            Bpm::try_from(110).expect("110"),
            TimeSignature::FOUR_FOUR,
            vec![m1, m2],
        );

        let expected = "\
\\tempo 110
\\tuning E4 B3 G3 D3 A2 E2
.
\\ts 4 4 (0.6 2.5).4 { d } r.8 0.6.2 |
3.6.4 5.6.4 r.2 { d }";

        assert_eq!(to_alphatex(&score).expect("valid export"), expected);
    }

    #[test]
    fn integrates_with_viterbi_for_pedal_tone_and_bass() {
        // Pedal-tone riff with preferred fret 7
        let mut pedal_measure = Measure::new();
        for pitch in [40, 52, 40, 55, 40, 52] {
            pedal_measure.push_beat(Beat::single(Note::unfretted(midi(pitch)), Duration::eighth()));
        }
        pedal_measure.push_beat(Beat::rest(Duration::quarter()));

        let mut guitar_score = Score::with_measures(
            Tuning::guitar_standard(),
            Bpm::try_from(120).expect("120"),
            TimeSignature::FOUR_FOUR,
            vec![pedal_measure],
        );
        let cfg = CostConfig {
            preferred_fret: Some(Fret::new(7)),
            ..CostConfig::default()
        };
        assign_monophonic_positions(&mut guitar_score, &cfg).expect("viterbi succeeds");

        let expected_guitar = "\
\\tempo 120
\\tuning E4 B3 G3 D3 A2 E2
.
\\ts 4 4 0.6.8 7.5.8 0.6.8 10.5.8 0.6.8 7.5.8 r.4";
        assert_eq!(
            to_alphatex(&guitar_score).expect("guitar alphatex"),
            expected_guitar
        );

        // 4-string bass score
        let mut bass_m1 = Measure::new();
        bass_m1.push_beat(Beat::single(
            Note::unfretted(midi(28)),
            Duration::quarter().with_dot(),
        ));
        bass_m1.push_beat(Beat::single(Note::unfretted(midi(31)), Duration::eighth()));
        bass_m1.push_beat(Beat::single(Note::unfretted(midi(33)), Duration::quarter()));
        bass_m1.push_beat(Beat::single(Note::unfretted(midi(35)), Duration::quarter()));

        let mut bass_score = Score::with_measures(
            Tuning::bass_4_standard(),
            Bpm::try_from(100).expect("100"),
            TimeSignature::FOUR_FOUR,
            vec![bass_m1],
        );
        assign_monophonic_positions(&mut bass_score, &CostConfig::default())
            .expect("bass viterbi succeeds");

        let expected_bass = "\
\\tempo 100
\\tuning G2 D2 A1 E1
.
\\ts 4 4 0.4.4 { d } 3.4.8 0.3.4 2.3.4";
        assert_eq!(
            to_alphatex(&bass_score).expect("bass alphatex"),
            expected_bass
        );
    }
}
