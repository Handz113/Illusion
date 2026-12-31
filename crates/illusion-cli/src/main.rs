//! Command-line interface for the Illusion transcription engine.

mod demo;

use std::fmt;
use std::process::ExitCode;

use illusion_core::fretboard::FretboardError;
use illusion_core::music::MusicError;
use illusion_core::notation::NotationError;

use demo::{DemoPreset, run_demo};

/// Unified error type for `illusion-cli`, aggregating argument parsing and core errors.
#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    /// Invalid command-line arguments or flags.
    Usage(String),
    /// Error propagated from `illusion_core::music`.
    Music(MusicError),
    /// Error propagated from `illusion_core::fretboard`.
    Fretboard(FretboardError),
    /// Error propagated from `illusion_core::notation`.
    Notation(NotationError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(msg) => write!(f, "usage error: {msg}\n\n{}", usage_text()),
            Self::Music(err) => write!(f, "music domain error: {err}"),
            Self::Fretboard(err) => write!(f, "fretboard solver error: {err}"),
            Self::Notation(err) => write!(f, "notation export error: {err}"),
        }
    }
}

impl std::error::Error for CliError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Usage(_) => None,
            Self::Music(err) => Some(err),
            Self::Fretboard(err) => Some(err),
            Self::Notation(err) => Some(err),
        }
    }
}

impl From<MusicError> for CliError {
    fn from(err: MusicError) -> Self {
        Self::Music(err)
    }
}

impl From<FretboardError> for CliError {
    fn from(err: FretboardError) -> Self {
        Self::Fretboard(err)
    }
}

impl From<NotationError> for CliError {
    fn from(err: NotationError) -> Self {
        Self::Notation(err)
    }
}

fn usage_text() -> String {
    format!(
        "Illusion CLI ({})\n\
         \n\
         Usage:\n\
         \x20 illusion-cli [--help | -h]\n\
         \x20 illusion-cli demo [pedal|pentatonic|bass] [--preferred-fret <N>]\n\
         \n\
         Examples:\n\
         \x20 illusion-cli demo pedal --preferred-fret 7\n\
         \x20 illusion-cli demo bass",
        illusion_core::core_info()
    )
}

fn run(args: impl IntoIterator<Item = String>) -> Result<String, CliError> {
    let mut iter = args.into_iter();
    let Some(command) = iter.next() else {
        return Ok(usage_text());
    };

    match command.as_str() {
        "--help" | "-h" | "help" => {
            if let Some(extra) = iter.next() {
                return Err(CliError::Usage(format!(
                    "unexpected argument '{extra}' after '{command}'"
                )));
            }
            Ok(usage_text())
        }
        "demo" => parse_and_run_demo(iter),
        other => Err(CliError::Usage(format!("unknown command '{other}'"))),
    }
}

fn parse_and_run_demo(mut iter: impl Iterator<Item = String>) -> Result<String, CliError> {
    let mut preset: Option<DemoPreset> = None;
    let mut preferred_fret: Option<u8> = None;

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(usage_text()),
            "--preferred-fret" => {
                if preferred_fret.is_some() {
                    return Err(CliError::Usage(
                        "--preferred-fret cannot be specified more than once".to_string(),
                    ));
                }
                let value = iter.next().ok_or_else(|| {
                    CliError::Usage("missing value for --preferred-fret".to_string())
                })?;
                let parsed = value.parse::<u8>().map_err(|_| {
                    CliError::Usage(format!(
                        "invalid value '{value}' for --preferred-fret (expected integer 0..=255)"
                    ))
                })?;
                preferred_fret = Some(parsed);
            }
            flag if flag.starts_with('-') => {
                return Err(CliError::Usage(format!("unknown flag '{flag}'")));
            }
            name => {
                if preset.is_some() {
                    return Err(CliError::Usage(format!(
                        "unexpected extra argument '{name}'"
                    )));
                }
                let parsed = DemoPreset::parse(name).ok_or_else(|| {
                    CliError::Usage(format!(
                        "unknown demo preset '{name}' (expected: pedal, pentatonic, bass)"
                    ))
                })?;
                preset = Some(parsed);
            }
        }
    }

    run_demo(preset.unwrap_or(DemoPreset::Pedal), preferred_fret)
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1)) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use illusion_core::music::Fret;

    fn run_slice(args: &[&str]) -> Result<String, CliError> {
        run(args.iter().map(|&s| s.to_string()))
    }

    #[test]
    fn no_args_and_help_show_core_info() {
        let no_args = run_slice(&[]).expect("no args returns usage");
        assert!(no_args.contains(&illusion_core::core_info()));

        let help = run_slice(&["--help"]).expect("--help returns usage");
        assert_eq!(no_args, help);
    }

    #[test]
    fn demo_accepts_preferred_fret_before_or_after_preset() {
        let after = run_slice(&["demo", "pedal", "--preferred-fret", "7"])
            .expect("flag after preset succeeds");
        let before = run_slice(&["demo", "--preferred-fret", "7", "pedal"])
            .expect("flag before preset succeeds");
        let default_preset =
            run_slice(&["demo", "--preferred-fret", "7"]).expect("default preset is pedal");

        assert_eq!(after, before);
        assert_eq!(after, default_preset);
        assert_eq!(
            after,
            "\\tempo 120\n\\tuning E4 B3 G3 D3 A2 E2\n.\n\\ts 4 4 0.6.8 7.5.8 0.6.8 10.5.8 0.6.8 7.5.8 r.4"
        );
    }

    #[test]
    fn demo_runs_pentatonic_and_bass_presets() {
        let pentatonic = run_slice(&["demo", "pentatonic"]).expect("pentatonic succeeds");
        assert!(pentatonic.starts_with("\\tempo 110\n\\tuning E4 B3 G3 D3 A2 E2\n.\n\\ts 4 4 "));
        assert!(pentatonic.contains(" |\n"));

        let bass = run_slice(&["demo", "bass"]).expect("bass succeeds");
        assert_eq!(
            bass,
            "\\tempo 100\n\\tuning G2 D2 A1 E1\n.\n\\ts 4 4 0.4.4 { d } 3.4.8 0.3.4 2.3.4 |\n0.2.4 2.3.4 0.3.4 r.4"
        );
    }

    #[test]
    fn rejects_invalid_arguments_and_out_of_range_preferred_fret() {
        assert!(matches!(
            run_slice(&["demo", "--preferred-fret"]),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(
            run_slice(&["demo", "--preferred-fret", "abc"]),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(
            run_slice(&["demo", "--preferred-fret", "5", "--preferred-fret", "7"]),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(
            run_slice(&["demo", "pedal", "bass"]),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(
            run_slice(&["demo", "unknown"]),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(
            run_slice(&["unknown-cmd"]),
            Err(CliError::Usage(_))
        ));

        assert_eq!(
            run_slice(&["demo", "pedal", "--preferred-fret", "99"]),
            Err(CliError::Music(MusicError::FretOutOfRange {
                fret: Fret::new(99),
                max_fret: 24,
            }))
        );
    }
}
