//! Left navigation sidebar with character roster and persistence status.

use egui::{CornerRadius, Stroke, StrokeKind};

use crate::domain::model::TrackerState;
use crate::storage::AppStorage;
use crate::ui::images::{AvatarDisplay, ImageCache, draw_avatar_or_placeholder};
use crate::ui::theme;

/// Renders the left sidebar panel and returns `true` if "+ Add Character" was clicked.
pub fn draw_sidebar_panel(
    ui: &mut egui::Ui,
    state: &mut TrackerState,
    images: &mut ImageCache,
    storage: &AppStorage,
    last_error: Option<&str>,
) -> bool {
    let mut open_add_modal = false;

    egui::Panel::left("sidebar")
        .resizable(true)
        .min_size(230.0)
        .max_size(320.0)
        .default_size(260.0)
        .frame(
            egui::Frame::new()
                .fill(theme::BG_SIDEBAR)
                .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                .inner_margin(egui::Margin::same(14)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(tex) = images.get_or_load_app_icon(ui.ctx()) {
                    ui.add(
                        egui::Image::from_texture((tex.id(), egui::vec2(26.0, 26.0)))
                            .corner_radius(CornerRadius::same(6)),
                    );
                }
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Genshin Tracker")
                            .size(18.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new("Character Pre-Farm")
                            .size(12.0)
                            .color(theme::TEXT_MUTED),
                    );
                });
            });

            ui.add_space(10.0);

            if ui
                .add_sized(
                    [ui.available_width(), 32.0],
                    theme::gold_button("+ Add Character"),
                )
                .clicked()
            {
                open_add_modal = true;
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            let footer_height = 28.0;
            let list_height = (ui.available_height() - footer_height).max(80.0);

            egui::ScrollArea::vertical()
                .id_salt("sidebar_roster")
                .max_height(list_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if state.characters.is_empty() {
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new("No characters yet.")
                                .size(12.5)
                                .color(theme::TEXT_MUTED),
                        );
                    } else {
                        draw_roster_list(ui, state, images, storage);
                    }
                });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                draw_footer(ui, storage, last_error);
            });
        });

    open_add_modal
}

fn draw_roster_list(
    ui: &mut egui::Ui,
    state: &mut TrackerState,
    images: &mut ImageCache,
    storage: &AppStorage,
) {
    let mut next_selected = state.selected_id;

    for character in &state.characters {
        let is_selected = state.selected_id == Some(character.id);
        let summary = character.progress_summary();
        let pct_label = format!(
            "{:.0}%",
            (summary.farmable_progress * 100.0).clamp(0.0, 100.0)
        );
        let bar_color = if summary.farmable_progress >= 1.0 - f32::EPSILON {
            theme::STATUS_DONE
        } else {
            theme::ACCENT_GOLD
        };

        let bg = if is_selected {
            theme::BG_SURFACE_HOVER
        } else {
            theme::BG_SURFACE
        };
        let border = if is_selected {
            theme::ACCENT_GOLD
        } else {
            theme::BORDER_SUBTLE
        };

        let frame_resp = egui::Frame::new()
            .fill(bg)
            .stroke(Stroke::new(if is_selected { 1.3 } else { 1.0 }, border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let _ = draw_avatar_or_placeholder(
                        ui,
                        images,
                        storage,
                        &AvatarDisplay {
                            name: &character.name,
                            element: character.element,
                            filename: character.portrait_file.as_deref(),
                            size: egui::vec2(36.0, 48.0),
                            interactive: false,
                            drop_highlighted: false,
                        },
                    );

                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let name_text = if character.name.trim().is_empty() {
                                "Unnamed"
                            } else {
                                character.name.as_str()
                            };
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(name_text)
                                        .size(13.5)
                                        .strong()
                                        .color(theme::TEXT_PRIMARY),
                                )
                                .truncate(),
                            );

                            if summary.hidden_group_count > 0 {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        theme::draw_pill_badge(
                                            ui,
                                            &format!("{} TBD", summary.hidden_group_count),
                                            theme::STATUS_WARN,
                                        );
                                    },
                                );
                            }
                        });

                        ui.add_space(3.0);

                        ui.horizontal(|ui| {
                            let bar_width = (ui.available_width() - 36.0).max(40.0);
                            ui.allocate_ui(egui::vec2(bar_width, 6.0), |ui| {
                                theme::draw_progress_bar(
                                    ui,
                                    summary.farmable_progress,
                                    bar_color,
                                    6.0,
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(&pct_label)
                                            .size(11.0)
                                            .color(theme::TEXT_SECONDARY),
                                    );
                                },
                            );
                        });
                    });
                });
            });

        let click_resp = ui.interact(
            frame_resp.response.rect,
            ui.scope_id().with(("sidebar_char", character.id)),
            egui::Sense::click(),
        );
        if click_resp.clicked() {
            next_selected = Some(character.id);
        }
        if click_resp.hovered() && !is_selected {
            ui.painter().rect_stroke(
                frame_resp.response.rect,
                CornerRadius::same(8),
                Stroke::new(1.0, theme::BORDER_STRONG),
                StrokeKind::Inside,
            );
        }

        ui.add_space(4.0);
    }

    state.selected_id = next_selected;
}

fn draw_footer(ui: &mut egui::Ui, storage: &AppStorage, last_error: Option<&str>) {
    ui.separator();
    if let Some(err) = last_error {
        ui.add(
            egui::Label::new(
                egui::RichText::new(err)
                    .size(11.5)
                    .color(theme::STATUS_DANGER),
            )
            .truncate(),
        );
    } else {
        let resp = ui.add(
            egui::Button::new(
                egui::RichText::new("Saved in Documents/Genshin Tracker")
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            )
            .frame(false),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp
            .on_hover_text(format!(
                "Click to open save folder:\n{}",
                storage.data_dir().display()
            ))
            .clicked()
        {
            storage.open_data_dir();
        }
    }
}
