#!/usr/bin/env python3
"""Synchronize the bundled offline Genshin Impact catalog and binary asset pack.

Fetches character, material, and weapon metadata from gi.yatta.moe and portrait
artwork from enka.network (with gi.yatta.moe fallback), then writes:
  - assets/catalog.json                (schema v2.2.0)
  - assets/catalog_pack.bin            (GPK1 little-endian binary pack)
  - assets/icons/mystic_enhancement_ore.png (128x128 fixed universal icon)
  - assets/catalog_report.txt
  - assets/PROVENANCE.md

Usage:
    python scripts/sync_genshin_catalog.py
"""

from __future__ import annotations

import io
import json
import struct
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
from typing import Any

from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent
ASSETS_DIR = REPO_ROOT / "assets"
ICONS_DIR = ASSETS_DIR / "icons"
CATALOG_JSON_PATH = ASSETS_DIR / "catalog.json"
PACK_BIN_PATH = ASSETS_DIR / "catalog_pack.bin"
MYSTIC_ORE_ICON_PATH = ICONS_DIR / "mystic_enhancement_ore.png"
REPORT_PATH = ASSETS_DIR / "catalog_report.txt"
PROVENANCE_PATH = ASSETS_DIR / "PROVENANCE.md"

API_BASE = "https://gi.yatta.moe/api/v2/en"
YATTA_UI_BASE = "https://gi.yatta.moe/assets/UI"
ENKA_UI_BASE = "https://enka.network/ui"
MYSTIC_ORE_URL = f"{YATTA_UI_BASE}/UI_ItemIcon_104013.png"

USER_AGENT = "Mozilla/5.0"
MAX_WORKERS = 12
REQUEST_TIMEOUT = 20
MAX_RETRIES = 3

CROWN_ID = "104319"
EXCLUDED_MANEKIN_IDS = {"10000117", "10000118"}
TRAVELER_KEEP_PREFIX = "10000005-"
TRAVELER_DROP_PREFIX = "10000007-"

ELEMENT_MAP = {
    "Fire": "Pyro",
    "Water": "Hydro",
    "Wind": "Anemo",
    "Electric": "Electro",
    "Grass": "Dendro",
    "Ice": "Cryo",
    "Rock": "Geo",
}

WEAPON_TYPE_MAP = {
    "WEAPON_SWORD_ONE_HAND": "Sword",
    "WEAPON_CLAYMORE": "Claymore",
    "WEAPON_POLE": "Polearm",
    "WEAPON_CATALYST": "Catalyst",
    "WEAPON_BOW": "Bow",
}

RANK_TO_RARITY = {
    1: "One",
    2: "Two",
    3: "Three",
    4: "Four",
    5: "Five",
}

ELEMENT_ORDER = ["Anemo", "Geo", "Electro", "Dendro", "Hydro", "Pyro", "Cryo"]


def fetch_bytes(url: str, retries: int = MAX_RETRIES) -> bytes:
    """Fetch raw bytes from URL with User-Agent header and retry backoff."""
    last_err: Exception | None = None
    for attempt in range(retries):
        req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
        try:
            with urllib.request.urlopen(req, timeout=REQUEST_TIMEOUT) as resp:
                return resp.read()
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            last_err = exc
            if isinstance(exc, urllib.error.HTTPError) and exc.code == 404:
                raise
            time.sleep(0.5 * (attempt + 1))
    raise RuntimeError(f"Failed to fetch {url}: {last_err}")


def fetch_json(url: str) -> dict[str, Any]:
    """Fetch and parse JSON response."""
    raw = fetch_bytes(url)
    return json.loads(raw.decode("utf-8"))


def rank_to_rarity(rank: int | None) -> str:
    """Map integer star rank (1..=5) to Rust StarRarity enum variant name."""
    if rank is None:
        return "One"
    return RANK_TO_RARITY.get(int(rank), "One")


def derive_talent_book_group_name(books: list[dict[str, Any]]) -> str:
    """Turn 'Teachings of Elegance' into 'Elegance Books'."""
    if not books:
        return "Talent Books"
    first_name = books[0]["name"]
    for prefix in ("Teachings of ", "Guide to ", "Philosophies of "):
        if first_name.startswith(prefix):
            series = first_name[len(prefix) :].strip()
            if series:
                return f"{series} Books"
    return "Talent Books"


def derive_common_group_name(drops: list[dict[str, Any]]) -> str:
    """Derive a concise readable group label from 3 enemy drop tiers."""
    if not drops:
        return "Common Enemy Drops"
    words_list = [d["name"].split() for d in drops]
    common_suffix: list[str] = []
    min_len = min(len(w) for w in words_list)
    for idx in range(1, min_len + 1):
        word = words_list[0][-idx]
        if all(w[-idx].lower() == word.lower() for w in words_list[1:]):
            common_suffix.append(word)
        else:
            break
    if common_suffix:
        suffix = " ".join(reversed(common_suffix))
        if not suffix.endswith("s"):
            if suffix.endswith(("sh", "ch", "x", "z")):
                suffix += "es"
            elif suffix.endswith("y") and len(suffix) > 1 and suffix[-2].lower() not in "aeiou":
                suffix = suffix[:-1] + "ies"
            else:
                suffix += "s"
        return suffix
    return f"{drops[0]['name']} Drops"


