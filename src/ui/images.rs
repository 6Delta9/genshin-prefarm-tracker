//! Bounded LRU image texture cache, drag-and-drop targets, and avatar/icon widgets.

use std::collections::HashMap;
use std::path::PathBuf;

use egui::{Color32, CornerRadius, Stroke, StrokeKind, TextureHandle, TextureOptions};
use image::imageops::FilterType;

use crate::domain::model::{Element, StarRarity};
use crate::storage::AppStorage;
use crate::ui::builtin_icons::BuiltinIcon;
use crate::ui::theme;

const MAX_CATALOG_TEXTURES: usize = 72;
const MAX_LOCAL_TEXTURES: usize = 40;
const MAX_DECODES_PER_FRAME: u8 = 6;
const DEFAULT_AVATAR_GPU_DIM: u32 = 256;

enum CachedImage {
    Loaded(TextureHandle),
    Failed,
}

struct LruEntry {
    image: CachedImage,
    last_used: u64,
}

/// Bounded LRU texture cache for local photos, fan art, built-in icons, and catalog assets.
#[derive(Default)]
pub struct ImageCache {
    frame_tick: u64,
    decodes_this_frame: u8,
    entries: HashMap<String, LruEntry>,
    builtins: HashMap<BuiltinIcon, CachedImage>,
    catalog: HashMap<String, LruEntry>,
    app_icon: Option<CachedImage>,
    default_avatar: Option<CachedImage>,
}

impl ImageCache {
    /// Advances the LRU frame clock and resets the per-frame decode budget.
    pub fn begin_frame(&mut self) {
        self.frame_tick = self.frame_tick.saturating_add(1);
        self.decodes_this_frame = 0;
    }

    /// Returns a cached local image texture from `images/` or loads it into the bounded LRU cache.
    pub fn get_or_load(
        &mut self,
        ctx: &egui::Context,
        storage: &AppStorage,
        filename: &str,
    ) -> Option<&TextureHandle> {
        let key = format!("img:{filename}");
        if self.entries.contains_key(&key) {
            if let Some(entry) = self.entries.get_mut(&key) {
                entry.last_used = self.frame_tick;
                return match &entry.image {
                    CachedImage::Loaded(handle) => Some(handle),
                    CachedImage::Failed => None,
                };
            }
            return None;
        }

        evict_lru_if_full(&mut self.entries, MAX_LOCAL_TEXTURES, self.frame_tick);
        let image = match load_texture_from_storage(ctx, storage, filename) {
            Some(handle) => CachedImage::Loaded(handle),
            None => CachedImage::Failed,
        };
        self.entries.insert(
            key.clone(),
            LruEntry {
                image,
                last_used: self.frame_tick,
            },
        );
        match self.entries.get(&key) {
            Some(entry) => match &entry.image {
                CachedImage::Loaded(handle) => Some(handle),
                CachedImage::Failed => None,
            },
            None => None,
        }
    }

    /// Returns a cached Fan Art gallery texture from `fanart/` or loads it into the bounded LRU cache.
    pub fn get_or_load_fanart(
        &mut self,
        ctx: &egui::Context,
        storage: &AppStorage,
        filename: &str,
    ) -> Option<&TextureHandle> {
        let key = format!("fanart:{filename}");
        if self.entries.contains_key(&key) {
            if let Some(entry) = self.entries.get_mut(&key) {
                entry.last_used = self.frame_tick;
                return match &entry.image {
                    CachedImage::Loaded(handle) => Some(handle),
                    CachedImage::Failed => None,
                };
            }
            return None;
        }

        evict_lru_if_full(&mut self.entries, MAX_LOCAL_TEXTURES, self.frame_tick);
        let loaded_handle =
            if let Some(art) = crate::ui::builtin_icons::find_bundled_fanart(filename) {
                image::load_from_memory(art.bytes)
                    .ok()
                    .map(|img| dynamic_image_to_texture(ctx, key.clone(), &img))
            } else {
                load_texture_from_fanart(ctx, storage, filename)
            };
        let image = match loaded_handle {
            Some(handle) => CachedImage::Loaded(handle),
            None => CachedImage::Failed,
        };
        self.entries.insert(
            key.clone(),
            LruEntry {
                image,
                last_used: self.frame_tick,
            },
        );
        match self.entries.get(&key) {
            Some(entry) => match &entry.image {
                CachedImage::Loaded(handle) => Some(handle),
                CachedImage::Failed => None,
            },
            None => None,
        }
    }

