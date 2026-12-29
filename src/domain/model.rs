//! Core character tracker state, material groups, and progress summaries.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Deserializer, Serialize};

use super::catalog::{CatalogCharacter, CatalogWeapon, WeaponType};
use super::crafting::{GroupEvaluation, evaluate_tiered_group};
use super::genshin_tables::{AscensionStage, RequiredResources, calculate_requirements};
use super::weapon_tables::{RequiredWeaponResources, WeaponTargets, calculate_weapon_requirements};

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

/// Canonical resource categories shared by characters and weapons.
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
    WeaponDomain,
    WeaponEliteDrops,
    WeaponCommonDrops,
    MysticEnhancementOre,
}

impl MaterialGroupId {
    /// Returns `true` for universal/fixed materials whose icons and names cannot be customized.
    #[must_use]
    pub const fn is_fixed(self) -> bool {
        matches!(
            self,
            Self::ElementalGems
                | Self::HerosWit
                | Self::CrownOfInsight
                | Self::Mora
                | Self::MysticEnhancementOre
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
            Self::MysticEnhancementOre => Some("Mystic Enhancement Ore"),
            Self::WorldBoss
            | Self::LocalSpecialty
            | Self::CommonDrops
            | Self::TalentBooks
            | Self::WeeklyBoss
            | Self::WeaponDomain
            | Self::WeaponEliteDrops
            | Self::WeaponCommonDrops => None,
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
    /// Bundled catalog asset pack key (e.g. `"mat:113023"`).
    #[serde(default)]
    pub catalog_icon_key: Option<String>,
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
        catalog_icon_key: None,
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

/// Optional per-character portrait offset and zoom framing adjustment.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtworkFraming {
    pub offset_x: f32,
    pub offset_y: f32,
    pub scale: f32,
}

impl ArtworkFraming {
    /// Minimum normalized horizontal/vertical framing offset.
    pub const MIN_OFFSET: f32 = -0.35;
    /// Maximum normalized horizontal/vertical framing offset.
    pub const MAX_OFFSET: f32 = 0.35;
    /// Minimum allowed framing zoom scale.
    pub const MIN_SCALE: f32 = 0.80;
    /// Maximum allowed framing zoom scale.
    pub const MAX_SCALE: f32 = 1.45;

    /// Clamps offsets and scale to valid ranges, replacing `NaN` values with defaults.
    #[must_use]
    pub fn clamped(self) -> Self {
        let offset_x = if self.offset_x.is_nan() {
            0.0
        } else {
            self.offset_x
        }
        .clamp(Self::MIN_OFFSET, Self::MAX_OFFSET);
        let offset_y = if self.offset_y.is_nan() {
            0.0
        } else {
            self.offset_y
        }
        .clamp(Self::MIN_OFFSET, Self::MAX_OFFSET);
        let scale = if self.scale.is_nan() { 1.0 } else { self.scale }
            .clamp(Self::MIN_SCALE, Self::MAX_SCALE);
        Self {
            offset_x,
            offset_y,
            scale,
        }
    }
}

impl Default for ArtworkFraming {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
        }
    }
}

/// A single tracked character and its resource inventory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterPlan {
    pub id: u64,
    pub name: String,
    pub element: Element,
    pub is_five_star: bool,
    pub portrait_file: Option<String>,
    pub notes: String,
    pub targets: CharacterTargets,
    pub groups: Vec<MaterialGroup>,
    /// Optional stable ID linking back to [`crate::domain::catalog::GameCatalog`].
    #[serde(default)]
    pub catalog_id: Option<String>,
    /// Bundled catalog portrait key (e.g. `"char:10000002"`).
    #[serde(default)]
    pub catalog_poster_key: Option<String>,
    /// Character's weapon category.
    #[serde(default)]
    pub weapon_type: WeaponType,
    /// Optional assigned weapon ID from [`crate::domain::catalog::GameCatalog`].
    #[serde(default)]
    pub assigned_weapon_id: Option<String>,
    /// Marks a character as completed/built so they are excluded from active farmable totals.
    #[serde(default)]
    pub is_built: bool,
    /// Optional per-character portrait framing override (defaults to catalog auto-framing).
    #[serde(default)]
    pub art_framing: Option<ArtworkFraming>,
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
            catalog_id: None,
            catalog_poster_key: None,
            weapon_type: WeaponType::Unknown,
            assigned_weapon_id: None,
            is_built: false,
            art_framing: None,
        }
    }

    /// Returns the effective clamped portrait framing (user override, catalog default, or neutral).
    #[must_use]
    pub fn effective_framing(&self, catalog: &super::catalog::GameCatalog) -> ArtworkFraming {
        if let Some(framing) = self.art_framing {
            return framing.clamped();
        }
        if let Some(ref cid) = self.catalog_id
            && let Some(entry) = catalog.find_character(cid)
        {
            return entry.default_framing();
        }
        ArtworkFraming::default()
    }

    /// Creates a new character plan pre-populated from a bundled [`CatalogCharacter`].
    ///
    /// Leaves `assigned_weapon_id` as `None` and keeps fixed universal material groups unchanged.
    #[must_use]
    pub fn from_catalog(id: u64, entry: &CatalogCharacter) -> Self {
        let mut plan = Self::new(id, entry.name.clone(), entry.element, entry.is_five_star);
        plan.catalog_id = Some(entry.id.clone());
        plan.catalog_poster_key = Some(entry.poster_key.clone());
        plan.weapon_type = entry.weapon_type;
        plan.assigned_weapon_id = None;

        for group in &mut plan.groups {
            match group.id {
                MaterialGroupId::ElementalGems
                | MaterialGroupId::HerosWit
                | MaterialGroupId::CrownOfInsight
                | MaterialGroupId::Mora
                | MaterialGroupId::WeaponDomain
                | MaterialGroupId::WeaponEliteDrops
                | MaterialGroupId::WeaponCommonDrops
                | MaterialGroupId::MysticEnhancementOre => {}
                MaterialGroupId::WorldBoss => {
                    if let Some(ref mat) = entry.world_boss {
                        group.custom_name.clone_from(&mat.name);
                        if let Some(first) = group.slots.first_mut() {
                            first.label.clone_from(&mat.name);
                            first.rarity = mat.rarity;
                            first.catalog_icon_key = Some(mat.icon_key.clone());
                        }
                    }
                }
                MaterialGroupId::LocalSpecialty => {
                    if let Some(ref mat) = entry.local_specialty {
                        group.custom_name.clone_from(&mat.name);
                        if let Some(first) = group.slots.first_mut() {
                            first.label.clone_from(&mat.name);
                            first.rarity = mat.rarity;
                            first.catalog_icon_key = Some(mat.icon_key.clone());
                        }
                    }
                }
                MaterialGroupId::CommonDrops => {
                    if !entry.common_group_name.is_empty() {
                        group.custom_name.clone_from(&entry.common_group_name);
                    }
                    for (slot, mat) in group.slots.iter_mut().zip(&entry.common_drops) {
                        slot.label.clone_from(&mat.name);
                        slot.rarity = mat.rarity;
                        slot.catalog_icon_key = Some(mat.icon_key.clone());
                    }
                }
                MaterialGroupId::TalentBooks => {
                    if !entry.talent_book_group_name.is_empty() {
                        group.custom_name.clone_from(&entry.talent_book_group_name);
                    }
                    for (slot, mat) in group.slots.iter_mut().zip(&entry.talent_books) {
                        slot.label.clone_from(&mat.name);
                        slot.rarity = mat.rarity;
                        slot.catalog_icon_key = Some(mat.icon_key.clone());
                    }
                }
                MaterialGroupId::WeeklyBoss => {
                    if let Some(ref mat) = entry.weekly_boss {
                        group.custom_name.clone_from(&mat.name);
                        if let Some(first) = group.slots.first_mut() {
                            first.label.clone_from(&mat.name);
                            first.rarity = mat.rarity;
                            first.catalog_icon_key = Some(mat.icon_key.clone());
                        }
                    }
                }
            }
        }

        plan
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
            MaterialGroupId::WeaponDomain
            | MaterialGroupId::WeaponEliteDrops
            | MaterialGroupId::WeaponCommonDrops
            | MaterialGroupId::MysticEnhancementOre => Vec::new(),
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

/// Tracked weapon leveling & ascension plan stored per profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponPlan {
    pub weapon_id: String,
    pub name: String,
    pub weapon_type: WeaponType,
    pub rarity: StarRarity,
    pub icon_key: String,
    #[serde(default)]
    pub targets: WeaponTargets,
    pub groups: Vec<MaterialGroup>,
}

