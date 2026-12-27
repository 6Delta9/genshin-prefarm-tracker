//! Compact fixed left navigation rail with vector icons and persistence status.

use std::cmp::Ordering;

use egui::{Color32, CornerRadius, Pos2, Stroke, StrokeKind};

use crate::storage::AppStorage;
use crate::ui::images::ImageCache;
use crate::ui::theme;

/// Top-level route displayed in the central workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveView {
    #[default]
    Profile,
    CharacterLibrary,
    Inventory,
    Settings,
    CharacterDetail(u64),
}

/// Navigation action emitted by [`draw_nav_rail`].
#[derive(Debug, Clone, Copy, Default)]
pub struct NavRailActions {
    pub navigate: Option<ActiveView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavIcon {
    Profile,
    Library,
    Inventory,
    Settings,
}

/// Renders the fixed 94px translucent glass navigation rail.
#[must_use]
pub fn draw_nav_rail(
    ui: &mut egui::Ui,
    active_view: ActiveView,
    character_count: usize,
    images: &mut ImageCache,
    storage: &AppStorage,
    last_error: Option<&str>,
) -> NavRailActions {
    let mut actions = NavRailActions::default();

    egui::Panel::left("nav_rail")
        .resizable(false)
        .min_size(94.0)
        .max_size(94.0)
        .default_size(94.0)
        .frame(
            egui::Frame::new()
                .fill(theme::GLASS_SIDEBAR)
                .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                .inner_margin(egui::Margin::symmetric(8, 14)),
        )
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                // Brand icon (navigates to Profile Home).
                if let Some(tex) = images.get_or_load_app_icon(ui.ctx()) {
                    let (icon_rect, icon_resp) =
                        ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
                    egui::Image::from_texture((tex.id(), egui::vec2(34.0, 34.0)))
                        .corner_radius(CornerRadius::same(8))
                        .paint_at(ui, icon_rect);
                    ui.painter().rect_stroke(
                        icon_rect,
                        CornerRadius::same(8),
                        Stroke::new(1.0, theme::HAIRLINE_LIGHT),
                        StrokeKind::Inside,
                    );
                    if icon_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if icon_resp
                        .on_hover_text("Genshin Tracker — My Profile")
                        .clicked()
                    {
                        actions.navigate = Some(ActiveView::Profile);
                    }
                }

                ui.add_space(16.0);
                draw_rail_hairline(ui);
                ui.add_space(14.0);

                // 4 primary navigation items (zero duplicate character list).
                let profile_active = matches!(
                    active_view,
                    ActiveView::Profile | ActiveView::CharacterDetail(_)
                );
                if draw_nav_item(
                    ui,
                    "nav_profile",
                    NavIcon::Profile,
                    "Profile",
                    profile_active,
                    (character_count > 0).then_some(character_count),
                    "My Profile & Characters",
                ) {
                    actions.navigate = Some(ActiveView::Profile);
                }

                ui.add_space(8.0);

                if draw_nav_item(
                    ui,
                    "nav_library",
                    NavIcon::Library,
                    "Library",
                    active_view == ActiveView::CharacterLibrary,
                    None,
                    "Character Library — Browse all playable Genshin characters",
                ) {
                    actions.navigate = Some(ActiveView::CharacterLibrary);
                }

                ui.add_space(8.0);

                if draw_nav_item(
                    ui,
                    "nav_inventory",
                    NavIcon::Inventory,
                    "Inventory",
                    active_view == ActiveView::Inventory,
                    None,
                    "Inventory — Aggregated materials across My Characters",
                ) {
                    actions.navigate = Some(ActiveView::Inventory);
                }

                ui.add_space(8.0);

                if draw_nav_item(
                    ui,
                    "nav_settings",
                    NavIcon::Settings,
                    "Settings",
                    active_view == ActiveView::Settings,
                    None,
                    "Settings — Profile, Wallpaper & Save Folder",
                ) {
                    actions.navigate = Some(ActiveView::Settings);
                }

                // Bottom save status indicator.
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    draw_status_button(ui, storage, last_error);
                });
            });
        });

    actions
}

fn draw_nav_item(
    ui: &mut egui::Ui,
    id_salt: &str,
    icon: NavIcon,
    label: &str,
    active: bool,
    badge_count: Option<usize>,
    tooltip: &str,
) -> bool {
    let size = egui::vec2(ui.available_width(), 58.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let id = ui.scope_id().with(id_salt);
    let hover_t = ui.ctx().animate_bool_responsive(id, resp.hovered());
    let radius = CornerRadius::same(11);

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let bg = if active {
        theme::with_alpha(theme::ACCENT_GOLD, 34)
    } else if hover_t > 0.01 {
        theme::with_alpha(Color32::WHITE, alpha_unit(hover_t * 0.08))
    } else {
        Color32::TRANSPARENT
    };
    let border = if active {
        theme::HAIRLINE_GOLD
    } else if hover_t > 0.01 {
        theme::with_alpha(Color32::WHITE, alpha_unit(hover_t * 0.14))
    } else {
        Color32::TRANSPARENT
    };

    ui.painter().rect_filled(rect, radius, bg);
    if border != Color32::TRANSPARENT {
        ui.painter()
            .rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
    }

    // Active left accent bar.
    if active {
        let bar = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + 2.0, rect.center().y - 12.0),
            egui::vec2(3.0, 24.0),
        );
        ui.painter()
            .rect_filled(bar, CornerRadius::same(2), theme::ACCENT_GOLD);
    }

    let fg = if active {
        theme::ACCENT_GOLD
    } else {
        theme::lerp_color(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, hover_t)
    };

    let icon_center = egui::pos2(rect.center().x, rect.min.y + 22.0);
    paint_vector_icon(ui.painter(), icon, icon_center, fg);

    ui.painter().text(
        egui::pos2(rect.center().x, rect.max.y - 13.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.5),
        fg,
    );

    if let Some(count) = badge_count {
        let text = if count > 99 {
            "99+".to_owned()
        } else {
            count.to_string()
        };
        let pill_w = match text.len().cmp(&2) {
            Ordering::Greater => 24.0,
            Ordering::Equal => 20.0,
            Ordering::Less => 16.0,
        };
        let pill_rect = egui::Rect::from_center_size(
            egui::pos2(rect.max.x - 13.0, rect.min.y + 11.0),
            egui::vec2(pill_w, 15.0),
        );
        ui.painter()
            .rect_filled(pill_rect, CornerRadius::same(8), theme::ACCENT_GOLD);
        ui.painter().text(
            pill_rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(9.5),
            Color32::from_rgb(0x14, 0x16, 0x1D),
        );
    }

    resp.on_hover_text(tooltip).clicked()
}

