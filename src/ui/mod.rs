//! Top-level `eframe` application shell, view routing, modals, toasts, and drag-and-drop wiring.

pub mod background;
pub mod builtin_icons;
pub mod cards;
pub mod catalog_assets;
pub mod character_catalog;
pub mod detail;
pub mod images;
pub mod inventory;
pub mod library;
pub mod modals;
pub mod settings;
pub mod sidebar;
pub mod theme;

use egui::{Color32, CornerRadius, Stroke};

use crate::domain::model::TrackerState;
use crate::storage::AppStorage;
use crate::ui::images::{DropTarget, ImageCache, open_external_url};
use crate::updater::{
    CURRENT_VERSION, PollOutcome, UpdateManager, UpdateStatus, default_staging_dir, format_bytes,
    launch_windows_installer_and_exit,
};

const TOAST_DURATION_SECS: f64 = 3.0;
const COPY_TOAST_DURATION_SECS: f64 = 1.8;

/// Root desktop application state implementing [`eframe::App`].
pub struct TrackerApp {
    storage: AppStorage,
    state: TrackerState,
    images: ImageCache,
    bg_cache: background::BackgroundCache,
    active_view: sidebar::ActiveView,
    library_state: library::LibraryViewState,
    catalog_state: character_catalog::CharacterLibraryState,
    inventory_state: inventory::InventoryState,
    detail_state: detail::DetailViewState,
    custom_modal: modals::CustomCharacterModal,
    weapon_modal: modals::WeaponPickerModal,
    avatar_modal: modals::ProfileAvatarPickerModal,
    appearance_modal: modals::ProfileAppearanceModal,
    profile_modal: modals::ProfileManagerModal,
    updater: UpdateManager,
    update_prompt_dismissed: bool,
    update_notes_expanded: bool,
    toast: Option<(String, f64)>,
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
        let mut updater = UpdateManager::default();
        if state.auto_check_updates {
            updater.check_now(&cc.egui_ctx, true);
        }

        Self {
            storage,
            state,
            images: ImageCache::default(),
            bg_cache: background::BackgroundCache::default(),
            active_view: sidebar::ActiveView::default(),
            library_state: library::LibraryViewState::default(),
            catalog_state: character_catalog::CharacterLibraryState::default(),
            inventory_state: inventory::InventoryState::default(),
            detail_state: detail::DetailViewState::default(),
            custom_modal: modals::CustomCharacterModal::default(),
            weapon_modal: modals::WeaponPickerModal::default(),
            avatar_modal: modals::ProfileAvatarPickerModal::default(),
            appearance_modal: modals::ProfileAppearanceModal::default(),
            profile_modal: modals::ProfileManagerModal::default(),
            updater,
            update_prompt_dismissed: false,
            update_notes_expanded: false,
            toast: None,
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

    fn show_toast(&mut self, ctx: &egui::Context, message: String) {
        self.show_toast_for(ctx, message, TOAST_DURATION_SECS);
    }

    fn show_toast_for(&mut self, ctx: &egui::Context, message: String, duration_secs: f64) {
        let now = ctx.input(|i| i.time);
        self.toast = Some((message, now + duration_secs));
    }

    fn cleanup_replaced_image(&mut self, old: &str) {
        self.images.evict(old);
        if !self.state.is_image_referenced(old) {
            self.storage.delete_image_if_exists(old);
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
            DropTarget::MaterialSlot { .. } | DropTarget::ProfileAvatar => {
                self.storage.import_image(&path)
            }
            DropTarget::ProfileBanner => self.storage.import_banner_image(&path),
        };

        match import_result {
            Ok(new_filename) => {
                if self.assign_dropped_image(target, new_filename) {
                    self.dirty = true;
                }
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
            }
        }
    }

    fn assign_dropped_image(&mut self, target: DropTarget, new_filename: String) -> bool {
        let old_to_clean = match target {
            DropTarget::CharacterPortrait(char_id) => {
                let Some(plan) = self
                    .state
                    .active_profile_mut()
                    .characters
                    .iter_mut()
                    .find(|c| c.id == char_id)
                else {
                    self.storage.delete_image_if_exists(&new_filename);
                    return false;
                };
                plan.portrait_file.replace(new_filename)
            }
            DropTarget::MaterialSlot {
                char_id,
                group_idx,
                slot_idx,
            } => {
                if let Some(slot) = self
                    .state
                    .active_profile_mut()
                    .characters
                    .iter_mut()
                    .find(|c| c.id == char_id)
                    .and_then(|plan| plan.groups.get_mut(group_idx))
                    .and_then(|group| {
                        if group.id.is_fixed() {
                            None
                        } else {
                            group.slots.get_mut(slot_idx)
                        }
                    })
                {
                    slot.image_file.replace(new_filename)
                } else {
                    self.storage.delete_image_if_exists(&new_filename);
                    return false;
                }
            }
            DropTarget::ProfileAvatar => {
                let profile = &mut self.state.active_profile_mut().profile;
                profile.avatar_catalog_id = None;
                profile.avatar_fanart_file = None;
                profile.avatar_file.replace(new_filename)
            }
            DropTarget::ProfileBanner => {
                let profile = &mut self.state.active_profile_mut().profile;
                profile.banner_catalog_id = None;
                profile.banner_file.replace(new_filename)
            }
        };

        if let Some(old) = old_to_clean {
            self.cleanup_replaced_image(&old);
        }
        true
    }
}

impl eframe::App for TrackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.images.begin_frame();

