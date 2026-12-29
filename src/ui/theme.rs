//! Refined Teyvat Celestial Slate theme, color palette, and shared UI primitives.

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::model::{Element, StarRarity};

pub const BG_BASE: Color32 = Color32::from_rgb(0x11, 0x14, 0x1B);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0x15, 0x19, 0x23);
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x1C, 0x22, 0x2F);
pub const BG_SURFACE_HOVER: Color32 = Color32::from_rgb(0x24, 0x2C, 0x3D);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x14, 0x18, 0x21);

pub const GLASS_SIDEBAR: Color32 = Color32::from_rgba_unmultiplied_const(14, 18, 27, 224);
pub const GLASS_RAIL: Color32 = Color32::from_rgba_unmultiplied_const(12, 16, 24, 228);
pub const RAIL_ACTIVE_BG: Color32 = Color32::from_rgba_unmultiplied_const(216, 180, 106, 36);
pub const GLASS_CARD: Color32 = Color32::from_rgba_unmultiplied_const(22, 28, 41, 214);
pub const GLASS_CARD_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(30, 38, 56, 232);
pub const GLASS_MODAL: Color32 = Color32::from_rgba_unmultiplied_const(20, 25, 37, 244);
pub const GLASS_INPUT: Color32 = Color32::from_rgba_unmultiplied_const(14, 18, 26, 232);

pub const HAIRLINE_LIGHT: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 22);
pub const HAIRLINE_GOLD: Color32 = Color32::from_rgba_unmultiplied_const(216, 180, 106, 110);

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

/// Rich luminous elemental palette used for character card backdrops, banners, and wallpapers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementPalette {
    pub top: Color32,
    pub mid: Color32,
    pub bottom: Color32,
    pub glow: Color32,
    pub pattern: Color32,
}

/// Returns the luminous [`ElementPalette`] for a Genshin [`Element`].
#[must_use]
pub const fn element_palette(element: Element) -> ElementPalette {
    match element {
        Element::Hydro => ElementPalette {
            top: Color32::from_rgb(0x14, 0x5B, 0x9E),
            mid: Color32::from_rgb(0x1E, 0x82, 0xCC),
            bottom: Color32::from_rgb(0x0B, 0x22, 0x42),
            glow: Color32::from_rgb(0x4F, 0xC3, 0xF7),
            pattern: Color32::from_rgb(0x7B, 0xD8, 0xFF),
        },
        Element::Dendro => ElementPalette {
            top: Color32::from_rgb(0x1D, 0x69, 0x35),
            mid: Color32::from_rgb(0x2E, 0x90, 0x4C),
            bottom: Color32::from_rgb(0x0D, 0x26, 0x17),
            glow: Color32::from_rgb(0x6E, 0xE0, 0x7E),
            pattern: Color32::from_rgb(0x98, 0xF0, 0x96),
        },
        Element::Pyro => ElementPalette {
            top: Color32::from_rgb(0xA6, 0x30, 0x1C),
            mid: Color32::from_rgb(0xCF, 0x52, 0x26),
            bottom: Color32::from_rgb(0x2B, 0x10, 0x0D),
            glow: Color32::from_rgb(0xFF, 0x8C, 0x4A),
            pattern: Color32::from_rgb(0xFF, 0xB0, 0x70),
        },
        Element::Cryo => ElementPalette {
            top: Color32::from_rgb(0x1E, 0x6B, 0x91),
            mid: Color32::from_rgb(0x3E, 0xA4, 0xCC),
            bottom: Color32::from_rgb(0x0E, 0x24, 0x38),
            glow: Color32::from_rgb(0x8C, 0xE6, 0xFF),
            pattern: Color32::from_rgb(0xC0, 0xF2, 0xFF),
        },
        Element::Electro => ElementPalette {
            top: Color32::from_rgb(0x4E, 0x26, 0x8F),
            mid: Color32::from_rgb(0x73, 0x3E, 0xC2),
            bottom: Color32::from_rgb(0x18, 0x0E, 0x30),
            glow: Color32::from_rgb(0xB9, 0x85, 0xFF),
            pattern: Color32::from_rgb(0xD4, 0xB0, 0xFF),
        },
        Element::Anemo => ElementPalette {
            top: Color32::from_rgb(0x18, 0x75, 0x6A),
            mid: Color32::from_rgb(0x2F, 0xA8, 0x93),
            bottom: Color32::from_rgb(0x0C, 0x29, 0x26),
            glow: Color32::from_rgb(0x6B, 0xEB, 0xD2),
            pattern: Color32::from_rgb(0xA2, 0xF5, 0xE4),
        },
        Element::Geo => ElementPalette {
            top: Color32::from_rgb(0x8C, 0x60, 0x16),
            mid: Color32::from_rgb(0xBE, 0x8B, 0x28),
            bottom: Color32::from_rgb(0x26, 0x1A, 0x0A),
            glow: Color32::from_rgb(0xF2, 0xC6, 0x5C),
            pattern: Color32::from_rgb(0xFF, 0xE0, 0x8A),
        },
        Element::Unknown => ElementPalette {
            top: Color32::from_rgb(0x28, 0x33, 0x4A),
            mid: Color32::from_rgb(0x1E, 0x27, 0x3A),
            bottom: Color32::from_rgb(0x10, 0x14, 0x1F),
            glow: Color32::from_rgb(0x8D, 0x96, 0xA8),
            pattern: Color32::from_rgb(0xAA, 0xB4, 0xC8),
        },
    }
}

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