    /// Returns a cached built-in icon texture or decodes it from embedded PNG bytes.
    pub fn get_or_load_builtin(
        &mut self,
        ctx: &egui::Context,
        icon: BuiltinIcon,
    ) -> Option<&TextureHandle> {
        match self.builtins.entry(icon).or_insert_with(|| {
            match load_texture_from_builtin(ctx, icon) {
                Some(handle) => CachedImage::Loaded(handle),
                None => CachedImage::Failed,
            }
        }) {
            CachedImage::Loaded(handle) => Some(handle),
            CachedImage::Failed => None,
        }
    }

    /// Returns a cached application icon texture or decodes it from embedded PNG bytes.
    pub fn get_or_load_app_icon(&mut self, ctx: &egui::Context) -> Option<&TextureHandle> {
        let cached = self.app_icon.get_or_insert_with(|| {
            let bytes = crate::ui::builtin_icons::APP_ICON_PNG;
            if bytes.is_empty() {
                return CachedImage::Failed;
            }
            match image::load_from_memory(bytes) {
                Ok(img) => {
                    CachedImage::Loaded(dynamic_image_to_texture(ctx, "app_icon".to_owned(), &img))
                }
                Err(_) => CachedImage::Failed,
            }
        });
        match cached {
            CachedImage::Loaded(handle) => Some(handle),
            CachedImage::Failed => None,
        }
    }

    /// Returns the bundled default profile avatar (`assets/profile.jpg`), resized once to
    /// `256×256` RGBA for crisp display with minimal memory footprint.
    pub fn get_or_load_default_avatar(&mut self, ctx: &egui::Context) -> Option<&TextureHandle> {
        let cached = self.default_avatar.get_or_insert_with(|| {
            let bytes = crate::ui::builtin_icons::DEFAULT_PROFILE_AVATAR_JPG;
            if bytes.is_empty() {
                return CachedImage::Failed;
            }
            match image::load_from_memory(bytes) {
                Ok(img) => {
                    let resized = if img.width() > DEFAULT_AVATAR_GPU_DIM
                        || img.height() > DEFAULT_AVATAR_GPU_DIM
                    {
                        img.resize(
                            DEFAULT_AVATAR_GPU_DIM,
                            DEFAULT_AVATAR_GPU_DIM,
                            FilterType::Lanczos3,
                        )
                    } else {
                        img
                    };
                    CachedImage::Loaded(dynamic_image_to_texture(
                        ctx,
                        "default_profile_avatar".to_owned(),
                        &resized,
                    ))
                }
                Err(_) => CachedImage::Failed,
            }
        });
        match cached {
            CachedImage::Loaded(handle) => Some(handle),
            CachedImage::Failed => None,
        }
    }

    /// Returns a cached bundled catalog texture or decodes it immediately into the bounded LRU cache.
    pub fn get_or_load_catalog(
        &mut self,
        ctx: &egui::Context,
        key: &str,
    ) -> Option<&TextureHandle> {
        if self.catalog.contains_key(key) {
            if let Some(entry) = self.catalog.get_mut(key) {
                entry.last_used = self.frame_tick;
                return match &entry.image {
                    CachedImage::Loaded(handle) => Some(handle),
                    CachedImage::Failed => None,
                };
            }
            return None;
        }

        evict_lru_if_full(&mut self.catalog, MAX_CATALOG_TEXTURES, self.frame_tick);
        let image = match load_texture_from_catalog(ctx, key) {
            Some(handle) => CachedImage::Loaded(handle),
            None => CachedImage::Failed,
        };
        self.catalog.insert(
            key.to_owned(),
            LruEntry {
                image,
                last_used: self.frame_tick,
            },
        );
        match self.catalog.get(key) {
            Some(entry) => match &entry.image {
                CachedImage::Loaded(handle) => Some(handle),
                CachedImage::Failed => None,
            },
            None => None,
        }
    }

