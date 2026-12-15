//! Local image texture cache, drag-and-drop targets, and avatar/icon widgets.

use std::collections::HashMap;
use std::path::PathBuf;

use egui::{Color32, CornerRadius, Stroke, StrokeKind, TextureHandle, TextureOptions};

use crate::domain::model::{Element, StarRarity};
use crate::storage::AppStorage;
use crate::ui::builtin_icons::BuiltinIcon;
use crate::ui::theme;

enum CachedImage {
    Loaded(TextureHandle),
    Failed,
}

/// Caches decoded local image textures by relative filename (and built-in
/// icons by [`BuiltinIcon`]) so missing or corrupt files are never re-read every frame.
#[derive(Default)]
pub struct ImageCache {
    entries: HashMap<String, CachedImage>,
    builtins: HashMap<BuiltinIcon, CachedImage>,
    app_icon: Option<CachedImage>,
}

impl ImageCache {
    /// Returns a cached texture or attempts to load it from `storage`.
    pub fn get_or_load(
        &mut self,
        ctx: &egui::Context,
        storage: &AppStorage,
        filename: &str,
    ) -> Option<&TextureHandle> {
        if !self.entries.contains_key(filename) {
            let entry = match load_texture_from_storage(ctx, storage, filename) {
                Some(handle) => CachedImage::Loaded(handle),
                None => CachedImage::Failed,
            };
            self.entries.insert(filename.to_owned(), entry);
        }

        match self.entries.get(filename) {
            Some(CachedImage::Loaded(handle)) => Some(handle),
            Some(CachedImage::Failed) | None => None,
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

    /// Removes a cached entry so a replaced or deleted image is no longer used.
    pub fn evict(&mut self, filename: &str) {
        self.entries.remove(filename);
    }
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
    pub size: f32,
    pub interactive: bool,
    pub drop_highlighted: bool,
    pub fixed_tooltip: Option<&'a str>,
}

/// Opens a native file picker filtered to supported image formats.
#[must_use]
pub fn pick_image_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
        .pick_file()
}

/// Renders a character portrait or element-tinted monogram badge.
pub fn draw_avatar_or_placeholder(
    ui: &mut egui::Ui,
    cache: &mut ImageCache,
    storage: &AppStorage,
    spec: &AvatarDisplay<'_>,
) -> ImageSlotOutcome {
    let monogram = avatar_monogram(spec.name);
    let accent = theme::element_color(spec.element);
    let radius = CornerRadius::same(if spec.size.y >= 80.0 { 10 } else { 7 });
    let font_size = if spec.size.y >= 80.0 { 28.0 } else { 14.0 };

    draw_slot_box(
        ui,
        cache,
        storage,
        SlotBoxParams {
            builtin_icon: None,
            filename: spec.filename,
            placeholder_text: &monogram,
            accent_color: accent,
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
            placeholder_text: spec.fallback_label,
            accent_color: accent,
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
    placeholder_text: &'a str,
    accent_color: Color32,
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
                .map(|handle| (handle.id(), handle.resolution_vec2()))
        })
        .or_else(|| {
            params.filename.and_then(|name| {
                cache
                    .get_or_load(ui.ctx(), storage, name)
                    .map(|handle| (handle.id(), handle.resolution_vec2()))
            })
        });

    if let Some((tex_id, tex_size)) = texture_info {
        let inner = rect.shrink(2.0);
        let inner_radius = CornerRadius::same(params.radius.nw.saturating_sub(1));
        let uv = compute_cover_uv(tex_size, inner.size(), params.top_bias);
        egui::Image::from_texture((tex_id, inner.size()))
            .uv(uv)
            .corner_radius(inner_radius)
            .paint_at(ui, inner);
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

        response.on_hover_text(
            "Left-click to choose photo\nRight-click to clear\nOr drag & drop an image file",
        );
    } else if let Some(tip) = params.fixed_tooltip {
        response.on_hover_text(tip);
    }

    ImageSlotOutcome { action, is_hovered }
}

fn compute_cover_uv(tex_size: egui::Vec2, box_size: egui::Vec2, top_bias: bool) -> egui::Rect {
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