impl WeaponPlan {
    /// Creates a weapon tracking plan pre-populated from a bundled [`CatalogWeapon`].
    #[must_use]
    pub fn from_catalog(weapon: &CatalogWeapon) -> Self {
        let mut domain_slots = vec![
            slot("2★ Domain", StarRarity::Two),
            slot("3★ Domain", StarRarity::Three),
            slot("4★ Domain", StarRarity::Four),
            slot("5★ Domain", StarRarity::Five),
        ];
        for (dst, mat) in domain_slots.iter_mut().zip(&weapon.domain_materials) {
            dst.label.clone_from(&mat.name);
            dst.rarity = mat.rarity;
            dst.catalog_icon_key = Some(mat.icon_key.clone());
        }

        let mut elite_slots = vec![
            slot("2★ Elite", StarRarity::Two),
            slot("3★ Elite", StarRarity::Three),
            slot("4★ Elite", StarRarity::Four),
        ];
        for (dst, mat) in elite_slots.iter_mut().zip(&weapon.elite_drops) {
            dst.label.clone_from(&mat.name);
            dst.rarity = mat.rarity;
            dst.catalog_icon_key = Some(mat.icon_key.clone());
        }

        let mut common_slots = vec![
            slot("1★ Common", StarRarity::One),
            slot("2★ Common", StarRarity::Two),
            slot("3★ Common", StarRarity::Three),
        ];
        for (dst, mat) in common_slots.iter_mut().zip(&weapon.common_drops) {
            dst.label.clone_from(&mat.name);
            dst.rarity = mat.rarity;
            dst.catalog_icon_key = Some(mat.icon_key.clone());
        }

        let domain_name = if weapon.domain_group_name.is_empty() {
            "Domain Materials".to_owned()
        } else {
            weapon.domain_group_name.clone()
        };
        let elite_name = if weapon.elite_group_name.is_empty() {
            "Elite Enemy Drops".to_owned()
        } else {
            weapon.elite_group_name.clone()
        };
        let common_name = if weapon.common_group_name.is_empty() {
            "Common Enemy Drops".to_owned()
        } else {
            weapon.common_group_name.clone()
        };

        Self {
            weapon_id: weapon.id.clone(),
            name: weapon.name.clone(),
            weapon_type: weapon.weapon_type,
            rarity: weapon.rarity,
            icon_key: weapon.icon_key.clone(),
            targets: WeaponTargets::default(),
            groups: vec![
                MaterialGroup {
                    id: MaterialGroupId::WeaponDomain,
                    custom_name: domain_name,
                    hidden: false,
                    slots: domain_slots,
                },
                MaterialGroup {
                    id: MaterialGroupId::WeaponEliteDrops,
                    custom_name: elite_name,
                    hidden: false,
                    slots: elite_slots,
                },
                MaterialGroup {
                    id: MaterialGroupId::WeaponCommonDrops,
                    custom_name: common_name,
                    hidden: false,
                    slots: common_slots,
                },
                MaterialGroup {
                    id: MaterialGroupId::MysticEnhancementOre,
                    custom_name: "Mystic Enhancement Ore".to_owned(),
                    hidden: false,
                    slots: vec![slot("Mystic Enhancement Ore (10k EXP)", StarRarity::Three)],
                },
                MaterialGroup {
                    id: MaterialGroupId::Mora,
                    custom_name: "Mora".to_owned(),
                    hidden: false,
                    slots: vec![slot("Mora", StarRarity::Three)],
                },
            ],
        }
    }

    /// Computes canonical weapon requirements for current targets.
    #[must_use]
    pub fn requirements(&self) -> RequiredWeaponResources {
        calculate_weapon_requirements(self.rarity, self.targets)
    }

    /// Returns the required tier counts for the specified weapon material group.
    #[must_use]
    pub fn needed_for_group(req: &RequiredWeaponResources, id: MaterialGroupId) -> Vec<u32> {
        match id {
            MaterialGroupId::WeaponDomain => req.domain_mats.to_vec(),
            MaterialGroupId::WeaponEliteDrops => req.elite_drops.to_vec(),
            MaterialGroupId::WeaponCommonDrops => req.common_drops.to_vec(),
            MaterialGroupId::MysticEnhancementOre => vec![req.mystic_ores],
            MaterialGroupId::Mora => vec![req.mora],
            _ => Vec::new(),
        }
    }

    /// Summarizes farmable and overall completion across all non-zero weapon material groups.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "group count <= 5, exact in f32")]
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

/// User-configurable wallpaper background and visual treatment settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackgroundSettings {
    /// Relative filename inside the app's local `images/` directory.
    pub wallpaper_file: Option<String>,
    /// Optional catalog character ID whose artwork is used as wallpaper.
    #[serde(default)]
    pub wallpaper_catalog_id: Option<String>,
    /// Blur strength in logical pixels (`MIN_BLUR..=MAX_BLUR`).
    pub blur_strength: f32,
    /// Brightness multiplier (`MIN_BRIGHTNESS..=MAX_BRIGHTNESS`).
    pub brightness: f32,
    /// Dark overlay scrim opacity (`MIN_OVERLAY_OPACITY..=MAX_OVERLAY_OPACITY`).
    pub overlay_opacity: f32,
}

impl BackgroundSettings {
    /// Minimum allowed blur strength.
    pub const MIN_BLUR: f32 = 0.0;
    /// Maximum allowed blur strength.
    pub const MAX_BLUR: f32 = 24.0;
    /// Minimum allowed brightness multiplier.
    pub const MIN_BRIGHTNESS: f32 = 0.25;
    /// Maximum allowed brightness multiplier.
    pub const MAX_BRIGHTNESS: f32 = 1.20;
    /// Minimum allowed dark overlay opacity.
    pub const MIN_OVERLAY_OPACITY: f32 = 0.20;
    /// Maximum allowed dark overlay opacity.
    pub const MAX_OVERLAY_OPACITY: f32 = 0.90;

    /// Clamps blur, brightness, and overlay opacity to their valid ranges, replacing `NaN`
    /// values with defaults first.
    pub fn clamp(&mut self) {
        let defaults = Self::default();
        self.blur_strength = if self.blur_strength.is_nan() {
            defaults.blur_strength
        } else {
            self.blur_strength
        }
        .clamp(Self::MIN_BLUR, Self::MAX_BLUR);
        self.brightness = if self.brightness.is_nan() {
            defaults.brightness
        } else {
            self.brightness
        }
        .clamp(Self::MIN_BRIGHTNESS, Self::MAX_BRIGHTNESS);
        self.overlay_opacity = if self.overlay_opacity.is_nan() {
            defaults.overlay_opacity
        } else {
            self.overlay_opacity
        }
        .clamp(Self::MIN_OVERLAY_OPACITY, Self::MAX_OVERLAY_OPACITY);
    }

    /// Resets visual adjustment sliders to defaults while keeping the configured wallpaper.
    pub fn reset_visuals(&mut self) {
        let defaults = Self::default();
        self.blur_strength = defaults.blur_strength;
        self.brightness = defaults.brightness;
        self.overlay_opacity = defaults.overlay_opacity;
    }

    /// Removes and returns the previous wallpaper filename and resets all settings to defaults.
    pub fn reset_all(&mut self) -> Option<String> {
        let previous = self.wallpaper_file.take();
        *self = Self::default();
        previous
    }
}

impl Default for BackgroundSettings {
    fn default() -> Self {
        Self {
            wallpaper_file: None,
            wallpaper_catalog_id: None,
            blur_strength: 1.0,
            brightness: 0.90,
            overlay_opacity: 0.35,
        }
    }
}

/// Customizable user profile shown in the progression library header.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserProfile {
    pub display_name: String,
    pub subtitle: String,
    /// Relative filename inside the app's local `images/` directory.
    pub avatar_file: Option<String>,
    /// Optional filename inside the reusable local `fanart/` gallery.
    #[serde(default)]
    pub avatar_fanart_file: Option<String>,
    /// Optional catalog character ID whose portrait is used as avatar.
    #[serde(default)]
    pub avatar_catalog_id: Option<String>,
    /// Relative filename inside the app's local `images/` directory.
    pub banner_file: Option<String>,
    /// Optional catalog character ID whose artwork is used as banner.
    #[serde(default)]
    pub banner_catalog_id: Option<String>,
    pub background: BackgroundSettings,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            display_name: "Traveler".to_owned(),
            subtitle: "Personal Progression Library".to_owned(),
            avatar_file: None,
            avatar_fanart_file: None,
            avatar_catalog_id: None,
            banner_file: None,
            banner_catalog_id: None,
            background: BackgroundSettings::default(),
        }
    }
}

/// Aggregate progression metrics across active (non-built) characters and equipped weapons.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccountProgressionOverview {
    pub total_characters: usize,
    pub built_characters: usize,
    pub in_progress_characters: usize,
    pub ready_characters: usize,
    pub average_farmable_progress: f32,
    pub average_total_progress: f32,
    pub hidden_tbd_groups: usize,
    pub remaining_mora: u64,
    pub remaining_heros_wit: u64,
    pub remaining_crowns: u64,
    pub remaining_weapon_ores: u64,
}

/// Aggregated material requirement across all tracked characters for the Inventory view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryAggregateItem {
    pub key: String,
    pub group_id: MaterialGroupId,
    pub name: String,
    pub group_label: String,
    pub rarity: StarRarity,
    pub catalog_icon_key: Option<String>,
    pub custom_image_file: Option<String>,
    pub element_for_fixed: Element,
    pub slot_idx_for_fixed: usize,
    pub total_owned: u64,
    pub total_needed: u64,
    pub remaining: u64,
    pub used_by: Vec<String>,
}

