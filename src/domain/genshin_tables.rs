//! Canonical Genshin Impact character leveling, ascension, and talent cost tables.
//!
//! All standard 4-star and 5-star Genshin characters share these exact material counts.

use serde::{Deserialize, Serialize};

use super::model::{CharacterTargets, TalentTarget};

/// Ordered character level & ascension milestones from Lv. 1 to Lv. 90.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AscensionStage {
    Lv1,
    Lv20,
    Lv20Asc,
    Lv40,
    Lv40Asc,
    Lv50,
    Lv50Asc,
    Lv60,
    Lv60Asc,
    Lv70,
    Lv70Asc,
    Lv80,
    Lv80Asc,
    Lv90,
}

impl AscensionStage {
    /// All 14 milestones in ascending order.
    pub const ALL: [Self; 14] = [
        Self::Lv1,
        Self::Lv20,
        Self::Lv20Asc,
        Self::Lv40,
        Self::Lv40Asc,
        Self::Lv50,
        Self::Lv50Asc,
        Self::Lv60,
        Self::Lv60Asc,
        Self::Lv70,
        Self::Lv70Asc,
        Self::Lv80,
        Self::Lv80Asc,
        Self::Lv90,
    ];

    /// Human-readable milestone label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Lv1 => "Lv. 1",
            Self::Lv20 => "Lv. 20",
            Self::Lv20Asc => "Lv. 20+ (A1)",
            Self::Lv40 => "Lv. 40",
            Self::Lv40Asc => "Lv. 40+ (A2)",
            Self::Lv50 => "Lv. 50",
            Self::Lv50Asc => "Lv. 50+ (A3)",
            Self::Lv60 => "Lv. 60",
            Self::Lv60Asc => "Lv. 60+ (A4)",
            Self::Lv70 => "Lv. 70",
            Self::Lv70Asc => "Lv. 70+ (A5)",
            Self::Lv80 => "Lv. 80",
            Self::Lv80Asc => "Lv. 80+ (A6)",
            Self::Lv90 => "Lv. 90",
        }
    }

    /// Zero-based index in `ALL`.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Lv1 => 0,
            Self::Lv20 => 1,
            Self::Lv20Asc => 2,
            Self::Lv40 => 3,
            Self::Lv40Asc => 4,
            Self::Lv50 => 5,
            Self::Lv50Asc => 6,
            Self::Lv60 => 7,
            Self::Lv60Asc => 8,
            Self::Lv70 => 9,
            Self::Lv70Asc => 10,
            Self::Lv80 => 11,
            Self::Lv80Asc => 12,
            Self::Lv90 => 13,
        }
    }
}

/// Incremental cost to advance from `AscensionStage::ALL[i]` to `ALL[i + 1]`.
struct StageStepCost {
    exp: u32,
    gems: [u32; 4],
    boss: u32,
    specialty: u32,
    common: [u32; 3],
    mora: u32,
}