def derive_domain_group_name(domain_mats: list[dict[str, Any]]) -> str:
    """Derive a concise weapon domain series label from the 4 tier names."""
    if not domain_mats:
        return "Weapon Domain Materials"
    first_name = domain_mats[0]["name"]
    prefixes = (
        "Tile of ",
        "Debris of ",
        "Fragment of ",
        "Scattered Piece of ",
        "Luminous Sands from ",
        "Lustrous Stone from ",
        "Relic from ",
        "Divine Body from ",
        "Grain of ",
        "Piece of ",
        "Bit of ",
        "Chunk of ",
        "Mist Veiled ",
        "Copper Talisman of ",
        "Iron Talisman of ",
        "Silver Talisman of ",
        "Golden Talisman of ",
        "Coral Branch of ",
        "Jeweled Branch of ",
        "Jade Branch of ",
        "Golden Branch of ",
        "Narukami's ",
        "Mask of ",
        "Oasis Garden's ",
        "Echo of ",
        "Dross of ",
        "Broken Goblet of ",
        "Night-Wind's ",
        "Delirious ",
        "Blazing ",
        "Artful Device ",
        "Ember of ",
        "Sundered ",
    )
    def strip_leading_article(label: str) -> str:
        low = label.lower()
        for article in ("the ", "an ", "a "):
            if low.startswith(article):
                return label[len(article) :].strip()
        return label

    for prefix in prefixes:
        if first_name.startswith(prefix):
            rest = first_name[len(prefix) :].strip()
            for tail in ("'s Tower", "'s City", "'s Epic", "'s Dream"):
                if rest.endswith(tail):
                    rest = rest[: -len(tail)].strip()
            rest = strip_leading_article(rest)
            if rest:
                return rest
    # Fallback: extract phrase after " of " and drop leading articles.
    if " of " in first_name:
        after_of = strip_leading_article(first_name.split(" of ", 1)[1].strip())
        if after_of:
            return after_of
    return strip_leading_article(first_name)


def make_mat_ref(mat_id: str, materials: dict[str, Any]) -> dict[str, Any] | None:
    """Create a CatalogMaterialRef dict from /material lookup."""
    info = materials.get(mat_id)
    if not isinstance(info, dict):
        return None
    return {
        "id": mat_id,
        "name": info.get("name", f"Material {mat_id}"),
        "rarity": rank_to_rarity(info.get("rank")),
        "icon_key": f"mat:{mat_id}",
    }