/// Isolated profile containing its own user settings, characters, and tracked weapons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileData {
    pub id: u64,
    pub profile: UserProfile,
    pub next_id: u64,
    pub selected_id: Option<u64>,
    pub characters: Vec<CharacterPlan>,
    #[serde(default)]
    pub weapons: Vec<WeaponPlan>,
}

impl Default for ProfileData {
    fn default() -> Self {
        Self {
            id: 1,
            profile: UserProfile::default(),
            next_id: 1,
            selected_id: None,
            characters: Vec::new(),
            weapons: Vec::new(),
        }
    }
}

impl ProfileData {
    /// Creates an empty profile with the given ID, display name, and subtitle.
    #[must_use]
    pub fn new(id: u64, display_name: String, subtitle: String) -> Self {
        Self {
            id,
            profile: UserProfile {
                display_name,
                subtitle,
                ..UserProfile::default()
            },
            next_id: 1,
            selected_id: None,
            characters: Vec::new(),
            weapons: Vec::new(),
        }
    }

    /// Adds a new character, selects it, and returns its assigned ID.
    pub fn add_character(&mut self, name: String, element: Element, is_five_star: bool) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.characters
            .push(CharacterPlan::new(id, name, element, is_five_star));
        self.selected_id = Some(id);
        id
    }

    /// Finds an existing tracked character matching `entry` by `catalog_id` or case-insensitive
    /// trimmed name.
    #[must_use]
    pub fn find_by_catalog_character(&self, entry: &CatalogCharacter) -> Option<u64> {
        let target_name = entry.name.trim().to_ascii_lowercase();
        self.characters.iter().find_map(|plan| {
            let id_match = plan.catalog_id.as_deref() == Some(entry.id.as_str());
            let name_match = plan.name.trim().to_ascii_lowercase() == target_name;
            (id_match || name_match).then_some(plan.id)
        })
    }

    /// Returns `true` if `entry` is already present in this profile's `My Characters`.
    #[must_use]
    pub fn contains_catalog_character(&self, entry: &CatalogCharacter) -> bool {
        self.find_by_catalog_character(entry).is_some()
    }

    /// Adds a character from the bundled catalog unless a duplicate already exists.
    ///
    /// Returns `Some(new_id)` on insertion, or `None` if already tracked.
    pub fn add_from_catalog(&mut self, entry: &CatalogCharacter) -> Option<u64> {
        if self.contains_catalog_character(entry) {
            return None;
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.characters.push(CharacterPlan::from_catalog(id, entry));
        self.selected_id = Some(id);
        Some(id)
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

    /// Ensures a [`WeaponPlan`] exists for `weapon`, preserving any previously saved progress.
    pub fn ensure_weapon_plan_from_catalog(&mut self, weapon: &CatalogWeapon) {
        if !self.weapons.iter().any(|w| w.weapon_id == weapon.id) {
            self.weapons.push(WeaponPlan::from_catalog(weapon));
        }
    }

    /// Assigns `weapon` to `char_id` and creates a [`WeaponPlan`] only if missing.
    pub fn assign_weapon(&mut self, char_id: u64, weapon: &CatalogWeapon) -> bool {
        let Some(plan) = self.characters.iter_mut().find(|c| c.id == char_id) else {
            return false;
        };
        plan.assigned_weapon_id = Some(weapon.id.clone());
        self.ensure_weapon_plan_from_catalog(weapon);
        true
    }

    /// Clears the equipped weapon on `char_id` while preserving the weapon's tracking progress.
    pub fn unequip_weapon(&mut self, char_id: u64) -> bool {
        let Some(plan) = self.characters.iter_mut().find(|c| c.id == char_id) else {
            return false;
        };
        plan.assigned_weapon_id = None;
        true
    }

    /// Looks up a tracked weapon plan by catalog weapon ID.
    #[must_use]
    pub fn weapon_plan(&self, weapon_id: &str) -> Option<&WeaponPlan> {
        self.weapons.iter().find(|w| w.weapon_id == weapon_id)
    }

    /// Looks up a mutable tracked weapon plan by catalog weapon ID.
    pub fn weapon_plan_mut(&mut self, weapon_id: &str) -> Option<&mut WeaponPlan> {
        self.weapons.iter_mut().find(|w| w.weapon_id == weapon_id)
    }

    fn active_equipped_weapons(&self) -> Vec<(&str, Vec<String>)> {
        let mut active: Vec<(&str, Vec<String>)> = Vec::new();
        for plan in &self.characters {
            if plan.is_built {
                continue;
            }
            let Some(ref wid) = plan.assigned_weapon_id else {
                continue;
            };
            if let Some((_, owners)) = active.iter_mut().find(|(id, _)| *id == wid.as_str()) {
                if !owners.iter().any(|name| name == &plan.name) {
                    owners.push(plan.name.clone());
                }
            } else {
                active.push((wid.as_str(), vec![plan.name.clone()]));
            }
        }
        active
    }

    /// Aggregates non-hidden, non-zero required materials across active (non-built) characters
    /// and their deduplicated equipped weapons.
    #[must_use]
    pub fn inventory_summary(&self) -> Vec<InventoryAggregateItem> {
        let mut items: Vec<InventoryAggregateItem> = Vec::new();
        let mut index_by_key: HashMap<String, usize> = HashMap::new();

        for plan in &self.characters {
            if plan.is_built {
                continue;
            }
            let req = plan.requirements();
            for group in &plan.groups {
                if group.hidden {
                    continue;
                }
                let needed = CharacterPlan::needed_for_group(&req, group.id);
                for (slot_idx, (slot, need)) in group.slots.iter().zip(needed).enumerate() {
                    if need == 0 {
                        continue;
                    }
                    fold_inventory_slot(
                        &mut items,
                        &mut index_by_key,
                        group,
                        slot_idx,
                        slot,
                        need,
                        plan.element,
                        &plan.name,
                    );
                }
            }
        }

        for (weapon_id, owners) in self.active_equipped_weapons() {
            let Some(wp) = self.weapon_plan(weapon_id) else {
                continue;
            };
            let used_by_label = format!("{} ({})", wp.name, owners.join(", "));
            let req = wp.requirements();
            for group in &wp.groups {
                if group.hidden {
                    continue;
                }
                let needed = WeaponPlan::needed_for_group(&req, group.id);
                for (slot_idx, (slot, need)) in group.slots.iter().zip(needed).enumerate() {
                    if need == 0 {
                        continue;
                    }
                    fold_inventory_slot(
                        &mut items,
                        &mut index_by_key,
                        group,
                        slot_idx,
                        slot,
                        need,
                        Element::Unknown,
                        &used_by_label,
                    );
                }
            }
        }

        items.sort_by(|a, b| {
            let rank = |id: MaterialGroupId| match id {
                MaterialGroupId::ElementalGems => 0,
                MaterialGroupId::WorldBoss => 1,
                MaterialGroupId::LocalSpecialty => 2,
                MaterialGroupId::CommonDrops => 3,
                MaterialGroupId::TalentBooks => 4,
                MaterialGroupId::WeeklyBoss => 5,
                MaterialGroupId::WeaponDomain => 6,
                MaterialGroupId::WeaponEliteDrops => 7,
                MaterialGroupId::WeaponCommonDrops => 8,
                MaterialGroupId::HerosWit => 9,
                MaterialGroupId::MysticEnhancementOre => 10,
                MaterialGroupId::CrownOfInsight => 11,
                MaterialGroupId::Mora => 12,
            };
            rank(a.group_id).cmp(&rank(b.group_id)).then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
        });

        items
    }

    /// Computes aggregate progression metrics across active (non-built) characters and their
    /// deduplicated equipped weapons.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "character count in a personal tracker fits in f32"
    )]
    pub fn progression_overview(&self) -> AccountProgressionOverview {
        let total_characters = self.characters.len();
        let mut built_characters = 0_usize;
        let mut in_progress_characters = 0_usize;
        let mut ready_characters = 0_usize;
        let mut farmable_sum = 0.0_f32;
        let mut total_sum = 0.0_f32;
        let mut hidden_tbd_groups = 0_usize;
        let mut remaining_mora = 0_u64;
        let mut remaining_heros_wit = 0_u64;
        let mut remaining_crowns = 0_u64;
        let mut remaining_weapon_ores = 0_u64;

        for plan in &self.characters {
            if plan.is_built {
                built_characters += 1;
                continue;
            }
            in_progress_characters += 1;

            let summary = plan.progress_summary();
            if summary.farmable_progress >= 1.0 - f32::EPSILON
                && (summary.farmable_total_groups > 0 || summary.hidden_group_count == 0)
            {
                ready_characters += 1;
            }
            farmable_sum += summary.farmable_progress;
            total_sum += summary.total_progress;
            hidden_tbd_groups += summary.hidden_group_count;

            let req = plan.requirements();
            for group in &plan.groups {
                if group.hidden {
                    continue;
                }
                let owned = group.slots.first().map_or(0, |s| u64::from(s.owned));
                match group.id {
                    MaterialGroupId::Mora => {
                        remaining_mora = remaining_mora
                            .saturating_add(u64::from(req.mora).saturating_sub(owned));
                    }
                    MaterialGroupId::HerosWit => {
                        remaining_heros_wit = remaining_heros_wit
                            .saturating_add(u64::from(req.heros_wit).saturating_sub(owned));
                    }
                    MaterialGroupId::CrownOfInsight => {
                        remaining_crowns = remaining_crowns
                            .saturating_add(u64::from(req.crowns).saturating_sub(owned));
                    }
                    _ => {}
                }
            }
        }

        for (weapon_id, _) in self.active_equipped_weapons() {
            let Some(wp) = self.weapon_plan(weapon_id) else {
                continue;
            };
            let req = wp.requirements();
            for group in &wp.groups {
                if group.hidden {
                    continue;
                }
                let owned = group.slots.first().map_or(0, |s| u64::from(s.owned));
                match group.id {
                    MaterialGroupId::Mora => {
                        remaining_mora = remaining_mora
                            .saturating_add(u64::from(req.mora).saturating_sub(owned));
                    }
                    MaterialGroupId::MysticEnhancementOre => {
                        remaining_weapon_ores = remaining_weapon_ores
                            .saturating_add(u64::from(req.mystic_ores).saturating_sub(owned));
                    }
                    _ => {}
                }
            }
        }

        let (average_farmable_progress, average_total_progress) = if in_progress_characters == 0 {
            (0.0, 0.0)
        } else {
            let denom = in_progress_characters as f32;
            (farmable_sum / denom, total_sum / denom)
        };

        AccountProgressionOverview {
            total_characters,
            built_characters,
            in_progress_characters,
            ready_characters,
            average_farmable_progress,
            average_total_progress,
            hidden_tbd_groups,
            remaining_mora,
            remaining_heros_wit,
            remaining_crowns,
            remaining_weapon_ores,
        }
    }

    fn is_image_referenced(&self, filename: &str) -> bool {
        if self.profile.avatar_file.as_deref() == Some(filename)
            || self.profile.banner_file.as_deref() == Some(filename)
            || self.profile.background.wallpaper_file.as_deref() == Some(filename)
        {
            return true;
        }
        for plan in &self.characters {
            if plan.portrait_file.as_deref() == Some(filename) {
                return true;
            }
            for group in &plan.groups {
                if group
                    .slots
                    .iter()
                    .any(|s| s.image_file.as_deref() == Some(filename))
                {
                    return true;
                }
            }
        }
        for wp in &self.weapons {
            for group in &wp.groups {
                if group
                    .slots
                    .iter()
                    .any(|s| s.image_file.as_deref() == Some(filename))
                {
                    return true;
                }
            }
        }
        false
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper folding one material slot into the aggregate map"
)]
fn fold_inventory_slot(
    items: &mut Vec<InventoryAggregateItem>,
    index_by_key: &mut HashMap<String, usize>,
    group: &MaterialGroup,
    slot_idx: usize,
    slot: &MaterialSlot,
    need: u32,
    plan_element: Element,
    used_by_label: &str,
) {
    let element_for_fixed = if group.id == MaterialGroupId::ElementalGems {
        plan_element
    } else {
        Element::Unknown
    };

    let key = if group.id.is_fixed() {
        format!("fixed:{:?}:{element_for_fixed:?}:{slot_idx}", group.id)
    } else if let Some(ref icon_key) = slot.catalog_icon_key {
        icon_key.clone()
    } else {
        format!(
            "custom:{:?}:{}:{}",
            group.id,
            group.custom_name.trim().to_ascii_lowercase(),
            slot.label.trim().to_ascii_lowercase()
        )
    };

    let (name, group_label) = if group.id.is_fixed() {
        let family = group
            .id
            .fixed_display_name(plan_element)
            .unwrap_or(&group.custom_name);
        let item_name = match group.id {
            MaterialGroupId::ElementalGems => format!("{family} {}", slot.label),
            MaterialGroupId::HerosWit => "Hero's Wit".to_owned(),
            MaterialGroupId::CrownOfInsight => "Crown of Insight".to_owned(),
            MaterialGroupId::Mora => "Mora".to_owned(),
            MaterialGroupId::MysticEnhancementOre => "Mystic Enhancement Ore".to_owned(),
            _ => slot.label.clone(),
        };
        (item_name, family.to_owned())
    } else {
        (slot.label.clone(), group.custom_name.clone())
    };

    if let Some(&idx) = index_by_key.get(&key) {
        let item = &mut items[idx];
        item.total_owned = item.total_owned.saturating_add(u64::from(slot.owned));
        item.total_needed = item.total_needed.saturating_add(u64::from(need));
        item.remaining = item.total_needed.saturating_sub(item.total_owned);
        if item.custom_image_file.is_none() && slot.image_file.is_some() {
            item.custom_image_file.clone_from(&slot.image_file);
        }
        if item.catalog_icon_key.is_none() && slot.catalog_icon_key.is_some() {
            item.catalog_icon_key.clone_from(&slot.catalog_icon_key);
        }
        if !item.used_by.iter().any(|u| u == used_by_label) {
            item.used_by.push(used_by_label.to_owned());
        }
    } else {
        let total_owned = u64::from(slot.owned);
        let total_needed = u64::from(need);
        let idx = items.len();
        items.push(InventoryAggregateItem {
            key: key.clone(),
            group_id: group.id,
            name,
            group_label,
            rarity: slot.rarity,
            catalog_icon_key: slot.catalog_icon_key.clone(),
            custom_image_file: slot.image_file.clone(),
            element_for_fixed,
            slot_idx_for_fixed: slot_idx,
            total_owned,
            total_needed,
            remaining: total_needed.saturating_sub(total_owned),
            used_by: vec![used_by_label.to_owned()],
        });
        index_by_key.insert(key, idx);
    }
}

