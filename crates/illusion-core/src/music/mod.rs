//! Musical domain types and invariants for pitch, tuning, fretboard positions, and scores.

mod error;
mod pitch;
mod score;
mod tuning;

pub use error::MusicError;
pub use pitch::MidiNote;
pub use score::{Beat, Bpm, Duration, Measure, Note, NoteValue, Score, TimeSignature};
pub use tuning::{Fret, FretPosition, StringNumber, Tuning};