/// Returns `color` with the given unmultiplied alpha (`0..=255`).
#[must_use]
pub const fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    let [r, g, b, a] = color.to_array();
    if a == 255 {
        return Color32::from_rgba_unmultiplied_const(r, g, b, alpha);
    }
    if a == 0 {
        return Color32::TRANSPARENT;
    }
    Color32::from_rgba_unmultiplied_const(
        unmultiply_channel(r, a),
        unmultiply_channel(g, a),
        unmultiply_channel(b, a),
        alpha,
    )
}

const fn unmultiply_channel(channel: u8, alpha: u8) -> u8 {
    let a = alpha as u32;
    let unmultiplied = (channel as u32 * 255 + a / 2) / a;
    if unmultiplied > 255 {
        255
    } else {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "guarded above to be at most 255"
        )]
        {
            unmultiplied as u8
        }
    }
}

/// Linearly interpolates between two colors in unmultiplied sRGBA space, clamping `t` to `0.0..=1.0`.
#[must_use]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
    let sa = a.to_srgba_unmultiplied();
    let sb = b.to_srgba_unmultiplied();
    let lerp_u8 = |c0: u8, c1: u8| -> u8 {
        let value = f32::from(c0) + (f32::from(c1) - f32::from(c0)) * t;
        to_u8_clamped(value)
    };
    Color32::from_rgba_unmultiplied(
        lerp_u8(sa[0], sb[0]),
        lerp_u8(sa[1], sb[1]),
        lerp_u8(sa[2], sb[2]),
        lerp_u8(sa[3], sb[3]),
    )
}

/// Paints a smooth vertical linear gradient across `rect`.
pub fn paint_vertical_gradient(
    painter: &egui::Painter,
    rect: egui::Rect,
    top: Color32,
    bottom: Color32,
) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// Paints a smooth horizontal linear gradient across `rect`.
pub fn paint_horizontal_gradient(
    painter: &egui::Painter,
    rect: egui::Rect,
    left: Color32,
    right: Color32,
) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// Paints a smooth rounded-bottom scrim over the lower ~38% of a poster card.
pub fn paint_poster_scrim(painter: &egui::Painter, rect: egui::Rect, radius: CornerRadius) {
    if !rect.is_positive() {
        return;
    }

    let h = rect.height().max(1.0);
    let y_start = rect.min.y + h * 0.62;
    let y_mid = rect.min.y + h * 0.79;
    let max_r = (rect.width() * 0.5).min(h * 0.5);
    let bottom_left_r = f32::from(radius.sw).min(max_r);
    let bottom_right_r = f32::from(radius.se).min(max_r);
    let r_bot = bottom_left_r.max(bottom_right_r);

    let mut ys = Vec::with_capacity(12);
    ys.push(y_start);
    ys.push(y_mid);
    if r_bot > 0.25 {
        let arc_start = (rect.max.y - r_bot).max(y_start);
        if arc_start > y_start + 0.5 && (arc_start - y_mid).abs() > 0.5 {
            ys.push(arc_start);
        }
        let steps = 7_u8;
        for step in 1..=steps {
            let frac = f32::from(step) / f32::from(steps);
            let y = arc_start + (rect.max.y - arc_start) * frac;
            if ys.last().is_none_or(|&prev| y > prev + 0.25) {
                ys.push(y);
            }
        }
    }
    if ys.last().is_none_or(|&prev| prev < rect.max.y - 0.1) {
        ys.push(rect.max.y);
    }
    ys.sort_by(f32::total_cmp);

    let mut mesh = egui::Mesh::default();
    for &y in &ys {
        let left_arc_dy = (y - (rect.max.y - bottom_left_r)).max(0.0);
        let inset_l = if left_arc_dy > 0.0 && bottom_left_r > 0.0 {
            bottom_left_r
                - (bottom_left_r * bottom_left_r - left_arc_dy * left_arc_dy)
                    .max(0.0)
                    .sqrt()
        } else {
            0.0
        };
        let right_arc_dy = (y - (rect.max.y - bottom_right_r)).max(0.0);
        let inset_r = if right_arc_dy > 0.0 && bottom_right_r > 0.0 {
            bottom_right_r
                - (bottom_right_r * bottom_right_r - right_arc_dy * right_arc_dy)
                    .max(0.0)
                    .sqrt()
        } else {
            0.0
        };

        let frac = ((y - rect.min.y) / h).clamp(0.62, 1.0);
        let alpha_f = if frac <= 0.79 {
            let t = (frac - 0.62) / (0.79 - 0.62);
            92.0 * t
        } else {
            let t = (frac - 0.79) / (1.0 - 0.79);
            92.0 + (202.0 - 92.0) * t
        };
        let color = Color32::from_rgba_unmultiplied(6, 9, 16, to_u8_clamped(alpha_f));
        mesh.colored_vertex(egui::pos2(rect.min.x + inset_l, y), color);
        mesh.colored_vertex(egui::pos2(rect.max.x - inset_r, y), color);
    }

    for row in 0..ys.len().saturating_sub(1) {
        let Ok(base) = u32::try_from(row * 2) else {
            break;
        };
        mesh.add_triangle(base, base + 1, base + 3);
        mesh.add_triangle(base, base + 3, base + 2);
    }

    painter.add(egui::Shape::mesh(mesh));
}

