//! Top-level `eframe` application shell, modal dialogs, and drag-and-drop wiring.

pub mod builtin_icons;
pub mod detail;
pub mod images;
pub mod sidebar;
pub mod theme;

use std::path::PathBuf;

use egui::{Color32, CornerRadius, Stroke};

use crate::domain::model::{Element, StarRarity, TrackerState};
use crate::storage::AppStorage;
use crate::ui::images::{DropTarget, ImageCache, pick_image_file};

#[derive(Debug, Clone)]
struct AddCharacterModal {
    open: bool,
    name: String,
    element: Element,
    is_five_star: bool,
    portrait_source: Option<PathBuf>,
}

impl Default for AddCharacterModal {
    fn default() -> Self {
        Self {
            open: false,
            name: String::new(),
            element: Element::Unknown,
            is_five_star: true,
            portrait_source: None,
        }
    }
}

impl AddCharacterModal {
    fn open_fresh(&mut self) {
        *self = Self {
            open: true,
            ..Self::default()
        };
    }
}

/// Root desktop application state implementing [`eframe::App`].
pub struct TrackerApp {
    storage: AppStorage,
    state: TrackerState,
    images: ImageCache,
    detail_state: detail::DetailViewState,
    add_modal: AddCharacterModal,
    hovered_drop_target: Option<DropTarget>,
    last_error: Option<String>,
    dirty: bool,
}

impl TrackerApp {
    /// Initializes theme, local storage, and persisted tracker state.
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_theme(&cc.egui_ctx);
        let storage = AppStorage::default_location();
        let (state, last_error) = match storage.load_state() {
            Ok(loaded) => (loaded, None),
            Err(err) => (TrackerState::default(), Some(err.to_string())),
        };

        Self {
            storage,
            state,
            images: ImageCache::default(),
            detail_state: detail::DetailViewState::default(),
            add_modal: AddCharacterModal::default(),
            hovered_drop_target: None,
            last_error,
            dirty: false,
        }
    }

    fn save_now(&mut self) {
        match self.storage.save_state(&self.state) {
            Ok(()) => {
                self.dirty = false;
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
            }
        }
    }

    fn handle_file_drops(&mut self, ctx: &egui::Context) {
        let dropped_path = ctx.input(|i| {
            i.raw
                .dropped_files
                .first()
                .map(|file| file.path().to_path_buf())
        });

        let Some(path) = dropped_path else {
            return;
        };
        let Some(target) = self.hovered_drop_target else {
            return;
        };

        let import_result = match target {
            DropTarget::CharacterPortrait(_) => self.storage.import_portrait_image(&path),
            DropTarget::MaterialSlot { .. } => self.storage.import_image(&path),
        };

        match import_result {
            Ok(new_filename) => {
                self.assign_dropped_image(target, new_filename);
                self.dirty = true;
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
            }
        }
    }

    fn assign_dropped_image(&mut self, target: DropTarget, new_filename: String) {
        match target {
            DropTarget::CharacterPortrait(char_id) => {
                if let Some(plan) = self.state.characters.iter_mut().find(|c| c.id == char_id)
                    && let Some(old) = plan.portrait_file.replace(new_filename)
                {
                    self.images.evict(&old);
                    self.storage.delete_image_if_exists(&old);
                }
            }
            DropTarget::MaterialSlot {
                char_id,
                group_idx,
                slot_idx,
            } => {
                if let Some(plan) = self.state.characters.iter_mut().find(|c| c.id == char_id)
                    && let Some(group) = plan.groups.get_mut(group_idx)
                {
                    if group.id.is_fixed() {
                        self.storage.delete_image_if_exists(&new_filename);
                        return;
                    }
                    if let Some(slot) = group.slots.get_mut(slot_idx)
                        && let Some(old) = slot.image_file.replace(new_filename)
                    {
                        self.images.evict(&old);
                        self.storage.delete_image_if_exists(&old);
                    }
                }
            }
        }
    }

    fn draw_add_character_modal(&mut self, ctx: &egui::Context) {
        if !self.add_modal.open {
            return;
        }

        let mut is_open = self.add_modal.open;
        let mut submit = false;
        let mut cancel = false;

        egui::Window::new("Add Character")
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(360.0)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("Character Name")
                        .size(12.5)
                        .color(theme::TEXT_SECONDARY),
                );
                let name_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.add_modal.name)
                        .desired_width(f32::INFINITY)
                        .hint_text("e.g. Furina, Skirk, New Unit..."),
                );
                if name_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Element")
                                .size(12.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                        egui::ComboBox::from_id_salt("modal_element_combo")
                            .selected_text(
                                egui::RichText::new(self.add_modal.element.label())
                                    .color(theme::element_color(self.add_modal.element)),
                            )
                            .show_ui(ui, |ui| {
                                for elem in Element::ALL {
                                    ui.selectable_value(
                                        &mut self.add_modal.element,
                                        elem,
                                        egui::RichText::new(elem.label())
                                            .color(theme::element_color(elem)),
                                    );
                                }
                            });
                    });

                    ui.add_space(16.0);

                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Rarity")
                                .size(12.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.horizontal(|ui| {
                            let five_color = theme::rarity_color(StarRarity::Five);
                            let four_color = theme::rarity_color(StarRarity::Four);
                            if ui
                                .selectable_label(
                                    self.add_modal.is_five_star,
                                    egui::RichText::new("5★").color(five_color),
                                )
                                .clicked()
                            {
                                self.add_modal.is_five_star = true;
                            }
                            if ui
                                .selectable_label(
                                    !self.add_modal.is_five_star,
                                    egui::RichText::new("4★").color(four_color),
                                )
                                .clicked()
                            {
                                self.add_modal.is_five_star = false;
                            }
                        });
                    });
                });

                ui.add_space(8.0);

                ui.label(
                    egui::RichText::new("Portrait Photo (Optional)")
                        .size(12.5)
                        .color(theme::TEXT_SECONDARY),
                );
                ui.horizontal(|ui| {
                    if ui.button("Choose Photo...").clicked()
                        && let Some(path) = pick_image_file()
                    {
                        self.add_modal.portrait_source = Some(path);
                    }
                    if let Some(path) = &self.add_modal.portrait_source {
                        let file_name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Selected");
                        ui.label(
                            egui::RichText::new(file_name)
                                .size(12.0)
                                .color(theme::TEXT_PRIMARY),
                        );
                        if ui.small_button("Clear").clicked() {
                            self.add_modal.portrait_source = None;
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("None")
                                .size(12.0)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                });

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_submit = !self.add_modal.name.trim().is_empty();
                        if ui
                            .add_enabled(can_submit, theme::gold_button("Create Character"))
                            .clicked()
                        {
                            submit = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    });
                });
            });

        if submit && !self.add_modal.name.trim().is_empty() {
            let trimmed = self.add_modal.name.trim().to_owned();
            let id = self.state.add_character(
                trimmed,
                self.add_modal.element,
                self.add_modal.is_five_star,
            );
            if let Some(src_path) = self.add_modal.portrait_source.take() {
                match self.storage.import_portrait_image(&src_path) {
                    Ok(filename) => {
                        if let Some(plan) = self.state.characters.iter_mut().find(|c| c.id == id) {
                            plan.portrait_file = Some(filename);
                        }
                        self.last_error = None;
                    }
                    Err(err) => {
                        self.last_error = Some(err.to_string());
                    }
                }
            }
            self.dirty = true;
            self.add_modal.open = false;
        } else if cancel || !is_open {
            self.add_modal.open = false;
        }
    }
}

