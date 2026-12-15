//! Core character tracker state, material groups, and progress summaries.

use serde::{Deserialize, Serialize};

use super::crafting::{GroupEvaluation, evaluate_tiered_group};
use super::genshin_tables::{AscensionStage, RequiredResources, calculate_requirements};

/// Genshin Impact element (plus `Unknown` for unannounced/placeholder characters).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Element {
    #[default]
    Unknown,
    Pyro,
    Hydro,
    Anemo,
    Electro,
    Dendro,
    Cryo,
    Geo,
}

impl Element {
    /// All elements in display order.
    pub const ALL: [Self; 8] = [
        Self::Unknown,
        Self::Pyro,
        Self::Hydro,
        Self::Anemo,
        Self::Electro,
        Self::Dendro,
        Self::Cryo,
        Self::Geo,
    ];

    /// Display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown / TBD",
            Self::Pyro => "Pyro",
            Self::Hydro => "Hydro",
            Self::Anemo => "Anemo",
            Self::Electro => "Electro",
            Self::Dendro => "Dendro",
            Self::Cryo => "Cryo",
            Self::Geo => "Geo",
        }
    }

    /// Canonical elemental gemstone family name.
    #[must_use]
    pub const fn gem_family_name(self) -> &'static str {
        match self {
            Self::Unknown => "Elemental Gems",
            Self::Pyro => "Agnidus Agate",
            Self::Hydro => "Varunada Lazurite",
            Self::Anemo => "Vayuda Turquoise",
            Self::Electro => "Vajrada Amethyst",
            Self::Dendro => "Nagadus Emerald",
            Self::Cryo => "Shivada Jade",
            Self::Geo => "Prithiva Topaz",
        }
    }
}

/// Genshin material rarity tier (`1★` to `5★`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StarRarity {
    One,
    Two,
    Three,
    Four,
    Five,
}

/// Canonical resource categories shared by every Genshin Impact character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialGroupId {
    ElementalGems,
    WorldBoss,
    LocalSpecialty,
    CommonDrops,
    TalentBooks,
    WeeklyBoss,
    HerosWit,
    CrownOfInsight,
    Mora,
}

impl MaterialGroupId {
    /// Returns `true` for universal/fixed materials whose icons and names cannot be customized.
    #[must_use]
    pub const fn is_fixed(self) -> bool {
        matches!(
            self,
            Self::ElementalGems | Self::HerosWit | Self::CrownOfInsight | Self::Mora
        )
    }

    /// Returns the fixed display name for fixed material groups, or `None` for customizable groups.
    #[must_use]
    pub const fn fixed_display_name(self, element: Element) -> Option<&'static str> {
        match self {
            Self::ElementalGems => Some(element.gem_family_name()),
            Self::HerosWit => Some("Hero's Wit"),
            Self::CrownOfInsight => Some("Crown of Insight"),
            Self::Mora => Some("Mora"),
            Self::WorldBoss
            | Self::LocalSpecialty
            | Self::CommonDrops
            | Self::TalentBooks
            | Self::WeeklyBoss => None,
        }
    }
}

/// Current and target level for a single talent (`1..=10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TalentTarget {
    pub current: u8,
    pub target: u8,
}

impl TalentTarget {
    /// Creates a clamped talent target (`1 <= current <= target <= 10`).
    #[must_use]
    pub fn new(current: u8, target: u8) -> Self {
        let c = current.clamp(1, 10);
        let t = target.clamp(c, 10);
        Self {
            current: c,
            target: t,
        }
    }

    /// Sets current talent level and ensures `target >= current`.
    pub fn set_current(&mut self, current: u8) {
        self.current = current.clamp(1, 10);
        if self.target < self.current {
            self.target = self.current;
        }
    }

    /// Sets target talent level and ensures `target >= current`.
    pub fn set_target(&mut self, target: u8) {
        self.target = target.clamp(self.current, 10);
    }
}

/// Character level & talent progression targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterTargets {
    pub level_current: AscensionStage,
    pub level_target: AscensionStage,
    pub normal: TalentTarget,
    pub skill: TalentTarget,
    pub burst: TalentTarget,
}

impl Default for CharacterTargets {
    fn default() -> Self {
        Self {
            level_current: AscensionStage::Lv1,
            level_target: AscensionStage::Lv90,
            normal: TalentTarget::new(1, 9),
            skill: TalentTarget::new(1, 9),
            burst: TalentTarget::new(1, 9),
        }
    }
}