/// Paints a luminous rounded elemental card backdrop with subtle motifs behind transparent art.
pub fn paint_element_card_backdrop(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: CornerRadius,
    element: Element,
    is_five_star: bool,
    hover_t: f32,
) {
    if !rect.is_positive() {
        return;
    }

    let hover = if hover_t.is_nan() {
        0.0
    } else {
        hover_t.clamp(0.0, 1.0)
    };
    let palette = element_palette(element);
    let rarity_nuance = if is_five_star {
        ACCENT_GOLD
    } else {
        Color32::from_rgb(0xA6, 0x77, 0xDC)
    };

    let top_color = lerp_color(
        lerp_color(palette.top, palette.glow, 0.08 * hover),
        rarity_nuance,
        if is_five_star { 0.08 } else { 0.04 },
    );
    let mid_color = lerp_color(palette.mid, palette.glow, 0.08 * hover);
    let bottom_color = palette.bottom;
    let center_color = lerp_color(palette.mid, palette.glow, 0.24 + 0.14 * hover);

    let perimeter = rounded_rect_perimeter(rect, radius);
    let Some((&first, remaining)) = perimeter.split_first() else {
        return;
    };

    let mut mesh = egui::Mesh::default();
    let h = rect.height().max(1.0);
    let center = egui::pos2(rect.center().x, rect.min.y + h * 0.36);
    mesh.colored_vertex(center, center_color);

    for &pos in std::iter::once(&first).chain(remaining.iter()) {
        let t = ((pos.y - rect.min.y) / h).clamp(0.0, 1.0);
        let color = if t <= 0.36 {
            lerp_color(top_color, mid_color, t / 0.36)
        } else {
            let low_t = ((t - 0.36) / 0.64).clamp(0.0, 1.0);
            let eased = low_t * low_t * (3.0 - 2.0 * low_t);
            lerp_color(mid_color, bottom_color, eased)
        };
        mesh.colored_vertex(pos, color);
    }

    let count = perimeter.len();
    for i in 0..count {
        let next = (i + 1) % count;
        let (Ok(a), Ok(b)) = (u32::try_from(i + 1), u32::try_from(next + 1)) else {
            break;
        };
        mesh.add_triangle(0, a, b);
    }
    painter.add(egui::Shape::mesh(mesh));

    // Soft radial halo behind head & shoulders, kept strictly inside rounded card bounds.
    let halo_bounds = rect.shrink(4.0);
    if halo_bounds.is_positive() {
        let halo_center = egui::pos2(rect.center().x, rect.min.y + h * 0.34);
        let max_r = (halo_bounds.width() * 0.44).min(halo_bounds.height() * 0.36);
        let glow_rgb = (palette.glow.r(), palette.glow.g(), palette.glow.b());
        let peak = 11.0 + 5.0 * hover;
        let clipped = painter.with_clip_rect(halo_bounds);
        paint_soft_glow(&clipped, halo_center, max_r, glow_rgb, peak);
    }

    // Subtle elemental motif lines strictly inside a safe inset rectangle.
    let motif_rect = rect.shrink(16.0);
    if motif_rect.width() >= 28.0 && motif_rect.height() >= 28.0 {
        let clipped = painter.with_clip_rect(motif_rect);
        paint_element_motif(&clipped, motif_rect, element, palette.pattern, hover);
    }
}