        match self.updater.poll() {
            PollOutcome::UpdateAvailable | PollOutcome::Error { silent: false } => {
                self.update_prompt_dismissed = false;
            }
            PollOutcome::UpToDate(version) => {
                self.show_toast_for(ui.ctx(), format!("Up to date (v{version})"), 2.8);
            }
            PollOutcome::Error { silent: true } | PollOutcome::None => {}
        }
        if self.updater.is_busy() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(120));
        }
        if let UpdateStatus::ReadyToInstall { staged_exe, .. } = &self.updater.status {
            let staged_path = staged_exe.clone();
            self.save_now();
            match launch_windows_installer_and_exit(&staged_path) {
                Ok(()) => {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
                Err(err) => {
                    self.last_error = Some(err.clone());
                    self.updater.set_error(err);
                }
            }
        }

        self.bg_cache.paint(
            ui.ctx(),
            ui.ctx().content_rect(),
            &self.storage,
            &self.state.active_profile().profile.background,
        );

        let files_being_dragged = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        let active_drop_target = if files_being_dragged {
            self.hovered_drop_target
        } else {
            None
        };
        self.hovered_drop_target = None;

        let nav_actions = sidebar::draw_nav_rail(
            ui,
            self.active_view,
            self.state.active_profile().characters.len(),
            &mut self.images,
            &self.storage,
            self.last_error.as_deref(),
        );
        if let Some(view) = nav_actions.navigate {
            self.active_view = view;
            if let sidebar::ActiveView::CharacterDetail(id) = view {
                self.state.active_profile_mut().selected_id = Some(id);
            }
        }

        match self.active_view {
            sidebar::ActiveView::Profile => {
                let mut lib_ctx = library::LibraryContext {
                    state: &mut self.state,
                    images: &mut self.images,
                    storage: &self.storage,
                    view_state: &mut self.library_state,
                    hovered_drop_target: &mut self.hovered_drop_target,
                    active_drop_target,
                    dirty: &mut self.dirty,
                    last_error: &mut self.last_error,
                };
                let lib_actions = library::draw_library_home(ui, &mut lib_ctx);
                if lib_actions.open_library {
                    self.active_view = sidebar::ActiveView::CharacterLibrary;
                }
                if lib_actions.open_settings {
                    self.active_view = sidebar::ActiveView::Settings;
                }
                if lib_actions.open_profile_manager {
                    self.profile_modal.open_fresh();
                }
                if lib_actions.open_avatar_picker {
                    let profile = &self.state.active_profile().profile;
                    self.avatar_modal.open_fresh(profile);
                }
                if let Some(pid) = lib_actions.switched_profile_id
                    && self.state.switch_profile(pid)
                {
                    self.detail_state = detail::DetailViewState::default();
                    self.library_state = library::LibraryViewState::default();
                    self.bg_cache.invalidate();
                    self.dirty = true;
                    let name = self.state.active_profile().profile.display_name.clone();
                    self.show_toast(ui.ctx(), format!("Switched to {name}"));
                }
                if let Some(cid) = lib_actions.set_as_profile_char_id {
                    self.appearance_modal.open_for(cid);
                }
                if let Some(id) = lib_actions.open_character_id {
                    self.state.active_profile_mut().selected_id = Some(id);
                    self.active_view = sidebar::ActiveView::CharacterDetail(id);
                }
            }
            sidebar::ActiveView::CharacterLibrary => {
                let catalog_actions = character_catalog::draw_character_library(
                    ui,
                    &mut self.state,
                    &mut self.catalog_state,
                    &mut self.images,
                    &mut self.dirty,
                );
                if let Some(name) = catalog_actions.added_character_name {
                    self.show_toast(ui.ctx(), format!("Added {name} to My Characters"));
                }
                if let Some(id) = catalog_actions.open_character_id {
                    self.state.active_profile_mut().selected_id = Some(id);
                    self.active_view = sidebar::ActiveView::CharacterDetail(id);
                }
                if let Some(cid) = catalog_actions.set_as_profile_char_id {
                    self.appearance_modal.open_for(cid);
                }
                if catalog_actions.open_custom_modal {
                    self.custom_modal.open_fresh();
                }
            }
            sidebar::ActiveView::Inventory => {
                inventory::draw_inventory_panel(
                    ui,
                    &self.state,
                    &mut self.inventory_state,
                    &mut self.images,
                    &self.storage,
                );
            }
            sidebar::ActiveView::Settings => {
                let settings_actions = settings::draw_settings_panel(
                    ui,
                    &mut self.state,
                    &mut self.images,
                    &mut self.bg_cache,
                    &self.storage,
                    &mut self.updater,
                    &mut self.update_notes_expanded,
                    &mut self.dirty,
                    &mut self.last_error,
                );
                if settings_actions.open_profile_manager {
                    self.profile_modal.open_fresh();
                }
                if settings_actions.open_avatar_picker {
                    let profile = &self.state.active_profile().profile;
                    self.avatar_modal.open_fresh(profile);
                }
            }
            sidebar::ActiveView::CharacterDetail(id) => {
                {
                    let profile = self.state.active_profile_mut();
                    if profile.selected_id != Some(id)
                        && profile.characters.iter().any(|c| c.id == id)
                    {
                        profile.selected_id = Some(id);
                    }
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
                let detail_actions = detail::draw_detail_panel(ui, &mut detail_ctx);
                if detail_actions.back_to_profile {
                    self.active_view = sidebar::ActiveView::Profile;
                }
                if detail_actions.open_character_library {
                    self.active_view = sidebar::ActiveView::CharacterLibrary;
                }
                if detail_actions.open_settings {
                    self.active_view = sidebar::ActiveView::Settings;
                }
                if let Some(cid) = detail_actions.set_as_profile_char_id {
                    self.appearance_modal.open_for(cid);
                }
                if let Some(name) = detail_actions.copied_material_name {
                    self.show_toast_for(
                        ui.ctx(),
                        format!("Copied \"{name}\""),
                        COPY_TOAST_DURATION_SECS,
                    );
                }
                if detail_actions.open_weapon_picker
                    && let Some(plan) = self
                        .state
                        .active_profile()
                        .characters
                        .iter()
                        .find(|c| c.id == id)
                {
                    let wt = plan.weapon_type;
                    self.weapon_modal.open_for(id, wt);
                }
            }
        }

        if let Some(new_id) = self.custom_modal.draw(
            ui.ctx(),
            &mut self.state,
            &self.storage,
            &mut self.dirty,
            &mut self.last_error,
        ) {
            self.state.active_profile_mut().selected_id = Some(new_id);
            self.active_view = sidebar::ActiveView::CharacterDetail(new_id);
        }

        self.weapon_modal
            .draw(ui.ctx(), &mut self.state, &mut self.images, &mut self.dirty);

        if let Some(msg) = self.avatar_modal.draw(
            ui.ctx(),
            &mut self.state,
            &mut self.images,
            &self.storage,
            &mut self.dirty,
            &mut self.last_error,
        ) {
            self.show_toast(ui.ctx(), msg);
        }

        if let Some(msg) = self.appearance_modal.draw(
            ui.ctx(),
            &mut self.state,
            &mut self.images,
            &mut self.bg_cache,
            &self.storage,
            &mut self.dirty,
        ) {
            self.show_toast(ui.ctx(), msg);
        }

        let profile_mgr_actions = self.profile_modal.draw(
            ui.ctx(),
            &mut self.state,
            &mut self.images,
            &mut self.bg_cache,
            &self.storage,
            &mut self.dirty,
        );
        if profile_mgr_actions.switched_profile {
            self.detail_state = detail::DetailViewState::default();
            self.library_state = library::LibraryViewState::default();
            if matches!(self.active_view, sidebar::ActiveView::CharacterDetail(_)) {
                self.active_view = sidebar::ActiveView::Profile;
            }
        }
        if let Some(msg) = profile_mgr_actions.toast {
            self.show_toast(ui.ctx(), msg);
        }
        if profile_mgr_actions.open_settings {
            self.active_view = sidebar::ActiveView::Settings;
        }

        if files_being_dragged {
            draw_drop_overlay(ui.ctx(), self.hovered_drop_target.is_some());
        }

        draw_update_prompt_modal(
            ui.ctx(),
            &mut self.updater,
            &mut self.update_prompt_dismissed,
            &mut self.update_notes_expanded,
        );

        draw_toast(ui.ctx(), &mut self.toast);

        self.handle_file_drops(ui.ctx());

        if self.dirty {
            self.save_now();
        }
    }
}

