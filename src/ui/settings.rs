//! Dedicated Settings screen for profile appearance, wallpaper tuning, and offline data info.

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::catalog::embedded_catalog;
use crate::domain::model::{BackgroundSettings, Element, TrackerState};
use crate::storage::AppStorage;
use crate::ui::background::BackgroundCache;
use crate::ui::images::{
    AvatarDisplay, ImageCache, draw_avatar_or_placeholder, draw_cover_image_clipped,
    open_external_url, pick_image_file,
};
use crate::ui::theme;
use crate::updater::{
    APP_NAME, CURRENT_VERSION, GITHUB_ISSUES_URL, GITHUB_OWNER, GITHUB_PROFILE_URL,
    GITHUB_REPO_URL, UpdateManager, UpdateStatus, default_staging_dir, format_bytes,
};

/// Actions emitted by [`draw_settings_panel`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsActions {
    pub open_profile_manager: bool,
    pub open_avatar_picker: bool,
}

/// Renders the dedicated Settings view with Profile, Background, Updates, Data, and About cards.
#[expect(
    clippy::too_many_arguments,
    reason = "Settings coordinates profile, background cache, storage, live updater, and error banner state"
)]
#[must_use]
pub fn draw_settings_panel(
    ui: &mut egui::Ui,
    state: &mut TrackerState,
    images: &mut ImageCache,
    bg_cache: &mut BackgroundCache,
    storage: &AppStorage,
    updater: &mut UpdateManager,
    update_notes_expanded: &mut bool,
    dirty: &mut bool,
    last_error: &mut Option<String>,
) -> SettingsActions {
    let mut actions = SettingsActions::default();

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("settings_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width(880.0);

                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                egui::RichText::new("Settings")
                                    .size(24.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Customize your active profile identity, live blurred wallpaper, and local save folder.",
                                )
                                .size(13.0)
                                .color(theme::TEXT_SECONDARY),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(theme::subtle_button("Manage Profiles")).clicked() {
                                actions.open_profile_manager = true;
                            }
                            let active_name = {
                                let t = state.active_profile().profile.display_name.trim();
                                if t.is_empty() { "Traveler" } else { t }
                            };
                            theme::draw_pill_badge(
                                ui,
                                &format!("Active: {active_name}"),
                                theme::ACCENT_GOLD,
                            );
                        });
                    });

                    ui.add_space(16.0);

                    // Error banner if an import or save error is active.
                    if let Some(err) = last_error.clone() {
                        egui::Frame::new()
                            .fill(theme::with_alpha(theme::STATUS_DANGER, 36))
                            .stroke(Stroke::new(1.0, theme::STATUS_DANGER))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(err)
                                            .size(12.5)
                                            .color(theme::STATUS_DANGER),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.add(theme::subtle_button("Dismiss")).clicked() {
                                                *last_error = None;
                                            }
                                        },
                                    );
                                });
                            });
                        ui.add_space(14.0);
                    }

                    // 1. My Profile card.
                    if draw_profile_settings_card(ui, state, images, storage, dirty, last_error) {
                        actions.open_avatar_picker = true;
                    }
                    ui.add_space(16.0);

                    // 2. Personalized Background card.
                    draw_background_settings_card(
                        ui,
                        state,
                        bg_cache,
                        storage,
                        dirty,
                        last_error,
                    );
                    ui.add_space(16.0);

                    // 3. Character Materials Display card.
                    draw_materials_display_card(ui, state, dirty);
                    ui.add_space(16.0);

                    // 4. Updates card.
                    draw_updates_card(ui, state, updater, update_notes_expanded, dirty);
                    ui.add_space(16.0);

                    // 5. Data & Catalog card.
                    draw_data_catalog_card(ui, storage);
                    ui.add_space(16.0);

                    // 6. About card.
                    draw_about_card(ui);
                    ui.add_space(20.0);
                });
        });

    actions
}

