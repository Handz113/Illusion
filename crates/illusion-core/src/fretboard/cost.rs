//! Deterministic integer cost model for fretboard ergonomics.

use crate::music::{Fret, FretPosition};

/// Weights and ergonomic bounds used by the Viterbi fingering solver.
///
/// All costs use `u32` integers so comparisons are total (`Ord`) and deterministic,
/// avoiding `NaN` or floating-point rounding differences.
///
/// Note: The current solver is a 1st-order Markov Viterbi model; when `preferred_fret`
/// is `None`, open strings (`fret == 0`) do not carry memory of the previous fretted hand
/// position across subsequent transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CostConfig {
    /// Weight applied to fret height (or distance from `preferred_fret`).
    pub fret_position_weight: u32,
    /// Optional target fret anchor to keep the fretting hand in a neck zone.
    pub preferred_fret: Option<Fret>,
    /// Emission penalty applied to open strings (`fret == 0`) when `preferred_fret` is `Some(_)`.
    ///
    /// Keeps open strings free when `preferred_fret` is `None`, while preventing open strings
    /// from pulling notes away from a mid-neck zone when an anchor fret is configured.
    pub open_string_in_zone_penalty: u32,
    /// Weight per fret of horizontal shift between two fretted notes (`fret > 0`).
    pub fret_distance_weight: u32,
    /// Maximum comfortable absolute fret difference `Δf = |from.fret - to.fret|` before
    /// applying the stretch penalty.
    ///
    /// For example, `3` corresponds to a strict 4-fret box (`f..=f+3`), while `4` permits
    /// a 1-fret stretch without extra surcharge.
    pub max_comfortable_span: u8,
    /// Extra penalty per fret beyond `max_comfortable_span`.
    pub stretch_penalty_weight: u32,
    /// Weight per string crossed (`|from.string - to.string|`).
    pub string_change_weight: u32,
}

impl Default for CostConfig {
    fn default() -> Self {
        Self {
            fret_position_weight: 2,
            preferred_fret: None,
            open_string_in_zone_penalty: 6,
            fret_distance_weight: 4,
            max_comfortable_span: 4,
            stretch_penalty_weight: 10,
            string_change_weight: 3,
        }
    }
}

impl CostConfig {
    /// Intrinsic cost of playing a single [`FretPosition`].
    #[must_use]
    pub const fn emission_cost(&self, pos: FretPosition) -> u32 {
        match (pos.fret.is_open(), self.preferred_fret) {
            (true, None) => 0,
            (true, Some(_)) => self.open_string_in_zone_penalty,
            (false, Some(preferred)) => {
                let dist = pos.fret.value().abs_diff(preferred.value()) as u32;
                dist.saturating_mul(self.fret_position_weight)
            }
            (false, None) => (pos.fret.value() as u32).saturating_mul(self.fret_position_weight),
        }
    }

    /// Cost of moving the hand from `from` to `to` across consecutive notes.
    ///
    /// Open strings (`fret == 0`) do not incur fret-distance or stretch penalties on either
    /// endpoint so pedal-tone riffs can exploit open strings naturally; only the string
    /// crossing cost is charged.
    #[must_use]
    pub const fn transition_cost(&self, from: FretPosition, to: FretPosition) -> u32 {
        let string_diff = from.string.value().abs_diff(to.string.value()) as u32;
        let string_cost = string_diff.saturating_mul(self.string_change_weight);

        let fret_cost = if from.fret.is_open() || to.fret.is_open() {
            0
        } else {
            let fret_diff = from.fret.value().abs_diff(to.fret.value());
            let base = (fret_diff as u32).saturating_mul(self.fret_distance_weight);
            let stretch = if fret_diff > self.max_comfortable_span {
                let excess = (fret_diff - self.max_comfortable_span) as u32;
                excess.saturating_mul(self.stretch_penalty_weight)
            } else {
                0
            };
            base.saturating_add(stretch)
        };

        fret_cost.saturating_add(string_cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::StringNumber;

    fn pos(string: u8, fret: u8) -> FretPosition {
        FretPosition::new(
            StringNumber::new(string).expect("test string >= 1"),
            Fret::new(fret),
        )
    }

    #[test]
    fn emission_cost_respects_open_strings_and_preferred_zone() {
        let default_cfg = CostConfig::default();
        assert_eq!(default_cfg.emission_cost(pos(6, 0)), 0);
        assert_eq!(default_cfg.emission_cost(pos(5, 7)), 14);

        let zone_cfg = CostConfig {
            preferred_fret: Some(Fret::new(7)),
            ..CostConfig::default()
        };
        assert_eq!(zone_cfg.emission_cost(pos(6, 0)), 6);
        assert_eq!(zone_cfg.emission_cost(pos(5, 7)), 0);
        assert_eq!(zone_cfg.emission_cost(pos(4, 5)), 4);
    }

    #[test]
    fn transition_cost_applies_pedal_tone_and_stretch_rules() {
        let cfg = CostConfig::default();

        // Identical position -> 0 cost
        assert_eq!(cfg.transition_cost(pos(5, 7), pos(5, 7)), 0);

        // Open string endpoint ignores fret distance (only string change = 1 * 3 = 3)
        assert_eq!(cfg.transition_cost(pos(6, 0), pos(5, 7)), 3);
        assert_eq!(cfg.transition_cost(pos(5, 7), pos(6, 0)), 3);

        // Within comfortable span (Δf = 4, same string): 4 * 4 = 16
        assert_eq!(cfg.transition_cost(pos(5, 5), pos(5, 9)), 16);

        // Exceeding span (Δf = 6, excess = 2, same string): 6 * 4 + 2 * 10 = 44
        assert_eq!(cfg.transition_cost(pos(5, 5), pos(5, 11)), 44);
    }
}