const fn default_true() -> bool {
    true
}

const fn default_materials_ui_scale() -> f32 {
    TrackerState::DEFAULT_MATERIALS_UI_SCALE
}

/// Persisted root application state (schema v2 with multi-profile support).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrackerState {
    pub version: u32,
    pub active_profile_id: u64,
    pub next_profile_id: u64,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_materials_ui_scale")]
    pub materials_ui_scale: f32,
    pub profiles: Vec<ProfileData>,
}

impl TrackerState {
    /// Default UI scale for Character Materials only (`1.25` = +25% larger).
    pub const DEFAULT_MATERIALS_UI_SCALE: f32 = 1.25;
    /// Minimum allowed UI scale for Character Materials (`100%`).
    pub const MIN_MATERIALS_UI_SCALE: f32 = 1.00;
    /// Maximum allowed UI scale for Character Materials (`175%`).
    pub const MAX_MATERIALS_UI_SCALE: f32 = 1.75;

    /// Clamps the Character Materials UI scale to [`Self::MIN_MATERIALS_UI_SCALE`]..=[`Self::MAX_MATERIALS_UI_SCALE`],
    /// replacing `NaN` with [`Self::DEFAULT_MATERIALS_UI_SCALE`].
    #[must_use]
    pub fn clamp_materials_ui_scale(scale: f32) -> f32 {
        if scale.is_nan() {
            Self::DEFAULT_MATERIALS_UI_SCALE
        } else {
            scale.clamp(Self::MIN_MATERIALS_UI_SCALE, Self::MAX_MATERIALS_UI_SCALE)
        }
    }
}

impl Default for TrackerState {
    fn default() -> Self {
        Self {
            version: 2,
            active_profile_id: 1,
            next_profile_id: 2,
            auto_check_updates: true,
            materials_ui_scale: Self::DEFAULT_MATERIALS_UI_SCALE,
            profiles: vec![ProfileData::default()],
        }
    }
}

#[derive(Deserialize)]
struct RawTrackerState {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    active_profile_id: Option<u64>,
    #[serde(default)]
    next_profile_id: Option<u64>,
    #[serde(default = "default_true")]
    auto_check_updates: bool,
    #[serde(default = "default_materials_ui_scale")]
    materials_ui_scale: f32,
    #[serde(default)]
    profiles: Vec<ProfileData>,
    // Legacy v1 fields
    #[serde(default)]
    next_id: u64,
    #[serde(default)]
    selected_id: Option<u64>,
    #[serde(default)]
    characters: Vec<CharacterPlan>,
    #[serde(default)]
    weapons: Vec<WeaponPlan>,
    #[serde(default)]
    profile: UserProfile,
}