fn draw_profile_settings_card(
    ui: &mut egui::Ui,
    state: &mut TrackerState,
    images: &mut ImageCache,
    storage: &AppStorage,
    dirty: &mut bool,
    last_error: &mut Option<String>,
) -> bool {
    let mut deferred_cleanup: Vec<String> = Vec::new();
    let mut open_avatar_picker = false;

    settings_card(
        ui,
        "My Profile",
        "Shown on your active Profile Home hero banner.",
        |ui| {
            let profile = &mut state.active_profile_mut().profile;
            let display_name = {
                let t = profile.display_name.trim();
                if t.is_empty() {
                    "Traveler".to_owned()
                } else {
                    t.to_owned()
                }
            };

            let (av_elem, av_file, av_fanart, av_key, av_default) =
                if let Some(af) = profile.avatar_file.as_deref() {
                    (Element::Geo, Some(af), None, None, false)
                } else if let Some(ff) = profile.avatar_fanart_file.as_deref() {
                    (Element::Geo, None, Some(ff), None, false)
                } else if let Some(cid) = profile.avatar_catalog_id.as_deref() {
                    let catalog = embedded_catalog();
                    if let Some(entry) = catalog.find_character(cid) {
                        (
                            entry.element,
                            None,
                            None,
                            Some(entry.poster_key.as_str()),
                            false,
                        )
                    } else {
                        (Element::Geo, None, None, None, true)
                    }
                } else {
                    (Element::Geo, None, None, None, true)
                };

            ui.horizontal_top(|ui| {
                let _ = draw_avatar_or_placeholder(
                    ui,
                    images,
                    storage,
                    &AvatarDisplay {
                        name: &display_name,
                        element: av_elem,
                        filename: av_file,
                        fanart_filename: av_fanart,
                        catalog_key: av_key,
                        use_default_avatar: av_default,
                        size: egui::vec2(72.0, 72.0),
                        interactive: false,
                        drop_highlighted: false,
                    },
                );

                ui.add_space(12.0);

                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Display Name")
                            .size(12.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut profile.display_name)
                                .desired_width(f32::INFINITY)
                                .hint_text("Traveler"),
                        )
                        .changed()
                    {
                        *dirty = true;
                    }

                    ui.add_space(8.0);

                    ui.label(
                        egui::RichText::new("Subtitle")
                            .size(12.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut profile.subtitle)
                                .desired_width(f32::INFINITY)
                                .hint_text("Personal Progression Library"),
                        )
                        .changed()
                    {
                        *dirty = true;
                    }
                });
            });

            ui.add_space(12.0);

            ui.horizontal_wrapped(|ui| {
                if ui.add(theme::gold_button("Fan Art & Avatars...")).clicked() {
                    open_avatar_picker = true;
                }
                if ui.add(theme::subtle_button("Upload Custom...")).clicked()
                    && let Some(path) = pick_image_file()
                {
                    match storage.import_image(&path) {
                        Ok(filename) => {
                            profile.avatar_catalog_id = None;
                            profile.avatar_fanart_file = None;
                            if let Some(old) = profile.avatar_file.replace(filename) {
                                deferred_cleanup.push(old);
                            }
                            *dirty = true;
                            *last_error = None;
                        }
                        Err(err) => {
                            *last_error = Some(err.to_string());
                        }
                    }
                }
                let has_avatar = profile.avatar_file.is_some()
                    || profile.avatar_fanart_file.is_some()
                    || profile.avatar_catalog_id.is_some();
                if ui
                    .add_enabled(has_avatar, theme::subtle_button("Reset to Default"))
                    .clicked()
                {
                    if let Some(old) = profile.avatar_file.take() {
                        deferred_cleanup.push(old);
                    }
                    profile.avatar_fanart_file = None;
                    profile.avatar_catalog_id = None;
                    *dirty = true;
                }
                if profile.avatar_file.is_some() {
                    theme::draw_pill_badge(ui, "Custom avatar", theme::STATUS_DONE);
                } else if let Some(fan_key) = profile.avatar_fanart_file.as_deref() {
                    if let Some(art) = crate::ui::builtin_icons::find_bundled_fanart(fan_key) {
                        theme::draw_pill_badge(
                            ui,
                            &format!("Fan Art: {}", art.label),
                            theme::ACCENT_GOLD,
                        );
                    } else {
                        theme::draw_pill_badge(ui, "Fan Art portrait", theme::ACCENT_GOLD);
                    }
                } else if let Some(cid) = profile.avatar_catalog_id.as_deref()
                    && let Some(entry) = embedded_catalog().find_character(cid)
                {
                    theme::draw_pill_badge(
                        ui,
                        &format!("Character avatar: {}", entry.name),
                        theme::element_color(entry.element),
                    );
                } else {
                    theme::draw_pill_badge(ui, "Default artwork", theme::ACCENT_GOLD);
                }
            });

            ui.add_space(14.0);
            draw_hairline(ui);
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("Profile Banner (16:5 crop or character artwork)")
                    .size(12.0)
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(6.0);

            let preview_w = ui.available_width().max(200.0);
            let preview_h = (preview_w * 0.2).clamp(80.0, 132.0);
            let (preview_rect, _) =
                ui.allocate_exact_size(egui::vec2(preview_w, preview_h), egui::Sense::hover());
            let preview_radius = CornerRadius::same(10);

            if let Some(filename) = profile.banner_file.as_deref()
                && let Some(handle) = images.get_or_load(ui.ctx(), storage, filename)
            {
                draw_cover_image_clipped(
                    ui,
                    preview_rect,
                    preview_radius,
                    handle.id(),
                    handle.resolution_vec2(),
                    true,
                    Color32::WHITE,
                );
            } else if let Some(cid) = profile.banner_catalog_id.as_deref()
                && let Some(entry) = embedded_catalog().find_character(cid)
            {
                let tex = images
                    .get_or_load_catalog(ui.ctx(), &entry.poster_key)
                    .map(|h| (h.id(), h.resolution_vec2()));
                theme::paint_character_banner_backdrop(
                    ui,
                    preview_rect,
                    preview_radius,
                    entry.element,
                    tex,
                );
            } else {
                theme::paint_character_banner_backdrop(
                    ui,
                    preview_rect,
                    preview_radius,
                    Element::Geo,
                    None,
                );
                ui.painter().text(
                    preview_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Default celestial banner gradient",
                    egui::FontId::proportional(12.0),
                    theme::TEXT_MUTED,
                );
            }
            ui.painter().rect_stroke(
                preview_rect,
                preview_radius,
                Stroke::new(1.0, theme::HAIRLINE_LIGHT),
                StrokeKind::Inside,
            );

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui.add(theme::subtle_button("Choose Banner...")).clicked()
                    && let Some(path) = pick_image_file()
                {
                    match storage.import_banner_image(&path) {
                        Ok(filename) => {
                            profile.banner_catalog_id = None;
                            if let Some(old) = profile.banner_file.replace(filename) {
                                deferred_cleanup.push(old);
                            }
                            *dirty = true;
                            *last_error = None;
                        }
                        Err(err) => {
                            *last_error = Some(err.to_string());
                        }
                    }
                }
                let has_banner =
                    profile.banner_file.is_some() || profile.banner_catalog_id.is_some();
                if ui
                    .add_enabled(has_banner, theme::subtle_button("Clear Banner"))
                    .clicked()
                {
                    if let Some(old) = profile.banner_file.take() {
                        deferred_cleanup.push(old);
                    }
                    profile.banner_catalog_id = None;
                    *dirty = true;
                }
                if profile.banner_file.is_none()
                    && let Some(cid) = profile.banner_catalog_id.as_deref()
                    && let Some(entry) = embedded_catalog().find_character(cid)
                {
                    theme::draw_pill_badge(
                        ui,
                        &format!("Character banner: {}", entry.name),
                        theme::element_color(entry.element),
                    );
                }
            });
        },
    );

    cleanup_if_unreferenced(deferred_cleanup, state, images, storage);
    open_avatar_picker
}

