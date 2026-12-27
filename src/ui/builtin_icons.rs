//! Embedded built-in PNG icons for fixed Genshin Impact material categories.

use crate::domain::model::{Element, MaterialGroupId};

/// Embedded 256×256 PNG application window and taskbar icon.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/app_icon.png");

/// Embedded default profile picture bundled from `assets/profile.jpg`.
pub const DEFAULT_PROFILE_AVATAR_JPG: &[u8] = include_bytes!("../../assets/profile.jpg");

/// Decodes [`APP_ICON_PNG`] into [`egui::IconData`] for the native window and taskbar.
#[must_use]
pub fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?;
    let rgba = img.into_rgba8();
    let width = rgba.width();
    let height = rgba.height();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

/// Built-in bundled icons for fixed Genshin Impact materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinIcon {
    Mora,
    HerosWit,
    MysticEnhancementOre,
    CrownOfInsight,
    /// Elemental ascension gem (`element` != `Unknown`, `tier` in `1..=4`).
    Gem(Element, u8),
}

impl BuiltinIcon {
    /// All 32 built-in material icons bundled into the binary.
    pub const ALL: [Self; 32] = [
        Self::Mora,
        Self::HerosWit,
        Self::MysticEnhancementOre,
        Self::CrownOfInsight,
        Self::Gem(Element::Pyro, 1),
        Self::Gem(Element::Pyro, 2),
        Self::Gem(Element::Pyro, 3),
        Self::Gem(Element::Pyro, 4),
        Self::Gem(Element::Hydro, 1),
        Self::Gem(Element::Hydro, 2),
        Self::Gem(Element::Hydro, 3),
        Self::Gem(Element::Hydro, 4),
        Self::Gem(Element::Anemo, 1),
        Self::Gem(Element::Anemo, 2),
        Self::Gem(Element::Anemo, 3),
        Self::Gem(Element::Anemo, 4),
        Self::Gem(Element::Electro, 1),
        Self::Gem(Element::Electro, 2),
        Self::Gem(Element::Electro, 3),
        Self::Gem(Element::Electro, 4),
        Self::Gem(Element::Dendro, 1),
        Self::Gem(Element::Dendro, 2),
        Self::Gem(Element::Dendro, 3),
        Self::Gem(Element::Dendro, 4),
        Self::Gem(Element::Cryo, 1),
        Self::Gem(Element::Cryo, 2),
        Self::Gem(Element::Cryo, 3),
        Self::Gem(Element::Cryo, 4),
        Self::Gem(Element::Geo, 1),
        Self::Gem(Element::Geo, 2),
        Self::Gem(Element::Geo, 3),
        Self::Gem(Element::Geo, 4),
    ];

    /// Resolves the built-in icon for a fixed material slot, or `None` for customizable slots
    /// or `ElementalGems` when `element` is [`Element::Unknown`].
    #[must_use]
    pub const fn for_fixed_slot(
        group_id: MaterialGroupId,
        element: Element,
        slot_idx: usize,
    ) -> Option<Self> {
        match group_id {
            MaterialGroupId::Mora => Some(Self::Mora),
            MaterialGroupId::HerosWit => Some(Self::HerosWit),
            MaterialGroupId::MysticEnhancementOre => Some(Self::MysticEnhancementOre),
            MaterialGroupId::CrownOfInsight => Some(Self::CrownOfInsight),
            MaterialGroupId::ElementalGems => {
                if matches!(element, Element::Unknown) {
                    return None;
                }
                let tier = match slot_idx {
                    0 => 1,
                    1 => 2,
                    2 => 3,
                    3 => 4,
                    _ => return None,
                };
                Some(Self::Gem(element, tier))
            }
            MaterialGroupId::WorldBoss
            | MaterialGroupId::LocalSpecialty
            | MaterialGroupId::CommonDrops
            | MaterialGroupId::TalentBooks
            | MaterialGroupId::WeeklyBoss
            | MaterialGroupId::WeaponDomain
            | MaterialGroupId::WeaponEliteDrops
            | MaterialGroupId::WeaponCommonDrops => None,
        }
    }