fn paint_vector_icon(painter: &egui::Painter, icon: NavIcon, center: Pos2, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    match icon {
        NavIcon::Profile => {
            // Head circle + shoulder arc.
            painter.circle_stroke(center + egui::vec2(0.0, -4.5), 4.0, stroke);
            let shoulders =
                egui::Rect::from_center_size(center + egui::vec2(0.0, 5.5), egui::vec2(14.5, 8.0));
            painter.rect_stroke(
                shoulders,
                CornerRadius {
                    nw: 5,
                    ne: 5,
                    sw: 2,
                    se: 2,
                },
                stroke,
                StrokeKind::Middle,
            );
        }
        NavIcon::Library => {
            // Clean 2x2 poster-card grid.
            let half = 3.8;
            let gap = 2.0;
            for dx in [-1.0_f32, 1.0_f32] {
                for dy in [-1.0_f32, 1.0_f32] {
                    let cell = egui::Rect::from_center_size(
                        center + egui::vec2(dx * (half + gap * 0.5), dy * (half + gap * 0.5)),
                        egui::vec2(7.0, 7.6),
                    );
                    painter.rect_stroke(cell, CornerRadius::same(1), stroke, StrokeKind::Middle);
                }
            }
        }
        NavIcon::Inventory => {
            // Layered crate / diamond stack representing resources.
            let top = [
                center + egui::vec2(0.0, -8.5),
                center + egui::vec2(8.5, -3.8),
                center + egui::vec2(0.0, 0.8),
                center + egui::vec2(-8.5, -3.8),
            ];
            for i in 0..4 {
                painter.line_segment([top[i], top[(i + 1) % 4]], stroke);
            }
            // Middle and bottom chevrons.
            let mid = [
                center + egui::vec2(-8.5, 1.2),
                center + egui::vec2(0.0, 5.8),
                center + egui::vec2(8.5, 1.2),
            ];
            painter.line_segment([mid[0], mid[1]], stroke);
            painter.line_segment([mid[1], mid[2]], stroke);

            let bot = [
                center + egui::vec2(-8.5, 5.4),
                center + egui::vec2(0.0, 10.0),
                center + egui::vec2(8.5, 5.4),
            ];
            painter.line_segment([bot[0], bot[1]], stroke);
            painter.line_segment([bot[1], bot[2]], stroke);
        }
        NavIcon::Settings => {
            // Clean gear: inner ring + outer ring + 6 radial teeth.
            painter.circle_stroke(center, 3.3, stroke);
            painter.circle_stroke(center, 6.2, Stroke::new(1.4, color));
            for i in 0..6 {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "loop index 0..6 is exact in f32"
                )]
                let angle = (i as f32) * std::f32::consts::TAU / 6.0;
                let dir = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + dir * 6.0, center + dir * 8.6],
                    Stroke::new(2.3, color),
                );
            }
        }
    }
}

fn draw_status_button(ui: &mut egui::Ui, storage: &AppStorage, last_error: Option<&str>) {
    let (dot_color, text, tooltip) = if let Some(err) = last_error {
        (theme::STATUS_DANGER, "Error", err.to_owned())
    } else {
        (
            theme::STATUS_DONE,
            "Saved",
            format!(
                "Auto-saved locally.\nClick to open save folder:\n{}",
                storage.data_dir().display()
            ),
        )
    };

    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(7),
            theme::with_alpha(Color32::WHITE, 14),
        );
    }

    let dot_center = egui::pos2(rect.min.x + 15.0, rect.center().y);
    ui.painter().circle_filled(dot_center, 3.6, dot_color);
    ui.painter().text(
        egui::pos2(rect.min.x + 25.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(11.0),
        if last_error.is_some() {
            theme::STATUS_DANGER
        } else {
            theme::TEXT_MUTED
        },
    );

    if resp.on_hover_text(tooltip).clicked() {
        storage.open_data_dir();
    }
    ui.add_space(6.0);
    draw_rail_hairline(ui);
}

fn draw_rail_hairline(ui: &mut egui::Ui) {
    let width = ui.available_width().max(12.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme::HAIRLINE_LIGHT);
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped unit float mapped cleanly to 0..=255"
)]
fn alpha_unit(t: f32) -> u8 {
    (t.clamp(0.0, 1.0) * 255.0).round() as u8
}