fn draw_background_settings_card(
    ui: &mut egui::Ui,
    state: &mut TrackerState,
    bg_cache: &mut BackgroundCache,
    storage: &AppStorage,
    dirty: &mut bool,
    last_error: &mut Option<String>,
) {
    let mut deferred_cleanup: Vec<String> = Vec::new();

    settings_card(
        ui,
        "Personalized Background",
        "All sliders update the full-window backdrop live.",
        |ui| {
            let settings = &mut state.active_profile_mut().profile.background;
            ui.horizontal_wrapped(|ui| {
                if settings.wallpaper_file.is_some() {
                    theme::draw_pill_badge(ui, "Custom wallpaper active", theme::STATUS_DONE);
                } else if let Some(cid) = settings.wallpaper_catalog_id.as_deref()
                    && let Some(entry) = embedded_catalog().find_character(cid)
                {
                    theme::draw_pill_badge(
                        ui,
                        &format!("Character wallpaper: {}", entry.name),
                        theme::element_color(entry.element),
                    );
                } else {
                    theme::draw_pill_badge(ui, "Default generated wallpaper", theme::ACCENT_GOLD);
                }

                ui.add_space(8.0);

                if ui
                    .add(theme::subtle_button("Choose Wallpaper..."))
                    .clicked()
                    && let Some(path) = pick_image_file()
                {
                    match storage.import_wallpaper_image(&path) {
                        Ok(filename) => {
                            settings.wallpaper_catalog_id = None;
                            if let Some(old) = settings.wallpaper_file.replace(filename) {
                                deferred_cleanup.push(old);
                            }
                            bg_cache.invalidate();
                            *dirty = true;
                            *last_error = None;
                        }
                        Err(err) => {
                            *last_error = Some(err.to_string());
                        }
                    }
                }

                let has_wallpaper =
                    settings.wallpaper_file.is_some() || settings.wallpaper_catalog_id.is_some();
                if ui
                    .add_enabled(has_wallpaper, theme::subtle_button("Use Default Wallpaper"))
                    .clicked()
                {
                    if let Some(old) = settings.wallpaper_file.take() {
                        deferred_cleanup.push(old);
                    }
                    settings.wallpaper_catalog_id = None;
                    bg_cache.invalidate();
                    *dirty = true;
                }
            });

            ui.add_space(14.0);
            draw_hairline(ui);
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("Blur Strength")
                    .size(12.5)
                    .color(theme::TEXT_SECONDARY),
            );
            let blur_resp = ui.add(
                egui::Slider::new(
                    &mut settings.blur_strength,
                    BackgroundSettings::MIN_BLUR..=BackgroundSettings::MAX_BLUR,
                )
                .step_by(0.5)
                .suffix(" px"),
            );
            if blur_resp.changed() {
                settings.clamp();
                *dirty = true;
            }

            ui.add_space(10.0);

            ui.label(
                egui::RichText::new("Brightness")
                    .size(12.5)
                    .color(theme::TEXT_SECONDARY),
            );
            let bright_resp = ui.add(
                egui::Slider::new(
                    &mut settings.brightness,
                    BackgroundSettings::MIN_BRIGHTNESS..=BackgroundSettings::MAX_BRIGHTNESS,
                )
                .step_by(0.01)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            );
            if bright_resp.changed() {
                settings.clamp();
                *dirty = true;
            }

            ui.add_space(10.0);

            ui.label(
                egui::RichText::new("Dark Overlay Opacity")
                    .size(12.5)
                    .color(theme::TEXT_SECONDARY),
            );
            let overlay_resp = ui.add(
                egui::Slider::new(
                    &mut settings.overlay_opacity,
                    BackgroundSettings::MIN_OVERLAY_OPACITY
                        ..=BackgroundSettings::MAX_OVERLAY_OPACITY,
                )
                .step_by(0.01)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            );
            if overlay_resp.changed() {
                settings.clamp();
                *dirty = true;
            }

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui
                    .add(theme::subtle_button("Reset Visuals"))
                    .on_hover_text(
                        "Restore default blur (1.0 px), brightness (90%) & overlay (35%), keeping active wallpaper",
                    )
                    .clicked()
                {
                    let before = settings.clone();
                    settings.reset_visuals();
                    if *settings != before {
                        *dirty = true;
                    }
                }
                if ui
                    .add(theme::subtle_button("Reset All"))
                    .on_hover_text(
                        "Remove custom or character wallpaper and restore defaults (1.0 px / 90% / 35%)",
                    )
                    .clicked()
                {
                    let before = settings.clone();
                    let old_opt = settings.reset_all();
                    if let Some(old) = old_opt {
                        deferred_cleanup.push(old);
                    }
                    if *settings != before {
                        bg_cache.invalidate();
                        *dirty = true;
                    }
                }
            });
        },
    );

    for old in deferred_cleanup {
        if !state.is_image_referenced(&old) {
            storage.delete_image_if_exists(&old);
        }
    }
}