    /// Lazily loads a bundled catalog texture while respecting a per-frame decode budget
    /// (`MAX_DECODES_PER_FRAME`) so scrolling large grids never freezes the UI thread.
    pub fn get_or_load_catalog_lazy(
        &mut self,
        ctx: &egui::Context,
        key: &str,
    ) -> Option<&TextureHandle> {
        if self.catalog.contains_key(key) {
            if let Some(entry) = self.catalog.get_mut(key) {
                entry.last_used = self.frame_tick;
                return match &entry.image {
                    CachedImage::Loaded(handle) => Some(handle),
                    CachedImage::Failed => None,
                };
            }
            return None;
        }

        if self.decodes_this_frame >= MAX_DECODES_PER_FRAME {
            ctx.request_repaint();
            return None;
        }

        self.decodes_this_frame = self.decodes_this_frame.saturating_add(1);
        self.get_or_load_catalog(ctx, key)
    }

    /// Removes a cached local `images/` entry so a replaced or deleted image is no longer used.
    pub fn evict(&mut self, filename: &str) {
        self.entries.remove(&format!("img:{filename}"));
    }

    /// Removes a cached `fanart/` entry so a deleted fan art image is no longer used.
    pub fn evict_fanart(&mut self, filename: &str) {
        self.entries.remove(&format!("fanart:{filename}"));
    }

    /// Current number of cached catalog GPU textures (useful for tests & diagnostics).
    #[must_use]
    pub fn catalog_cache_len(&self) -> usize {
        self.catalog.len()
    }
}

fn evict_lru_if_full(map: &mut HashMap<String, LruEntry>, max_entries: usize, current_tick: u64) {
    if map.len() < max_entries {
        return;
    }
    let victim = map
        .iter()
        .filter(|(_, entry)| entry.last_used < current_tick)
        .min_by_key(|(_, entry)| entry.last_used)
        .map(|(k, _)| k.clone());
    if let Some(key) = victim {
        map.remove(&key);
    }
}

fn load_texture_from_catalog(ctx: &egui::Context, key: &str) -> Option<TextureHandle> {
    let bytes = crate::ui::catalog_assets::get_catalog_asset_bytes(key)?;
    if bytes.is_empty() {
        return None;
    }
    let img = image::load_from_memory(bytes).ok()?;
    Some(dynamic_image_to_texture(
        ctx,
        format!("catalog:{key}"),
        &img,
    ))
}

fn load_texture_from_storage(
    ctx: &egui::Context,
    storage: &AppStorage,
    filename: &str,
) -> Option<TextureHandle> {
    let path = storage.resolve_image_path(filename)?;
    let img = image::open(&path).ok()?;
    Some(dynamic_image_to_texture(
        ctx,
        format!("img:{filename}"),
        &img,
    ))
}

fn load_texture_from_fanart(
    ctx: &egui::Context,
    storage: &AppStorage,
    filename: &str,
) -> Option<TextureHandle> {
    let path = storage.resolve_fanart_path(filename)?;
    let img = image::open(&path).ok()?;
    Some(dynamic_image_to_texture(
        ctx,
        format!("fanart:{filename}"),
        &img,
    ))
}

fn load_texture_from_builtin(ctx: &egui::Context, icon: BuiltinIcon) -> Option<TextureHandle> {
    let bytes = icon.png_bytes();
    if bytes.is_empty() {
        return None;
    }
    let img = image::load_from_memory(bytes).ok()?;
    Some(dynamic_image_to_texture(
        ctx,
        format!("builtin:{icon:?}"),
        &img,
    ))
}

fn dynamic_image_to_texture(
    ctx: &egui::Context,
    name: String,
    img: &image::DynamicImage,
) -> TextureHandle {
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    ctx.load_texture(name, color_image, TextureOptions::LINEAR)
}

/// Identifies which UI image slot a dragged file is hovering over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropTarget {
    CharacterPortrait(u64),
    MaterialSlot {
        char_id: u64,
        group_idx: usize,
        slot_idx: usize,
    },
    ProfileAvatar,
    ProfileBanner,
}

/// User action triggered by clicking an interactive image slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSlotAction {
    None,
    Picked(PathBuf),
    Cleared,
}

/// Result of rendering an avatar or material icon slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageSlotOutcome {
    pub action: ImageSlotAction,
    pub is_hovered: bool,
}

