//! Built-in musical demo presets to exercise the Slice 1 pipeline end-to-end.

use illusion_core::fretboard::{CostConfig, assign_monophonic_positions};
use illusion_core::music::{
    Beat, Bpm, Duration, Fret, Measure, MidiNote, MusicError, Note, Score, TimeSignature, Tuning,
};
use illusion_core::notation::to_alphatex;

use crate::CliError;

/// Available built-in demo riffs for the CLI `demo` subcommand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoPreset {
    /// Open-E pedal-tone riff on 6-string standard guitar.
    Pedal,
    /// Two-measure Bb minor pentatonic run on 6-string standard guitar.
    Pentatonic,
    /// Two-measure 4-string bassline featuring dotted rhythm and a rest.
    Bass,
}

impl DemoPreset {
    /// Parses a CLI preset name (`pedal`, `pentatonic`, or `bass`).
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "pedal" => Some(Self::Pedal),
            "pentatonic" => Some(Self::Pentatonic),
            "bass" => Some(Self::Bass),
            _ => None,
        }
    }
}

/// Builds the chosen demo [`Score`], solves fretboard positions with Viterbi,
/// and serializes the result to `AlphaTex`.
pub fn run_demo(preset: DemoPreset, preferred_fret: Option<u8>) -> Result<String, CliError> {
    let mut score = build_score(preset)?;

    let mut config = CostConfig::default();
    if let Some(fret_num) = preferred_fret {
        let max_fret = score.tuning().max_fret();
        if fret_num > max_fret {
            return Err(MusicError::FretOutOfRange {
                fret: Fret::new(fret_num),
                max_fret,
            }
            .into());
        }
        config.preferred_fret = Some(Fret::new(fret_num));
    }

    assign_monophonic_positions(&mut score, &config)?;
    let alphatex = to_alphatex(&score)?;
    Ok(alphatex)
}

fn build_score(preset: DemoPreset) -> Result<Score, MusicError> {
    match preset {
        DemoPreset::Pedal => build_pedal_score(),
        DemoPreset::Pentatonic => build_pentatonic_score(),
        DemoPreset::Bass => build_bass_score(),
    }
}

fn build_pedal_score() -> Result<Score, MusicError> {
    // 4/4 at 120 BPM: E2 E3 E2 G3 E2 E3 (8ths) + quarter rest
    let mut m1 = Measure::new();
    for raw_midi in [40, 52, 40, 55, 40, 52] {
        m1.push_beat(Beat::single(
            Note::unfretted(MidiNote::try_from(raw_midi)?),
            Duration::eighth(),
        ));
    }
    m1.push_beat(Beat::rest(Duration::quarter()));

    Ok(Score::with_measures(
        Tuning::guitar_standard(),
        Bpm::try_from(120)?,
        TimeSignature::FOUR_FOUR,
        vec![m1],
    ))
}

fn build_pentatonic_score() -> Result<Score, MusicError> {
    // 4/4 at 110 BPM: Bb minor pentatonic up & down across two bars
    let mut m1 = Measure::new();
    for raw_midi in [46, 49, 51, 53] {
        m1.push_beat(Beat::single(
            Note::unfretted(MidiNote::try_from(raw_midi)?),
            Duration::quarter(),
        ));
    }

    let mut m2 = Measure::new();
    for raw_midi in [56, 58, 56, 53] {
        m2.push_beat(Beat::single(
            Note::unfretted(MidiNote::try_from(raw_midi)?),
            Duration::quarter(),
        ));
    }

    Ok(Score::with_measures(
        Tuning::guitar_standard(),
        Bpm::try_from(110)?,
        TimeSignature::FOUR_FOUR,
        vec![m1, m2],
    ))
}

fn build_bass_score() -> Result<Score, MusicError> {
    // 4/4 at 100 BPM on 4-string bass: dotted quarter + eighth + quarters + rest
    let mut m1 = Measure::new();
    m1.push_beat(Beat::single(
        Note::unfretted(MidiNote::try_from(28)?), // E1
        Duration::quarter().with_dot(),
    ));
    m1.push_beat(Beat::single(
        Note::unfretted(MidiNote::try_from(31)?), // G1
        Duration::eighth(),
    ));
    m1.push_beat(Beat::single(
        Note::unfretted(MidiNote::try_from(33)?), // A1
        Duration::quarter(),
    ));
    m1.push_beat(Beat::single(
        Note::unfretted(MidiNote::try_from(35)?), // B1
        Duration::quarter(),
    ));

    let mut m2 = Measure::new();
    for raw_midi in [38, 35, 33] {
        m2.push_beat(Beat::single(
            Note::unfretted(MidiNote::try_from(raw_midi)?),
            Duration::quarter(),
        ));
    }
    m2.push_beat(Beat::rest(Duration::quarter()));

    Ok(Score::with_measures(
        Tuning::bass_4_standard(),
        Bpm::try_from(100)?,
        TimeSignature::FOUR_FOUR,
        vec![m1, m2],
    ))
}