fn cleanup_if_unreferenced(
    files: Vec<String>,
    state: &TrackerState,
    images: &mut ImageCache,
    storage: &AppStorage,
) {
    for old in files {
        if !state.is_image_referenced(&old) {
            images.evict(&old);
            storage.delete_image_if_exists(&old);
        }
    }
}

fn draw_materials_display_card(ui: &mut egui::Ui, state: &mut TrackerState, dirty: &mut bool) {
    settings_card(
        ui,
        "Character Materials Display",
        "Adjust icons, titles, and stepper controls on Character Materials only (Weapons & Inventory stay unchanged).",
        |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Materials UI Size")
                        .size(12.5)
                        .color(theme::TEXT_SECONDARY),
                );
                theme::draw_pill_badge(
                    ui,
                    &format!(
                        "{:.0}%",
                        TrackerState::clamp_materials_ui_scale(state.materials_ui_scale) * 100.0
                    ),
                    theme::ACCENT_GOLD,
                );
            });
            ui.add_space(6.0);
            let slider_resp = ui.add(
                egui::Slider::new(
                    &mut state.materials_ui_scale,
                    TrackerState::MIN_MATERIALS_UI_SCALE..=TrackerState::MAX_MATERIALS_UI_SCALE,
                )
                .step_by(0.05)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            );
            if slider_resp.changed() {
                state.materials_ui_scale =
                    TrackerState::clamp_materials_ui_scale(state.materials_ui_scale);
                *dirty = true;
            }

            ui.add_space(10.0);
            let is_default = (state.materials_ui_scale - TrackerState::DEFAULT_MATERIALS_UI_SCALE)
                .abs()
                < f32::EPSILON;
            if ui
                .add_enabled(!is_default, theme::subtle_button("Reset (125%)"))
                .on_hover_text("Restore the default 125% Character Materials UI size")
                .clicked()
            {
                state.materials_ui_scale = TrackerState::DEFAULT_MATERIALS_UI_SCALE;
                *dirty = true;
            }
        },
    );
}