def extract_character_materials(
    char_id: str,
    detail: dict[str, Any],
    materials: dict[str, Any],
    is_traveler: bool,
) -> tuple[dict[str, Any], list[str]]:
    """Extract canonical material references for a character detail payload."""
    notes: list[str] = []

    promote_list = detail.get("upgrade", {}).get("promote", [])
    promote_counts: dict[str, list[int]] = {}
    for entry in promote_list:
        if not isinstance(entry, dict):
            continue
        cost_items = entry.get("costItems") or {}
        for mid, cnt in cost_items.items():
            promote_counts.setdefault(str(mid), []).append(int(cnt))

    talent_dict = detail.get("talent") or {}
    talent_items: dict[str, set[int]] = {}
    for tv in talent_dict.values():
        if not isinstance(tv, dict):
            continue
        t_promote = tv.get("promote") or {}
        if not isinstance(t_promote, dict):
            continue
        for lv_str, lp in t_promote.items():
            if not isinstance(lp, dict):
                continue
            cost_items = lp.get("costItems") or {}
            try:
                lv = int(lv_str)
            except ValueError:
                lv = 0
            for mid in cost_items:
                talent_items.setdefault(str(mid), set()).add(lv)

    # 1. Local specialty: rank 1 ascension item with counts [3,10,20,30,45,60] or rank 1.
    local_specialty_id: str | None = None
    for mid, counts in sorted(promote_counts.items()):
        if mid.startswith("1041") or mid.startswith("112") or mid.startswith("113"):
            continue
        info = materials.get(mid, {})
        if sorted(counts) == [3, 10, 20, 30, 45, 60] or info.get("rank") == 1:
            local_specialty_id = mid
            break

    # 2. World boss: rank 4 ascension item in 113xxx.
    world_boss_id: str | None = None
    for mid in sorted(promote_counts):
        if mid.startswith("1041") or mid == local_specialty_id or mid.startswith("112"):
            continue
        info = materials.get(mid, {})
        if info.get("rank") == 4 and mid.startswith("113"):
            world_boss_id = mid
            break
    if world_boss_id is None and not is_traveler:
        for mid in sorted(promote_counts):
            if mid.startswith("1041") or mid == local_specialty_id or mid.startswith("112"):
                continue
            info = materials.get(mid, {})
            if info.get("rank") == 4:
                world_boss_id = mid
                break

    # 3. Common drops: 3 tiers from ascension promote (prefer 112xxx).
    common_ids = [
        mid
        for mid in sorted(promote_counts)
        if mid.startswith("112") and mid != local_specialty_id and mid != world_boss_id
    ]
    if len(common_ids) != 3:
        t_common = [mid for mid in sorted(talent_items) if mid.startswith("112")]
        merged = sorted(set(common_ids) | set(t_common))
        if len(merged) >= 3:
            common_ids = merged[:3]
    common_ids.sort(key=lambda mid: (int(materials.get(mid, {}).get("rank", 0)), int(mid)))
    if len(common_ids) > 3:
        common_ids = common_ids[:3]

    # 4. Talent books: 1043xx excluding Crown 104319.
    book_ids = [
        mid for mid in sorted(talent_items) if mid.startswith("1043") and mid != CROWN_ID
    ]
    book_ids.sort(key=lambda mid: int(mid))
    if is_traveler and len(book_ids) > 3:
        by_rank: dict[int, list[str]] = {}
        for mid in book_ids:
            r = int(materials.get(mid, {}).get("rank", 0))
            by_rank.setdefault(r, []).append(mid)
        primary_trio = []
        for r in (2, 3, 4):
            if by_rank.get(r):
                primary_trio.append(by_rank[r][0])
        if len(primary_trio) == 3:
            book_ids = primary_trio
            notes.append("Traveler cycles 3 regional book series; recorded primary trio")
        else:
            book_ids = book_ids[:3]
    elif len(book_ids) > 3:
        notes.append(f"More than 3 talent books found ({book_ids}); kept first 3")
        book_ids = book_ids[:3]
    book_ids.sort(key=lambda mid: (int(materials.get(mid, {}).get("rank", 0)), int(mid)))

    # 5. Weekly boss: rank 5 talent promote item (113xxx, excluding Crown).
    weekly_boss_id: str | None = None
    for mid in sorted(talent_items):
        if mid == CROWN_ID:
            continue
        info = materials.get(mid, {})
        if info.get("rank") == 5 and (mid.startswith("113") or max(talent_items[mid], default=0) >= 7):
            weekly_boss_id = mid
            break

    world_boss = make_mat_ref(world_boss_id, materials) if world_boss_id else None
    local_specialty = make_mat_ref(local_specialty_id, materials) if local_specialty_id else None
    common_drops = [r for mid in common_ids if (r := make_mat_ref(mid, materials)) is not None]
    talent_books = [r for mid in book_ids if (r := make_mat_ref(mid, materials)) is not None]
    weekly_boss = make_mat_ref(weekly_boss_id, materials) if weekly_boss_id else None

    if not is_traveler:
        missing = []
        if world_boss is None:
            missing.append("world_boss")
        if local_specialty is None:
            missing.append("local_specialty")
        if len(common_drops) != 3:
            missing.append(f"common_drops({len(common_drops)})")
        if len(talent_books) != 3:
            missing.append(f"talent_books({len(talent_books)})")
        if weekly_boss is None:
            missing.append("weekly_boss")
        if missing:
            notes.append(f"Incomplete material mapping: {', '.join(missing)}")

    return (
        {
            "world_boss": world_boss,
            "local_specialty": local_specialty,
            "common_group_name": derive_common_group_name(common_drops),
            "common_drops": common_drops,
            "talent_book_group_name": derive_talent_book_group_name(talent_books),
            "talent_books": talent_books,
            "weekly_boss": weekly_boss,
        },
        notes,
    )


