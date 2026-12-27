//! Shared character card backdrop, aspect-preserving portrait framing, and capsule chrome.

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::model::{ArtworkFraming, Element};
use crate::ui::theme;

/// Display parameters for [`paint_character_card_base`].
pub struct CharacterCardFrame<'a> {
    pub rect: egui::Rect,
    pub radius: CornerRadius,
    pub name: &'a str,
    pub element: Element,
    pub is_five_star: bool,
    pub hover_t: f32,
    pub tint: Color32,
    pub tex: Option<(egui::TextureId, egui::Vec2)>,
    pub framing: ArtworkFraming,
}

/// Paints transparent or custom character artwork inside `card_rect` preserving exact proportions.
///
/// Square/near-square bust portraits are bottom-anchored cleanly so they never float with a chest
/// cutoff gap while leaving elemental sky above heads for top badges. Non-square uploads use a
/// top-biased cover fit. Output UVs are intersected strictly with `card_rect` so zero pixels bleed
/// past rounded corners.
pub fn paint_character_artwork_framed(
    ui: &egui::Ui,
    card_rect: egui::Rect,
    radius: CornerRadius,
    tex_id: egui::TextureId,
    tex_size: egui::Vec2,
    framing: ArtworkFraming,
    tint: Color32,
) {
    if !card_rect.is_positive() || tex_size.x <= 0.0 || tex_size.y <= 0.0 {
        return;
    }

    let framing = framing.clamped();
    let tex_aspect = tex_size.x / tex_size.y;
    let is_square_bust = (0.85..=1.18).contains(&tex_aspect);

    let raw_rect = if is_square_bust {
        let draw_w = card_rect.width() * 1.04 * framing.scale;
        let draw_h = draw_w / tex_aspect;
        let center_x = card_rect.center().x + framing.offset_x * card_rect.width();
        let y_shift = if framing.offset_y < 0.0 {
            framing.offset_y * card_rect.height() * 0.5
        } else {
            framing.offset_y * card_rect.height()
        };
        let bottom_y = card_rect.max.y + y_shift;
        egui::Rect::from_min_max(
            egui::pos2(center_x - draw_w * 0.5, bottom_y - draw_h),
            egui::pos2(center_x + draw_w * 0.5, bottom_y),
        )
    } else {
        let box_aspect = card_rect.width() / card_rect.height();
        let (base_w, base_h) = if tex_aspect > box_aspect {
            let h = card_rect.height();
            (h * tex_aspect, h)
        } else {
            let w = card_rect.width();
            (w, w / tex_aspect)
        };
        let draw_w = base_w * framing.scale;
        let draw_h = base_h * framing.scale;
        let min_x = card_rect.min.x
            + (card_rect.width() - draw_w) * 0.5
            + framing.offset_x * card_rect.width();
        let min_y = card_rect.min.y
            + (card_rect.height() - draw_h) * 0.15
            + framing.offset_y * card_rect.height();
        egui::Rect::from_min_size(egui::pos2(min_x, min_y), egui::vec2(draw_w, draw_h))
    };

    let visible = raw_rect.intersect(card_rect);
    if !visible.is_positive() {
        return;
    }

    let raw_w = raw_rect.width().max(1.0);
    let raw_h = raw_rect.height().max(1.0);
    let u0 = ((visible.min.x - raw_rect.min.x) / raw_w).clamp(0.0, 1.0);
    let u1 = ((visible.max.x - raw_rect.min.x) / raw_w).clamp(0.0, 1.0);
    let v0 = ((visible.min.y - raw_rect.min.y) / raw_h).clamp(0.0, 1.0);
    let v1 = ((visible.max.y - raw_rect.min.y) / raw_h).clamp(0.0, 1.0);

    let touch_left = (visible.min.x - card_rect.min.x).abs() <= 0.5;
    let touch_right = (visible.max.x - card_rect.max.x).abs() <= 0.5;
    let touch_top = (visible.min.y - card_rect.min.y).abs() <= 0.5;
    let touch_bottom = (visible.max.y - card_rect.max.y).abs() <= 0.5;

    let clipped_radius = CornerRadius {
        nw: if touch_left && touch_top {
            radius.nw
        } else {
            0
        },
        ne: if touch_right && touch_top {
            radius.ne
        } else {
            0
        },
        sw: if touch_left && touch_bottom {
            radius.sw
        } else {
            0
        },
        se: if touch_right && touch_bottom {
            radius.se
        } else {
            0
        },
    };

    egui::Image::from_texture((tex_id, visible.size()))
        .uv(egui::Rect::from_min_max(
            egui::pos2(u0, v0),
            egui::pos2(u1, v1),
        ))
        .tint(tint)
        .corner_radius(clipped_radius)
        .paint_at(ui, visible);
}

/// Paints the complete shared base of a character poster card: luminous element backdrop,
/// framed transparent artwork (or monogram fallback), rounded bottom scrim, and top rarity/element
/// capsules.
pub fn paint_character_card_base(ui: &mut egui::Ui, spec: &CharacterCardFrame<'_>) {
    theme::paint_element_card_backdrop(
        ui.painter(),
        spec.rect,
        spec.radius,
        spec.element,
        spec.is_five_star,
        spec.hover_t,
    );

    if let Some((tex_id, tex_size)) = spec.tex {
        paint_character_artwork_framed(
            ui,
            spec.rect,
            spec.radius,
            tex_id,
            tex_size,
            spec.framing,
            spec.tint,
        );
    } else {
        let palette = theme::element_palette(spec.element);
        let mono = card_monogram(spec.name);
        ui.painter().text(
            spec.rect.center() - egui::vec2(0.0, 18.0),
            egui::Align2::CENTER_CENTER,
            mono,
            egui::FontId::proportional(38.0),
            palette.pattern,
        );
        ui.painter().text(
            spec.rect.center() + egui::vec2(0.0, 22.0),
            egui::Align2::CENTER_CENTER,
            "No photo yet",
            egui::FontId::proportional(11.0),
            theme::TEXT_SECONDARY,
        );
    }

    theme::paint_poster_scrim(ui.painter(), spec.rect, spec.radius);

    // Top-left rarity capsule + top-right element pill via `new_child` so parent row cursor never shifts.
    let top_rect = egui::Rect::from_min_size(
        spec.rect.min + egui::vec2(8.0, 8.0),
        egui::vec2((spec.rect.width() - 16.0).max(20.0), 24.0),
    );
    let mut top_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(top_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );

    let rarity_color = if spec.is_five_star {
        theme::ACCENT_GOLD
    } else {
        Color32::from_rgb(0xC2, 0x99, 0xF0)
    };
    draw_card_capsule(
        &mut top_ui,
        if spec.is_five_star { "5★" } else { "4★" },
        rarity_color,
    );

    if spec.element != Element::Unknown {
        top_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            draw_card_capsule(
                ui,
                spec.element.label(),
                theme::element_palette(spec.element).pattern,
            );
        });
    }
}

fn draw_card_capsule(ui: &mut egui::Ui, label: &str, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(10, 14, 22, 198))
        .stroke(Stroke::new(1.0, theme::with_alpha(color, 130)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(10.5).strong().color(color));
        });
}

fn card_monogram(name: &str) -> String {
    let mut chars = name.trim().chars().filter(|c| !c.is_whitespace());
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

/// Convenience helper for stroking a card's crisp inner border.
pub fn paint_card_border(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: CornerRadius,
    width: f32,
    color: Color32,
) {
    painter.rect_stroke(rect, radius, Stroke::new(width, color), StrokeKind::Inside);
}
