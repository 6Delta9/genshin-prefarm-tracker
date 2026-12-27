//! Zero-copy reader for the embedded offline Genshin catalog asset pack (`GPK1`).

use std::collections::HashMap;
use std::sync::OnceLock;

const PACK_MAGIC: &[u8; 4] = b"GPK1";
const CATALOG_PACK_BYTES: &[u8] = include_bytes!("../../assets/catalog_pack.bin");

static PACK_INDEX: OnceLock<HashMap<&'static str, &'static [u8]>> = OnceLock::new();

fn pack_index() -> &'static HashMap<&'static str, &'static [u8]> {
    PACK_INDEX.get_or_init(|| parse_pack(CATALOG_PACK_BYTES).unwrap_or_default())
}

/// Returns the raw embedded image bytes (JPEG/WebP/PNG) for `key`, if present.
#[must_use]
pub fn get_catalog_asset_bytes(key: &str) -> Option<&'static [u8]> {
    pack_index().get(key).copied()
}

/// Returns the number of entries indexed from the embedded catalog pack.
#[must_use]
pub fn catalog_asset_count() -> usize {
    pack_index().len()
}

fn parse_pack(bytes: &'static [u8]) -> Option<HashMap<&'static str, &'static [u8]>> {
    if bytes.get(0..4) != Some(PACK_MAGIC.as_slice()) {
        return None;
    }

    let mut cursor = 4_usize;
    let count = usize::try_from(read_u32_le(bytes, &mut cursor)?).ok()?;
    let mut map = HashMap::with_capacity(count.min(bytes.len() / 10));

    for _ in 0..count {
        let key_len = usize::from(read_u16_le(bytes, &mut cursor)?);
        let key_end = cursor.checked_add(key_len)?;
        let key_bytes = bytes.get(cursor..key_end)?;
        let key = std::str::from_utf8(key_bytes).ok()?;
        cursor = key_end;

        let offset = usize::try_from(read_u32_le(bytes, &mut cursor)?).ok()?;
        let len = usize::try_from(read_u32_le(bytes, &mut cursor)?).ok()?;
        let blob_end = offset.checked_add(len)?;
        let blob = bytes.get(offset..blob_end)?;
        map.insert(key, blob);
    }

    Some(map)
}

fn read_u16_le(bytes: &[u8], cursor: &mut usize) -> Option<u16> {
    let end = cursor.checked_add(2)?;
    let slice = bytes.get(*cursor..end)?;
    let arr: [u8; 2] = slice.try_into().ok()?;
    *cursor = end;
    Some(u16::from_le_bytes(arr))
}

fn read_u32_le(bytes: &[u8], cursor: &mut usize) -> Option<u32> {
    let end = cursor.checked_add(4)?;
    let slice = bytes.get(*cursor..end)?;
    let arr: [u8; 4] = slice.try_into().ok()?;
    *cursor = end;
    Some(u32::from_le_bytes(arr))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    use crate::domain::catalog::embedded_catalog;

    #[test]
    fn embedded_pack_has_valid_magic_and_entries() {
        assert_eq!(CATALOG_PACK_BYTES.get(0..4), Some(PACK_MAGIC.as_slice()));
        assert!(catalog_asset_count() > 0, "catalog pack must not be empty");
    }

    #[test]
    fn parse_pack_rejects_bad_magic_and_truncated_data() {
        assert!(parse_pack(b"NOPE\x00\x00\x00\x00").is_none());
        assert!(parse_pack(b"GPK1\x01\x00\x00\x00\x04\x00ab").is_none());
    }

    #[test]
    fn all_referenced_catalog_assets_exist_and_decode() {
        let catalog = embedded_catalog();
        assert!(!catalog.characters.is_empty(), "catalog characters empty");
        assert!(!catalog.weapons.is_empty(), "catalog weapons empty");

        let mut keys: HashSet<&str> = HashSet::new();
        for character in &catalog.characters {
            keys.insert(&character.poster_key);
            if let Some(ref mat) = character.world_boss {
                keys.insert(&mat.icon_key);
            }
            if let Some(ref mat) = character.local_specialty {
                keys.insert(&mat.icon_key);
            }
            for mat in &character.common_drops {
                keys.insert(&mat.icon_key);
            }
            for mat in &character.talent_books {
                keys.insert(&mat.icon_key);
            }
            if let Some(ref mat) = character.weekly_boss {
                keys.insert(&mat.icon_key);
            }
        }
        for weapon in &catalog.weapons {
            keys.insert(&weapon.icon_key);
            for mat in &weapon.domain_materials {
                keys.insert(&mat.icon_key);
            }
            for mat in &weapon.elite_drops {
                keys.insert(&mat.icon_key);
            }
            for mat in &weapon.common_drops {
                keys.insert(&mat.icon_key);
            }
        }

        let mut missing = Vec::new();
        let mut undecodable = Vec::new();
        for key in keys {
            let Some(bytes) = get_catalog_asset_bytes(key) else {
                missing.push(key);
                continue;
            };
            match image::load_from_memory(bytes) {
                Ok(img) if img.width() > 0 && img.height() > 0 => {}
                Ok(_) => undecodable.push((key, "zero dimensions".to_owned())),
                Err(err) => undecodable.push((key, err.to_string())),
            }
        }

        assert!(
            missing.is_empty(),
            "missing catalog asset keys: {missing:?}"
        );
        assert!(
            undecodable.is_empty(),
            "undecodable catalog assets: {undecodable:?}"
        );

        // Guard against opaque black-background character poster regressions.
        let mut opaque_posters = Vec::new();
        for character in catalog.characters.iter().take(5) {
            let Some(bytes) = get_catalog_asset_bytes(&character.poster_key) else {
                opaque_posters.push(character.poster_key.as_str());
                continue;
            };
            let Ok(img) = image::load_from_memory(bytes) else {
                opaque_posters.push(character.poster_key.as_str());
                continue;
            };
            let rgba = img.to_rgba8();
            if !rgba.pixels().any(|p| p[3] < 250) {
                opaque_posters.push(character.poster_key.as_str());
            }
        }
        assert!(
            opaque_posters.is_empty(),
            "sampled character posters lack transparency: {opaque_posters:?}"
        );
    }
}