impl<'de> Deserialize<'de> for TrackerState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawTrackerState::deserialize(deserializer)?;
        if !raw.profiles.is_empty() {
            let max_id = raw.profiles.iter().map(|p| p.id).max().unwrap_or(1);
            let active_profile_id = raw
                .active_profile_id
                .filter(|&id| raw.profiles.iter().any(|p| p.id == id))
                .unwrap_or_else(|| raw.profiles.first().map_or(1, |p| p.id));
            let next_profile_id = raw
                .next_profile_id
                .unwrap_or(max_id.saturating_add(1))
                .max(max_id.saturating_add(1));
            return Ok(Self {
                version: 2,
                active_profile_id,
                next_profile_id,
                auto_check_updates: raw.auto_check_updates,
                materials_ui_scale: Self::clamp_materials_ui_scale(raw.materials_ui_scale),
                profiles: raw.profiles,
            });
        }

        // Lossless migration from legacy v1 schema (or missing profile field in v0.4).
        let _ = raw.version;
        let max_char_id = raw.characters.iter().map(|c| c.id).max().unwrap_or(0);
        let next_id = raw.next_id.max(max_char_id.saturating_add(1)).max(1);
        let selected_id = raw
            .selected_id
            .filter(|&id| raw.characters.iter().any(|c| c.id == id))
            .or_else(|| raw.characters.first().map(|c| c.id));
        let migrated = ProfileData {
            id: 1,
            profile: raw.profile,
            next_id,
            selected_id,
            characters: raw.characters,
            weapons: raw.weapons,
        };
        Ok(Self {
            version: 2,
            active_profile_id: 1,
            next_profile_id: 2,
            auto_check_updates: raw.auto_check_updates,
            materials_ui_scale: Self::clamp_materials_ui_scale(raw.materials_ui_scale),
            profiles: vec![migrated],
        })
    }
}

impl TrackerState {
    /// Returns the currently active profile.
    #[must_use]
    pub fn active_profile(&self) -> &ProfileData {
        static FALLBACK: OnceLock<ProfileData> = OnceLock::new();
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile_id)
            .or_else(|| self.profiles.first())
            .unwrap_or_else(|| FALLBACK.get_or_init(ProfileData::default))
    }

    /// Returns a mutable reference to the currently active profile.
    pub fn active_profile_mut(&mut self) -> &mut ProfileData {
        if self.profiles.is_empty() {
            self.profiles.push(ProfileData::default());
            self.active_profile_id = 1;
            self.next_profile_id = self.next_profile_id.max(2);
        }
        let idx = self
            .profiles
            .iter()
            .position(|p| p.id == self.active_profile_id)
            .unwrap_or(0);
        self.active_profile_id = self.profiles[idx].id;
        &mut self.profiles[idx]
    }

    /// Returns all profiles in display order.
    #[must_use]
    pub fn profiles(&self) -> &[ProfileData] {
        &self.profiles
    }

    /// Creates a new isolated profile, switches to it, and returns its ID.
    pub fn create_profile(&mut self, display_name: String, subtitle: String) -> u64 {
        let id = self.next_profile_id;
        self.next_profile_id = self.next_profile_id.saturating_add(1);
        self.profiles
            .push(ProfileData::new(id, display_name, subtitle));
        self.active_profile_id = id;
        id
    }

    /// Switches the active profile to `profile_id`, returning `true` if found.
    pub fn switch_profile(&mut self, profile_id: u64) -> bool {
        if self.profiles.iter().any(|p| p.id == profile_id) {
            self.active_profile_id = profile_id;
            true
        } else {
            false
        }
    }

    /// Deletes a profile by ID unless it is the last remaining profile.
    pub fn delete_profile(&mut self, profile_id: u64) -> Option<ProfileData> {
        if self.profiles.len() <= 1 {
            return None;
        }
        let pos = self.profiles.iter().position(|p| p.id == profile_id)?;
        let removed = self.profiles.remove(pos);
        if self.active_profile_id == profile_id {
            let fallback = self
                .profiles
                .get(pos)
                .or_else(|| self.profiles.last())
                .map_or(1, |p| p.id);
            self.active_profile_id = fallback;
        }
        Some(removed)
    }

    /// Returns `true` if any profile, character, weapon, or material slot references `filename`.
    #[must_use]
    pub fn is_image_referenced(&self, filename: &str) -> bool {
        self.profiles
            .iter()
            .any(|p| p.is_image_referenced(filename))
    }

    /// Returns `true` if any profile uses `filename` from the local Fan Art gallery.
    #[must_use]
    pub fn is_fanart_referenced(&self, filename: &str) -> bool {
        self.profiles
            .iter()
            .any(|p| p.profile.avatar_fanart_file.as_deref() == Some(filename))
    }

    /// Adds a new character to the active profile, selects it, and returns its ID.
    pub fn add_character(&mut self, name: String, element: Element, is_five_star: bool) -> u64 {
        self.active_profile_mut()
            .add_character(name, element, is_five_star)
    }

    /// Finds a character in the active profile matching `entry` by catalog ID or name.
    #[must_use]
    pub fn find_by_catalog_character(&self, entry: &CatalogCharacter) -> Option<u64> {
        self.active_profile().find_by_catalog_character(entry)
    }

    /// Returns `true` if `entry` is already tracked in the active profile.
    #[must_use]
    pub fn contains_catalog_character(&self, entry: &CatalogCharacter) -> bool {
        self.active_profile().contains_catalog_character(entry)
    }

    /// Adds a catalog character to the active profile unless already present.
    pub fn add_from_catalog(&mut self, entry: &CatalogCharacter) -> Option<u64> {
        self.active_profile_mut().add_from_catalog(entry)
    }

    /// Removes a character by ID from the active profile.
    pub fn remove_character(&mut self, id: u64) -> Option<CharacterPlan> {
        self.active_profile_mut().remove_character(id)
    }

    /// Returns the active profile's selected character, if any.
    #[must_use]
    pub fn selected_character(&self) -> Option<&CharacterPlan> {
        self.active_profile().selected_character()
    }

    /// Returns a mutable reference to the active profile's selected character, if any.
    pub fn selected_character_mut(&mut self) -> Option<&mut CharacterPlan> {
        self.active_profile_mut().selected_character_mut()
    }

    /// Computes aggregate progression metrics for the active profile.
    #[must_use]
    pub fn progression_overview(&self) -> AccountProgressionOverview {
        self.active_profile().progression_overview()
    }

    /// Aggregates active material requirements for the active profile.
    #[must_use]
    pub fn inventory_summary(&self) -> Vec<InventoryAggregateItem> {
        self.active_profile().inventory_summary()
    }

    /// Assigns `weapon` to `char_id` in the active profile, creating a plan only if missing.
    pub fn assign_weapon(&mut self, char_id: u64, weapon: &CatalogWeapon) -> bool {
        self.active_profile_mut().assign_weapon(char_id, weapon)
    }

    /// Unequips the weapon from `char_id` in the active profile while keeping its plan.
    pub fn unequip_weapon(&mut self, char_id: u64) -> bool {
        self.active_profile_mut().unequip_weapon(char_id)
    }
}

/// Formats a `u32` with thousands separators (e.g., `7_050_900` -> `"7,050,900"`).
#[must_use]
pub fn format_number(n: u32) -> String {
    format_number_u64(u64::from(n))
}

