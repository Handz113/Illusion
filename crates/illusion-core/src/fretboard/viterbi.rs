//! 1st-order Viterbi dynamic programming solver for monophonic lines.

use crate::music::{FretPosition, MidiNote, Score, Tuning};

use super::{CostConfig, FretboardError};

/// Finds a deterministic, ergonomic sequence of [`FretPosition`]s for a monophonic
/// sequence of [`MidiNote`]s on the given [`Tuning`].
///
/// This prototype implements a 1st-order Markov Viterbi search: each state depends only
/// on the previous state's `(string, fret)`. Consequently, when `config.preferred_fret`
/// is `None`, passing through an open string (`fret == 0`) does not retain memory of the
/// previous fretted hand position.
///
/// # Errors
///
/// Returns [`FretboardError::NoteOutOfRange`] if any note in `notes` has no playable
/// position within `tuning`.
pub fn solve_monophonic(
    tuning: &Tuning,
    notes: &[MidiNote],
    config: &CostConfig,
) -> Result<Vec<FretPosition>, FretboardError> {
    if notes.is_empty() {
        return Ok(Vec::new());
    }

    // Step 1: Build candidate positions per time step; fail early if any note is unplayable.
    let mut candidates_per_step: Vec<Vec<FretPosition>> = Vec::with_capacity(notes.len());
    for (note_index, &note) in notes.iter().enumerate() {
        let positions = tuning.positions_for_note(note);
        if positions.is_empty() {
            return Err(FretboardError::NoteOutOfRange { note_index, note });
        }
        candidates_per_step.push(positions);
    }

    let step_count = candidates_per_step.len();
    let mut dp: Vec<Vec<u32>> = Vec::with_capacity(step_count);
    let mut backpointers: Vec<Vec<usize>> = Vec::with_capacity(step_count);

    // Step 2: Initialize t = 0 with emission costs only.
    let first_candidates = &candidates_per_step[0];
    let first_costs: Vec<u32> = first_candidates
        .iter()
        .map(|&pos| config.emission_cost(pos))
        .collect();
    backpointers.push(vec![0; first_candidates.len()]);
    dp.push(first_costs);

    // Step 3: Forward DP pass for t = 1..step_count.
    for t in 1..step_count {
        let prev_candidates = &candidates_per_step[t - 1];
        let prev_costs = &dp[t - 1];
        let curr_candidates = &candidates_per_step[t];

        let mut curr_costs = Vec::with_capacity(curr_candidates.len());
        let mut curr_back = Vec::with_capacity(curr_candidates.len());

        for &curr_pos in curr_candidates {
            let emission = config.emission_cost(curr_pos);
            let mut best_total = u32::MAX;
            let mut best_prev_idx = 0;

            // Strict `<` breaks ties deterministically in favor of earlier candidates
            // (higher string / lower fret, matching `Tuning::positions_for_note`).
            for (prev_idx, (&prev_pos, &prev_cost)) in
                prev_candidates.iter().zip(prev_costs.iter()).enumerate()
            {
                let candidate_total = prev_cost
                    .saturating_add(config.transition_cost(prev_pos, curr_pos))
                    .saturating_add(emission);
                if candidate_total < best_total {
                    best_total = candidate_total;
                    best_prev_idx = prev_idx;
                }
            }

            curr_costs.push(best_total);
            curr_back.push(best_prev_idx);
        }

        dp.push(curr_costs);
        backpointers.push(curr_back);
    }

    // Step 4: Find best final state and backtrack from t = step_count - 1 down to 0.
    let last_costs = &dp[step_count - 1];
    let mut best_idx = 0;
    let mut best_final_cost = u32::MAX;
    for (idx, &cost) in last_costs.iter().enumerate() {
        if cost < best_final_cost {
            best_final_cost = cost;
            best_idx = idx;
        }
    }

    let mut path_indices = vec![0; step_count];
    let mut cursor = best_idx;
    for t in (0..step_count).rev() {
        path_indices[t] = cursor;
        cursor = backpointers[t][cursor];
    }

    let resolved = candidates_per_step
        .iter()
        .zip(path_indices)
        .map(|(candidates, idx)| candidates[idx])
        .collect();

    Ok(resolved)
}

