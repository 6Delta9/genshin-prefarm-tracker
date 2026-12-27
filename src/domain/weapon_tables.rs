//! Canonical Genshin Impact weapon leveling and ascension cost tables (3★, 4★, 5★).

use serde::{Deserialize, Serialize};

use super::genshin_tables::AscensionStage;
use super::model::StarRarity;

/// Ordered weapon level & ascension milestones (`Lv1..=Lv90`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponTargets {
    pub level_current: AscensionStage,
    pub level_target: AscensionStage,
}

impl Default for WeaponTargets {
    fn default() -> Self {
        Self {
            level_current: AscensionStage::Lv1,
            level_target: AscensionStage::Lv90,
        }
    }
}

/// Aggregate resources required to reach a weapon's level & ascension targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RequiredWeaponResources {
    /// `[2★, 3★, 4★, 5★]` domain material counts.
    pub domain_mats: [u32; 4],
    /// `[2★, 3★, 4★]` elite enemy drop counts.
    pub elite_drops: [u32; 3],
    /// `[1★, 2★, 3★]` common enemy drop counts.
    pub common_drops: [u32; 3],
    /// Raw weapon EXP needed across selected level steps.
    pub exp: u32,
    /// Mystic Enhancement Ores (10,000 EXP each, rounded up).
    pub mystic_ores: u32,
    /// Total Mora (`ascension Mora + exp / 10`).
    pub mora: u32,
}

struct WeaponStepCost {
    exp: u32,
    domain: [u32; 4],
    elite: [u32; 3],
    common: [u32; 3],
    asc_mora: u32,
}