/// Paints a wide rounded element-tinted banner backdrop with well-framed transparent artwork.
pub fn paint_character_banner_backdrop(
    ui: &egui::Ui,
    rect: egui::Rect,
    radius: CornerRadius,
    element: Element,
    tex: Option<(egui::TextureId, egui::Vec2)>,
) {
    if !rect.is_positive() {
        return;
    }

    let painter = ui.painter();
    let palette = element_palette(element);
    let left_color = lerp_color(Color32::from_rgb(0x0B, 0x0F, 0x19), palette.bottom, 0.55);
    let mid_color = lerp_color(palette.bottom, palette.top, 0.58);
    let right_color = lerp_color(palette.mid, palette.top, 0.42);

    let perimeter = rounded_rect_perimeter(rect, radius);
    if !perimeter.is_empty() {
        let mut bg_mesh = egui::Mesh::default();
        let w = rect.width().max(1.0);
        bg_mesh.colored_vertex(
            egui::pos2(rect.min.x + w * 0.55, rect.center().y),
            mid_color,
        );
        for &pos in &perimeter {
            let t = ((pos.x - rect.min.x) / w).clamp(0.0, 1.0);
            let color = if t <= 0.55 {
                lerp_color(left_color, mid_color, t / 0.55)
            } else {
                lerp_color(mid_color, right_color, (t - 0.55) / 0.45)
            };
            bg_mesh.colored_vertex(pos, color);
        }
        let count = perimeter.len();
        for i in 0..count {
            let next = (i + 1) % count;
            let (Ok(a), Ok(b)) = (u32::try_from(i + 1), u32::try_from(next + 1)) else {
                break;
            };
            bg_mesh.add_triangle(0, a, b);
        }
        painter.add(egui::Shape::mesh(bg_mesh));
    }

    // Subtle right-half elemental motif behind the character bust.
    let motif_rect = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + rect.width() * 0.56, rect.min.y + 14.0),
        egui::pos2(rect.max.x - 16.0, rect.max.y - 14.0),
    );
    if motif_rect.width() >= 40.0 && motif_rect.height() >= 40.0 {
        let clipped = painter.with_clip_rect(motif_rect);
        paint_element_motif(&clipped, motif_rect, element, palette.pattern, 0.25);
    }

    if let Some((tex_id, tex_size)) = tex
        && tex_size.x > 0.0
        && tex_size.y > 0.0
    {
        let aspect = tex_size.x / tex_size.y;
        let max_art_w = (rect.width() * 0.42).max(48.0);
        let target_h = (rect.height() * 1.04).max(1.0);
        let natural_w = target_h * aspect;
        let draw_w = natural_w.min(max_art_w);
        let draw_h = draw_w / aspect;

        let art_max_x = (rect.max.x - 10.0).max(rect.min.x + draw_w);
        let art_min_x = (art_max_x - draw_w).max(rect.min.x + rect.width() * 0.48);
        let raw_top = rect.max.y - draw_h;
        let vis_top = raw_top.max(rect.min.y + 4.0);
        let art_rect = egui::Rect::from_min_max(
            egui::pos2(art_min_x, vis_top),
            egui::pos2(art_max_x.min(rect.max.x), rect.max.y),
        );

        let v_top = ((vis_top - raw_top) / draw_h).clamp(0.0, 0.25);
        let uv_rect = egui::Rect::from_min_max(egui::pos2(0.0, v_top), egui::pos2(1.0, 1.0));
        let edge_clearance = (rect.max.x - art_rect.max.x).max(0.0);
        let right_radius = CornerRadius {
            nw: 0,
            sw: 0,
            ne: if edge_clearance < f32::from(radius.ne) {
                radius.ne
            } else {
                0
            },
            se: if edge_clearance < f32::from(radius.se) {
                radius.se
            } else {
                0
            },
        };
        painter.add(rounded_right_faded_texture_shape(
            art_rect,
            right_radius,
            tex_id,
            uv_rect,
            248.0,
            0.24,
        ));
    }

    // Subtle left-side readability scrim keeping profile name, buttons & KPIs razor-sharp.
    let scrim_rect = egui::Rect::from_min_max(
        rect.min,
        egui::pos2(rect.min.x + rect.width() * 0.58, rect.max.y),
    );
    let scrim_perim = rounded_rect_perimeter(
        scrim_rect,
        CornerRadius {
            nw: radius.nw,
            sw: radius.sw,
            ne: 0,
            se: 0,
        },
    );
    if !scrim_perim.is_empty() {
        let mut scrim_mesh = egui::Mesh::default();
        let sw = scrim_rect.width().max(1.0);
        let scrim_left = Color32::from_rgba_unmultiplied(9, 13, 21, 165);
        let scrim_right = Color32::from_rgba_unmultiplied(9, 13, 21, 0);
        scrim_mesh.colored_vertex(
            scrim_rect.center(),
            lerp_color(scrim_left, scrim_right, 0.5),
        );
        for &pos in &scrim_perim {
            let t = ((pos.x - scrim_rect.min.x) / sw).clamp(0.0, 1.0);
            let eased = t * t;
            scrim_mesh.colored_vertex(pos, lerp_color(scrim_left, scrim_right, eased));
        }
        let count = scrim_perim.len();
        for i in 0..count {
            let next = (i + 1) % count;
            let (Ok(a), Ok(b)) = (u32::try_from(i + 1), u32::try_from(next + 1)) else {
                break;
            };
            scrim_mesh.add_triangle(0, a, b);
        }
        painter.add(egui::Shape::mesh(scrim_mesh));
    }
}