/// Display parameters for [`draw_avatar_or_placeholder`].
pub struct AvatarDisplay<'a> {
    pub name: &'a str,
    pub element: Element,
    pub filename: Option<&'a str>,
    pub fanart_filename: Option<&'a str>,
    pub catalog_key: Option<&'a str>,
    pub use_default_avatar: bool,
    pub size: egui::Vec2,
    pub interactive: bool,
    pub drop_highlighted: bool,
}

/// Display parameters for [`draw_material_icon_button`].
pub struct MaterialIconDisplay<'a> {
    pub rarity: StarRarity,
    pub fallback_label: &'a str,
    pub builtin_icon: Option<BuiltinIcon>,
    pub filename: Option<&'a str>,
    pub catalog_key: Option<&'a str>,
    pub size: f32,
    pub interactive: bool,
    pub drop_highlighted: bool,
    pub fixed_tooltip: Option<&'a str>,
}

/// Opens an `https://` URL in the user's default browser.
pub fn open_external_url(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

/// Opens a native file picker filtered to supported image formats.
#[must_use]
pub fn pick_image_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
        .pick_file()
}

/// Opens a native multi-file picker for importing fan art portraits into the local gallery.
#[must_use]
pub fn pick_image_files() -> Vec<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
        .pick_files()
        .unwrap_or_default()
}

/// Renders a character portrait, user/fan-art/default avatar, or element-tinted monogram badge.
pub fn draw_avatar_or_placeholder(
    ui: &mut egui::Ui,
    cache: &mut ImageCache,
    storage: &AppStorage,
    spec: &AvatarDisplay<'_>,
) -> ImageSlotOutcome {
    let monogram = avatar_monogram(spec.name);
    let accent = theme::element_color(spec.element);
    let radius = CornerRadius::same(if spec.size.y >= 110.0 {
        16
    } else if spec.size.y >= 80.0 {
        12
    } else {
        8
    });
    let font_size = if spec.size.y >= 80.0 { 28.0 } else { 14.0 };

    draw_slot_box(
        ui,
        cache,
        storage,
        SlotBoxParams {
            builtin_icon: None,
            filename: spec.filename,
            fanart_filename: spec.fanart_filename,
            catalog_key: spec.catalog_key,
            use_default_avatar: spec.use_default_avatar,
            placeholder_text: &monogram,
            accent_color: accent,
            backdrop_element: Some(spec.element),
            size: spec.size,
            radius,
            font_size,
            interactive: spec.interactive,
            drop_highlighted: spec.drop_highlighted,
            top_bias: true,
            fixed_tooltip: None,
        },
    )
}

/// Renders a material icon button or rarity-tinted tier placeholder.
pub fn draw_material_icon_button(
    ui: &mut egui::Ui,
    cache: &mut ImageCache,
    storage: &AppStorage,
    spec: &MaterialIconDisplay<'_>,
) -> ImageSlotOutcome {
    let accent = theme::rarity_color(spec.rarity);
    draw_slot_box(
        ui,
        cache,
        storage,
        SlotBoxParams {
            builtin_icon: spec.builtin_icon,
            filename: spec.filename,
            fanart_filename: None,
            catalog_key: spec.catalog_key,
            use_default_avatar: false,
            placeholder_text: spec.fallback_label,
            accent_color: accent,
            backdrop_element: None,
            size: egui::vec2(spec.size, spec.size),
            radius: CornerRadius::same(7),
            font_size: 11.0,
            interactive: spec.interactive,
            drop_highlighted: spec.drop_highlighted,
            top_bias: false,
            fixed_tooltip: spec.fixed_tooltip,
        },
    )
}

#[derive(Clone, Copy)]
struct SlotBoxParams<'a> {
    builtin_icon: Option<BuiltinIcon>,
    filename: Option<&'a str>,
    fanart_filename: Option<&'a str>,
    catalog_key: Option<&'a str>,
    use_default_avatar: bool,
    placeholder_text: &'a str,
    accent_color: Color32,
    backdrop_element: Option<Element>,
    size: egui::Vec2,
    radius: CornerRadius,
    font_size: f32,
    interactive: bool,
    drop_highlighted: bool,
    top_bias: bool,
    fixed_tooltip: Option<&'a str>,
}

