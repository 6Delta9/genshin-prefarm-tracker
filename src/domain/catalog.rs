//! Bundled offline Genshin Impact character, material, and weapon catalog.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::model::{Element, StarRarity};

/// Genshin Impact weapon category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum WeaponType {
    #[default]
    Unknown,
    Sword,
    Claymore,
    Polearm,
    Catalyst,
    Bow,
}

impl WeaponType {
    /// All 5 concrete weapon categories in canonical order.
    pub const ALL: [Self; 5] = [
        Self::Sword,
        Self::Claymore,
        Self::Polearm,
        Self::Catalyst,
        Self::Bow,
    ];

    /// Human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::Sword => "Sword",
            Self::Claymore => "Claymore",
            Self::Polearm => "Polearm",
            Self::Catalyst => "Catalyst",
            Self::Bow => "Bow",
        }
    }
}

/// Reference to a canonical ascension or talent material in the bundled catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogMaterialRef {
    pub id: String,
    pub name: String,
    pub rarity: StarRarity,
    pub icon_key: String,
}

const fn default_art_scale() -> f32 {
    1.0
}

/// Playable character entry inside the bundled offline catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogCharacter {
    pub id: String,
    pub name: String,
    pub element: Element,
    pub is_five_star: bool,
    pub weapon_type: WeaponType,
    pub release_ts: u64,
    pub poster_key: String,
    #[serde(default)]
    pub art_offset_x: f32,
    #[serde(default)]
    pub art_offset_y: f32,
    #[serde(default = "default_art_scale")]
    pub art_scale: f32,
    pub world_boss: Option<CatalogMaterialRef>,
    pub local_specialty: Option<CatalogMaterialRef>,
    pub common_group_name: String,
    pub common_drops: Vec<CatalogMaterialRef>,
    pub talent_book_group_name: String,
    pub talent_books: Vec<CatalogMaterialRef>,
    pub weekly_boss: Option<CatalogMaterialRef>,
}

impl CatalogCharacter {
    /// Returns clamped automatic artwork framing defaults for this character.
    #[must_use]
    pub fn default_framing(&self) -> super::model::ArtworkFraming {
        super::model::ArtworkFraming {
            offset_x: self.art_offset_x,
            offset_y: self.art_offset_y,
            scale: self.art_scale,
        }
        .clamped()
    }
}

/// Playable weapon entry inside the bundled offline catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogWeapon {
    pub id: String,
    pub name: String,
    pub weapon_type: WeaponType,
    pub rarity: StarRarity,
    pub icon_key: String,
    #[serde(default)]
    pub domain_group_name: String,
    #[serde(default)]
    pub domain_materials: Vec<CatalogMaterialRef>,
    #[serde(default)]
    pub elite_group_name: String,
    #[serde(default)]
    pub elite_drops: Vec<CatalogMaterialRef>,
    #[serde(default)]
    pub common_group_name: String,
    #[serde(default)]
    pub common_drops: Vec<CatalogMaterialRef>,
}

/// Root offline catalog deserialized from `assets/catalog.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GameCatalog {
    pub version: String,
    pub source: String,
    pub characters: Vec<CatalogCharacter>,
    pub weapons: Vec<CatalogWeapon>,
}

impl GameCatalog {
    /// Looks up a catalog character by stable ID.
    #[must_use]
    pub fn find_character(&self, id: &str) -> Option<&CatalogCharacter> {
        self.characters.iter().find(|c| c.id == id)
    }

    /// Looks up a catalog weapon by stable ID.
    #[must_use]
    pub fn find_weapon(&self, id: &str) -> Option<&CatalogWeapon> {
        self.weapons.iter().find(|w| w.id == id)
    }

    /// Returns all catalog weapons matching the given weapon type.
    #[must_use]
    pub fn weapons_for_type(&self, wt: WeaponType) -> Vec<&CatalogWeapon> {
        self.weapons
            .iter()
            .filter(|w| w.weapon_type == wt)
            .collect()
    }
}

