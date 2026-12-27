//! Embedded built-in PNG icons for fixed Genshin Impact material categories.

use crate::domain::model::{Element, MaterialGroupId};

/// Embedded 256×256 PNG application window and taskbar icon.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/app_icon.png");

/// Embedded default profile picture bundled from `assets/profile.jpg`.
pub const DEFAULT_PROFILE_AVATAR_JPG: &[u8] = include_bytes!("../../assets/profile.jpg");

/// Key prefix stored in `UserProfile::avatar_fanart_file` for embedded Fan Art avatars.
pub const BUNDLED_FANART_PREFIX: &str = "bundled:";

/// Metadata and embedded bytes for one bundled Fan Art profile picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundledFanArt {
    pub id: &'static str,
    pub label: &'static str,
    pub bytes: &'static [u8],
}

/// All 14 bundled Fan Art profile pictures (`256×256` JPEG) displayed alongside the default avatar.
pub const BUNDLED_FANART: [BundledFanArt; 14] = [
    BundledFanArt {
        id: "arlecchino_1",
        label: "Arlecchino I",
        bytes: include_bytes!("../../assets/avatars/arlecchino_1.jpg"),
    },
    BundledFanArt {
        id: "arlecchino_2",
        label: "Arlecchino II",
        bytes: include_bytes!("../../assets/avatars/arlecchino_2.jpg"),
    },
    BundledFanArt {
        id: "columbina",
        label: "Columbina",
        bytes: include_bytes!("../../assets/avatars/columbina.jpg"),
    },
    BundledFanArt {
        id: "flins",
        label: "Flins",
        bytes: include_bytes!("../../assets/avatars/flins.jpg"),
    },
    BundledFanArt {
        id: "kazuha",
        label: "Kaedehara Kazuha",
        bytes: include_bytes!("../../assets/avatars/kazuha.jpg"),
    },
    BundledFanArt {
        id: "nahida",
        label: "Nahida",
        bytes: include_bytes!("../../assets/avatars/nahida.jpg"),
    },
    BundledFanArt {
        id: "navia",
        label: "Navia",
        bytes: include_bytes!("../../assets/avatars/navia.jpg"),
    },
    BundledFanArt {
        id: "nefer",
        label: "Nefer",
        bytes: include_bytes!("../../assets/avatars/nefer.jpg"),
    },
    BundledFanArt {
        id: "raiden",
        label: "Raiden Shogun",
        bytes: include_bytes!("../../assets/avatars/raiden.jpg"),
    },
    BundledFanArt {
        id: "scaramouche",
        label: "Wanderer",
        bytes: include_bytes!("../../assets/avatars/scaramouche.jpg"),
    },
    BundledFanArt {
        id: "shenhe",
        label: "Shenhe",
        bytes: include_bytes!("../../assets/avatars/shenhe.jpg"),
    },
    BundledFanArt {
        id: "yoimiya_1",
        label: "Yoimiya I",
        bytes: include_bytes!("../../assets/avatars/yoimiya_1.jpg"),
    },
    BundledFanArt {
        id: "yoimiya_2",
        label: "Yoimiya II",
        bytes: include_bytes!("../../assets/avatars/yoimiya_2.jpg"),
    },
    BundledFanArt {
        id: "zhongli",
        label: "Zhongli",
        bytes: include_bytes!("../../assets/avatars/zhongli.jpg"),
    },
];

/// Looks up a bundled Fan Art portrait by its `"bundled:<id>"` storage key.
#[must_use]
pub fn find_bundled_fanart(key: &str) -> Option<&'static BundledFanArt> {
    let id = key.strip_prefix(BUNDLED_FANART_PREFIX)?;
    BUNDLED_FANART.iter().find(|art| art.id == id)
}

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

    #[test]
    fn all_bundled_fanart_avatars_decode_cleanly() {
        let mut seen = std::collections::HashSet::new();
        for art in BUNDLED_FANART {
            assert!(
                seen.insert(art.id),
                "duplicate bundled fanart id: {}",
                art.id
            );
            let key = format!("{BUNDLED_FANART_PREFIX}{}", art.id);
            assert!(find_bundled_fanart(&key).is_some());
            let Ok(img) = image::load_from_memory(art.bytes) else {
                panic!("failed to decode bundled fanart {}", art.id);
            };
            assert_eq!(
                (img.width(), img.height()),
                (256, 256),
                "unexpected size for {}",
                art.id
            );
        }
        assert_eq!(find_bundled_fanart("fan_123.png"), None);
    }
}