const STAGE_STEPS: [StageStepCost; 13] = [
    // Lv1 -> Lv20
    StageStepCost {
        exp: 120_175,
        gems: [0, 0, 0, 0],
        boss: 0,
        specialty: 0,
        common: [0, 0, 0],
        mora: 24_200,
    },
    // Lv20 -> Lv20Asc (A1)
    StageStepCost {
        exp: 0,
        gems: [1, 0, 0, 0],
        boss: 0,
        specialty: 3,
        common: [3, 0, 0],
        mora: 20_000,
    },
    // Lv20Asc -> Lv40
    StageStepCost {
        exp: 578_325,
        gems: [0, 0, 0, 0],
        boss: 0,
        specialty: 0,
        common: [0, 0, 0],
        mora: 115_800,
    },
    // Lv40 -> Lv40Asc (A2)
    StageStepCost {
        exp: 0,
        gems: [0, 3, 0, 0],
        boss: 2,
        specialty: 10,
        common: [15, 0, 0],
        mora: 40_000,
    },
    // Lv40Asc -> Lv50
    StageStepCost {
        exp: 579_100,
        gems: [0, 0, 0, 0],
        boss: 0,
        specialty: 0,
        common: [0, 0, 0],
        mora: 116_000,
    },
    // Lv50 -> Lv50Asc (A3)
    StageStepCost {
        exp: 0,
        gems: [0, 6, 0, 0],
        boss: 4,
        specialty: 20,
        common: [0, 12, 0],
        mora: 60_000,
    },
    // Lv50Asc -> Lv60
    StageStepCost {
        exp: 854_125,
        gems: [0, 0, 0, 0],
        boss: 0,
        specialty: 0,
        common: [0, 0, 0],
        mora: 171_000,
    },
    // Lv60 -> Lv60Asc (A4)
    StageStepCost {
        exp: 0,
        gems: [0, 0, 3, 0],
        boss: 8,
        specialty: 30,
        common: [0, 18, 0],
        mora: 80_000,
    },
    // Lv60Asc -> Lv70
    StageStepCost {
        exp: 1_195_925,
        gems: [0, 0, 0, 0],
        boss: 0,
        specialty: 0,
        common: [0, 0, 0],
        mora: 239_200,
    },
    // Lv70 -> Lv70Asc (A5)
    StageStepCost {
        exp: 0,
        gems: [0, 0, 6, 0],
        boss: 12,
        specialty: 45,
        common: [0, 0, 12],
        mora: 100_000,
    },
    // Lv70Asc -> Lv80
    StageStepCost {
        exp: 1_611_875,
        gems: [0, 0, 0, 0],
        boss: 0,
        specialty: 0,
        common: [0, 0, 0],
        mora: 322_400,
    },
    // Lv80 -> Lv80Asc (A6)
    StageStepCost {
        exp: 0,
        gems: [0, 0, 0, 6],
        boss: 20,
        specialty: 60,
        common: [0, 0, 24],
        mora: 120_000,
    },
    // Lv80Asc -> Lv90
    StageStepCost {
        exp: 3_423_125,
        gems: [0, 0, 0, 0],
        boss: 0,
        specialty: 0,
        common: [0, 0, 0],
        mora: 684_800,
    },
];

/// Incremental cost to upgrade a single talent from `lvl` to `lvl + 1` (`1..=9`).
struct TalentStepCost {
    books: [u32; 3],
    common: [u32; 3],
    weekly: u32,
    crown: u32,
    mora: u32,
}

const TALENT_STEPS: [TalentStepCost; 9] = [
    // 1 -> 2
    TalentStepCost {
        books: [3, 0, 0],
        common: [6, 0, 0],
        weekly: 0,
        crown: 0,
        mora: 12_500,
    },
    // 2 -> 3
    TalentStepCost {
        books: [0, 2, 0],
        common: [0, 3, 0],
        weekly: 0,
        crown: 0,
        mora: 17_500,
    },
    // 3 -> 4
    TalentStepCost {
        books: [0, 4, 0],
        common: [0, 4, 0],
        weekly: 0,
        crown: 0,
        mora: 25_000,
    },
    // 4 -> 5
    TalentStepCost {
        books: [0, 6, 0],
        common: [0, 6, 0],
        weekly: 0,
        crown: 0,
        mora: 30_000,
    },
    // 5 -> 6
    TalentStepCost {
        books: [0, 9, 0],
        common: [0, 9, 0],
        weekly: 0,
        crown: 0,
        mora: 37_500,
    },
    // 6 -> 7
    TalentStepCost {
        books: [0, 0, 4],
        common: [0, 0, 4],
        weekly: 1,
        crown: 0,
        mora: 120_000,
    },
    // 7 -> 8
    TalentStepCost {
        books: [0, 0, 6],
        common: [0, 0, 6],
        weekly: 1,
        crown: 0,
        mora: 260_000,
    },
    // 8 -> 9
    TalentStepCost {
        books: [0, 0, 12],
        common: [0, 0, 9],
        weekly: 2,
        crown: 0,
        mora: 450_000,
    },
    // 9 -> 10
    TalentStepCost {
        books: [0, 0, 16],
        common: [0, 0, 12],
        weekly: 2,
        crown: 1,
        mora: 700_000,
    },
];