/// Formats a `u64` with thousands separators (e.g., `14_101_800` -> `"14,101,800"`).
#[must_use]
pub fn format_number_u64(n: u64) -> String {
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
        assert_eq!(state.version, 2);
        assert_eq!(state.profiles().len(), 1);
        assert_eq!(state.active_profile().characters.len(), 0);
        assert_eq!(state.active_profile().selected_id, None);

        let id1 = state.add_character("New Cryo".to_owned(), Element::Cryo, true);
        let id2 = state.add_character("Pyro Unit".to_owned(), Element::Pyro, false);
        assert_eq!(state.active_profile().selected_id, Some(id2));

        let removed = state.remove_character(id2);
        assert!(removed.is_some());
        assert_eq!(state.active_profile().selected_id, Some(id1));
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

    #[test]
    fn legacy_json_without_profile_deserializes_with_defaults() {
        let legacy_json = r#"{
            "version": 1,
            "next_id": 2,
            "selected_id": 1,
            "characters": []
        }"#;

        let Ok(state) = serde_json::from_str::<TrackerState>(legacy_json) else {
            panic!("legacy JSON without profile should deserialize cleanly");
        };

        assert_eq!(state.version, 2);
        assert_eq!(state.active_profile().next_id, 2);
        assert_eq!(state.active_profile().selected_id, None);
        assert_eq!(state.active_profile().profile, UserProfile::default());
        assert_eq!(state.active_profile().profile.display_name, "Traveler");
        assert_eq!(
            state.active_profile().profile.subtitle,
            "Personal Progression Library"
        );
        assert_eq!(state.active_profile().profile.avatar_file, None);
        assert_eq!(state.active_profile().profile.banner_file, None);
        assert_eq!(
            state.active_profile().profile.background,
            BackgroundSettings::default()
        );
    }

    #[test]
    fn background_settings_clamp_and_reset_behavior() {
        let defaults = BackgroundSettings::default();
        assert!((defaults.blur_strength - 1.0).abs() < f32::EPSILON);
        assert!((defaults.brightness - 0.90).abs() < f32::EPSILON);
        assert!((defaults.overlay_opacity - 0.35).abs() < f32::EPSILON);
        assert_eq!(defaults.wallpaper_catalog_id, None);

        let mut settings = BackgroundSettings {
            wallpaper_file: Some("wall.png".to_owned()),
            wallpaper_catalog_id: Some("10000002".to_owned()),
            blur_strength: 99.0,
            brightness: -5.0,
            overlay_opacity: f32::NAN,
        };

        settings.clamp();
        assert!((settings.blur_strength - BackgroundSettings::MAX_BLUR).abs() < f32::EPSILON);
        assert!((settings.brightness - BackgroundSettings::MIN_BRIGHTNESS).abs() < f32::EPSILON);
        assert!((settings.overlay_opacity - defaults.overlay_opacity).abs() < f32::EPSILON);

        settings.blur_strength = f32::NAN;
        settings.brightness = f32::NAN;
        settings.overlay_opacity = 2.0;
        settings.clamp();
        let max_overlay = BackgroundSettings::MAX_OVERLAY_OPACITY;
        assert!((settings.blur_strength - defaults.blur_strength).abs() < f32::EPSILON);
        assert!((settings.brightness - defaults.brightness).abs() < f32::EPSILON);
        assert!((settings.overlay_opacity - max_overlay).abs() < f32::EPSILON);

        settings.blur_strength = 12.0;
        settings.reset_visuals();
        assert_eq!(settings.wallpaper_file.as_deref(), Some("wall.png"));
        assert_eq!(settings.wallpaper_catalog_id.as_deref(), Some("10000002"));
        assert!((settings.blur_strength - defaults.blur_strength).abs() < f32::EPSILON);
        assert!((settings.brightness - defaults.brightness).abs() < f32::EPSILON);
        assert!((settings.overlay_opacity - defaults.overlay_opacity).abs() < f32::EPSILON);

        settings.blur_strength = 4.0;
        let removed = settings.reset_all();
        assert_eq!(removed.as_deref(), Some("wall.png"));
        assert_eq!(settings, defaults);
    }

    #[test]
    fn progression_overview_handles_empty_and_aggregates_multiple_characters() {
        let mut state = TrackerState::default();
        let empty = state.progression_overview();
        assert_eq!(empty.total_characters, 0);
        assert_eq!(empty.built_characters, 0);
        assert_eq!(empty.in_progress_characters, 0);
        assert_eq!(empty.ready_characters, 0);
        assert!((empty.average_farmable_progress - 0.0).abs() < f32::EPSILON);
        assert!((empty.average_total_progress - 0.0).abs() < f32::EPSILON);
        assert_eq!(empty.hidden_tbd_groups, 0);
        assert_eq!(empty.remaining_mora, 0);
        assert_eq!(empty.remaining_heros_wit, 0);
        assert_eq!(empty.remaining_crowns, 0);
        assert_eq!(empty.remaining_weapon_ores, 0);

        // Character 1: all visible groups complete, Mora hidden (skipped from remaining counts).
        let id1 = state.add_character("Ready Unit".to_owned(), Element::Hydro, true);
        let Some(c1) = state
            .active_profile_mut()
            .characters
            .iter_mut()
            .find(|c| c.id == id1)
        else {
            panic!("expected character 1");
        };
        c1.targets.normal = TalentTarget::new(1, 10);
        let req1 = c1.requirements();
        for group in &mut c1.groups {
            if group.id == MaterialGroupId::Mora {
                group.hidden = true;
            } else {
                let needed = CharacterPlan::needed_for_group(&req1, group.id);
                for (slot, need) in group.slots.iter_mut().zip(needed) {
                    slot.owned = need;
                }
            }
        }
        let s1 = c1.progress_summary();

        // Character 2: untouched default targets, Hero's Wit hidden (skipped from remaining counts).
        let id2 = state.add_character("New Unit".to_owned(), Element::Pyro, false);
        let Some(c2) = state
            .active_profile_mut()
            .characters
            .iter_mut()
            .find(|c| c.id == id2)
        else {
            panic!("expected character 2");
        };
        c2.targets.skill = TalentTarget::new(1, 10);
        c2.targets.burst = TalentTarget::new(1, 10);
        let req2 = c2.requirements();
        for group in &mut c2.groups {
            if group.id == MaterialGroupId::HerosWit {
                group.hidden = true;
            }
        }
        let s2 = c2.progress_summary();

        let overview = state.progression_overview();
        let avg_farmable = f32::midpoint(s1.farmable_progress, s2.farmable_progress);
        let avg_total = f32::midpoint(s1.total_progress, s2.total_progress);
        assert_eq!(overview.total_characters, 2);
        assert_eq!(overview.built_characters, 0);
        assert_eq!(overview.in_progress_characters, 2);
        assert_eq!(overview.ready_characters, 1);
        assert_eq!(overview.hidden_tbd_groups, 2);
        assert!((overview.average_farmable_progress - avg_farmable).abs() < 1e-6);
        assert!((overview.average_total_progress - avg_total).abs() < 1e-6);
        // Mora hidden on c1, counted on c2; Hero's Wit complete on c1 & hidden on c2; Crowns complete on c1 & full req2 on c2.
        assert_eq!(overview.remaining_mora, u64::from(req2.mora));
        assert_eq!(overview.remaining_heros_wit, 0);
        assert_eq!(overview.remaining_crowns, u64::from(req2.crowns));
    }

    #[test]
    fn format_number_u64_inserts_commas() {
        assert_eq!(format_number_u64(0), "0");
        assert_eq!(format_number_u64(999), "999");
        assert_eq!(format_number_u64(1_000), "1,000");
        assert_eq!(format_number_u64(14_101_800), "14,101,800");
    }

    #[test]
    fn from_catalog_and_duplicate_prevention_work() {
        use crate::domain::catalog::CatalogMaterialRef;

        let entry = CatalogCharacter {
            id: "10000002".to_owned(),
            name: "Kamisato Ayaka".to_owned(),
            element: Element::Cryo,
            is_five_star: true,
            weapon_type: WeaponType::Sword,
            release_ts: 1_626_814_800,
            poster_key: "char:10000002".to_owned(),
            art_offset_x: 0.0,
            art_offset_y: 0.0,
            art_scale: 1.0,
            world_boss: Some(CatalogMaterialRef {
                id: "113023".to_owned(),
                name: "Perpetual Heart".to_owned(),
                rarity: StarRarity::Four,
                icon_key: "mat:113023".to_owned(),
            }),
            local_specialty: Some(CatalogMaterialRef {
                id: "101202".to_owned(),
                name: "Sakura Bloom".to_owned(),
                rarity: StarRarity::One,
                icon_key: "mat:101202".to_owned(),
            }),
            common_group_name: "Handguards".to_owned(),
            common_drops: vec![
                CatalogMaterialRef {
                    id: "112044".to_owned(),
                    name: "Old Handguard".to_owned(),
                    rarity: StarRarity::One,
                    icon_key: "mat:112044".to_owned(),
                },
                CatalogMaterialRef {
                    id: "112045".to_owned(),
                    name: "Kageuchi Handguard".to_owned(),
                    rarity: StarRarity::Two,
                    icon_key: "mat:112045".to_owned(),
                },
                CatalogMaterialRef {
                    id: "112046".to_owned(),
                    name: "Famed Handguard".to_owned(),
                    rarity: StarRarity::Three,
                    icon_key: "mat:112046".to_owned(),
                },
            ],
            talent_book_group_name: "Elegance Books".to_owned(),
            talent_books: vec![
                CatalogMaterialRef {
                    id: "104323".to_owned(),
                    name: "Teachings of Elegance".to_owned(),
                    rarity: StarRarity::Two,
                    icon_key: "mat:104323".to_owned(),
                },
                CatalogMaterialRef {
                    id: "104324".to_owned(),
                    name: "Guide to Elegance".to_owned(),
                    rarity: StarRarity::Three,
                    icon_key: "mat:104324".to_owned(),
                },
                CatalogMaterialRef {
                    id: "104325".to_owned(),
                    name: "Philosophies of Elegance".to_owned(),
                    rarity: StarRarity::Four,
                    icon_key: "mat:104325".to_owned(),
                },
            ],
            weekly_boss: Some(CatalogMaterialRef {
                id: "113018".to_owned(),
                name: "Bloodjade Branch".to_owned(),
                rarity: StarRarity::Five,
                icon_key: "mat:113018".to_owned(),
            }),
        };

        let mut state = TrackerState::default();
        assert!(!state.contains_catalog_character(&entry));
        let Some(id) = state.add_from_catalog(&entry) else {
            panic!("expected first catalog insert to succeed");
        };
        assert_eq!(state.active_profile().selected_id, Some(id));
        assert!(state.contains_catalog_character(&entry));
        assert_eq!(state.add_from_catalog(&entry), None);

        let Some(plan) = state.selected_character() else {
            panic!("expected selected character");
        };
        assert_eq!(plan.catalog_id.as_deref(), Some("10000002"));
        assert_eq!(plan.catalog_poster_key.as_deref(), Some("char:10000002"));
        assert_eq!(plan.weapon_type, WeaponType::Sword);
        assert_eq!(plan.assigned_weapon_id, None);

        let boss = plan
            .groups
            .iter()
            .find(|g| g.id == MaterialGroupId::WorldBoss);
        assert_eq!(
            boss.map(|g| g.custom_name.as_str()),
            Some("Perpetual Heart")
        );
        assert_eq!(
            boss.and_then(|g| g.slots.first())
                .and_then(|s| s.catalog_icon_key.as_deref()),
            Some("mat:113023")
        );

        // Case-insensitive name match prevents duplicate even if catalog_id is absent.
        let mut state2 = TrackerState::default();
        state2.add_character("  kamisato ayaka ".to_owned(), Element::Cryo, true);
        assert!(state2.contains_catalog_character(&entry));
        assert_eq!(state2.add_from_catalog(&entry), None);
    }

    #[test]
    fn legacy_v05_character_without_catalog_fields_deserializes() {
        let json = r#"{
            "version": 1,
            "next_id": 2,
            "selected_id": 1,
            "characters": [
                {
                    "id": 1,
                    "name": "Furina",
                    "element": "Hydro",
                    "is_five_star": true,
                    "portrait_file": null,
                    "notes": "",
                    "targets": {
                        "level_current": "Lv1",
                        "level_target": "Lv90",
                        "normal": { "current": 1, "target": 9 },
                        "skill": { "current": 1, "target": 9 },
                        "burst": { "current": 1, "target": 9 }
                    },
                    "groups": [
                        {
                            "id": "Mora",
                            "custom_name": "Mora",
                            "hidden": false,
                            "slots": [
                                {
                                    "label": "Mora",
                                    "rarity": "Three",
                                    "owned": 50000,
                                    "image_file": null
                                }
                            ]
                        }
                    ]
                }
            ]
        }"#;

        let Ok(state) = serde_json::from_str::<TrackerState>(json) else {
            panic!("legacy v0.5 JSON should deserialize cleanly");
        };
        assert_eq!(state.version, 2);
        let plan = &state.active_profile().characters[0];
        assert_eq!(plan.catalog_id, None);
        assert_eq!(plan.catalog_poster_key, None);
        assert_eq!(plan.weapon_type, WeaponType::Unknown);
        assert_eq!(plan.assigned_weapon_id, None);
        assert!(!plan.is_built);
        assert_eq!(plan.groups[0].slots[0].catalog_icon_key, None);
    }

    #[test]
    fn inventory_summary_aggregates_shared_materials_and_skips_hidden() {
        let mut state = TrackerState::default();
        let id1 = state.add_character("Alpha".to_owned(), Element::Hydro, true);
        let id2 = state.add_character("Beta".to_owned(), Element::Pyro, true);

        let Some(c1) = state
            .active_profile_mut()
            .characters
            .iter_mut()
            .find(|c| c.id == id1)
        else {
            panic!("missing c1");
        };
        c1.targets.skill = TalentTarget::new(1, 10);
        if let Some(mora) = c1.groups.iter_mut().find(|g| g.id == MaterialGroupId::Mora) {
            mora.slots[0].owned = 100_000;
        }
        if let Some(wb) = c1
            .groups
            .iter_mut()
            .find(|g| g.id == MaterialGroupId::WorldBoss)
        {
            wb.slots[0].label = "Shared Core".to_owned();
            wb.slots[0].catalog_icon_key = Some("mat:999999".to_owned());
            wb.slots[0].owned = 10;
        }
        let req1 = c1.requirements();

        let Some(c2) = state
            .active_profile_mut()
            .characters
            .iter_mut()
            .find(|c| c.id == id2)
        else {
            panic!("missing c2");
        };
        if let Some(wb) = c2
            .groups
            .iter_mut()
            .find(|g| g.id == MaterialGroupId::WorldBoss)
        {
            wb.slots[0].label = "Shared Core".to_owned();
            wb.slots[0].catalog_icon_key = Some("mat:999999".to_owned());
            wb.slots[0].owned = 6;
        }
        if let Some(spec) = c2
            .groups
            .iter_mut()
            .find(|g| g.id == MaterialGroupId::LocalSpecialty)
        {
            spec.hidden = true;
            spec.slots[0].catalog_icon_key = Some("mat:hidden_spec".to_owned());
        }
        let req2 = c2.requirements();

        let items = state.inventory_summary();
        let mora = items.iter().find(|i| i.group_id == MaterialGroupId::Mora);
        assert!(mora.is_some());
        if let Some(m) = mora {
            assert_eq!(m.total_owned, 100_000);
            assert_eq!(m.total_needed, u64::from(req1.mora) + u64::from(req2.mora));
            assert_eq!(m.remaining, m.total_needed - 100_000);
            assert_eq!(m.used_by, vec!["Alpha", "Beta"]);
        }

        let shared = items.iter().find(|i| i.key == "mat:999999");
        assert!(shared.is_some());
        if let Some(s) = shared {
            assert_eq!(s.total_owned, 16);
            assert_eq!(
                s.total_needed,
                u64::from(req1.world_boss) + u64::from(req2.world_boss)
            );
            assert_eq!(s.used_by, vec!["Alpha", "Beta"]);
        }

        assert!(items.iter().all(|i| i.key != "mat:hidden_spec"));
    }

    #[test]
    fn legacy_v1_json_migration_preserves_custom_settings() {
        let legacy_json = r#"{
            "version": 1,
            "next_id": 5,
            "selected_id": 3,
            "characters": [
                {
                    "id": 3,
                    "name": "Furina",
                    "element": "Hydro",
                    "is_five_star": true,
                    "portrait_file": "furina.png",
                    "notes": "C2 goal",
                    "targets": {
                        "level_current": "Lv1",
                        "level_target": "Lv90",
                        "normal": { "current": 1, "target": 9 },
                        "skill": { "current": 1, "target": 10 },
                        "burst": { "current": 1, "target": 10 }
                    },
                    "groups": []
                }
            ],
            "profile": {
                "display_name": "Zizo",
                "subtitle": "Fontaine Crew",
                "avatar_file": "av.png",
                "banner_file": "bn.png",
                "background": {
                    "wallpaper_file": "wp.png",
                    "blur_strength": 14.5,
                    "brightness": 0.65,
                    "overlay_opacity": 0.72
                }
            }
        }"#;

        let Ok(state) = serde_json::from_str::<TrackerState>(legacy_json) else {
            panic!("legacy v1 JSON should migrate cleanly");
        };
        assert_eq!(state.version, 2);
        assert_eq!(state.active_profile_id, 1);
        assert_eq!(state.profiles().len(), 1);
        let p = state.active_profile();
        assert_eq!(p.next_id, 5);
        assert_eq!(p.selected_id, Some(3));
        assert_eq!(p.profile.display_name, "Zizo");
        assert_eq!(p.profile.subtitle, "Fontaine Crew");
        assert_eq!(p.profile.avatar_file.as_deref(), Some("av.png"));
        assert_eq!(p.profile.banner_file.as_deref(), Some("bn.png"));
        assert_eq!(
            p.profile.background.wallpaper_file.as_deref(),
            Some("wp.png")
        );
        assert!((p.profile.background.blur_strength - 14.5).abs() < f32::EPSILON);
        assert!((p.profile.background.brightness - 0.65).abs() < f32::EPSILON);
        assert!((p.profile.background.overlay_opacity - 0.72).abs() < f32::EPSILON);
        assert_eq!(p.characters.len(), 1);
        assert_eq!(p.characters[0].name, "Furina");
        assert_eq!(p.characters[0].portrait_file.as_deref(), Some("furina.png"));
        assert!(!p.characters[0].is_built);
        assert!(state.is_image_referenced("wp.png"));
        assert!(state.is_image_referenced("furina.png"));
    }

    #[test]
    fn built_character_excluded_from_overview_and_inventory_until_restored() {
        let mut state = TrackerState::default();
        let id = state.add_character("Built Unit".to_owned(), Element::Cryo, true);
        let active_id = state.add_character("Active Unit".to_owned(), Element::Anemo, true);

        let req_active = {
            let Some(p) = state
                .active_profile()
                .characters
                .iter()
                .find(|c| c.id == active_id)
            else {
                panic!("missing active char");
            };
            p.requirements()
        };

        if let Some(c) = state
            .active_profile_mut()
            .characters
            .iter_mut()
            .find(|c| c.id == id)
        {
            c.is_built = true;
        }

        let ov = state.progression_overview();
        assert_eq!(ov.total_characters, 2);
        assert_eq!(ov.built_characters, 1);
        assert_eq!(ov.in_progress_characters, 1);
        assert_eq!(ov.remaining_mora, u64::from(req_active.mora));

        let inv = state.inventory_summary();
        let mora = inv.iter().find(|i| i.group_id == MaterialGroupId::Mora);
        assert_eq!(
            mora.map(|m| m.used_by.as_slice()),
            Some(&["Active Unit".to_owned()][..])
        );

        // Restore built character: counted again immediately.
        if let Some(c) = state
            .active_profile_mut()
            .characters
            .iter_mut()
            .find(|c| c.id == id)
        {
            c.is_built = false;
        }
        let ov2 = state.progression_overview();
        assert_eq!(ov2.built_characters, 0);
        assert_eq!(ov2.in_progress_characters, 2);
        assert!(ov2.remaining_mora > u64::from(req_active.mora));
    }

    #[test]
    fn weapon_assign_track_unequip_reequip_and_dedup_inventory() {
        use crate::domain::catalog::CatalogMaterialRef;

        let sword = CatalogWeapon {
            id: "11501".to_owned(),
            name: "Aquila Favonia".to_owned(),
            weapon_type: WeaponType::Sword,
            rarity: StarRarity::Five,
            icon_key: "wpn:11501".to_owned(),
            domain_group_name: "Decarabian".to_owned(),
            domain_materials: vec![
                CatalogMaterialRef {
                    id: "114001".to_owned(),
                    name: "Tile".to_owned(),
                    rarity: StarRarity::Two,
                    icon_key: "mat:114001".to_owned(),
                },
                CatalogMaterialRef {
                    id: "114002".to_owned(),
                    name: "Debris".to_owned(),
                    rarity: StarRarity::Three,
                    icon_key: "mat:114002".to_owned(),
                },
                CatalogMaterialRef {
                    id: "114003".to_owned(),
                    name: "Fragment".to_owned(),
                    rarity: StarRarity::Four,
                    icon_key: "mat:114003".to_owned(),
                },
                CatalogMaterialRef {
                    id: "114004".to_owned(),
                    name: "Scattered Piece".to_owned(),
                    rarity: StarRarity::Five,
                    icon_key: "mat:114004".to_owned(),
                },
            ],
            elite_group_name: "Horns".to_owned(),
            elite_drops: vec![
                CatalogMaterialRef {
                    id: "112014".to_owned(),
                    name: "Heavy Horn".to_owned(),
                    rarity: StarRarity::Two,
                    icon_key: "mat:112014".to_owned(),
                },
                CatalogMaterialRef {
                    id: "112015".to_owned(),
                    name: "Black Bronze Horn".to_owned(),
                    rarity: StarRarity::Three,
                    icon_key: "mat:112015".to_owned(),
                },
                CatalogMaterialRef {
                    id: "112016".to_owned(),
                    name: "Black Crystal Horn".to_owned(),
                    rarity: StarRarity::Four,
                    icon_key: "mat:112016".to_owned(),
                },
            ],
            common_group_name: "Arrowheads".to_owned(),
            common_drops: vec![
                CatalogMaterialRef {
                    id: "112011".to_owned(),
                    name: "Firm Arrowhead".to_owned(),
                    rarity: StarRarity::One,
                    icon_key: "mat:112011".to_owned(),
                },
                CatalogMaterialRef {
                    id: "112012".to_owned(),
                    name: "Sharp Arrowhead".to_owned(),
                    rarity: StarRarity::Two,
                    icon_key: "mat:112012".to_owned(),
                },
                CatalogMaterialRef {
                    id: "112013".to_owned(),
                    name: "Weathered Arrowhead".to_owned(),
                    rarity: StarRarity::Three,
                    icon_key: "mat:112013".to_owned(),
                },
            ],
        };

        let mut state = TrackerState::default();
        let c1 = state.add_character("Bennett".to_owned(), Element::Pyro, false);
        let c2 = state.add_character("Jean".to_owned(), Element::Anemo, true);

        assert!(state.assign_weapon(c1, &sword));
        if let Some(wp) = state.active_profile_mut().weapon_plan_mut("11501")
            && let Some(ore) = wp
                .groups
                .iter_mut()
                .find(|g| g.id == MaterialGroupId::MysticEnhancementOre)
        {
            ore.slots[0].owned = 107;
        }

        // Assign same weapon to second active character -> progress preserved, counted ONCE!
        assert!(state.assign_weapon(c2, &sword));
        let ov = state.progression_overview();
        assert_eq!(ov.remaining_weapon_ores, 800);

        let inv = state.inventory_summary();
        let ore_item = inv
            .iter()
            .find(|i| i.group_id == MaterialGroupId::MysticEnhancementOre);
        assert_eq!(ore_item.map(|i| i.total_needed), Some(907));
        assert_eq!(ore_item.map(|i| i.total_owned), Some(107));
        assert_eq!(ore_item.map(|i| i.remaining), Some(800));
        assert_eq!(
            ore_item.map(|i| i.used_by.as_slice()),
            Some(&["Aquila Favonia (Bennett, Jean)".to_owned()][..])
        );

        // Unequip both -> weapon plan progress preserved, but removed from active totals.
        assert!(state.unequip_weapon(c1));
        assert!(state.unequip_weapon(c2));
        assert_eq!(state.progression_overview().remaining_weapon_ores, 0);
        assert!(state.active_profile().weapon_plan("11501").is_some());

        // Re-equip -> saved owned count (107) still intact.
        assert!(state.assign_weapon(c1, &sword));
        assert_eq!(state.progression_overview().remaining_weapon_ores, 800);
    }

    #[test]
    fn multi_profile_isolation_and_delete_protection() {
        let mut state = TrackerState::default();
        let p1 = state.active_profile_id;
        state.add_character("Main Char".to_owned(), Element::Hydro, true);

        // Cannot delete last remaining profile.
        assert_eq!(state.delete_profile(p1), None);
        assert_eq!(state.profiles().len(), 1);

        let p2 = state.create_profile("Alt Account".to_owned(), "F2P Challenge".to_owned());
        assert_ne!(p1, p2);
        assert_eq!(state.active_profile_id, p2);
        assert_eq!(state.active_profile().characters.len(), 0);
        state.add_character("Alt Char".to_owned(), Element::Electro, false);

        assert!(state.switch_profile(p1));
        assert_eq!(state.active_profile().characters.len(), 1);
        assert_eq!(state.active_profile().characters[0].name, "Main Char");

        let removed = state.delete_profile(p2);
        assert!(removed.is_some());
        assert_eq!(state.profiles().len(), 1);
        assert_eq!(state.active_profile_id, p1);
    }

    #[test]
    fn artwork_framing_clamps_and_defaults_backward_compatibly() {
        let clamped = ArtworkFraming {
            offset_x: 2.0,
            offset_y: f32::NAN,
            scale: 0.1,
        }
        .clamped();
        assert!((clamped.offset_x - ArtworkFraming::MAX_OFFSET).abs() < f32::EPSILON);
        assert!(clamped.offset_y.abs() < f32::EPSILON);
        assert!((clamped.scale - ArtworkFraming::MIN_SCALE).abs() < f32::EPSILON);

        let high = ArtworkFraming {
            offset_x: -9.0,
            offset_y: 5.0,
            scale: f32::NAN,
        }
        .clamped();
        assert!((high.offset_x - ArtworkFraming::MIN_OFFSET).abs() < f32::EPSILON);
        assert!((high.offset_y - ArtworkFraming::MAX_OFFSET).abs() < f32::EPSILON);
        assert!((high.scale - 1.0).abs() < f32::EPSILON);

        let legacy_json = r#"{
            "id": 1,
            "name": "Legacy",
            "element": "Cryo",
            "is_five_star": true,
            "portrait_file": null,
            "notes": "",
            "targets": {
                "level_current": "Lv1",
                "level_target": "Lv90",
                "normal": { "current": 1, "target": 9 },
                "skill": { "current": 1, "target": 9 },
                "burst": { "current": 1, "target": 9 }
            },
            "groups": []
        }"#;
        let Ok(plan) = serde_json::from_str::<CharacterPlan>(legacy_json) else {
            panic!("character JSON without art_framing should deserialize");
        };
        assert_eq!(plan.art_framing, None);
        let eff = plan.effective_framing(&super::super::catalog::GameCatalog::default());
        assert_eq!(eff, ArtworkFraming::default());
    }

    #[test]
    fn materials_ui_scale_defaults_clamps_and_deserializes_legacy() {
        let fresh = TrackerState::default();
        assert!(
            (fresh.materials_ui_scale - TrackerState::DEFAULT_MATERIALS_UI_SCALE).abs()
                < f32::EPSILON
        );
        assert!(
            (TrackerState::clamp_materials_ui_scale(f32::NAN)
                - TrackerState::DEFAULT_MATERIALS_UI_SCALE)
                .abs()
                < f32::EPSILON
        );
        assert!(
            (TrackerState::clamp_materials_ui_scale(0.2) - TrackerState::MIN_MATERIALS_UI_SCALE)
                .abs()
                < f32::EPSILON
        );
        assert!(
            (TrackerState::clamp_materials_ui_scale(5.0) - TrackerState::MAX_MATERIALS_UI_SCALE)
                .abs()
                < f32::EPSILON
        );

        let legacy_json = r#"{
            "version": 2,
            "active_profile_id": 1,
            "next_profile_id": 2,
            "profiles": []
        }"#;
        let Ok(state) = serde_json::from_str::<TrackerState>(legacy_json) else {
            panic!("state JSON without materials_ui_scale should deserialize");
        };
        assert!((state.materials_ui_scale - 1.25).abs() < f32::EPSILON);

        let high_json = r#"{
            "version": 2,
            "active_profile_id": 1,
            "next_profile_id": 2,
            "materials_ui_scale": 9.0,
            "profiles": []
        }"#;
        let Ok(clamped_state) = serde_json::from_str::<TrackerState>(high_json) else {
            panic!("state JSON with oversized materials_ui_scale should deserialize");
        };
        assert!((clamped_state.materials_ui_scale - 1.75).abs() < f32::EPSILON);
    }
}