fn draw_updates_card(
    ui: &mut egui::Ui,
    state: &mut TrackerState,
    updater: &mut UpdateManager,
    notes_expanded: &mut bool,
    dirty: &mut bool,
) {
    let mut start_release = None;
    let mut check_requested = false;
    let is_busy = updater.is_busy();

    settings_card(
        ui,
        "Updates",
        "Optional update checks against official GitHub Releases. The app always works offline.",
        |ui| {
            ui.horizontal_wrapped(|ui| {
                theme::draw_pill_badge(
                    ui,
                    &format!("Installed: v{CURRENT_VERSION}"),
                    theme::ACCENT_GOLD,
                );
                match &updater.status {
                    UpdateStatus::Idle => {
                        ui.label(
                            egui::RichText::new("Not checked yet in this session.")
                                .size(12.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                    }
                    UpdateStatus::Checking { .. } => {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new("Checking GitHub Releases...")
                                .size(12.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                    }
                    UpdateStatus::UpToDate { version } => {
                        theme::draw_pill_badge(
                            ui,
                            &format!("Up to date (v{version})"),
                            theme::STATUS_DONE,
                        );
                    }
                    UpdateStatus::Available(info) => {
                        theme::draw_pill_badge(
                            ui,
                            &format!("Latest: v{}", info.version),
                            theme::STATUS_DONE,
                        );
                    }
                    UpdateStatus::Downloading { .. } => {
                        theme::draw_pill_badge(ui, "Downloading update...", theme::ACCENT_GOLD);
                    }
                    UpdateStatus::Verifying { .. } => {
                        theme::draw_pill_badge(ui, "Verifying SHA-256...", theme::ACCENT_GOLD);
                    }
                    UpdateStatus::ReadyToInstall { release, .. } => {
                        theme::draw_pill_badge(
                            ui,
                            &format!("Installing v{}...", release.version),
                            theme::STATUS_DONE,
                        );
                    }
                    UpdateStatus::Error { message, .. } => {
                        ui.label(
                            egui::RichText::new(message)
                                .size(12.5)
                                .color(theme::STATUS_DANGER),
                        );
                    }
                }
            });

            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(!is_busy, theme::gold_button("Check for Updates"))
                    .clicked()
                {
                    check_requested = true;
                }
                if ui
                    .checkbox(
                        &mut state.auto_check_updates,
                        "Automatically check for updates on startup",
                    )
                    .changed()
                {
                    *dirty = true;
                }
            });

            match &updater.status {
                UpdateStatus::Available(info) => {
                    ui.add_space(12.0);
                    draw_hairline(ui);
                    ui.add_space(10.0);

                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Version v{} is available ({})",
                                info.version,
                                if info.exe_size > 0 {
                                    format_bytes(info.exe_size)
                                } else {
                                    "Windows x64".to_owned()
                                }
                            ))
                            .size(13.5)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                        );
                    });
                    ui.label(
                        egui::RichText::new(
                            "Your profiles, characters, inventory, fan art, and wallpapers in Documents\\Genshin Tracker are never overwritten.",
                        )
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if cfg!(target_os = "windows")
                            && info.exe_download_url.is_some()
                            && ui.add(theme::gold_button("Update Now")).clicked()
                        {
                            start_release = Some(info.clone());
                        }
                        let notes_label = if *notes_expanded {
                            "Hide Release Notes"
                        } else {
                            "View Release Notes"
                        };
                        if ui.add(theme::subtle_button(notes_label)).clicked() {
                            *notes_expanded = !*notes_expanded;
                        }
                        if ui.add(theme::subtle_button("Open Release Page")).clicked() {
                            open_external_url(&info.html_url);
                        }
                    });
                    if *notes_expanded && !info.body.trim().is_empty() {
                        ui.add_space(8.0);
                        egui::Frame::new()
                            .fill(theme::GLASS_INPUT)
                            .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(info.body.trim())
                                        .size(12.0)
                                        .color(theme::TEXT_SECONDARY),
                                );
                            });
                    }
                }
                UpdateStatus::Downloading {
                    release,
                    downloaded,
                    total,
                } => {
                    ui.add_space(10.0);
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
                        egui::RichText::new(format!(
                            "Downloading v{} — {} / {} ({:.0}%)",
                            release.version,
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
                    ui.add_space(4.0);
                    theme::draw_progress_bar(ui, frac, theme::ACCENT_GOLD, 8.0);
                }
                UpdateStatus::Verifying { release } => {
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new(format!(
                                "Verifying v{} executable & SHA-256 signature...",
                                release.version
                            ))
                            .size(12.0)
                            .color(theme::TEXT_SECONDARY),
                        );
                    });
                }
                _ => {}
            }
        },
    );

    if check_requested {
        updater.check_now(ui.ctx(), false);
    }
    if let Some(release) = start_release {
        updater.start_update(ui.ctx(), release, default_staging_dir());
    }
}

