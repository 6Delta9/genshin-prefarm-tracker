//! 3:1 upward-only crafting evaluation for tiered Genshin materials.

/// Per-tier status after accounting for 3:1 upward crafting from lower-tier surpluses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierStatus {
    pub owned: u32,
    pub needed: u32,
    pub effective_with_craft: u32,
    pub crafted_from_below: u32,
    pub shortfall: u32,
    pub is_satisfied: bool,
}

/// Summary evaluation for a 1-to-4-tier material group.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupEvaluation {
    pub tiers: Vec<TierStatus>,
    /// Normalized progress in `0.0..=1.0`.
    pub progress: f32,
    pub is_complete: bool,
    pub uses_crafting: bool,
}

/// Evaluates a tiered material group using Genshin's 3:1 upward-only crafting rule.
///
/// Lower-tier surpluses (`owned - needed`) craft upward at 3:1 into the next tier.
/// Higher-tier surpluses never uncraft downward.
#[must_use]
pub fn evaluate_tiered_group(owned: &[u32], needed: &[u32]) -> GroupEvaluation {
    let len = owned.len().min(needed.len());
    let mut tiers = Vec::with_capacity(len);
    let mut carry_up: u32 = 0;
    let mut uses_crafting = false;

    for i in 0..len {
        let own = owned[i];
        let need = needed[i];
        let effective = own.saturating_add(carry_up);
        let shortfall = need.saturating_sub(effective);
        let surplus = effective.saturating_sub(need);
        let crafted_from_below = carry_up.min(need.saturating_sub(own));
        if crafted_from_below > 0 {
            uses_crafting = true;
        }
        carry_up = surplus / 3;

        tiers.push(TierStatus {
            owned: own,
            needed: need,
            effective_with_craft: effective,
            crafted_from_below,
            shortfall,
            is_satisfied: shortfall == 0,
        });
    }

    let is_complete = tiers.iter().all(|t| t.is_satisfied);
    let progress = if is_complete {
        1.0
    } else {
        compute_base_unit_progress(&owned[..len], &needed[..len])
    };

    GroupEvaluation {
        tiers,
        progress,
        is_complete,
        uses_crafting,
    }
}

/// Computes fractional progress in base-tier units (`3^tier`), carrying exact
/// lower-tier surpluses upward without ever converting higher tiers downward.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "UI progress bar ratio only needs f32 precision in 0.0..=1.0"
)]
fn compute_base_unit_progress(owned: &[u32], needed: &[u32]) -> f32 {
    let mut total_needed_base: u64 = 0;
    let mut total_covered_base: u64 = 0;
    let mut carry_base: u64 = 0;
    let mut weight: u64 = 1;

    for (&own, &need) in owned.iter().zip(needed.iter()) {
        let need_base = u64::from(need).saturating_mul(weight);
        let available_base = u64::from(own)
            .saturating_mul(weight)
            .saturating_add(carry_base);

        total_needed_base = total_needed_base.saturating_add(need_base);
        total_covered_base = total_covered_base.saturating_add(available_base.min(need_base));

        // Carry only multiples of 3 * weight upward? No: carry exact base remainder
        // upward so partial 1/3 or 2/3 progress toward the next tier reflects smoothly,
        // while still never exceeding next tier's need when summed.
        carry_base = available_base.saturating_sub(need_base);
        weight = weight.saturating_mul(3);
    }

    if total_needed_base == 0 {
        return 1.0;
    }

    (total_covered_base as f64 / total_needed_base as f64).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_upward_crafting_satisfies_higher_tiers() {
        // Need [1, 9, 9, 6]; own [100, 0, 0, 0]:
        // 100 - 1 = 99 sliver -> 33 fragments; 33 - 9 = 24 -> 8 chunks; not enough for 9 chunks + 6 gems.
        // Own [1 + 3*(9 + 3*(9 + 3*6)), 0, 0, 0] = [1 + 3*(9 + 81), 0, 0, 0] = [271, 0, 0, 0]
        let eval = evaluate_tiered_group(&[271, 0, 0, 0], &[1, 9, 9, 6]);
        assert!(eval.is_complete);
        assert!(eval.uses_crafting);
        assert_eq!(eval.tiers[1].crafted_from_below, 9);
        assert_eq!(eval.tiers[2].crafted_from_below, 9);
        assert_eq!(eval.tiers[3].crafted_from_below, 6);
    }

    #[test]
    fn higher_tier_surplus_never_uncrafts_downward() {
        let eval = evaluate_tiered_group(&[0, 0, 0, 10], &[1, 9, 9, 6]);
        assert!(!eval.is_complete);
        assert!(!eval.tiers[0].is_satisfied);
        assert!(!eval.tiers[1].is_satisfied);
        assert!(!eval.tiers[2].is_satisfied);
        assert!(eval.tiers[3].is_satisfied);
        assert_eq!(eval.tiers[0].shortfall, 1);
    }

    #[test]
    fn zero_needed_is_always_complete() {
        let eval = evaluate_tiered_group(&[0, 0, 0], &[0, 0, 0]);
        assert!(eval.is_complete);
        assert!((eval.progress - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn partial_crafting_gives_monotonic_progress() {
        let low = evaluate_tiered_group(&[1, 0, 0], &[0, 1, 0]);
        let mid = evaluate_tiered_group(&[2, 0, 0], &[0, 1, 0]);
        let full = evaluate_tiered_group(&[3, 0, 0], &[0, 1, 0]);
        assert!(low.progress < mid.progress);
        assert!(mid.progress < full.progress);
        assert!(full.is_complete);
    }
}