fn draw_update_prompt_modal(
    ctx: &egui::Context,
    updater: &mut UpdateManager,
    dismissed: &mut bool,
    notes_expanded: &mut bool,
) {
    // Non-intrusive startup checking status pill in the bottom-right corner.
    if matches!(updater.status, UpdateStatus::Checking { .. }) {
        egui::Area::new(egui::Id::unique("update_checking_status_pill"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -20.0))
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::GLASS_MODAL)
                    .stroke(Stroke::new(1.0, theme::HAIRLINE_GOLD))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                egui::RichText::new("Checking for updates...")
                                    .size(12.5)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                        });
                    });
            });
        return;
    }

    let in_progress = matches!(
        updater.status,
        UpdateStatus::Downloading { .. } | UpdateStatus::Verifying { .. }
    );
    if *dismissed && !in_progress {
        return;
    }

    let window_title = match &updater.status {
        UpdateStatus::Available(_) => "Update Available",
        UpdateStatus::Downloading { .. } | UpdateStatus::Verifying { .. } => {
            "Updating Genshin Resource Tracker"
        }
        UpdateStatus::Error { silent: false, .. } => "Update Failed",
        _ => return,
    };

    let mut start_release = None;
    let mut retry_check = false;
    let mut close_prompt = false;

    egui::Window::new(window_title)
        .id(egui::Id::unique("startup_update_dialog"))
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .fade_in(false)
        .fade_out(false)
        .default_width(440.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .frame(
            egui::Frame::new()
                .fill(theme::GLASS_MODAL)
                .stroke(Stroke::new(1.2, theme::HAIRLINE_GOLD))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::same(18)),
        )
        .show(ctx, |ui| {
            ui.set_width(404.0);
            match &updater.status {
                UpdateStatus::Available(info) => {
                    ui.horizontal_wrapped(|ui| {
                        theme::draw_pill_badge(
                            ui,
                            &format!("v{CURRENT_VERSION}"),
                            theme::TEXT_SECONDARY,
                        );
                        ui.label(
                            egui::RichText::new("→")
                                .size(13.0)
                                .strong()
                                .color(theme::ACCENT_GOLD),
                        );
                        theme::draw_pill_badge(
                            ui,
                            &format!("v{}", info.version),
                            theme::STATUS_DONE,
                        );
                        if info.exe_size > 0 {
                            ui.label(
                                egui::RichText::new(format_bytes(info.exe_size))
                                    .size(11.5)
                                    .color(theme::TEXT_MUTED),
                            );
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(
                            "A new stable version is ready. Your saved profiles and data in Documents\\Genshin Tracker stay completely untouched.",
                        )
                        .size(12.5)
                        .color(theme::TEXT_SECONDARY),
                    );
                    if *notes_expanded && !info.body.trim().is_empty() {
                        ui.add_space(10.0);
                        egui::Frame::new()
                            .fill(theme::GLASS_INPUT)
                            .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt("update_prompt_notes_scroll")
                                    .max_height(160.0)
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            egui::RichText::new(info.body.trim())
                                                .size(11.5)
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                    });
                            });
                    }
                    ui.add_space(14.0);
                    ui.horizontal_wrapped(|ui| {
                        if cfg!(target_os = "windows") && info.exe_download_url.is_some() {
                            if ui.add(theme::gold_button("Update Now")).clicked() {
                                start_release = Some(info.clone());
                            }
                        } else if ui.add(theme::gold_button("Open Release")).clicked() {
                            open_external_url(&info.html_url);
                        }
                        let notes_btn = if *notes_expanded {
                            "Hide Notes"
                        } else {
                            "View Release Notes"
                        };
                        if ui.add(theme::subtle_button(notes_btn)).clicked() {
                            *notes_expanded = !*notes_expanded;
                        }
                        if ui.add(theme::subtle_button("Remind Me Later")).clicked() {
                            close_prompt = true;
                        }
                    });
                }
                UpdateStatus::Downloading {
                    release,
                    downloaded,
                    total,
                } => {
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "Progress bar ratio does not require exact precision beyond 53 bits"
                    )]
                    let frac = if *total > 0 {
                        (*downloaded as f32 / *total as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    ui.label(
                        egui::RichText::new(format!("Downloading v{}...", release.version))
                            .size(14.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.add_space(8.0);
                    theme::draw_progress_bar(ui, frac, theme::ACCENT_GOLD, 8.0);
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{} / {} ({:.0}%)",
                            format_bytes(*downloaded),
                            if *total > 0 {
                                format_bytes(*total)
                            } else {
                                "…".to_owned()
                            },
                            frac * 100.0
                        ))
                        .size(12.0)
                        .color(theme::TEXT_SECONDARY),
                    );
                }
                UpdateStatus::Verifying { release } => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new(format!(
                                "Verifying v{} SHA-256 signature...",
                                release.version
                            ))
                            .size(13.5)
                            .color(theme::TEXT_PRIMARY),
                        );
                    });
                }
                UpdateStatus::Error {
                    message,
                    silent: false,
                } => {
                    ui.label(
                        egui::RichText::new(message)
                            .size(12.5)
                            .color(theme::STATUS_DANGER),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.add(theme::gold_button("Retry Check")).clicked() {
                            retry_check = true;
                        }
                        if ui.add(theme::subtle_button("Close")).clicked() {
                            close_prompt = true;
                        }
                    });
                }
                _ => {}
            }
        });

    if close_prompt {
        *dismissed = true;
    }
    if retry_check {
        updater.check_now(ctx, false);
    }
    if let Some(release) = start_release {
        updater.start_update(ctx, release, default_staging_dir());
    }
}