/// Aggregate resources required to reach a character's level and talent targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RequiredResources {
    /// `[Sliver, Fragment, Chunk, Gemstone]`
    pub gems: [u32; 4],
    pub world_boss: u32,
    pub local_specialty: u32,
    /// `[1★, 2★, 3★]`
    pub common_drops: [u32; 3],
    /// `[Teachings (2★), Guide (3★), Philosophies (4★)]`
    pub talent_books: [u32; 3],
    pub weekly_boss: u32,
    /// Number of Hero's Wit books (20,000 EXP each, rounded up).
    pub heros_wit: u32,
    pub crowns: u32,
    pub mora: u32,
}

/// Calculates exact required resources for the given character targets.
#[must_use]
pub fn calculate_requirements(targets: CharacterTargets) -> RequiredResources {
    let mut res = RequiredResources::default();
    let mut total_exp: u32 = 0;

    let start_idx = targets.level_current.index();
    let end_idx = targets.level_target.index();
    if start_idx < end_idx {
        for step in &STAGE_STEPS[start_idx..end_idx] {
            total_exp += step.exp;
            for (dst, src) in res.gems.iter_mut().zip(step.gems) {
                *dst += src;
            }
            res.world_boss += step.boss;
            res.local_specialty += step.specialty;
            for (dst, src) in res.common_drops.iter_mut().zip(step.common) {
                *dst += src;
            }
            res.mora += step.mora;
        }
    }

    res.heros_wit = total_exp.div_ceil(20_000);

    for talent in [targets.normal, targets.skill, targets.burst] {
        accumulate_talent(talent, &mut res);
    }

    res
}

fn accumulate_talent(talent: TalentTarget, res: &mut RequiredResources) {
    let current = talent.current.clamp(1, 10) as usize;
    let target = talent.target.clamp(1, 10) as usize;
    if current >= target {
        return;
    }
    for step in &TALENT_STEPS[(current - 1)..(target - 1)] {
        for (dst, src) in res.talent_books.iter_mut().zip(step.books) {
            *dst += src;
        }
        for (dst, src) in res.common_drops.iter_mut().zip(step.common) {
            *dst += src;
        }
        res.weekly_boss += step.weekly;
        res.crowns += step.crown;
        res.mora += step.mora;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lv1_to_lv90_triple_crown_matches_canonical_totals() {
        let targets = CharacterTargets {
            level_current: AscensionStage::Lv1,
            level_target: AscensionStage::Lv90,
            normal: TalentTarget::new(1, 10),
            skill: TalentTarget::new(1, 10),
            burst: TalentTarget::new(1, 10),
        };

        let req = calculate_requirements(targets);
        assert_eq!(req.gems, [1, 9, 9, 6]);
        assert_eq!(req.world_boss, 46);
        assert_eq!(req.local_specialty, 168);
        assert_eq!(req.common_drops, [36, 96, 129]);
        assert_eq!(req.talent_books, [9, 63, 114]);
        assert_eq!(req.weekly_boss, 18);
        assert_eq!(req.heros_wit, 419);
        assert_eq!(req.crowns, 3);
        assert_eq!(req.mora, 7_050_900);
    }

    #[test]
    fn lv1_to_lv90_no_talents_matches_canonical_totals() {
        let targets = CharacterTargets {
            level_current: AscensionStage::Lv1,
            level_target: AscensionStage::Lv90,
            normal: TalentTarget::new(1, 1),
            skill: TalentTarget::new(1, 1),
            burst: TalentTarget::new(1, 1),
        };

        let req = calculate_requirements(targets);
        assert_eq!(req.gems, [1, 9, 9, 6]);
        assert_eq!(req.world_boss, 46);
        assert_eq!(req.local_specialty, 168);
        assert_eq!(req.common_drops, [18, 30, 36]);
        assert_eq!(req.talent_books, [0, 0, 0]);
        assert_eq!(req.weekly_boss, 0);
        assert_eq!(req.heros_wit, 419);
        assert_eq!(req.crowns, 0);
        assert_eq!(req.mora, 2_093_400);
    }

    #[test]
    fn current_at_or_above_target_yields_zero() {
        let targets = CharacterTargets {
            level_current: AscensionStage::Lv90,
            level_target: AscensionStage::Lv80,
            normal: TalentTarget::new(8, 8),
            skill: TalentTarget::new(10, 6),
            burst: TalentTarget::new(9, 9),
        };

        let req = calculate_requirements(targets);
        assert_eq!(req, RequiredResources::default());
    }
}