fn draw_slot_box(
    ui: &mut egui::Ui,
    cache: &mut ImageCache,
    storage: &AppStorage,
    params: SlotBoxParams<'_>,
) -> ImageSlotOutcome {
    let sense = if params.interactive {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(params.size, sense);
    let is_hovered = response.hovered() || ui.rect_contains_pointer(rect);
    let drop_highlighted = params.interactive && params.drop_highlighted;

    let bg = if drop_highlighted {
        Color32::from_rgba_unmultiplied(
            theme::ACCENT_GOLD.r(),
            theme::ACCENT_GOLD.g(),
            theme::ACCENT_GOLD.b(),
            36,
        )
    } else if params.interactive && response.hovered() {
        theme::BG_SURFACE_HOVER
    } else {
        theme::BG_INPUT
    };

    ui.painter().rect_filled(rect, params.radius, bg);

    let texture_info = params
        .builtin_icon
        .and_then(|icon| {
            cache
                .get_or_load_builtin(ui.ctx(), icon)
                .map(|handle| (handle.id(), handle.resolution_vec2(), false))
        })
        .or_else(|| {
            params.filename.and_then(|name| {
                cache
                    .get_or_load(ui.ctx(), storage, name)
                    .map(|handle| (handle.id(), handle.resolution_vec2(), false))
            })
        })
        .or_else(|| {
            params.fanart_filename.and_then(|name| {
                cache
                    .get_or_load_fanart(ui.ctx(), storage, name)
                    .map(|handle| (handle.id(), handle.resolution_vec2(), false))
            })
        })
        .or_else(|| {
            params.catalog_key.and_then(|key| {
                cache
                    .get_or_load_catalog_lazy(ui.ctx(), key)
                    .map(|handle| (handle.id(), handle.resolution_vec2(), true))
            })
        })
        .or_else(|| {
            if params.use_default_avatar {
                cache
                    .get_or_load_default_avatar(ui.ctx())
                    .map(|handle| (handle.id(), handle.resolution_vec2(), false))
            } else {
                None
            }
        });

    if let Some((tex_id, tex_size, is_catalog_art)) = texture_info {
        let inner = rect.shrink(2.0);
        let inner_radius = CornerRadius::same(params.radius.nw.saturating_sub(1));
        if params.top_bias && is_catalog_art {
            let element = params.backdrop_element.unwrap_or(Element::Unknown);
            let hover_t = if params.interactive && response.hovered() {
                0.75
            } else {
                0.0
            };
            theme::paint_element_card_backdrop(
                ui.painter(),
                inner,
                inner_radius,
                element,
                false,
                hover_t,
            );
        }
        let tex_aspect = if tex_size.y > 0.0 {
            tex_size.x / tex_size.y
        } else {
            1.0
        };
        if params.top_bias && (0.85..=1.18).contains(&tex_aspect) {
            let box_aspect = if inner.height() > 0.0 {
                inner.width() / inner.height()
            } else {
                1.0
            };
            if (box_aspect - tex_aspect).abs() <= 0.12 {
                egui::Image::from_texture((tex_id, inner.size()))
                    .tint(Color32::WHITE)
                    .corner_radius(inner_radius)
                    .paint_at(ui, inner);
            } else {
                draw_cover_image_clipped(
                    ui,
                    inner,
                    inner_radius,
                    tex_id,
                    tex_size,
                    params.top_bias,
                    Color32::WHITE,
                );
            }
        } else {
            draw_cover_image_clipped(
                ui,
                inner,
                inner_radius,
                tex_id,
                tex_size,
                params.top_bias,
                Color32::WHITE,
            );
        }
    } else if params.interactive {
        if params.size.y >= 80.0 {
            ui.painter().text(
                rect.center() - egui::vec2(0.0, 10.0),
                egui::Align2::CENTER_CENTER,
                params.placeholder_text,
                egui::FontId::proportional(params.font_size),
                params.accent_color,
            );
            ui.painter().text(
                rect.center() + egui::vec2(0.0, 22.0),
                egui::Align2::CENTER_CENTER,
                "+ photo",
                egui::FontId::proportional(11.0),
                theme::TEXT_SECONDARY,
            );
        } else {
            ui.painter().text(
                rect.center() - egui::vec2(0.0, 6.0),
                egui::Align2::CENTER_CENTER,
                params.placeholder_text,
                egui::FontId::proportional(params.font_size),
                params.accent_color,
            );
            ui.painter().text(
                rect.center() + egui::vec2(0.0, 9.0),
                egui::Align2::CENTER_CENTER,
                "+ add",
                egui::FontId::proportional(9.5),
                theme::ACCENT_GOLD,
            );
        }
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            params.placeholder_text,
            egui::FontId::proportional(params.font_size),
            params.accent_color,
        );
    }

    let (border_width, border_color) = if drop_highlighted {
        (2.0, theme::ACCENT_GOLD)
    } else if params.interactive && response.hovered() {
        (1.5, theme::ACCENT_GOLD)
    } else {
        (1.2, params.accent_color)
    };

    ui.painter().rect_stroke(
        rect,
        params.radius,
        Stroke::new(border_width, border_color),
        StrokeKind::Inside,
    );

    let mut action = ImageSlotAction::None;
    if params.interactive {
        if response.clicked()
            && let Some(path) = pick_image_file()
        {
            action = ImageSlotAction::Picked(path);
        } else if response.secondary_clicked() && params.filename.is_some() {
            action = ImageSlotAction::Cleared;
        }

        let tooltip = if params.filename.is_some() && params.catalog_key.is_some() {
            "Left-click to replace custom photo\nRight-click to revert to default artwork\nOr drag & drop an image file"
        } else if params.catalog_key.is_some() {
            "Left-click to set a custom photo override\nOr drag & drop an image file"
        } else {
            "Left-click to choose photo\nRight-click to clear\nOr drag & drop an image file"
        };
        response.on_hover_text(tooltip);
    } else if let Some(tip) = params.fixed_tooltip {
        response.on_hover_text(tip);
    }

    ImageSlotOutcome { action, is_hovered }
}