/// Assigns ergonomic [`FretPosition`] values to every pitched note in a monophonic [`Score`].
///
/// Rests (`0` notes) are skipped. Validates the entire score before mutating any note so
/// that an error leaves `score` untouched.
///
/// # Errors
///
/// Returns:
/// - [`FretboardError::PolyphonicBeatUnsupported`] if any beat contains `2` or more notes.
/// - [`FretboardError::NoteOutOfRange`] if any note cannot be played on `score.tuning()`.
pub fn assign_monophonic_positions(
    score: &mut Score,
    config: &CostConfig,
) -> Result<(), FretboardError> {
    // Pass 1 (immutable): validate monophonic invariant and collect raw MIDI pitches.
    let mut pitches = Vec::new();
    for (measure_index, measure) in score.measures().iter().enumerate() {
        for (beat_index, beat) in measure.beats().iter().enumerate() {
            match beat.notes() {
                [] => {}
                [note] => pitches.push(note.pitch),
                notes => {
                    return Err(FretboardError::PolyphonicBeatUnsupported {
                        measure_index,
                        beat_index,
                        note_count: notes.len(),
                    });
                }
            }
        }
    }

    let positions = solve_monophonic(score.tuning(), &pitches, config)?;

    // Pass 2 (mutable): assign solved positions safely via pattern matching.
    let mut pos_iter = positions.into_iter();
    for measure in score.measures_mut() {
        for beat in measure.beats_mut() {
            if let [note] = beat.notes_mut() {
                note.position = pos_iter.next();
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::{Beat, Bpm, Duration, Fret, Measure, Note, StringNumber, TimeSignature};

    fn midi(value: u8) -> MidiNote {
        MidiNote::new(value).expect("test MIDI note must be valid")
    }

    fn pos(string: u8, fret: u8) -> FretPosition {
        FretPosition::new(
            StringNumber::new(string).expect("test string >= 1"),
            Fret::new(fret),
        )
    }

    #[test]
    fn handles_empty_and_single_note_inputs() {
        let guitar = Tuning::guitar_standard();
        let cfg = CostConfig::default();

        assert_eq!(solve_monophonic(&guitar, &[], &cfg), Ok(Vec::new()));

        let single = solve_monophonic(&guitar, &[midi(40)], &cfg).expect("E2 is playable");
        assert_eq!(single, vec![pos(6, 0)]);
    }

    #[test]
    fn repeated_note_preserves_same_string_and_fret() {
        let guitar = Tuning::guitar_standard();
        let cfg = CostConfig::default();

        let solved =
            solve_monophonic(&guitar, &[midi(52), midi(52), midi(52)], &cfg).expect("E3 playable");
        assert_eq!(solved.len(), 3);
        assert_eq!(solved[0], solved[1]);
        assert_eq!(solved[1], solved[2]);
    }

    #[test]
    fn pentatonic_box_stays_compact_without_absurd_jumps() {
        let guitar = Tuning::guitar_standard();
        // Bb minor pentatonic ascending (no open strings): Bb2, Db3, Eb3, F3, Ab3, Bb3
        let scale = [midi(46), midi(49), midi(51), midi(53), midi(56), midi(58)];
        let cfg = CostConfig::default();

        let solved = solve_monophonic(&guitar, &scale, &cfg).expect("scale is playable");
        assert_eq!(
            solved,
            vec![
                pos(5, 1), // Bb2
                pos(5, 4), // Db3
                pos(4, 1), // Eb3
                pos(4, 3), // F3
                pos(3, 1), // Ab3
                pos(3, 3), // Bb3
            ]
        );

        let min_fret = solved.iter().map(|p| p.fret.value()).min().unwrap_or(0);
        let max_fret = solved.iter().map(|p| p.fret.value()).max().unwrap_or(0);
        assert!(max_fret - min_fret <= 3, "span was {min_fret}..={max_fret}");
    }

    #[test]
    fn pedal_tone_uses_open_string_without_breaking_mid_neck_zone() {
        let guitar = Tuning::guitar_standard();
        // E2 (40) -> E3 (52) -> E2 (40) -> G3 (55)
        let riff = [midi(40), midi(52), midi(40), midi(55)];
        let cfg = CostConfig {
            preferred_fret: Some(Fret::new(7)),
            ..CostConfig::default()
        };

        let solved = solve_monophonic(&guitar, &riff, &cfg).expect("pedal-tone riff playable");
        assert_eq!(
            solved,
            vec![
                pos(6, 0),  // Open E2 pedal
                pos(5, 7),  // E3 on 7th fret, 5th string
                pos(6, 0),  // Open E2 pedal
                pos(5, 10), // G3 stays fretted near zone instead of open string 3
            ]
        );
    }

    #[test]
    fn works_agnostically_for_four_string_bass() {
        let bass = Tuning::bass_4_standard();
        // E1 (28) -> G1 (31) -> A1 (33) -> B1 (35) -> D2 (38)
        let bassline = [midi(28), midi(31), midi(33), midi(35), midi(38)];
        let cfg = CostConfig::default();

        let solved = solve_monophonic(&bass, &bassline, &cfg).expect("bassline is playable");
        assert_eq!(solved.len(), 5);
        assert!(solved.iter().all(|p| p.string.value() <= 4));
        assert!(solved.iter().all(|p| p.fret.value() <= 5));
        assert_eq!(solved[0], pos(4, 0));
    }

    #[test]
    fn returns_note_out_of_range_error() {
        let guitar = Tuning::guitar_standard();
        let cfg = CostConfig::default();

        // MIDI 39 (D#2) is one semitone below guitar standard E2 (40)
        let err = solve_monophonic(&guitar, &[midi(40), midi(39)], &cfg);
        assert_eq!(
            err,
            Err(FretboardError::NoteOutOfRange {
                note_index: 1,
                note: midi(39),
            })
        );
    }

    #[test]
    fn assign_monophonic_positions_skips_rests_and_populates_notes() {
        let mut score = Score::new(
            Tuning::guitar_standard(),
            Bpm::try_from(120).expect("120"),
            TimeSignature::FOUR_FOUR,
        );
        let mut measure = Measure::new();
        measure.push_beat(Beat::single(Note::unfretted(midi(40)), Duration::quarter()));
        measure.push_beat(Beat::rest(Duration::quarter()));
        measure.push_beat(Beat::single(Note::unfretted(midi(45)), Duration::half()));
        score.push_measure(measure);

        assign_monophonic_positions(&mut score, &CostConfig::default())
            .expect("monophonic score succeeds");

        let beats = score.measures()[0].beats();
        assert_eq!(beats[0].notes()[0].position, Some(pos(6, 0)));
        assert!(beats[1].is_rest());
        assert_eq!(beats[2].notes()[0].position, Some(pos(5, 0)));
    }

    #[test]
    fn assign_monophonic_positions_rejects_chords_atomically() {
        let mut score = Score::new(
            Tuning::guitar_standard(),
            Bpm::try_from(120).expect("120"),
            TimeSignature::FOUR_FOUR,
        );
        let mut measure = Measure::new();
        measure.push_beat(Beat::single(Note::unfretted(midi(40)), Duration::quarter()));
        measure.push_beat(Beat::chord(
            vec![Note::unfretted(midi(40)), Note::unfretted(midi(47))],
            Duration::quarter(),
        ));
        score.push_measure(measure);

        let err = assign_monophonic_positions(&mut score, &CostConfig::default());
        assert_eq!(
            err,
            Err(FretboardError::PolyphonicBeatUnsupported {
                measure_index: 0,
                beat_index: 1,
                note_count: 2,
            })
        );
        // Ensure earlier notes were NOT mutated before returning the error.
        assert_eq!(score.measures()[0].beats()[0].notes()[0].position, None);
    }
}