def extract_weapon_materials(
    wid: str,
    detail: dict[str, Any],
    materials: dict[str, Any],
) -> tuple[dict[str, Any], list[str]]:
    """Extract canonical domain/elite/common ascension materials from /weapon/<id>."""
    notes: list[str] = []
    promote_list = detail.get("upgrade", {}).get("promote", [])

    domain_ids: set[str] = set()
    elite_ids: list[str] = []
    common_ids: list[str] = []

    for entry in promote_list:
        if not isinstance(entry, dict):
            continue
        for mid in entry.get("costItems") or {}:
            ms = str(mid)
            if ms.startswith("114"):
                domain_ids.add(ms)

    # Partition 112xxx deterministically by promote slot and rank:
    # A1 (promote[1]): elite rank 2, common rank 1
    # A3 (promote[3]): elite rank 3, common rank 2
    # A5 (promote[5]): elite rank 4, common rank 3
    slot_specs = [(1, 2, 1), (3, 3, 2), (5, 4, 3)]
    for p_idx, elite_rank, common_rank in slot_specs:
        if p_idx >= len(promote_list) or not isinstance(promote_list[p_idx], dict):
            continue
        cost_items = promote_list[p_idx].get("costItems") or {}
        tier_112 = [str(mid) for mid in cost_items if str(mid).startswith("112")]
        e_match = [mid for mid in tier_112 if int(materials.get(mid, {}).get("rank", 0)) == elite_rank]
        c_match = [mid for mid in tier_112 if int(materials.get(mid, {}).get("rank", 0)) == common_rank]
        if e_match:
            elite_ids.append(e_match[0])
        if c_match:
            common_ids.append(c_match[0])

    # Fallback if promote slots had unusual indices
    if len(elite_ids) != 3 or len(common_ids) != 3:
        notes.append(
            f"Non-standard weapon promote layout (elite={elite_ids}, common={common_ids})"
        )

    sorted_domain_ids = sorted(
        domain_ids,
        key=lambda mid: (int(materials.get(mid, {}).get("rank", 0)), int(mid)),
    )
    domain_mats = [r for mid in sorted_domain_ids if (r := make_mat_ref(mid, materials)) is not None]
    elite_drops = [r for mid in elite_ids if (r := make_mat_ref(mid, materials)) is not None]
    common_drops = [r for mid in common_ids if (r := make_mat_ref(mid, materials)) is not None]

    missing = []
    if len(domain_mats) != 4:
        missing.append(f"domain_materials({len(domain_mats)})")
    if len(elite_drops) != 3:
        missing.append(f"elite_drops({len(elite_drops)})")
    if len(common_drops) != 3:
        missing.append(f"common_drops({len(common_drops)})")
    if missing:
        notes.append(f"Incomplete weapon material mapping: {', '.join(missing)}")

    return (
        {
            "domain_group_name": derive_domain_group_name(domain_mats),
            "domain_materials": domain_mats,
            "elite_group_name": derive_common_group_name(elite_drops),
            "elite_drops": elite_drops,
            "common_group_name": derive_common_group_name(common_drops),
            "common_drops": common_drops,
        },
        notes,
    )


def encode_poster(raw: bytes, quality: int = 88) -> tuple[bytes, bool, dict[str, float]]:
    """Preserve true 1:1 256x256 RGBA WebP proportions and compute auto-framing metadata."""
    canvas_size = 256

    with Image.open(io.BytesIO(raw)) as src:
        img = src.convert("RGBA")

        # Clean imperceptible alpha halo noise ONLY (alpha <= 4 -> 0), preserving dark art pixels.
        alpha = img.getchannel("A")
        alpha_clean = alpha.point(lambda a: 0 if a <= 4 else a)
        img.putalpha(alpha_clean)

        if img.size != (canvas_size, canvas_size):
            cw, ch = img.size
            scale = min(canvas_size / max(cw, 1), canvas_size / max(ch, 1))
            new_w = max(1, min(canvas_size, round(cw * scale)))
            new_h = max(1, min(canvas_size, round(ch * scale)))
            img = img.resize((new_w, new_h), Image.Resampling.LANCZOS)
            canvas = Image.new("RGBA", (canvas_size, canvas_size), (0, 0, 0, 0))
            paste_x = (canvas_size - new_w) // 2
            paste_y = (canvas_size - new_h) // 2
            canvas.paste(img, (paste_x, paste_y), img)
        else:
            canvas = img

        final_alpha = canvas.getchannel("A")
        extrema = final_alpha.getextrema()
        has_transparency = bool(extrema is not None and extrema[0] < 255)

        mask = final_alpha.point(lambda a: 255 if a > 12 else 0)
        bbox = mask.getbbox()
        if bbox is not None:
            x0, y0, x1, _y1 = bbox
            art_offset_x = round(max(-0.10, min(0.10, (128.0 - (x0 + x1) * 0.5) / 256.0)), 4)
            if y0 <= 4:
                art_offset_y = 0.02
            elif y0 >= 22:
                art_offset_y = round(max(-0.06, min(0.0, -(y0 - 16.0) / 256.0)), 4)
            else:
                art_offset_y = 0.0
        else:
            art_offset_x = 0.0
            art_offset_y = 0.0

        framing = {
            "art_offset_x": art_offset_x,
            "art_offset_y": art_offset_y,
            "art_scale": 1.0,
        }

        buf = io.BytesIO()
        canvas.save(buf, format="WEBP", quality=quality, method=4)
        return buf.getvalue(), has_transparency, framing


def encode_icon(raw: bytes, size: int = 96, quality: int = 84) -> bytes:
    """Fit icon into square RGBA canvas and encode as WebP."""
    with Image.open(io.BytesIO(raw)) as img:
        img = img.convert("RGBA")
        img.thumbnail((size, size), Image.Resampling.LANCZOS)
        if img.size != (size, size):
            canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
            ox = (size - img.width) // 2
            oy = (size - img.height) // 2
            canvas.paste(img, (ox, oy), img)
            img = canvas
        buf = io.BytesIO()
        img.save(buf, format="WEBP", quality=quality, method=4)
        return buf.getvalue()


