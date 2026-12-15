//! Refined Teyvat Celestial Slate theme, color palette, and shared UI primitives.

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::model::{Element, StarRarity};

pub const BG_BASE: Color32 = Color32::from_rgb(0x11, 0x14, 0x1B);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0x15, 0x19, 0x23);
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x1C, 0x22, 0x2F);
pub const BG_SURFACE_HOVER: Color32 = Color32::from_rgb(0x24, 0x2C, 0x3D);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x14, 0x18, 0x21);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x29, 0x32, 0x44);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x3B, 0x47, 0x60);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEE, 0xF1, 0xF6);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xA7, 0xB0, 0xC0);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x71, 0x7C, 0x91);

pub const ACCENT_GOLD: Color32 = Color32::from_rgb(0xD8, 0xB4, 0x6A);
pub const STATUS_DONE: Color32 = Color32::from_rgb(0x56, 0xC2, 0x88);
pub const STATUS_CRAFT: Color32 = Color32::from_rgb(0x5A, 0xA9, 0xE6);
pub const STATUS_WARN: Color32 = Color32::from_rgb(0xE2, 0xA8, 0x4B);
pub const STATUS_DANGER: Color32 = Color32::from_rgb(0xE0, 0x6C, 0x75);

/// Returns the signature accent color for a Genshin [`Element`].
#[must_use]
pub const fn element_color(element: Element) -> Color32 {
    match element {
        Element::Unknown => Color32::from_rgb(0x8D, 0x96, 0xA8),
        Element::Pyro => Color32::from_rgb(0xEF, 0x79, 0x56),
        Element::Hydro => Color32::from_rgb(0x4F, 0xA9, 0xEB),
        Element::Anemo => Color32::from_rgb(0x5A, 0xC8, 0xA8),
        Element::Electro => Color32::from_rgb(0xB3, 0x7F, 0xEA),
        Element::Dendro => Color32::from_rgb(0x7C, 0xC4, 0x58),
        Element::Cryo => Color32::from_rgb(0x7E, 0xCE, 0xE8),
        Element::Geo => Color32::from_rgb(0xE2, 0xB5, 0x58),
    }
}

/// Returns the rarity border/badge color for a [`StarRarity`].
#[must_use]
pub const fn rarity_color(rarity: StarRarity) -> Color32 {
    match rarity {
        StarRarity::One => Color32::from_rgb(0x8A, 0x92, 0xA2),
        StarRarity::Two => Color32::from_rgb(0x58, 0xB0, 0x7C),
        StarRarity::Three => Color32::from_rgb(0x56, 0x9B, 0xDB),
        StarRarity::Four => Color32::from_rgb(0xA6, 0x77, 0xDC),
        StarRarity::Five => Color32::from_rgb(0xD8, 0xA3, 0x4E),
    }
}

/// Applies the Teyvat Celestial Slate dark theme to the `egui::Context`.
pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_BASE;
    visuals.window_fill = BG_SURFACE;
    visuals.window_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.extreme_bg_color = BG_INPUT;
    visuals.faint_bg_color = BG_SURFACE;
    visuals.override_text_color = Some(TEXT_PRIMARY);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xD8, 0xB4, 0x6A, 48);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_GOLD);

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = BG_SURFACE;
    visuals.widgets.inactive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = BG_SURFACE_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BG_SURFACE_HOVER;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = BG_SURFACE_HOVER;
    visuals.widgets.active.weak_bg_fill = BG_SURFACE_HOVER;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT_GOLD);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_GOLD);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.widgets.open.bg_fill = BG_SURFACE_HOVER;
    visuals.widgets.open.weak_bg_fill = BG_SURFACE_HOVER;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT_GOLD);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);

    ctx.set_visuals(visuals);

    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.window_margin = egui::Margin::same(14);
    });
}

/// Draws a sleek horizontal progress bar filling the available width.
pub fn draw_progress_bar(ui: &mut egui::Ui, progress: f32, fill_color: Color32, height: f32) {
    let clamped = progress.clamp(0.0, 1.0);
    let width = ui.available_width().max(24.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let radius = CornerRadius::same(if height >= 8.0 { 4 } else { 3 });

    let painter = ui.painter();
    painter.rect_filled(rect, radius, BG_INPUT);
    if clamped > 0.0 {
        let fill_width = (rect.width() * clamped).max(height.min(rect.width()));
        let fill_rect = egui::Rect::from_min_size(rect.min, egui::vec2(fill_width, rect.height()));
        painter.rect_filled(fill_rect, radius, fill_color);
    }
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, BORDER_SUBTLE),
        StrokeKind::Inside,
    );
}

/// Draws a small rounded pill badge with tinted background and border.
pub fn draw_pill_badge(ui: &mut egui::Ui, label: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 120);
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(11.0).strong().color(color));
        });
}

/// Primary gold-accented button style.
pub fn gold_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(
        egui::RichText::new(label)
            .strong()
            .color(Color32::from_rgb(0x14, 0x16, 0x1D)),
    )
    .fill(ACCENT_GOLD)
    .stroke(Stroke::new(1.0, ACCENT_GOLD))
    .corner_radius(CornerRadius::same(6))
}