impl eframe::App for TrackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let files_being_dragged = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        let active_drop_target = if files_being_dragged {
            self.hovered_drop_target
        } else {
            None
        };
        self.hovered_drop_target = None;

        if sidebar::draw_sidebar_panel(
            ui,
            &mut self.state,
            &mut self.images,
            &self.storage,
            self.last_error.as_deref(),
        ) {
            self.add_modal.open_fresh();
        }

        let mut detail_ctx = detail::DetailContext {
            state: &mut self.state,
            images: &mut self.images,
            storage: &self.storage,
            view_state: &mut self.detail_state,
            hovered_drop_target: &mut self.hovered_drop_target,
            active_drop_target,
            dirty: &mut self.dirty,
            last_error: &mut self.last_error,
        };
        if detail::draw_detail_panel(ui, &mut detail_ctx) {
            self.add_modal.open_fresh();
        }

        self.draw_add_character_modal(ui.ctx());

        if files_being_dragged {
            draw_drop_overlay(ui.ctx(), self.hovered_drop_target.is_some());
        }

        self.handle_file_drops(ui.ctx());

        if self.dirty {
            self.save_now();
        }
    }
}

fn draw_drop_overlay(ctx: &egui::Context, over_target: bool) {
    let text = if over_target {
        "Release to assign image to this slot"
    } else {
        "Drop image onto a character portrait or material icon slot"
    };
    let border = if over_target {
        theme::STATUS_DONE
    } else {
        theme::ACCENT_GOLD
    };

    egui::Area::new(egui::Id::unique("drag_drop_banner"))
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 12.0))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(0x14, 0x18, 0x21, 235))
                .stroke(Stroke::new(1.5, border))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(text).size(13.0).strong().color(border));
                });
        });
}
