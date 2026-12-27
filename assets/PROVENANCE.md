# Bundled Catalog Asset Provenance

This directory contains a pre-generated offline catalog (v2.2.0) and compressed binary
image pack embedded into `genshin-tracker` at compile time. The desktop app makes
**zero runtime network requests** for catalog data or artwork.

## Source APIs & CDNs

- Metadata (characters, ascension/talent materials, weapons & weapon ascension materials):
  - `https://gi.yatta.moe/api/v2/en/avatar`
  - `https://gi.yatta.moe/api/v2/en/avatar/<id>`
  - `https://gi.yatta.moe/api/v2/en/material`
  - `https://gi.yatta.moe/api/v2/en/weapon`
  - `https://gi.yatta.moe/api/v2/en/weapon/<id>`
- Character portraits (primary, true-color 32-bit RGBA):
  - `https://enka.network/ui/<icon>.png`
- Character portrait fallback:
  - `https://gi.yatta.moe/assets/UI/<icon>.png`
- Material icons, weapon icons, and fixed Mystic Enhancement Ore icon:
  - `https://gi.yatta.moe/assets/UI/<icon>.png`
  - `https://gi.yatta.moe/assets/UI/UI_ItemIcon_104013.png` -> `assets/icons/mystic_enhancement_ore.png` (128x128 RGBA PNG)

## Profile Pictures & Fan Art Policy

- **Default Profile Picture:** `assets/profile.jpg` (user-supplied local artwork bundled directly into the app).
- **Bundled Fan Art Avatars (`assets/avatars/`):** 14 user-supplied profile portraits (cropped square around faces and resized to `256x256` JPEG, total `388,028` bytes), bundled offline alongside `assets/profile.jpg` (15 total built-in avatars):
  - `arlecchino_1.jpg` (Arlecchino I)
  - `arlecchino_2.jpg` (Arlecchino II)
  - `columbina.jpg` (Columbina)
  - `flins.jpg` (Flins)
  - `kazuha.jpg` (Kaedehara Kazuha)
  - `nahida.jpg` (Nahida)
  - `navia.jpg` (Navia)
  - `nefer.jpg` (Nefer)
  - `raiden.jpg` (Raiden Shogun)
  - `scaramouche.jpg` (Wanderer)
  - `shenhe.jpg` (Shenhe)
  - `yoimiya_1.jpg` (Yoimiya I)
  - `yoimiya_2.jpg` (Yoimiya II)
  - `zhongli.jpg` (Zhongli)
- **Local Gallery:** Users can also import additional portraits anytime into `Documents\Genshin Tracker\fanart\` using **+ Add Fan Art...** inside the picker.

## Rights & Trademark Notice

All Genshin Impact character names, artwork, material names/icons, and weapon
names/icons are intellectual property of **miHoYo / HoYoverse (Cognosphere Pte. Ltd.)**.
This project is an unofficial, non-commercial personal resource tracker and is not
affiliated with or endorsed by HoYoverse.

## Bundled Snapshot Summary

- **Catalog schema:** `2.2.0`
- **Characters:** 131 playable elemental characters
- **Weapons:** 246 (3★–5★, full ascension materials included)
- **Referenced unique material icons:** 483
- **Transparent RGBA portraits:** 131 / 131 (`256x256` 1:1 WebP)
- **Encoding:** portraits: 256x256 RGBA WebP q88, icons: 96x96 RGBA WebP q84
- **`assets/icons/mystic_enhancement_ore.png`:** 17,927 bytes (128x128 RGBA PNG)
- **`assets/catalog.json`:** 736,990 bytes
- **`assets/catalog_pack.bin`:** 5,519,678 bytes (`GPK1` little-endian pack)
- **Missing assets:** 0
- **Enka portrait fallbacks:** 0

### Exclusions & Deduplication

- Deduplicated Female Traveler variant: 10000007-anemo (Traveler, element=Anemo)
- Deduplicated Female Traveler variant: 10000007-cryo (Traveler, element=Cryo)
- Deduplicated Female Traveler variant: 10000007-dendro (Traveler, element=Dendro)
- Deduplicated Female Traveler variant: 10000007-electro (Traveler, element=Electro)
- Deduplicated Female Traveler variant: 10000007-geo (Traveler, element=Geo)
- Deduplicated Female Traveler variant: 10000007-hydro (Traveler, element=Hydro)
- Deduplicated Female Traveler variant: 10000007-pyro (Traveler, element=Pyro)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 310001 (Serpent Devourer)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 310002 (Serpent Devourer - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 310003 (Golden Bough of Nemorensis)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 310004 (Golden Bough of Nemorensis - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 320001 (Ardent Storm)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 320002 (Ardent Storm - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 320003 (Silver Radiance of Gradlon)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 320004 (Silver Radiance of Gradlon - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 330001 (Shattered Moon)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 330002 (Shattered Moon - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 330003 (Starlight of Fylkir)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 330004 (Starlight of Fylkir - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 340001 (Hallowed Fetters)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 340002 (Hallowed Fetters - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 340003 (Dawnstar of Shahar)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 340004 (Dawnstar of Shahar - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 350001 (Starpiercer)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 350002 (Starpiercer - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 350003 (Yayu)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 350004 (Yayu - Sublimation)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 380001 (Phantasmal Gift: Star Omen)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 380002 (Super Awesome Magic Key)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 380003 (A Touch of Frost in Scorching Summer!)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 390001 (Unbreakable: Durandarte)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 390002 (Exaiphanes Blade: First Light)
- Excluded cosmetic weapon skin (isWeaponSkin=true): 390003 (Exaiphanes Blade: Brilliance)
- Excluded non-elemental UGC mannequin: 10000117 (Manekin)
- Excluded non-elemental UGC mannequin: 10000118 (Manekina)

## Regeneration

Requires Python 3.13+ and Pillow:

```bash
python scripts/sync_genshin_catalog.py
```

Full diagnostics are written to `assets/catalog_report.txt`.