/// Paints a texture scaled to cover `rect` with rounded corners and tint.
pub fn draw_cover_image_clipped(
    ui: &egui::Ui,
    rect: egui::Rect,
    radius: CornerRadius,
    tex_id: egui::TextureId,
    tex_size: egui::Vec2,
    top_bias: bool,
    tint: Color32,
) {
    let uv = compute_cover_uv(tex_size, rect.size(), top_bias);
    egui::Image::from_texture((tex_id, rect.size()))
        .uv(uv)
        .tint(tint)
        .corner_radius(radius)
        .paint_at(ui, rect);
}

/// Computes normalized UV coordinates that cover `box_size` without distortion.
#[must_use]
pub fn compute_cover_uv(tex_size: egui::Vec2, box_size: egui::Vec2, top_bias: bool) -> egui::Rect {
    if tex_size.x <= 0.0 || tex_size.y <= 0.0 || box_size.x <= 0.0 || box_size.y <= 0.0 {
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    }

    let tex_aspect = tex_size.x / tex_size.y;
    let box_aspect = box_size.x / box_size.y;

    if (tex_aspect - box_aspect).abs() < 0.001 {
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    }

    if tex_aspect > box_aspect {
        let frac = (box_aspect / tex_aspect).clamp(0.01, 1.0);
        let margin = (1.0 - frac) * 0.5;
        egui::Rect::from_min_max(egui::pos2(margin, 0.0), egui::pos2(1.0 - margin, 1.0))
    } else {
        let frac = (tex_aspect / box_aspect).clamp(0.01, 1.0);
        let extra = 1.0 - frac;
        let top = extra * if top_bias { 0.2 } else { 0.5 };
        egui::Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(1.0, top + frac))
    }
}

fn avatar_monogram(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "?".to_owned();
    }
    let mut chars = trimmed.chars().filter(|c| !c.is_whitespace());
    let mut out = String::with_capacity(2);
    if let Some(first) = chars.next() {
        for ch in first.to_uppercase() {
            out.push(ch);
        }
    }
    if let Some(second) = chars.next() {
        for ch in second.to_uppercase() {
            out.push(ch);
        }
    }
    if out.is_empty() { "?".to_owned() } else { out }
}
