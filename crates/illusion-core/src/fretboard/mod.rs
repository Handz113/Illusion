//! Ergonomic fretboard fingering solver using dynamic programming (Viterbi).

mod cost;
mod error;
mod viterbi;

pub use cost::CostConfig;
pub use error::FretboardError;
pub use viterbi::{assign_monophonic_positions, solve_monophonic};