fn draw_toast(ctx: &egui::Context, toast: &mut Option<(String, f64)>) {
    let now = ctx.input(|i| i.time);
    let Some((message, expires_at)) = toast.as_ref() else {
        return;
    };
    let remaining = *expires_at - now;
    if remaining <= 0.0 {
        *toast = None;
        return;
    }

    let alpha_factor = (remaining / 0.45).clamp(0.0, 1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "alpha_factor is clamped to 0.0..=1.0 so scaled values fit in u8"
    )]
    let (bg_alpha, border_alpha, text_alpha) = (
        (232.0 * alpha_factor).round() as u8,
        (180.0 * alpha_factor).round() as u8,
        (255.0 * alpha_factor).round() as u8,
    );

    let bg = theme::with_alpha(theme::GLASS_MODAL, bg_alpha);
    let border = theme::with_alpha(theme::STATUS_DONE, border_alpha);
    let fg = theme::with_alpha(theme::TEXT_PRIMARY, text_alpha);

    egui::Area::new(egui::Id::unique("app_toast_banner"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(bg)
                .stroke(Stroke::new(1.2, border))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(egui::Margin::symmetric(16, 8))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(message).size(13.0).strong().color(fg));
                });
        });

    ctx.request_repaint_after(std::time::Duration::from_millis(50));
}

fn draw_drop_overlay(ctx: &egui::Context, over_target: bool) {
    let text = if over_target {
        "Release to assign image to this slot"
    } else {
        "Drop image onto a character portrait, profile avatar/banner, or material icon slot"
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