/// One concrete inventory slot inside a material group (e.g., Fragment, Boss Drop, Mora).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialSlot {
    pub label: String,
    pub rarity: StarRarity,
    pub owned: u32,
    /// Relative filename inside the app's local `images/` directory.
    pub image_file: Option<String>,
}

/// A canonical Genshin material category (either tiered or single-slot).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialGroup {
    pub id: MaterialGroupId,
    pub custom_name: String,
    /// Marks unreleased / unknown / TBD materials that cannot be farmed yet.
    pub hidden: bool,
    pub slots: Vec<MaterialSlot>,
}

impl MaterialGroup {
    /// Builds the 9 canonical material groups with sensible defaults.
    #[must_use]
    pub fn default_groups() -> Vec<Self> {
        vec![
            Self {
                id: MaterialGroupId::ElementalGems,
                custom_name: "Elemental Gems".to_owned(),
                hidden: false,
                slots: vec![
                    slot("Sliver", StarRarity::Two),
                    slot("Fragment", StarRarity::Three),
                    slot("Chunk", StarRarity::Four),
                    slot("Gemstone", StarRarity::Five),
                ],
            },
            Self {
                id: MaterialGroupId::WorldBoss,
                custom_name: "World Boss Material".to_owned(),
                hidden: false,
                slots: vec![slot("Boss Drop", StarRarity::Four)],
            },
            Self {
                id: MaterialGroupId::LocalSpecialty,
                custom_name: "Local Specialty".to_owned(),
                hidden: false,
                slots: vec![slot("Specialty", StarRarity::One)],
            },
            Self {
                id: MaterialGroupId::CommonDrops,
                custom_name: "Common Enemy Drops".to_owned(),
                hidden: false,
                slots: vec![
                    slot("1★ Drop", StarRarity::One),
                    slot("2★ Drop", StarRarity::Two),
                    slot("3★ Drop", StarRarity::Three),
                ],
            },
            Self {
                id: MaterialGroupId::TalentBooks,
                custom_name: "Talent Books".to_owned(),
                hidden: false,
                slots: vec![
                    slot("Teachings", StarRarity::Two),
                    slot("Guide", StarRarity::Three),
                    slot("Philosophies", StarRarity::Four),
                ],
            },
            Self {
                id: MaterialGroupId::WeeklyBoss,
                custom_name: "Weekly Boss Material".to_owned(),
                hidden: false,
                slots: vec![slot("Weekly Drop", StarRarity::Five)],
            },
            Self {
                id: MaterialGroupId::HerosWit,
                custom_name: "Hero's Wit".to_owned(),
                hidden: false,
                slots: vec![slot("Hero's Wit (20k EXP)", StarRarity::Four)],
            },
            Self {
                id: MaterialGroupId::CrownOfInsight,
                custom_name: "Crown of Insight".to_owned(),
                hidden: false,
                slots: vec![slot("Crown", StarRarity::Five)],
            },
            Self {
                id: MaterialGroupId::Mora,
                custom_name: "Mora".to_owned(),
                hidden: false,
                slots: vec![slot("Mora", StarRarity::Three)],
            },
        ]
    }

    /// Evaluates this group against the required tier counts.
    #[must_use]
    pub fn evaluate(&self, needed: &[u32]) -> GroupEvaluation {
        let owned: Vec<u32> = self.slots.iter().map(|s| s.owned).collect();
        evaluate_tiered_group(&owned, needed)
    }
}

fn slot(label: &str, rarity: StarRarity) -> MaterialSlot {
    MaterialSlot {
        label: label.to_owned(),
        rarity,
        owned: 0,
        image_file: None,
    }
}

/// Overall completion summary for a character plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgressSummary {
    /// Average progress across visible (non-hidden) active groups (`0.0..=1.0`).
    pub farmable_progress: f32,
    /// Average progress across all active groups (hidden groups count as `0.0`).
    pub total_progress: f32,
    pub farmable_done_groups: usize,
    pub farmable_total_groups: usize,
    pub hidden_group_count: usize,
}

/// A single tracked character and its resource inventory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterPlan {
    pub id: u64,
    pub name: String,
    pub element: Element,
    pub is_five_star: bool,
    pub portrait_file: Option<String>,
    pub notes: String,
    pub targets: CharacterTargets,
    pub groups: Vec<MaterialGroup>,
}