/// Returns the lazily parsed bundled offline catalog embedded via `include_bytes!`.
#[must_use]
pub fn embedded_catalog() -> &'static GameCatalog {
    static CATALOG: OnceLock<GameCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let raw = include_bytes!("../../assets/catalog.json");
        serde_json::from_slice(raw).unwrap_or_default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn embedded_catalog_parses_with_expected_counts_and_unique_ids() {
        let catalog = embedded_catalog();
        assert!(
            catalog.characters.len() >= 120,
            "expected >= 120 characters, got {}",
            catalog.characters.len()
        );
        assert!(
            catalog.weapons.len() >= 200,
            "expected >= 200 weapons, got {}",
            catalog.weapons.len()
        );

        let mut seen_ids = HashSet::new();
        for ch in &catalog.characters {
            assert!(
                seen_ids.insert(ch.id.as_str()),
                "duplicate character id: {}",
                ch.id
            );
        }
    }

    #[test]
    fn non_traveler_concrete_characters_have_real_material_refs() {
        let catalog = embedded_catalog();
        for ch in &catalog.characters {
            if ch.id.starts_with("10000005-") {
                continue;
            }
            assert!(
                ch.world_boss.is_some(),
                "{} ({}) missing world_boss",
                ch.name,
                ch.id
            );
            assert!(
                ch.local_specialty.is_some(),
                "{} ({}) missing local_specialty",
                ch.name,
                ch.id
            );
            assert_eq!(
                ch.common_drops.len(),
                3,
                "{} ({}) expected 3 common_drops, got {}",
                ch.name,
                ch.id,
                ch.common_drops.len()
            );
            assert_eq!(
                ch.talent_books.len(),
                3,
                "{} ({}) expected 3 talent_books, got {}",
                ch.name,
                ch.id,
                ch.talent_books.len()
            );
            assert!(
                ch.weekly_boss.is_some(),
                "{} ({}) missing weekly_boss",
                ch.name,
                ch.id
            );
        }
    }

    #[test]
    fn weapon_type_helpers_and_lookups_work() {
        assert_eq!(WeaponType::ALL.len(), 5);
        assert_eq!(WeaponType::Sword.label(), "Sword");
        assert_eq!(WeaponType::Polearm.label(), "Polearm");
        assert_eq!(WeaponType::Unknown.label(), "Unknown");

        let catalog = embedded_catalog();
        let swords = catalog.weapons_for_type(WeaponType::Sword);
        assert!(swords.iter().all(|w| w.weapon_type == WeaponType::Sword));
        let Some(first_sword) = swords.first() else {
            panic!("expected at least one sword in bundled catalog");
        };
        assert_eq!(
            catalog
                .find_weapon(&first_sword.id)
                .map(|w| w.name.as_str()),
            Some(first_sword.name.as_str())
        );
    }

    #[test]
    fn every_weapon_has_complete_ascension_material_refs() {
        let catalog = embedded_catalog();
        for w in &catalog.weapons {
            // Story sword Exaiphanes Blade (11521) has empty `ascension` / `costItems` upstream.
            if w.id == "11521" {
                continue;
            }
            assert_eq!(
                w.domain_materials.len(),
                4,
                "{} ({}) expected 4 domain_materials, got {}",
                w.name,
                w.id,
                w.domain_materials.len()
            );
            assert_eq!(
                w.elite_drops.len(),
                3,
                "{} ({}) expected 3 elite_drops, got {}",
                w.name,
                w.id,
                w.elite_drops.len()
            );
            assert_eq!(
                w.common_drops.len(),
                3,
                "{} ({}) expected 3 common_drops, got {}",
                w.name,
                w.id,
                w.common_drops.len()
            );
        }
    }

    #[test]
    fn character_framing_metadata_is_valid() {
        let catalog = embedded_catalog();
        for ch in &catalog.characters {
            assert!(
                (0.5..=2.0).contains(&ch.art_scale),
                "{} ({}) has invalid art_scale: {}",
                ch.name,
                ch.id,
                ch.art_scale
            );
            let framing = ch.default_framing();
            assert!(
                (super::super::model::ArtworkFraming::MIN_SCALE
                    ..=super::super::model::ArtworkFraming::MAX_SCALE)
                    .contains(&framing.scale)
            );
        }
    }
}