const FIVE_STAR_STEPS: [WeaponStepCost; 13] = [
    // Lv1 -> Lv20
    WeaponStepCost {
        exp: 121_550,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A1
    WeaponStepCost {
        exp: 0,
        domain: [5, 0, 0, 0],
        elite: [5, 0, 0],
        common: [3, 0, 0],
        asc_mora: 10_000,
    },
    // Lv20Asc -> Lv40
    WeaponStepCost {
        exp: 622_800,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A2
    WeaponStepCost {
        exp: 0,
        domain: [0, 5, 0, 0],
        elite: [18, 0, 0],
        common: [12, 0, 0],
        asc_mora: 20_000,
    },
    // Lv40Asc -> Lv50
    WeaponStepCost {
        exp: 628_150,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A3
    WeaponStepCost {
        exp: 0,
        domain: [0, 9, 0, 0],
        elite: [0, 9, 0],
        common: [0, 9, 0],
        asc_mora: 30_000,
    },
    // Lv50Asc -> Lv60
    WeaponStepCost {
        exp: 927_675,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A4
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 5, 0],
        elite: [0, 18, 0],
        common: [0, 14, 0],
        asc_mora: 45_000,
    },
    // Lv60Asc -> Lv70
    WeaponStepCost {
        exp: 1_299_125,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A5
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 9, 0],
        elite: [0, 0, 14],
        common: [0, 0, 9],
        asc_mora: 55_000,
    },
    // Lv70Asc -> Lv80
    WeaponStepCost {
        exp: 1_750_375,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A6
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 0, 6],
        elite: [0, 0, 27],
        common: [0, 0, 18],
        asc_mora: 65_000,
    },
    // Lv80Asc -> Lv90
    WeaponStepCost {
        exp: 3_714_775,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
];

const FOUR_STAR_STEPS: [WeaponStepCost; 13] = [
    // Lv1 -> Lv20
    WeaponStepCost {
        exp: 81_000,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A1
    WeaponStepCost {
        exp: 0,
        domain: [3, 0, 0, 0],
        elite: [3, 0, 0],
        common: [2, 0, 0],
        asc_mora: 5_000,
    },
    // Lv20Asc -> Lv40
    WeaponStepCost {
        exp: 415_125,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A2
    WeaponStepCost {
        exp: 0,
        domain: [0, 3, 0, 0],
        elite: [12, 0, 0],
        common: [8, 0, 0],
        asc_mora: 15_000,
    },
    // Lv40Asc -> Lv50
    WeaponStepCost {
        exp: 418_725,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A3
    WeaponStepCost {
        exp: 0,
        domain: [0, 6, 0, 0],
        elite: [0, 6, 0],
        common: [0, 6, 0],
        asc_mora: 20_000,
    },
    // Lv50Asc -> Lv60
    WeaponStepCost {
        exp: 618_400,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A4
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 3, 0],
        elite: [0, 12, 0],
        common: [0, 9, 0],
        asc_mora: 30_000,
    },
    // Lv60Asc -> Lv70
    WeaponStepCost {
        exp: 866_050,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A5
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 6, 0],
        elite: [0, 0, 9],
        common: [0, 0, 6],
        asc_mora: 35_000,
    },
    // Lv70Asc -> Lv80
    WeaponStepCost {
        exp: 1_166_875,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A6
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 0, 4],
        elite: [0, 0, 18],
        common: [0, 0, 12],
        asc_mora: 45_000,
    },
    // Lv80Asc -> Lv90
    WeaponStepCost {
        exp: 2_476_475,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
];

const THREE_STAR_STEPS: [WeaponStepCost; 13] = [
    // Lv1 -> Lv20
    WeaponStepCost {
        exp: 53_475,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A1
    WeaponStepCost {
        exp: 0,
        domain: [2, 0, 0, 0],
        elite: [2, 0, 0],
        common: [1, 0, 0],
        asc_mora: 5_000,
    },
    // Lv20Asc -> Lv40
    WeaponStepCost {
        exp: 274_000,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A2
    WeaponStepCost {
        exp: 0,
        domain: [0, 2, 0, 0],
        elite: [8, 0, 0],
        common: [5, 0, 0],
        asc_mora: 10_000,
    },
    // Lv40Asc -> Lv50
    WeaponStepCost {
        exp: 276_350,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A3
    WeaponStepCost {
        exp: 0,
        domain: [0, 4, 0, 0],
        elite: [0, 4, 0],
        common: [0, 4, 0],
        asc_mora: 15_000,
    },
    // Lv50Asc -> Lv60
    WeaponStepCost {
        exp: 408_150,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A4
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 2, 0],
        elite: [0, 8, 0],
        common: [0, 6, 0],
        asc_mora: 20_000,
    },
    // Lv60Asc -> Lv70
    WeaponStepCost {
        exp: 571_625,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A5
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 4, 0],
        elite: [0, 0, 6],
        common: [0, 0, 4],
        asc_mora: 25_000,
    },
    // Lv70Asc -> Lv80
    WeaponStepCost {
        exp: 770_125,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
    // A6
    WeaponStepCost {
        exp: 0,
        domain: [0, 0, 0, 3],
        elite: [0, 0, 12],
        common: [0, 0, 8],
        asc_mora: 30_000,
    },
    // Lv80Asc -> Lv90
    WeaponStepCost {
        exp: 1_634_475,
        domain: [0, 0, 0, 0],
        elite: [0, 0, 0],
        common: [0, 0, 0],
        asc_mora: 0,
    },
];

/// Calculates exact required resources for the given weapon rarity and targets.
#[must_use]
pub fn calculate_weapon_requirements(
    rarity: StarRarity,
    targets: WeaponTargets,
) -> RequiredWeaponResources {
    let start_idx = targets.level_current.index();
    let end_idx = targets.level_target.index();
    if start_idx >= end_idx {
        return RequiredWeaponResources::default();
    }

    let steps = match rarity {
        StarRarity::Five => &FIVE_STAR_STEPS,
        StarRarity::Four => &FOUR_STAR_STEPS,
        StarRarity::Three | StarRarity::Two | StarRarity::One => &THREE_STAR_STEPS,
    };

    let mut res = RequiredWeaponResources::default();
    let mut asc_mora = 0_u32;

    for step in &steps[start_idx..end_idx] {
        res.exp += step.exp;
        for (dst, src) in res.domain_mats.iter_mut().zip(step.domain) {
            *dst += src;
        }
        for (dst, src) in res.elite_drops.iter_mut().zip(step.elite) {
            *dst += src;
        }
        for (dst, src) in res.common_drops.iter_mut().zip(step.common) {
            *dst += src;
        }
        asc_mora += step.asc_mora;
    }

    res.mystic_ores = res.exp.div_ceil(10_000);
    res.mora = asc_mora + (res.exp / 10);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_star_lv1_to_lv90_matches_canonical_totals() {
        let req = calculate_weapon_requirements(StarRarity::Five, WeaponTargets::default());
        assert_eq!(req.domain_mats, [5, 14, 14, 6]);
        assert_eq!(req.elite_drops, [23, 27, 41]);
        assert_eq!(req.common_drops, [15, 23, 27]);
        assert_eq!(req.exp, 9_064_450);
        assert_eq!(req.mystic_ores, 907);
        assert_eq!(req.mora, 1_131_445);
    }

    #[test]
    fn four_star_lv1_to_lv90_matches_canonical_totals() {
        let req = calculate_weapon_requirements(StarRarity::Four, WeaponTargets::default());
        assert_eq!(req.domain_mats, [3, 9, 9, 4]);
        assert_eq!(req.elite_drops, [15, 18, 27]);
        assert_eq!(req.common_drops, [10, 15, 18]);
        assert_eq!(req.exp, 6_042_650);
        assert_eq!(req.mystic_ores, 605);
        assert_eq!(req.mora, 754_265);
    }

    #[test]
    fn three_star_lv1_to_lv90_matches_canonical_totals() {
        let req = calculate_weapon_requirements(StarRarity::Three, WeaponTargets::default());
        assert_eq!(req.domain_mats, [2, 6, 6, 3]);
        assert_eq!(req.elite_drops, [10, 12, 18]);
        assert_eq!(req.common_drops, [6, 10, 12]);
        assert_eq!(req.exp, 3_988_200);
        assert_eq!(req.mystic_ores, 399);
        assert_eq!(req.mora, 503_820);
    }

    #[test]
    fn partial_range_and_inverted_targets_work() {
        let partial = calculate_weapon_requirements(
            StarRarity::Five,
            WeaponTargets {
                level_current: AscensionStage::Lv60,
                level_target: AscensionStage::Lv80Asc,
            },
        );
        // Steps covered: A4, Lv60Asc->70, A5, Lv70Asc->80, A6
        assert_eq!(partial.domain_mats, [0, 0, 14, 6]);
        assert_eq!(partial.elite_drops, [0, 18, 41]);
        assert_eq!(partial.common_drops, [0, 14, 27]);
        assert_eq!(partial.exp, 1_299_125 + 1_750_375);
        assert_eq!(partial.mystic_ores, partial.exp.div_ceil(10_000));
        assert_eq!(partial.mora, 45_000 + 55_000 + 65_000 + (partial.exp / 10));

        let empty = calculate_weapon_requirements(
            StarRarity::Four,
            WeaponTargets {
                level_current: AscensionStage::Lv90,
                level_target: AscensionStage::Lv70,
            },
        );
        assert_eq!(empty, RequiredWeaponResources::default());

        let same = calculate_weapon_requirements(
            StarRarity::Three,
            WeaponTargets {
                level_current: AscensionStage::Lv80,
                level_target: AscensionStage::Lv80,
            },
        );
        assert_eq!(same, RequiredWeaponResources::default());
    }
}