impl CharacterPlan {
    /// Creates a new character plan with standard Genshin material groups and zeroed counts.
    #[must_use]
    pub fn new(id: u64, name: String, element: Element, is_five_star: bool) -> Self {
        Self {
            id,
            name,
            element,
            is_five_star,
            portrait_file: None,
            notes: String::new(),
            targets: CharacterTargets::default(),
            groups: MaterialGroup::default_groups(),
        }
    }

    /// Computes exact canonical resource requirements for current targets.
    #[must_use]
    pub fn requirements(&self) -> RequiredResources {
        calculate_requirements(self.targets)
    }

    /// Returns the required tier counts for the specified material group.
    #[must_use]
    pub fn needed_for_group(req: &RequiredResources, id: MaterialGroupId) -> Vec<u32> {
        match id {
            MaterialGroupId::ElementalGems => req.gems.to_vec(),
            MaterialGroupId::WorldBoss => vec![req.world_boss],
            MaterialGroupId::LocalSpecialty => vec![req.local_specialty],
            MaterialGroupId::CommonDrops => req.common_drops.to_vec(),
            MaterialGroupId::TalentBooks => req.talent_books.to_vec(),
            MaterialGroupId::WeeklyBoss => vec![req.weekly_boss],
            MaterialGroupId::HerosWit => vec![req.heros_wit],
            MaterialGroupId::CrownOfInsight => vec![req.crowns],
            MaterialGroupId::Mora => vec![req.mora],
        }
    }

    /// Summarizes farmable and overall completion across all non-zero groups.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "group count <= 9, exact in f32")]
    pub fn progress_summary(&self) -> ProgressSummary {
        let req = self.requirements();
        let mut farmable_sum = 0.0_f32;
        let mut total_sum = 0.0_f32;
        let mut farmable_done = 0_usize;
        let mut farmable_total = 0_usize;
        let mut active_total = 0_usize;
        let mut hidden_count = 0_usize;

        for group in &self.groups {
            let needed = Self::needed_for_group(&req, group.id);
            if needed.iter().all(|&n| n == 0) {
                continue;
            }
            active_total += 1;
            if group.hidden {
                hidden_count += 1;
                continue;
            }

            let eval = group.evaluate(&needed);
            farmable_total += 1;
            farmable_sum += eval.progress;
            total_sum += eval.progress;
            if eval.is_complete {
                farmable_done += 1;
            }
        }

        let farmable_progress = if farmable_total == 0 {
            if active_total == 0 { 1.0 } else { 0.0 }
        } else {
            farmable_sum / farmable_total as f32
        };

        let total_progress = if active_total == 0 {
            1.0
        } else {
            total_sum / active_total as f32
        };

        ProgressSummary {
            farmable_progress,
            total_progress,
            farmable_done_groups: farmable_done,
            farmable_total_groups: farmable_total,
            hidden_group_count: hidden_count,
        }
    }
}

/// Persisted root application state. Starts completely empty by design.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackerState {
    pub version: u32,
    pub next_id: u64,
    pub selected_id: Option<u64>,
    pub characters: Vec<CharacterPlan>,
}

impl Default for TrackerState {
    fn default() -> Self {
        Self {
            version: 1,
            next_id: 1,
            selected_id: None,
            characters: Vec::new(),
        }
    }
}

impl TrackerState {
    /// Adds a new character, selects it, and returns its assigned ID.
    pub fn add_character(&mut self, name: String, element: Element, is_five_star: bool) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.characters
            .push(CharacterPlan::new(id, name, element, is_five_star));
        self.selected_id = Some(id);
        id
    }

    /// Removes a character by ID and updates `selected_id` if needed.
    pub fn remove_character(&mut self, id: u64) -> Option<CharacterPlan> {
        let pos = self.characters.iter().position(|c| c.id == id)?;
        let removed = self.characters.remove(pos);
        if self.selected_id == Some(id) {
            self.selected_id = self
                .characters
                .get(pos)
                .or_else(|| self.characters.last())
                .map(|c| c.id);
        }
        Some(removed)
    }

    /// Returns the currently selected character, if any.
    #[must_use]
    pub fn selected_character(&self) -> Option<&CharacterPlan> {
        let id = self.selected_id?;
        self.characters.iter().find(|c| c.id == id)
    }

    /// Returns a mutable reference to the currently selected character, if any.
    pub fn selected_character_mut(&mut self) -> Option<&mut CharacterPlan> {
        let id = self.selected_id?;
        self.characters.iter_mut().find(|c| c.id == id)
    }
}