fn paint_element_motif(
    painter: &egui::Painter,
    rect: egui::Rect,
    element: Element,
    color: Color32,
    hover_t: f32,
) {
    let base_alpha = to_u8_clamped(18.0 + 10.0 * hover_t);
    let soft_alpha = to_u8_clamped(14.0 + 8.0 * hover_t);
    let stroke = Stroke::new(1.1, with_alpha(color, base_alpha));
    let soft = with_alpha(color, soft_alpha);
    let w = rect.width();
    let h = rect.height();

    match element {
        Element::Hydro => {
            let c = egui::pos2(rect.max.x - w * 0.24, rect.min.y + h * 0.28);
            for frac in [0.16, 0.29, 0.43] {
                paint_arc_polyline(
                    painter,
                    c,
                    w.min(h) * frac,
                    0.35,
                    std::f32::consts::PI + 0.55,
                    stroke,
                );
            }
            painter.circle_filled(
                egui::pos2(rect.min.x + w * 0.20, rect.min.y + h * 0.22),
                2.2,
                soft,
            );
            painter.circle_filled(
                egui::pos2(rect.max.x - w * 0.16, rect.min.y + h * 0.52),
                1.8,
                soft,
            );
        }
        Element::Dendro => {
            let c = egui::pos2(rect.max.x - w * 0.26, rect.min.y + h * 0.24);
            let r = w.min(h) * 0.20;
            let pts = [
                c + egui::vec2(0.0, -r),
                c + egui::vec2(r * 0.62, 0.0),
                c + egui::vec2(0.0, r),
                c + egui::vec2(-r * 0.62, 0.0),
                c + egui::vec2(0.0, -r),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), stroke));
            painter.line_segment(
                [c + egui::vec2(0.0, -r * 0.8), c + egui::vec2(0.0, r * 0.8)],
                stroke,
            );
            for (fx, fy, sr) in [(0.22, 0.18, 2.4), (0.34, 0.40, 1.8), (0.82, 0.44, 2.0)] {
                painter.circle_filled(
                    egui::pos2(rect.min.x + w * fx, rect.min.y + h * fy),
                    sr,
                    soft,
                );
            }
        }
        Element::Pyro => {
            let p0 = egui::pos2(rect.min.x + w * 0.18, rect.min.y + h * 0.52);
            let p1 = egui::pos2(rect.max.x - w * 0.12, rect.min.y + h * 0.10);
            painter.line_segment([p0, p1], stroke);
            let p2 = egui::pos2(rect.min.x + w * 0.34, rect.min.y + h * 0.62);
            let p3 = egui::pos2(rect.max.x - w * 0.08, rect.min.y + h * 0.28);
            painter.line_segment([p2, p3], Stroke::new(0.9, soft));
            for (fx, fy, sr) in [
                (0.24, 0.26, 2.0),
                (0.76, 0.18, 2.5),
                (0.84, 0.38, 1.8),
                (0.60, 0.12, 1.6),
            ] {
                painter.circle_filled(
                    egui::pos2(rect.min.x + w * fx, rect.min.y + h * fy),
                    sr,
                    soft,
                );
            }
        }
        Element::Cryo => {
            let c = egui::pos2(rect.max.x - w * 0.25, rect.min.y + h * 0.25);
            let arm = w.min(h) * 0.20;
            for idx in 0..6_u8 {
                let angle = f32::from(idx) * std::f32::consts::FRAC_PI_3;
                let dir = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment([c, c + dir * arm], stroke);
                let branch = c + dir * (arm * 0.62);
                let perp_a = angle + 0.72;
                let perp_b = angle - 0.72;
                painter.line_segment(
                    [
                        branch,
                        branch + egui::vec2(perp_a.cos(), perp_a.sin()) * (arm * 0.30),
                    ],
                    Stroke::new(0.9, soft),
                );
                painter.line_segment(
                    [
                        branch,
                        branch + egui::vec2(perp_b.cos(), perp_b.sin()) * (arm * 0.30),
                    ],
                    Stroke::new(0.9, soft),
                );
            }
        }
        Element::Electro => {
            let c = egui::pos2(rect.min.x + w * 0.28, rect.min.y + h * 0.26);
            paint_arc_polyline(painter, c, w.min(h) * 0.28, -0.5, 1.25, stroke);
            let star_c = egui::pos2(rect.max.x - w * 0.24, rect.min.y + h * 0.22);
            let r = w.min(h) * 0.13;
            let pts = [
                star_c + egui::vec2(0.0, -r),
                star_c + egui::vec2(r * 0.36, -r * 0.36),
                star_c + egui::vec2(r, 0.0),
                star_c + egui::vec2(r * 0.36, r * 0.36),
                star_c + egui::vec2(0.0, r),
                star_c + egui::vec2(-r * 0.36, r * 0.36),
                star_c + egui::vec2(-r, 0.0),
                star_c + egui::vec2(-r * 0.36, -r * 0.36),
                star_c + egui::vec2(0.0, -r),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), stroke));
        }
        Element::Anemo => {
            let c1 = egui::pos2(rect.min.x + w * 0.44, rect.min.y + h * 0.36);
            paint_arc_polyline(painter, c1, w.min(h) * 0.34, -2.5, -0.35, stroke);
            let c2 = egui::pos2(rect.min.x + w * 0.56, rect.min.y + h * 0.46);
            paint_arc_polyline(
                painter,
                c2,
                w.min(h) * 0.26,
                -2.2,
                -0.15,
                Stroke::new(0.9, soft),
            );
            painter.circle_filled(
                egui::pos2(rect.max.x - w * 0.20, rect.min.y + h * 0.18),
                2.0,
                soft,
            );
        }
        Element::Geo => {
            let c = egui::pos2(rect.max.x - w * 0.26, rect.min.y + h * 0.28);
            for frac in [0.14, 0.24] {
                let r = w.min(h) * frac;
                let pts = [
                    c + egui::vec2(0.0, -r),
                    c + egui::vec2(r, 0.0),
                    c + egui::vec2(0.0, r),
                    c + egui::vec2(-r, 0.0),
                    c + egui::vec2(0.0, -r),
                ];
                painter.add(egui::Shape::line(pts.to_vec(), stroke));
            }
            painter.line_segment(
                [
                    egui::pos2(rect.min.x + w * 0.14, rect.min.y + h * 0.40),
                    egui::pos2(rect.max.x - w * 0.18, rect.min.y + h * 0.08),
                ],
                Stroke::new(0.9, soft),
            );
        }
        Element::Unknown => {
            let star_c = egui::pos2(rect.max.x - w * 0.26, rect.min.y + h * 0.22);
            let r = w.min(h) * 0.10;
            painter.line_segment(
                [star_c + egui::vec2(-r, 0.0), star_c + egui::vec2(r, 0.0)],
                stroke,
            );
            painter.line_segment(
                [star_c + egui::vec2(0.0, -r), star_c + egui::vec2(0.0, r)],
                stroke,
            );
        }
    }
}