    /// Returns the embedded PNG bytes for this icon, or `&[]` for invalid combinations.
    #[must_use]
    pub const fn png_bytes(self) -> &'static [u8] {
        match self {
            Self::Mora => include_bytes!("../../assets/icons/mora.png"),
            Self::HerosWit => include_bytes!("../../assets/icons/heros_wit.png"),
            Self::MysticEnhancementOre => {
                include_bytes!("../../assets/icons/mystic_enhancement_ore.png")
            }
            Self::CrownOfInsight => include_bytes!("../../assets/icons/crown_of_insight.png"),
            Self::Gem(Element::Pyro, 1) => include_bytes!("../../assets/icons/gem_pyro_1.png"),
            Self::Gem(Element::Pyro, 2) => include_bytes!("../../assets/icons/gem_pyro_2.png"),
            Self::Gem(Element::Pyro, 3) => include_bytes!("../../assets/icons/gem_pyro_3.png"),
            Self::Gem(Element::Pyro, 4) => include_bytes!("../../assets/icons/gem_pyro_4.png"),
            Self::Gem(Element::Hydro, 1) => include_bytes!("../../assets/icons/gem_hydro_1.png"),
            Self::Gem(Element::Hydro, 2) => include_bytes!("../../assets/icons/gem_hydro_2.png"),
            Self::Gem(Element::Hydro, 3) => include_bytes!("../../assets/icons/gem_hydro_3.png"),
            Self::Gem(Element::Hydro, 4) => include_bytes!("../../assets/icons/gem_hydro_4.png"),
            Self::Gem(Element::Anemo, 1) => include_bytes!("../../assets/icons/gem_anemo_1.png"),
            Self::Gem(Element::Anemo, 2) => include_bytes!("../../assets/icons/gem_anemo_2.png"),
            Self::Gem(Element::Anemo, 3) => include_bytes!("../../assets/icons/gem_anemo_3.png"),
            Self::Gem(Element::Anemo, 4) => include_bytes!("../../assets/icons/gem_anemo_4.png"),
            Self::Gem(Element::Electro, 1) => {
                include_bytes!("../../assets/icons/gem_electro_1.png")
            }
            Self::Gem(Element::Electro, 2) => {
                include_bytes!("../../assets/icons/gem_electro_2.png")
            }
            Self::Gem(Element::Electro, 3) => {
                include_bytes!("../../assets/icons/gem_electro_3.png")
            }
            Self::Gem(Element::Electro, 4) => {
                include_bytes!("../../assets/icons/gem_electro_4.png")
            }
            Self::Gem(Element::Dendro, 1) => include_bytes!("../../assets/icons/gem_dendro_1.png"),
            Self::Gem(Element::Dendro, 2) => include_bytes!("../../assets/icons/gem_dendro_2.png"),
            Self::Gem(Element::Dendro, 3) => include_bytes!("../../assets/icons/gem_dendro_3.png"),
            Self::Gem(Element::Dendro, 4) => include_bytes!("../../assets/icons/gem_dendro_4.png"),
            Self::Gem(Element::Cryo, 1) => include_bytes!("../../assets/icons/gem_cryo_1.png"),
            Self::Gem(Element::Cryo, 2) => include_bytes!("../../assets/icons/gem_cryo_2.png"),
            Self::Gem(Element::Cryo, 3) => include_bytes!("../../assets/icons/gem_cryo_3.png"),
            Self::Gem(Element::Cryo, 4) => include_bytes!("../../assets/icons/gem_cryo_4.png"),
            Self::Gem(Element::Geo, 1) => include_bytes!("../../assets/icons/gem_geo_1.png"),
            Self::Gem(Element::Geo, 2) => include_bytes!("../../assets/icons/gem_geo_2.png"),
            Self::Gem(Element::Geo, 3) => include_bytes!("../../assets/icons/gem_geo_3.png"),
            Self::Gem(Element::Geo, 4) => include_bytes!("../../assets/icons/gem_geo_4.png"),
            Self::Gem(_, _) => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_icons_decode_as_non_empty_images() {
        for icon in BuiltinIcon::ALL {
            let bytes = icon.png_bytes();
            assert!(!bytes.is_empty(), "empty PNG bytes for {icon:?}");
            let Ok(img) = image::load_from_memory(bytes) else {
                panic!("failed to decode built-in icon {icon:?}");
            };
            assert!(
                img.width() > 0 && img.height() > 0,
                "zero dimensions for {icon:?}"
            );
        }
    }

    #[test]
    fn for_fixed_slot_maps_fixed_and_custom_groups() {
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::Mora, Element::Unknown, 0),
            Some(BuiltinIcon::Mora)
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::HerosWit, Element::Pyro, 0),
            Some(BuiltinIcon::HerosWit)
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::MysticEnhancementOre, Element::Unknown, 0),
            Some(BuiltinIcon::MysticEnhancementOre)
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::CrownOfInsight, Element::Cryo, 0),
            Some(BuiltinIcon::CrownOfInsight)
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::ElementalGems, Element::Unknown, 0),
            None
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::ElementalGems, Element::Anemo, 2),
            Some(BuiltinIcon::Gem(Element::Anemo, 3))
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::ElementalGems, Element::Anemo, 4),
            None
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::WorldBoss, Element::Pyro, 0),
            None
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::WeaponDomain, Element::Pyro, 0),
            None
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::WeaponEliteDrops, Element::Pyro, 0),
            None
        );
        assert_eq!(
            BuiltinIcon::for_fixed_slot(MaterialGroupId::WeaponCommonDrops, Element::Pyro, 0),
            None
        );
    }

    #[test]
    fn window_icon_decodes_to_256x256_rgba() {
        let Some(icon) = load_window_icon() else {
            panic!("expected APP_ICON_PNG to decode into IconData");
        };
        assert_eq!(icon.width, 256);
        assert_eq!(icon.height, 256);
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
    }

    #[test]
    fn default_profile_avatar_decodes_cleanly() {
        let Ok(img) = image::load_from_memory(DEFAULT_PROFILE_AVATAR_JPG) else {
            panic!("expected DEFAULT_PROFILE_AVATAR_JPG to decode");
        };
        assert_eq!((img.width(), img.height()), (1000, 1000));
    }
}