/// Formats a `u32` with thousands separators (e.g., `7_050_900` -> `"7,050,900"`).
#[must_use]
pub fn format_number(n: u32) -> String {
    let s = n.to_string();
    let len = s.len();
    if len <= 3 {
        return s;
    }
    let mut out = String::with_capacity(len + len / 3);
    for (idx, ch) in s.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_state_starts_empty_and_manages_selection() {
        let mut state = TrackerState::default();
        assert_eq!(state.characters.len(), 0);
        assert_eq!(state.selected_id, None);

        let id1 = state.add_character("New Cryo".to_owned(), Element::Cryo, true);
        let id2 = state.add_character("Pyro Unit".to_owned(), Element::Pyro, false);
        assert_eq!(state.selected_id, Some(id2));

        let removed = state.remove_character(id2);
        assert!(removed.is_some());
        assert_eq!(state.selected_id, Some(id1));
    }

    #[test]
    fn hidden_groups_excluded_from_farmable_progress() {
        let mut plan = CharacterPlan::new(1, "Unreleased".to_owned(), Element::Unknown, true);
        plan.targets.normal = TalentTarget::new(1, 1);
        plan.targets.skill = TalentTarget::new(1, 1);
        plan.targets.burst = TalentTarget::new(1, 1);

        // Hide WorldBoss and LocalSpecialty, satisfy everything else.
        let req = plan.requirements();
        for group in &mut plan.groups {
            if matches!(
                group.id,
                MaterialGroupId::WorldBoss | MaterialGroupId::LocalSpecialty
            ) {
                group.hidden = true;
            } else {
                let needed = CharacterPlan::needed_for_group(&req, group.id);
                for (slot, need) in group.slots.iter_mut().zip(needed) {
                    slot.owned = need;
                }
            }
        }

        let summary = plan.progress_summary();
        assert_eq!(summary.hidden_group_count, 2);
        assert!((summary.farmable_progress - 1.0).abs() < f32::EPSILON);
        assert!(summary.total_progress < 1.0);
    }

    #[test]
    fn format_number_inserts_commas() {
        assert_eq!(format_number(0), "0");
        assert_eq!(format_number(999), "999");
        assert_eq!(format_number(1_000), "1,000");
        assert_eq!(format_number(7_050_900), "7,050,900");
    }

    #[test]
    fn element_gem_family_names_match_canonical_names() {
        let expected = [
            (Element::Unknown, "Elemental Gems"),
            (Element::Pyro, "Agnidus Agate"),
            (Element::Hydro, "Varunada Lazurite"),
            (Element::Anemo, "Vayuda Turquoise"),
            (Element::Electro, "Vajrada Amethyst"),
            (Element::Dendro, "Nagadus Emerald"),
            (Element::Cryo, "Shivada Jade"),
            (Element::Geo, "Prithiva Topaz"),
        ];
        assert_eq!(expected.len(), Element::ALL.len());
        for (element, name) in expected {
            assert_eq!(element.gem_family_name(), name);
        }
    }

    #[test]
    fn fixed_vs_customizable_material_groups() {
        let fixed = [
            MaterialGroupId::ElementalGems,
            MaterialGroupId::HerosWit,
            MaterialGroupId::CrownOfInsight,
            MaterialGroupId::Mora,
        ];
        for id in fixed {
            assert!(id.is_fixed());
        }

        let customizable = [
            MaterialGroupId::WorldBoss,
            MaterialGroupId::LocalSpecialty,
            MaterialGroupId::CommonDrops,
            MaterialGroupId::TalentBooks,
            MaterialGroupId::WeeklyBoss,
        ];
        for id in customizable {
            assert!(!id.is_fixed());
            assert_eq!(id.fixed_display_name(Element::Pyro), None);
            assert_eq!(id.fixed_display_name(Element::Unknown), None);
        }

        assert_eq!(
            MaterialGroupId::ElementalGems.fixed_display_name(Element::Cryo),
            Some("Shivada Jade")
        );
        assert_eq!(
            MaterialGroupId::ElementalGems.fixed_display_name(Element::Unknown),
            Some("Elemental Gems")
        );
        assert_eq!(
            MaterialGroupId::HerosWit.fixed_display_name(Element::Geo),
            Some("Hero's Wit")
        );
        assert_eq!(
            MaterialGroupId::CrownOfInsight.fixed_display_name(Element::Hydro),
            Some("Crown of Insight")
        );
        assert_eq!(
            MaterialGroupId::Mora.fixed_display_name(Element::Anemo),
            Some("Mora")
        );
    }
}