fn paint_arc_polyline(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    stroke: Stroke,
) {
    let steps = 14_u8;
    let mut pts = Vec::with_capacity(usize::from(steps) + 1);
    for step in 0..=steps {
        let t = f32::from(step) / f32::from(steps);
        let angle = start_angle + (end_angle - start_angle) * t;
        pts.push(egui::pos2(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        ));
    }
    painter.add(egui::Shape::line(pts, stroke));
}

/// Renders a clickable material name paired with a compact vector Copy icon button.
///
/// Clicking either the label or icon copies `copy_text` to the clipboard, shows a brief
/// green checkmark `"Copied"` feedback state, and returns `Some(copy_text.to_owned())`.
pub fn draw_copyable_material_name(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    display_label: &str,
    copy_text: &str,
    max_width: Option<f32>,
) -> Option<String> {
    draw_copyable_material_name_scaled(ui, id_salt, display_label, copy_text, max_width, 1.0)
}

/// Same as [`draw_copyable_material_name`], scaled proportionally by `scale` for enlarged views.
pub fn draw_copyable_material_name_scaled(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    display_label: &str,
    copy_text: &str,
    max_width: Option<f32>,
    scale: f32,
) -> Option<String> {
    use std::hash::Hasher as _;
    let s = if scale.is_nan() {
        1.0
    } else {
        scale.clamp(0.75, 2.0)
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    id_salt.hash(&mut hasher);
    let copy_id = ui.scope_id().with("copy_feedback").with(hasher.finish());

    let now = ui.ctx().input(|i| i.time);
    let copied_until: Option<f64> = ui.ctx().data(|d| d.get_temp(copy_id));
    let is_copied = copied_until.is_some_and(|exp| now < exp);
    if is_copied {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(80));
    }

    let mut copied_value = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0 * s;

        let reserved = if is_copied { 60.0 * s } else { 22.0 * s };
        let label_text = egui::RichText::new(display_label)
            .size(13.0 * s)
            .strong()
            .color(TEXT_PRIMARY);
        let label_resp = if let Some(limit) = max_width {
            let label_max = (limit - reserved).max(32.0);
            ui.add_sized(
                egui::vec2(label_max, 18.0 * s),
                egui::Label::new(label_text)
                    .truncate()
                    .sense(egui::Sense::click()),
            )
        } else {
            ui.add(
                egui::Label::new(label_text)
                    .truncate()
                    .sense(egui::Sense::click()),
            )
        };

        if label_resp.hovered() {
            let underline_y = label_resp.rect.bottom() - 1.0;
            ui.painter().line_segment(
                [
                    egui::pos2(label_resp.rect.left(), underline_y),
                    egui::pos2(label_resp.rect.right(), underline_y),
                ],
                Stroke::new(1.0, with_alpha(ACCENT_GOLD, 165)),
            );
        }
        let label_clicked = label_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!("Click to copy: {copy_text}"))
            .clicked();

        let icon_clicked = if is_copied {
            let (check_rect, _) =
                ui.allocate_exact_size(egui::vec2(12.0 * s, 12.0 * s), egui::Sense::hover());
            let c = check_rect.center();
            ui.painter().line_segment(
                [
                    c + egui::vec2(-4.0 * s, 0.5 * s),
                    c + egui::vec2(-s, 3.5 * s),
                ],
                Stroke::new(1.6 * s, STATUS_DONE),
            );
            ui.painter().line_segment(
                [
                    c + egui::vec2(-s, 3.5 * s),
                    c + egui::vec2(4.5 * s, -3.0 * s),
                ],
                Stroke::new(1.6 * s, STATUS_DONE),
            );
            ui.label(
                egui::RichText::new("Copied")
                    .size(10.5 * s)
                    .strong()
                    .color(STATUS_DONE),
            );
            false
        } else {
            let (btn_rect, btn_resp) =
                ui.allocate_exact_size(egui::vec2(18.0 * s, 18.0 * s), egui::Sense::click());
            let icon_color = if btn_resp.hovered() {
                ui.painter().rect_filled(
                    btn_rect,
                    CornerRadius::same(to_u8_clamped(4.0 * s)),
                    with_alpha(ACCENT_GOLD, 32),
                );
                ACCENT_GOLD
            } else {
                TEXT_MUTED
            };
            let stroke = Stroke::new(1.15 * s, icon_color);
            let back = egui::Rect::from_center_size(
                btn_rect.center() + egui::vec2(-1.8 * s, -1.8 * s),
                egui::vec2(7.0 * s, 8.2 * s),
            );
            let front = egui::Rect::from_center_size(
                btn_rect.center() + egui::vec2(1.8 * s, 1.8 * s),
                egui::vec2(7.0 * s, 8.2 * s),
            );
            ui.painter()
                .rect_stroke(back, CornerRadius::same(1), stroke, StrokeKind::Inside);
            ui.painter()
                .rect_filled(front, CornerRadius::same(1), BG_INPUT);
            ui.painter()
                .rect_stroke(front, CornerRadius::same(1), stroke, StrokeKind::Inside);
            btn_resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("Copy \"{copy_text}\""))
                .clicked()
        };

        if label_clicked || icon_clicked {
            ui.ctx().copy_text(copy_text.to_owned());
            ui.ctx().data_mut(|d| d.insert_temp(copy_id, now + 1.6));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(80));
            copied_value = Some(copy_text.to_owned());
        }
    });

    copied_value
}