fn draw_about_card(ui: &mut egui::Ui) {
    settings_card(
        ui,
        "About",
        "Project details, creator links, and issue reporting.",
        |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(APP_NAME)
                        .size(16.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                theme::draw_pill_badge(ui, &format!("v{CURRENT_VERSION}"), theme::ACCENT_GOLD);
                theme::draw_pill_badge(ui, &format!("by {GITHUB_OWNER}"), theme::TEXT_SECONDARY);
            });
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "Unofficial offline-first fan utility for planning Genshin Impact character and weapon progression. Not affiliated with or endorsed by HoYoverse / COGNOSPHERE.",
                )
                .size(12.0)
                .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if ui.add(theme::gold_button("GitHub Profile")).clicked() {
                    open_external_url(GITHUB_PROFILE_URL);
                }
                if ui
                    .add(theme::subtle_button("Open GitHub Repository"))
                    .clicked()
                {
                    open_external_url(GITHUB_REPO_URL);
                }
                if ui.add(theme::subtle_button("Report an Issue")).clicked() {
                    open_external_url(GITHUB_ISSUES_URL);
                }
            });
        },
    );
}

fn draw_data_catalog_card(ui: &mut egui::Ui, storage: &AppStorage) {
    let catalog = embedded_catalog();
    settings_card(
        ui,
        "Data & Catalog",
        "All tracking data and bundled assets stay strictly local.",
        |ui| {
            ui.label(
                egui::RichText::new("Save Folder")
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                egui::Frame::new()
                    .fill(theme::GLASS_INPUT)
                    .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                    .corner_radius(CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(storage.data_dir().display().to_string())
                                .size(12.5)
                                .color(theme::TEXT_PRIMARY),
                        );
                    });

                if ui.add(theme::gold_button("Open Save Folder")).clicked() {
                    storage.open_data_dir();
                }
            });

            ui.add_space(12.0);
            draw_hairline(ui);
            ui.add_space(10.0);

            ui.label(
                egui::RichText::new("Bundled Offline Catalog")
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new(format!(
                    "{} playable characters • {} weapons • 100% offline",
                    catalog.characters.len(),
                    catalog.weapons.len()
                ))
                .size(13.5)
                .strong()
                .color(theme::TEXT_PRIMARY),
            );
            if !catalog.version.is_empty() {
                ui.label(
                    egui::RichText::new(format!("Catalog snapshot: {}", catalog.version))
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                );
            }
        },
    );
}

fn settings_card(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(title)
                    .size(17.0)
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.label(
                egui::RichText::new(subtitle)
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(14.0);
            add_contents(ui);
        });
}

fn draw_hairline(ui: &mut egui::Ui) {
    let width = ui.available_width().max(8.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme::HAIRLINE_LIGHT);
}