def save_mystic_ore_icon() -> int:
    """Download and save the fixed 128x128 RGBA Mystic Enhancement Ore icon."""
    ICONS_DIR.mkdir(parents=True, exist_ok=True)
    raw = fetch_bytes(MYSTIC_ORE_URL)
    with Image.open(io.BytesIO(raw)) as img:
        img = img.convert("RGBA")
        img = img.resize((128, 128), Image.Resampling.LANCZOS)
        img.save(MYSTIC_ORE_ICON_PATH, format="PNG", optimize=True)
    return MYSTIC_ORE_ICON_PATH.stat().st_size


def write_gpk1(entries: dict[str, bytes], dest: Path) -> int:
    """Write GPK1 little-endian binary asset pack and return byte size."""
    sorted_keys = sorted(entries.keys())
    header_size = 4 + 4  # magic + count
    for key in sorted_keys:
        key_bytes = key.encode("utf-8")
        header_size += 2 + len(key_bytes) + 4 + 4

    index_buf = bytearray()
    blob_buf = bytearray()
    offset = header_size
    for key in sorted_keys:
        key_bytes = key.encode("utf-8")
        blob = entries[key]
        index_buf.extend(struct.pack("<H", len(key_bytes)))
        index_buf.extend(key_bytes)
        index_buf.extend(struct.pack("<II", offset, len(blob)))
        blob_buf.extend(blob)
        offset += len(blob)

    out = bytearray(b"GPK1")
    out.extend(struct.pack("<I", len(sorted_keys)))
    out.extend(index_buf)
    out.extend(blob_buf)
    dest.write_bytes(out)
    return len(out)