fn rounded_rect_perimeter(rect: egui::Rect, radius: CornerRadius) -> Vec<egui::Pos2> {
    let max_r = (rect.width() * 0.5).min(rect.height() * 0.5);
    let corner_steps = 5_usize;
    let corners = [
        (
            f32::from(radius.ne).min(max_r),
            rect.max.x,
            rect.min.y,
            -1.0_f32,
            1.0_f32,
            -std::f32::consts::FRAC_PI_2,
        ),
        (
            f32::from(radius.se).min(max_r),
            rect.max.x,
            rect.max.y,
            -1.0_f32,
            -1.0_f32,
            0.0,
        ),
        (
            f32::from(radius.sw).min(max_r),
            rect.min.x,
            rect.max.y,
            1.0_f32,
            -1.0_f32,
            std::f32::consts::FRAC_PI_2,
        ),
        (
            f32::from(radius.nw).min(max_r),
            rect.min.x,
            rect.min.y,
            1.0_f32,
            1.0_f32,
            std::f32::consts::PI,
        ),
    ];

    let mut pts = Vec::with_capacity(corners.len() * (corner_steps + 1));
    for (r, cx_edge, cy_edge, ox, oy, start_angle) in corners {
        if r <= 0.25 {
            pts.push(egui::pos2(cx_edge, cy_edge));
            continue;
        }
        let cx = cx_edge + ox * r;
        let cy = cy_edge + oy * r;
        for step in 0..=corner_steps {
            #[expect(clippy::cast_precision_loss, reason = "corner_steps is 5")]
            let frac = step as f32 / corner_steps as f32;
            let angle = start_angle + frac * std::f32::consts::FRAC_PI_2;
            pts.push(egui::pos2(cx + r * angle.cos(), cy + r * angle.sin()));
        }
    }
    pts
}

fn rounded_right_faded_texture_shape(
    rect: egui::Rect,
    corner_radius: CornerRadius,
    tex_id: egui::TextureId,
    uv: egui::Rect,
    max_alpha: f32,
    fade_frac: f32,
) -> egui::Shape {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let r = f32::from(corner_radius.ne.max(corner_radius.se))
        .min(w * 0.5)
        .min(h * 0.5);
    let straight_right = rect.max.x - r;

    let body_steps = 12_u8;
    let arc_steps = 6_u8;
    let mut xs = Vec::with_capacity(usize::from(body_steps) + usize::from(arc_steps) + 1);
    for i in 0..=body_steps {
        let t = f32::from(i) / f32::from(body_steps);
        xs.push(rect.min.x + (straight_right - rect.min.x) * t);
    }
    if r > 0.0 {
        for i in 1..=arc_steps {
            let angle = (f32::from(i) / f32::from(arc_steps)) * std::f32::consts::FRAC_PI_2;
            xs.push(straight_right + r * angle.sin());
        }
    }

    let fade_width = fade_frac.clamp(0.05, 0.90);
    let mut mesh = egui::Mesh::with_texture(tex_id);
    for &x in &xs {
        let dx = (x - straight_right).max(0.0);
        let dy = if dx > 0.0 && r > 0.0 {
            r - (r * r - dx * dx).max(0.0).sqrt()
        } else {
            0.0
        };
        let top_y = rect.min.y + dy;
        let bot_y = rect.max.y - dy;

        let u_frac = ((x - rect.min.x) / w).clamp(0.0, 1.0);
        let u = egui::lerp(uv.min.x..=uv.max.x, u_frac);
        let v_top = egui::lerp(uv.min.y..=uv.max.y, (top_y - rect.min.y) / h);
        let v_bot = egui::lerp(uv.min.y..=uv.max.y, (bot_y - rect.min.y) / h);

        let fade_t = (u_frac / fade_width).clamp(0.0, 1.0);
        let eased = fade_t * fade_t * (3.0 - 2.0 * fade_t);
        let alpha = to_u8_clamped(max_alpha * eased);
        let color = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);

        mesh.vertices.push(egui::epaint::Vertex {
            pos: egui::pos2(x, top_y),
            uv: egui::pos2(u, v_top),
            color,
        });
        mesh.vertices.push(egui::epaint::Vertex {
            pos: egui::pos2(x, bot_y),
            uv: egui::pos2(u, v_bot),
            color,
        });
    }

    let col_count = xs.len();
    for col in 0..col_count.saturating_sub(1) {
        let Ok(base) = u32::try_from(col * 2) else {
            break;
        };
        mesh.add_triangle(base, base + 2, base + 1);
        mesh.add_triangle(base + 1, base + 2, base + 3);
    }

    egui::Shape::mesh(mesh)
}

/// Paints the default nocturnal Teyvat celestial backdrop with subtle corner glows.
pub fn paint_default_celestial_backdrop(
    painter: &egui::Painter,
    rect: egui::Rect,
    brightness: f32,
) {
    let b = if brightness.is_nan() {
        0.90
    } else {
        brightness.clamp(0.25, 1.20)
    };
    let stops = [
        (0.00, scale_rgb(13, 19, 34, b)),
        (0.38, scale_rgb(20, 28, 48, b)),
        (0.72, scale_rgb(16, 21, 34, b)),
        (1.00, scale_rgb(10, 13, 21, b)),
    ];
    paint_vertical_gradient_stops(painter, rect, &stops);

    let clipped = painter.with_clip_rect(rect);
    let max_dim = rect.width().max(rect.height()).max(1.0);
    let glow_scale = b.min(1.15);

    paint_soft_glow(
        &clipped,
        egui::pos2(
            rect.right() - rect.width() * 0.14,
            rect.top() + rect.height() * 0.18,
        ),
        max_dim * 0.48,
        (ACCENT_GOLD.r(), ACCENT_GOLD.g(), ACCENT_GOLD.b()),
        7.0 * glow_scale,
    );
    paint_soft_glow(
        &clipped,
        egui::pos2(
            rect.left() + rect.width() * 0.16,
            rect.top() + rect.height() * 0.24,
        ),
        max_dim * 0.52,
        (92, 142, 224),
        7.5 * glow_scale,
    );
    paint_soft_glow(
        &clipped,
        egui::pos2(rect.center().x, rect.bottom() + rect.height() * 0.08),
        max_dim * 0.46,
        (208, 174, 112),
        4.5 * glow_scale,
    );
}

fn paint_vertical_gradient_stops(
    painter: &egui::Painter,
    rect: egui::Rect,
    stops: &[(f32, Color32)],
) {
    if stops.len() < 2 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    let left = rect.left();
    let right = rect.right();
    let top = rect.top();
    let height = rect.height();

    for &(frac, color) in stops {
        let y = top + height * frac.clamp(0.0, 1.0);
        mesh.colored_vertex(egui::pos2(left, y), color);
        mesh.colored_vertex(egui::pos2(right, y), color);
    }

    for idx in 0..stops.len() - 1 {
        let Ok(base) = u32::try_from(idx * 2) else {
            break;
        };
        mesh.add_triangle(base, base + 1, base + 3);
        mesh.add_triangle(base, base + 3, base + 2);
    }

    painter.add(egui::Shape::mesh(mesh));
}

fn paint_soft_glow(
    painter: &egui::Painter,
    center: egui::Pos2,
    max_radius: f32,
    rgb: (u8, u8, u8),
    peak_alpha: f32,
) {
    const LAYERS: [(f32, f32); 5] = [
        (1.00, 0.25),
        (0.80, 0.35),
        (0.62, 0.45),
        (0.45, 0.55),
        (0.30, 0.65),
    ];
    for (radius_frac, alpha_frac) in LAYERS {
        let alpha = to_u8_clamped(peak_alpha * alpha_frac);
        if alpha > 0 {
            painter.circle_filled(
                center,
                max_radius * radius_frac,
                Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, alpha),
            );
        }
    }
}

fn scale_rgb(r: u8, g: u8, b: u8, factor: f32) -> Color32 {
    Color32::from_rgb(
        to_u8_clamped(f32::from(r) * factor),
        to_u8_clamped(f32::from(g) * factor),
        to_u8_clamped(f32::from(b) * factor),
    )
}

fn to_u8_clamped(value: f32) -> u8 {
    if value.is_nan() {
        return 0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "value is rounded and clamped to 0.0..=255.0"
    )]
    {
        value.round().clamp(0.0, 255.0) as u8
    }
}

/// Case-insensitive ASCII string comparison without heap allocations.
#[must_use]
pub fn cmp_ignore_ascii_case(a: &str, b: &str) -> std::cmp::Ordering {
    a.bytes()
        .map(|byte| byte.to_ascii_lowercase())
        .cmp(b.bytes().map(|byte| byte.to_ascii_lowercase()))
}

/// Applies the Teyvat Celestial Slate dark theme to the `egui::Context`.
pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_BASE;
    visuals.window_fill = GLASS_MODAL;
    visuals.window_stroke = Stroke::new(1.0, HAIRLINE_LIGHT);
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
    draw_pill_badge_scaled(ui, label, color, 1.0);
}

/// Same as [`draw_pill_badge`], scaled proportionally by `scale` for enlarged views.
pub fn draw_pill_badge_scaled(ui: &mut egui::Ui, label: &str, color: Color32, scale: f32) {
    let s = if scale.is_nan() {
        1.0
    } else {
        scale.clamp(0.75, 2.0)
    };
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 120);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "scaled badge margin is clamped within i8 bounds"
    )]
    let (mx, my) = (
        (8.0 * s).round().clamp(4.0, 20.0) as i8,
        (2.0 * s).round().clamp(1.0, 8.0) as i8,
    );
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(to_u8_clamped(10.0 * s)))
        .inner_margin(egui::Margin::symmetric(mx, my))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(11.0 * s)
                    .strong()
                    .color(color),
            );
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

/// Secondary translucent glass button style with subtle hairline border.
pub fn subtle_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(label).color(TEXT_PRIMARY))
        .fill(GLASS_CARD)
        .stroke(Stroke::new(1.0, HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(6))
}