def main() -> int:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    ICONS_DIR.mkdir(parents=True, exist_ok=True)
    report_lines: list[str] = []

    print("[1/6] Fetching avatar, material, and weapon indices + Mystic Ore icon...")
    avatars_raw = fetch_json(f"{API_BASE}/avatar")["data"]["items"]
    materials_raw = fetch_json(f"{API_BASE}/material")["data"]["items"]
    weapons_raw = fetch_json(f"{API_BASE}/weapon")["data"]["items"]
    mystic_ore_size = save_mystic_ore_icon()

    selected_avatars: list[tuple[str, dict[str, Any], bool]] = []
    exclusions: list[str] = []
    for raw_id, meta in avatars_raw.items():
        aid = str(raw_id)
        name = meta.get("name", aid)
        elem_raw = meta.get("element")
        if aid in EXCLUDED_MANEKIN_IDS:
            exclusions.append(f"Excluded non-elemental UGC mannequin: {aid} ({name})")
            continue
        if elem_raw not in ELEMENT_MAP:
            exclusions.append(f"Excluded non-elemental avatar: {aid} ({name}, element={elem_raw})")
            continue
        if aid.startswith(TRAVELER_DROP_PREFIX):
            exclusions.append(
                f"Deduplicated Female Traveler variant: {aid} ({name}, element={ELEMENT_MAP[elem_raw]})"
            )
            continue
        is_traveler = aid.startswith(TRAVELER_KEEP_PREFIX)
        selected_avatars.append((aid, meta, is_traveler))

    selected_weapons: list[tuple[str, dict[str, Any]]] = [
        (str(raw_id), meta)
        for raw_id, meta in weapons_raw.items()
        if int(meta.get("rank") or 0) in (3, 4, 5)
    ]

    print(
        f"[2/6] Fetching detail JSON for {len(selected_avatars)} characters "
        f"and {len(selected_weapons)} weapons..."
    )
    char_details: dict[str, dict[str, Any]] = {}
    wpn_details: dict[str, dict[str, Any]] = {}
    with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
        c_futs = {
            pool.submit(fetch_json, f"{API_BASE}/avatar/{aid}"): aid
            for aid, _, _ in selected_avatars
        }
        w_futs = {
            pool.submit(fetch_json, f"{API_BASE}/weapon/{wid}"): wid
            for wid, _ in selected_weapons
        }
        for fut in as_completed(c_futs):
            aid = c_futs[fut]
            char_details[aid] = fut.result()["data"]
        for fut in as_completed(w_futs):
            wid = w_futs[fut]
            wpn_details[wid] = fut.result()["data"]

    characters: list[dict[str, Any]] = []
    referenced_mat_ids: set[str] = set()
    mapping_notes: list[str] = []
    poster_icon_map: dict[str, str] = {}

    for aid, meta, is_traveler in selected_avatars:
        detail = char_details[aid]
        elem = ELEMENT_MAP[meta["element"]]
        weapon_type = WEAPON_TYPE_MAP.get(meta.get("weaponType", ""), "Unknown")
        display_name = f"Traveler ({elem})" if is_traveler else meta.get("name", aid)
        release_ts = int(meta.get("release") or 0)
        is_five_star = int(meta.get("rank") or 0) >= 5
        icon_name = meta.get("icon") or detail.get("icon") or ""
        poster_key = f"char:{aid}"
        poster_icon_map[aid] = icon_name

        mat_bundle, notes = extract_character_materials(aid, detail, materials_raw, is_traveler)
        for note in notes:
            mapping_notes.append(f"char {aid} ({display_name}): {note}")

        for key in ("world_boss", "local_specialty", "weekly_boss"):
            if mat_bundle[key]:
                referenced_mat_ids.add(mat_bundle[key]["id"])
        for list_key in ("common_drops", "talent_books"):
            for ref in mat_bundle[list_key]:
                referenced_mat_ids.add(ref["id"])

        characters.append(
            {
                "id": aid,
                "name": display_name,
                "element": elem,
                "is_five_star": is_five_star,
                "weapon_type": weapon_type,
                "release_ts": release_ts,
                "poster_key": poster_key,
                **mat_bundle,
            }
        )

    characters.sort(
        key=lambda c: (
            -int(c["release_ts"]),
            ELEMENT_ORDER.index(c["element"]) if c["element"] in ELEMENT_ORDER else 99,
            c["name"],
        )
    )

    weapons: list[dict[str, Any]] = []
    weapon_icon_map: dict[str, str] = {}
    weapon_notes: list[str] = []
    for wid, meta in selected_weapons:
        detail = wpn_details[wid]
        if detail.get("isWeaponSkin"):
            exclusions.append(
                f"Excluded cosmetic weapon skin (isWeaponSkin=true): {wid} ({meta.get('name', wid)})"
            )
            continue
        rank = int(meta.get("rank") or 0)
        weapon_icon_map[wid] = meta.get("icon", "")
        wpn_name = meta.get("name", wid)
        wpn_mats, notes = extract_weapon_materials(wid, detail, materials_raw)
        for note in notes:
            weapon_notes.append(f"wpn {wid} ({wpn_name}): {note}")
        for list_key in ("domain_materials", "elite_drops", "common_drops"):
            for ref in wpn_mats[list_key]:
                referenced_mat_ids.add(ref["id"])
        weapons.append(
            {
                "id": wid,
                "name": wpn_name,
                "weapon_type": WEAPON_TYPE_MAP.get(meta.get("type", ""), "Unknown"),
                "rarity": rank_to_rarity(rank),
                "icon_key": f"wpn:{wid}",
                **wpn_mats,
            }
        )
    rarity_order = {"Five": 0, "Four": 1, "Three": 2, "Two": 3, "One": 4}
    weapons.sort(key=lambda w: (rarity_order.get(w["rarity"], 9), w["weapon_type"], w["name"]))

    print(
        f"[3/6] Downloading & encoding {len(characters)} RGBA posters, "
        f"{len(referenced_mat_ids)} material icons, {len(weapons)} weapon icons..."
    )
    poster_raw: dict[str, bytes] = {}
    poster_fallbacks: list[str] = []
    missing_assets: list[str] = []

    def dl_poster(aid: str, icon_name: str) -> tuple[str, bytes | None, bool]:
        if not icon_name:
            return aid, None, False
        enka_url = f"{ENKA_UI_BASE}/{icon_name}.png"
        try:
            return aid, fetch_bytes(enka_url), False
        except Exception:
            yatta_url = f"{YATTA_UI_BASE}/{icon_name}.png"
            try:
                return aid, fetch_bytes(yatta_url), True
            except Exception:
                return aid, None, True

    def dl_yatta_icon(key: str, icon_name: str) -> tuple[str, bytes | None]:
        if not icon_name:
            return key, None
        try:
            return key, fetch_bytes(f"{YATTA_UI_BASE}/{icon_name}.png")
        except Exception:
            return key, None

    mat_raw: dict[str, bytes] = {}
    wpn_raw: dict[str, bytes] = {}

    with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
        f_posters = [
            pool.submit(dl_poster, aid, icon) for aid, icon in poster_icon_map.items()
        ]
        f_mats = [
            pool.submit(dl_yatta_icon, mid, materials_raw.get(mid, {}).get("icon", ""))
            for mid in sorted(referenced_mat_ids)
        ]
        f_wpns = [
            pool.submit(dl_yatta_icon, wid, icon) for wid, icon in weapon_icon_map.items()
        ]

        for fut in as_completed(f_posters):
            aid, data, used_fallback = fut.result()
            if data is None:
                missing_assets.append(f"char:{aid} ({poster_icon_map[aid]})")
            else:
                poster_raw[aid] = data
                if used_fallback:
                    poster_fallbacks.append(f"char:{aid} ({poster_icon_map[aid]})")

        for fut in as_completed(f_mats):
            mid, data = fut.result()
            if data is None:
                missing_assets.append(f"mat:{mid}")
            else:
                mat_raw[mid] = data

        for fut in as_completed(f_wpns):
            wid, data = fut.result()
            if data is None:
                missing_assets.append(f"wpn:{wid}")
            else:
                wpn_raw[wid] = data

    print("[4/6] Encoding GPK1 asset pack (256x256 RGBA portraits + icons)...")

    def build_pack(
        poster_q: int, icon_size: int, icon_q: int
    ) -> tuple[dict[str, bytes], int, int, dict[str, dict[str, float]]]:
        entries: dict[str, bytes] = {}
        transparent_count = 0
        framings: dict[str, dict[str, float]] = {}
        for aid, data in poster_raw.items():
            blob, has_alpha, framing = encode_poster(data, quality=poster_q)
            entries[f"char:{aid}"] = blob
            framings[aid] = framing
            if has_alpha:
                transparent_count += 1
        for mid, data in mat_raw.items():
            entries[f"mat:{mid}"] = encode_icon(data, size=icon_size, quality=icon_q)
        for wid, data in wpn_raw.items():
            entries[f"wpn:{wid}"] = encode_icon(data, size=icon_size, quality=icon_q)
        size_bytes = write_gpk1(entries, PACK_BIN_PATH)
        return entries, size_bytes, transparent_count, framings

    pack_entries, pack_size, transparent_posters, framings = build_pack(
        poster_q=88, icon_size=96, icon_q=84
    )
    encoding_note = "portraits: 256x256 RGBA WebP q88, icons: 96x96 RGBA WebP q84"
    if pack_size > 10 * 1024 * 1024:
        print(f"Pack is {pack_size / (1024 * 1024):.2f} MiB (>10 MiB); re-encoding at q82...")
        pack_entries, pack_size, transparent_posters, framings = build_pack(
            poster_q=82, icon_size=96, icon_q=82
        )
        encoding_note = "portraits: 256x256 RGBA WebP q82, icons: 96x96 RGBA WebP q82"

    for c in characters:
        fr = framings.get(
            c["id"], {"art_offset_x": 0.0, "art_offset_y": 0.0, "art_scale": 1.0}
        )
        c["art_offset_x"] = fr["art_offset_x"]
        c["art_offset_y"] = fr["art_offset_y"]
        c["art_scale"] = fr["art_scale"]

    print("[5/6] Writing catalog.json (v2.2.0), catalog_report.txt, and PROVENANCE.md...")
    catalog_doc = {
        "version": "2.2.0",
        "source": "enka.network / gi.yatta.moe",
        "characters": characters,
        "weapons": weapons,
    }
    catalog_json_text = json.dumps(catalog_doc, indent=2, ensure_ascii=False) + "\n"
    CATALOG_JSON_PATH.write_text(catalog_json_text, encoding="utf-8")
    catalog_size = CATALOG_JSON_PATH.stat().st_size

    non_traveler_incomplete = [
        line for line in mapping_notes if "Incomplete material mapping" in line
    ]
    incomplete_weapons = [
        line for line in weapon_notes if "Incomplete weapon material mapping" in line
    ]
    report_lines.extend(
        [
            "Genshin Impact Offline Catalog Sync Report (v2.2.0)",
            "===================================================",
            f"Characters included      : {len(characters)}",
            f"Weapons included         : {len(weapons)} (3★–5★)",
            f"Unique mats packed       : {len(mat_raw)} / {len(referenced_mat_ids)}",
            f"Portraits packed         : {len(poster_raw)} / {len(characters)}",
            f"Transparent RGBA art     : {transparent_posters} / {len(poster_raw)}",
            f"Weapon icons packed      : {len(wpn_raw)} / {len(weapons)}",
            f"Total pack entries       : {len(pack_entries)}",
            f"Encoding settings        : {encoding_note}",
            f"mystic_enhancement_ore   : {mystic_ore_size:,} bytes (128x128 RGBA PNG)",
            f"catalog.json size        : {catalog_size:,} bytes ({catalog_size / 1024:.1f} KiB)",
            f"catalog_pack.bin         : {pack_size:,} bytes ({pack_size / (1024 * 1024):.2f} MiB)",
            f"Enka portrait fallbacks  : {len(poster_fallbacks)}",
            f"Missing assets           : {len(missing_assets)}",
            f"Incomplete concrete char : {len(non_traveler_incomplete)}",
            f"Incomplete weapons       : {len(incomplete_weapons)}",
            "",
            "Exclusions & Deduplication:",
        ]
    )
    report_lines.extend(f"  - {line}" for line in sorted(exclusions))
    report_lines.append("")
    report_lines.append("Poster Fallbacks (gi.yatta.moe UI icon instead of enka.network 32-bit RGBA):")
    if poster_fallbacks:
        report_lines.extend(f"  - {line}" for line in sorted(poster_fallbacks))
    else:
        report_lines.append("  (none)")
    report_lines.append("")
    report_lines.append("Character Material Mapping Notes:")
    if mapping_notes:
        report_lines.extend(f"  - {line}" for line in sorted(mapping_notes))
    else:
        report_lines.append("  (none)")
    report_lines.append("")
    report_lines.append("Weapon Material Mapping Notes:")
    if weapon_notes:
        report_lines.extend(f"  - {line}" for line in sorted(weapon_notes))
    else:
        report_lines.append("  (none)")
    report_lines.append("")
    report_lines.append("Missing Assets:")
    if missing_assets:
        report_lines.extend(f"  - {line}" for line in sorted(missing_assets))
    else:
        report_lines.append("  (none)")
    report_text = "\n".join(report_lines) + "\n"
    REPORT_PATH.write_text(report_text, encoding="utf-8")

    provenance_lines = [
        "# Bundled Catalog Asset Provenance",
        "",
        "This directory contains a pre-generated offline catalog (v2.2.0) and compressed binary",
        "image pack embedded into `genshin-tracker` at compile time. The desktop app makes",
        "**zero runtime network requests** for catalog data or artwork.",
        "",
        "## Source APIs & CDNs",
        "",
        "- Metadata (characters, ascension/talent materials, weapons & weapon ascension materials):",
        "  - `https://gi.yatta.moe/api/v2/en/avatar`",
        "  - `https://gi.yatta.moe/api/v2/en/avatar/<id>`",
        "  - `https://gi.yatta.moe/api/v2/en/material`",
        "  - `https://gi.yatta.moe/api/v2/en/weapon`",
        "  - `https://gi.yatta.moe/api/v2/en/weapon/<id>`",
        "- Character portraits (primary, true-color 32-bit RGBA):",
        "  - `https://enka.network/ui/<icon>.png`",
        "- Character portrait fallback:",
        "  - `https://gi.yatta.moe/assets/UI/<icon>.png`",
        "- Material icons, weapon icons, and fixed Mystic Enhancement Ore icon:",
        "  - `https://gi.yatta.moe/assets/UI/<icon>.png`",
        "  - `https://gi.yatta.moe/assets/UI/UI_ItemIcon_104013.png` -> `assets/icons/mystic_enhancement_ore.png` (128x128 RGBA PNG)",
        "",
        "## Profile Pictures & Fan Art Policy",
        "",
        "- **Default Profile Picture:** `assets/profile.jpg` (user-supplied local artwork bundled directly into the app).",
        "- **Fan Art Tab:** Does **not** pre-bundle third-party internet fan art without explicit artist redistribution permission, and does **not** label official portraits as fan art. Users can import their own fan-art images into the reusable offline **Fan Art Gallery** (`Documents\\Genshin Tracker\\fanart\\`) directly inside the picker.",
        "",
        "## Rights & Trademark Notice",
        "",
        "All Genshin Impact character names, artwork, material names/icons, and weapon",
        "names/icons are intellectual property of **miHoYo / HoYoverse (Cognosphere Pte. Ltd.)**.",
        "This project is an unofficial, non-commercial personal resource tracker and is not",
        "affiliated with or endorsed by HoYoverse.",
        "",
        "## Bundled Snapshot Summary",
        "",
        "- **Catalog schema:** `2.2.0`",
        f"- **Characters:** {len(characters)} playable elemental characters",
        f"- **Weapons:** {len(weapons)} (3★–5★, full ascension materials included)",
        f"- **Referenced unique material icons:** {len(mat_raw)}",
        f"- **Transparent RGBA portraits:** {transparent_posters} / {len(poster_raw)} (`256x256` 1:1 WebP)",
        f"- **Encoding:** {encoding_note}",
        f"- **`assets/icons/mystic_enhancement_ore.png`:** {mystic_ore_size:,} bytes (128x128 RGBA PNG)",
        f"- **`assets/catalog.json`:** {catalog_size:,} bytes",
        f"- **`assets/catalog_pack.bin`:** {pack_size:,} bytes (`GPK1` little-endian pack)",
        f"- **Missing assets:** {len(missing_assets)}",
        f"- **Enka portrait fallbacks:** {len(poster_fallbacks)}",
        "",
        "### Exclusions & Deduplication",
        "",
    ]
    for line in sorted(exclusions):
        provenance_lines.append(f"- {line}")
    provenance_lines.extend(
        [
            "",
            "## Regeneration",
            "",
            "Requires Python 3.13+ and Pillow:",
            "",
            "```bash",
            "python scripts/sync_genshin_catalog.py",
            "```",
            "",
            "Full diagnostics are written to `assets/catalog_report.txt`.",
            "",
        ]
    )
    PROVENANCE_PATH.write_text("\n".join(provenance_lines), encoding="utf-8")

    print("[6/6] Sync complete.")
    print(report_text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
