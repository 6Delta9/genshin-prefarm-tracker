//! Cinematic Profile Home: wide hero banner, profile switcher, and `My Characters` poster grid.

use std::cmp::Ordering;

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::catalog::{WeaponType, embedded_catalog};
use crate::domain::genshin_tables::AscensionStage;
use crate::domain::model::{CharacterPlan, Element, StarRarity, TrackerState, format_number_u64};
use crate::storage::AppStorage;
use crate::ui::cards::{CharacterCardFrame, paint_character_card_base};
use crate::ui::images::{
    AvatarDisplay, DropTarget, ImageCache, draw_avatar_or_placeholder, draw_cover_image_clipped,
};
use crate::ui::theme;

const CONCRETE_ELEMENTS: [Element; 7] = [
    Element::Pyro,
    Element::Hydro,
    Element::Anemo,
    Element::Electro,
    Element::Dendro,
    Element::Cryo,
    Element::Geo,
];

/// Status filter tabs for the `My Characters` poster grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CharacterStatusFilter {
    #[default]
    All,
    InProgress,
    Built,
}

/// Sort ordering for the `My Characters` poster grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CharacterSort {
    #[default]
    RecentlyAdded,
    NameAsc,
    Rarity,
    Element,
    ProgressHigh,
    ProgressLow,
}

impl CharacterSort {
    const ALL: [Self; 6] = [
        Self::RecentlyAdded,
        Self::NameAsc,
        Self::Rarity,
        Self::Element,
        Self::ProgressHigh,
        Self::ProgressLow,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::RecentlyAdded => "Recently Added",
            Self::NameAsc => "Name A–Z",
            Self::Rarity => "Rarity",
            Self::Element => "Element",
            Self::ProgressHigh => "Progress Highest",
            Self::ProgressLow => "Progress Lowest",
        }
    }
}

/// Ephemeral UI state for the Profile Home view.
#[derive(Debug, Clone, Default)]
pub struct LibraryViewState {
    pub status_filter: CharacterStatusFilter,
    pub element_filter: Option<Element>,
    pub sort: CharacterSort,
}

/// Navigation and modal actions emitted by [`draw_library_home`].
#[derive(Debug, Clone, Default)]
pub struct LibraryActions {
    pub open_character_id: Option<u64>,
    pub open_library: bool,
    pub open_settings: bool,
    pub open_profile_manager: bool,
    pub open_avatar_picker: bool,
    pub switched_profile_id: Option<u64>,
    pub set_as_profile_char_id: Option<String>,
}

/// Shared mutable references needed to render the Profile Home view.
pub struct LibraryContext<'a> {
    pub state: &'a mut TrackerState,
    pub images: &'a mut ImageCache,
    pub storage: &'a AppStorage,
    pub view_state: &'a mut LibraryViewState,
    pub hovered_drop_target: &'a mut Option<DropTarget>,
    pub active_drop_target: Option<DropTarget>,
    pub dirty: &'a mut bool,
    pub last_error: &'a mut Option<String>,
}

/// Renders the Profile Home central panel with cinematic banner and `My Characters` posters.
#[must_use]
pub fn draw_library_home(ui: &mut egui::Ui, ctx: &mut LibraryContext<'_>) -> LibraryActions {
    let mut actions = LibraryActions::default();

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("profile_home_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    draw_profile_hero(ui, ctx, &mut actions);
                    ui.add_space(24.0);
                    draw_characters_section(ui, ctx, &mut actions);
                    ui.add_space(18.0);
                });
        });

    actions
}

fn draw_profile_hero(
    ui: &mut egui::Ui,
    ctx: &mut LibraryContext<'_>,
    actions: &mut LibraryActions,
) {
    let avail_w = ui.available_width().max(280.0);
    let compact = avail_w < 840.0;
    let avatar_dim = if avail_w < 680.0 { 112.0 } else { 136.0 };
    let banner_h = if compact { 276.0 } else { 228.0 };
    let radius = CornerRadius::same(16);
    let banner_rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(avail_w, banner_h));

    let active_id = ctx.state.active_profile().id;
    let profile_choices: Vec<(u64, String)> = ctx
        .state
        .profiles()
        .iter()
        .map(|p| {
            let t = p.profile.display_name.trim();
            let name = if t.is_empty() { "Traveler" } else { t };
            (p.id, name.to_owned())
        })
        .collect();

    let overview = ctx.state.progression_overview();
    let user_profile = &ctx.state.active_profile().profile;
    let banner_file = user_profile.banner_file.clone();
    let banner_catalog_id = user_profile.banner_catalog_id.clone();
    let display_name = {
        let trimmed = user_profile.display_name.trim();
        if trimmed.is_empty() {
            "Traveler".to_owned()
        } else {
            trimmed.to_owned()
        }
    };
    let subtitle = user_profile.subtitle.trim().to_owned();
    let avatar_file = user_profile.avatar_file.clone();
    let avatar_fanart = user_profile.avatar_fanart_file.clone();
    let avatar_catalog_id = user_profile.avatar_catalog_id.clone();

    // Banner backdrop priority: custom banner_file -> banner_catalog_id -> celestial default.
    if let Some(bf) = banner_file.as_deref()
        && let Some(handle) = ctx.images.get_or_load(ui.ctx(), ctx.storage, bf)
    {
        draw_cover_image_clipped(
            ui,
            banner_rect,
            radius,
            handle.id(),
            handle.resolution_vec2(),
            true,
            Color32::WHITE,
        );
        let scrim_rect = banner_rect.shrink(1.0);
        theme::paint_horizontal_gradient(
            ui.painter(),
            scrim_rect,
            Color32::from_rgba_unmultiplied(0x0B, 0x0F, 0x18, 226),
            Color32::from_rgba_unmultiplied(0x0B, 0x0F, 0x18, 112),
        );
    } else if let Some(cid) = banner_catalog_id.as_deref()
        && let Some(entry) = embedded_catalog().find_character(cid)
    {
        let tex = ctx
            .images
            .get_or_load_catalog(ui.ctx(), &entry.poster_key)
            .map(|h| (h.id(), h.resolution_vec2()));
        theme::paint_character_banner_backdrop(ui, banner_rect, radius, entry.element, tex);
    } else {
        theme::paint_character_banner_backdrop(ui, banner_rect, radius, Element::Geo, None);
    }

    let is_banner_drop = ctx.active_drop_target == Some(DropTarget::ProfileBanner);
    if is_banner_drop {
        ui.painter().rect_filled(
            banner_rect,
            radius,
            theme::with_alpha(theme::ACCENT_GOLD, 32),
        );
    }

    let avatar_drop_active = ctx.active_drop_target == Some(DropTarget::ProfileAvatar);
    let (avatar_elem, avatar_catalog_key) = if avatar_file.is_some() || avatar_fanart.is_some() {
        (Element::Geo, None)
    } else if let Some(aid) = avatar_catalog_id.as_deref()
        && let Some(achar) = embedded_catalog().find_character(aid)
    {
        (achar.element, Some(achar.poster_key.as_str()))
    } else {
        (Element::Geo, None)
    };
    let use_default_avatar =
        avatar_file.is_none() && avatar_fanart.is_none() && avatar_catalog_key.is_none();

    let has_catalog_banner_art = banner_file.is_none() && banner_catalog_id.is_some();
    let mut switch_choice: Option<u64> = None;

    let mut inner_rect = banner_rect.shrink2(egui::vec2(28.0, 22.0));
    if has_catalog_banner_art && avail_w >= 860.0 {
        let art_reserve_w = (avail_w * 0.27).clamp(215.0, 285.0);
        inner_rect.max.x = (inner_rect.max.x - art_reserve_w).max(inner_rect.min.x + 420.0);
    }

    // Left column: 136x136 (~40% larger) vertically centered profile avatar with double-ring frame.
    let avatar_y = inner_rect.min.y + ((inner_rect.height() - avatar_dim) * 0.5).max(0.0);
    let avatar_rect = egui::Rect::from_min_size(
        egui::pos2(inner_rect.min.x, avatar_y),
        egui::vec2(avatar_dim, avatar_dim),
    );
    let avatar_radius = CornerRadius::same(16);

    let mut av_ui = ui.new_child(egui::UiBuilder::new().max_rect(avatar_rect));
    let outcome = draw_avatar_or_placeholder(
        &mut av_ui,
        ctx.images,
        ctx.storage,
        &AvatarDisplay {
            name: &display_name,
            element: avatar_elem,
            filename: avatar_file.as_deref(),
            fanart_filename: avatar_fanart.as_deref(),
            catalog_key: avatar_catalog_key,
            use_default_avatar,
            size: egui::vec2(avatar_dim, avatar_dim),
            interactive: false,
            drop_highlighted: avatar_drop_active,
        },
    );
    let avatar_resp = ui.interact(
        avatar_rect,
        ui.scope_id().with("hero_profile_avatar_btn"),
        egui::Sense::click(),
    );
    let avatar_hovered = outcome.is_hovered || avatar_resp.hovered();

    ui.painter().rect_stroke(
        avatar_rect.expand(2.5),
        CornerRadius::same(18),
        Stroke::new(1.0, theme::with_alpha(theme::ACCENT_GOLD, 95)),
        StrokeKind::Outside,
    );
    if avatar_drop_active || avatar_resp.hovered() {
        ui.painter().rect_stroke(
            avatar_rect,
            avatar_radius,
            Stroke::new(2.2, theme::ACCENT_GOLD),
            StrokeKind::Inside,
        );
    }
    if avatar_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if avatar_resp
        .on_hover_text(
            "Click to choose from Fan Art / Avatar Library or upload a photo\nOr drag & drop an image file",
        )
        .clicked()
    {
        actions.open_avatar_picker = true;
    }

    // Right column: balanced profile name, controls, hairline divider, and account KPIs.
    let content_rect = egui::Rect::from_min_max(
        egui::pos2(avatar_rect.max.x + 24.0, inner_rect.min.y),
        inner_rect.max,
    );
    let mut hero_ui = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));
    hero_ui.vertical(|ui| {
        let block_pad = if compact { 6.0 } else { 18.0 };
        ui.add_space(block_pad);

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&display_name)
                            .size(27.0)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .truncate(),
                );
                if !subtitle.is_empty() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&subtitle)
                                .size(13.5)
                                .color(theme::TEXT_SECONDARY),
                        )
                        .truncate(),
                    );
                }
            });

            if !compact {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ui
                        .add(theme::subtle_button("Edit Profile & Wallpaper"))
                        .on_hover_text("Customize profile, avatar, banner & background")
                        .clicked()
                    {
                        actions.open_settings = true;
                    }
                    if ui
                        .add(theme::subtle_button("Manage Profiles"))
                        .on_hover_text("Create, switch, edit, or delete local profiles")
                        .clicked()
                    {
                        actions.open_profile_manager = true;
                    }
                    draw_profile_switcher_combo(
                        ui,
                        active_id,
                        &display_name,
                        &profile_choices,
                        &mut switch_choice,
                    );
                });
            }
        });

        if compact {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                draw_profile_switcher_combo(
                    ui,
                    active_id,
                    &display_name,
                    &profile_choices,
                    &mut switch_choice,
                );
                if ui.add(theme::subtle_button("Manage Profiles")).clicked() {
                    actions.open_profile_manager = true;
                }
                if ui
                    .add(theme::subtle_button("Edit Profile & Wallpaper"))
                    .clicked()
                {
                    actions.open_settings = true;
                }
            });
        }

        ui.add_space(18.0);
        let line_w = ui.available_width().max(40.0);
        let (line_rect, _) = ui.allocate_exact_size(egui::vec2(line_w, 1.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(line_rect, CornerRadius::ZERO, theme::HAIRLINE_LIGHT);
        ui.add_space(14.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(26.0, 10.0);

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    egui::RichText::new("Active / Total")
                        .size(11.0)
                        .color(theme::TEXT_MUTED),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        egui::RichText::new(format!(
                            "{} / {}",
                            overview.in_progress_characters, overview.total_characters
                        ))
                        .size(16.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                    );
                    if overview.built_characters > 0 {
                        theme::draw_pill_badge(
                            ui,
                            &format!("{} built", overview.built_characters),
                            theme::STATUS_DONE,
                        );
                    }
                });
            });

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(
                    egui::RichText::new("Active Progress")
                        .size(11.0)
                        .color(theme::TEXT_MUTED),
                );
                let pct = (overview.average_farmable_progress * 100.0).clamp(0.0, 100.0);
                let bar_color = if overview.in_progress_characters > 0
                    && overview.average_farmable_progress >= 1.0 - f32::EPSILON
                {
                    theme::STATUS_DONE
                } else {
                    theme::ACCENT_GOLD
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.label(
                        egui::RichText::new(format!("{pct:.0}%"))
                            .size(16.5)
                            .strong()
                            .color(bar_color),
                    );
                    ui.allocate_ui(egui::vec2(82.0, 6.0), |ui| {
                        theme::draw_progress_bar(
                            ui,
                            overview.average_farmable_progress,
                            bar_color,
                            6.0,
                        );
                    });
                });
            });

            draw_kpi_item(
                ui,
                "Mora",
                &format_number_u64(overview.remaining_mora),
                theme::ACCENT_GOLD,
            );

            draw_kpi_item(
                ui,
                "Hero's Wit",
                &format_number_u64(overview.remaining_heros_wit),
                theme::rarity_color(StarRarity::Four),
            );

            if overview.remaining_weapon_ores > 0 {
                draw_kpi_item(
                    ui,
                    "Weapon Ores",
                    &format_number_u64(overview.remaining_weapon_ores),
                    theme::STATUS_CRAFT,
                );
            }

            if overview.hidden_tbd_groups > 0 {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(
                        egui::RichText::new("Unreleased")
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    );
                    theme::draw_pill_badge(
                        ui,
                        &format!("{} TBD", overview.hidden_tbd_groups),
                        theme::STATUS_WARN,
                    );
                });
            }
        });
    });

    if let Some(target_pid) = switch_choice
        && target_pid != active_id
    {
        actions.switched_profile_id = Some(target_pid);
    }

    let (border_w, border_col) = if is_banner_drop {
        (2.0, theme::ACCENT_GOLD)
    } else {
        (1.0, theme::HAIRLINE_LIGHT)
    };
    ui.painter().rect_stroke(
        banner_rect,
        radius,
        Stroke::new(border_w, border_col),
        StrokeKind::Inside,
    );

    if avatar_hovered {
        *ctx.hovered_drop_target = Some(DropTarget::ProfileAvatar);
    } else if ui.rect_contains_pointer(banner_rect) {
        *ctx.hovered_drop_target = Some(DropTarget::ProfileBanner);
    }

    ui.advance_cursor_after_rect(banner_rect);
}

fn draw_profile_switcher_combo(
    ui: &mut egui::Ui,
    active_id: u64,
    active_name: &str,
    choices: &[(u64, String)],
    out_switch: &mut Option<u64>,
) {
    let mut selected = active_id;
    egui::ComboBox::from_id_salt("hero_profile_switcher")
        .selected_text(
            egui::RichText::new(active_name)
                .size(12.0)
                .color(theme::ACCENT_GOLD),
        )
        .width(128.0)
        .show_ui(ui, |ui| {
            for (pid, pname) in choices {
                if ui.selectable_value(&mut selected, *pid, pname).clicked() && *pid != active_id {
                    *out_switch = Some(*pid);
                }
            }
        });
}

fn draw_kpi_item(ui: &mut egui::Ui, label: &str, value: &str, value_color: Color32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(
            egui::RichText::new(label)
                .size(11.0)
                .color(theme::TEXT_MUTED),
        );
        ui.label(
            egui::RichText::new(value)
                .size(16.5)
                .strong()
                .color(value_color),
        );
    });
}

fn draw_characters_section(
    ui: &mut egui::Ui,
    ctx: &mut LibraryContext<'_>,
    actions: &mut LibraryActions,
) {
    let chars = &ctx.state.active_profile().characters;
    let total_count = chars.len();
    let built_count = chars.iter().filter(|c| c.is_built).count();
    let in_progress_count = total_count.saturating_sub(built_count);
    let filtered_ids = collect_filtered_sorted_ids(chars, ctx.view_state);

    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new("My Characters")
                .size(20.0)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        let is_filtered = ctx.view_state.element_filter.is_some()
            || ctx.view_state.status_filter != CharacterStatusFilter::All;
        let count_text = if is_filtered {
            format!("{} / {total_count}", filtered_ids.len())
        } else {
            format!("{total_count}")
        };
        theme::draw_pill_badge(ui, &count_text, theme::ACCENT_GOLD);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(theme::gold_button("+ Add Character"))
                .on_hover_text("Browse Character Library to add playable characters")
                .clicked()
            {
                actions.open_library = true;
            }
            egui::ComboBox::from_id_salt("profile_sort_combo")
                .selected_text(ctx.view_state.sort.label())
                .width(142.0)
                .show_ui(ui, |ui| {
                    for sort in CharacterSort::ALL {
                        ui.selectable_value(&mut ctx.view_state.sort, sort, sort.label());
                    }
                });
            ui.label(
                egui::RichText::new("Sort")
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
        });
    });

    ui.add_space(10.0);

    if total_count > 0 {
        // Status filter tabs (All / In Progress / Built) + Element pills.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            if filter_pill(
                ui,
                &format!("All ({total_count})"),
                ctx.view_state.status_filter == CharacterStatusFilter::All,
                theme::ACCENT_GOLD,
            ) {
                ctx.view_state.status_filter = CharacterStatusFilter::All;
            }
            if filter_pill(
                ui,
                &format!("In Progress ({in_progress_count})"),
                ctx.view_state.status_filter == CharacterStatusFilter::InProgress,
                theme::STATUS_CRAFT,
            ) {
                ctx.view_state.status_filter = CharacterStatusFilter::InProgress;
            }
            if filter_pill(
                ui,
                &format!("Built ({built_count})"),
                ctx.view_state.status_filter == CharacterStatusFilter::Built,
                theme::STATUS_DONE,
            ) {
                ctx.view_state.status_filter = CharacterStatusFilter::Built;
            }

            ui.add_space(10.0);

            if filter_pill(
                ui,
                "All Elements",
                ctx.view_state.element_filter.is_none(),
                theme::ACCENT_GOLD,
            ) {
                ctx.view_state.element_filter = None;
            }
            for elem in CONCRETE_ELEMENTS {
                let selected = ctx.view_state.element_filter == Some(elem);
                if filter_pill(ui, elem.label(), selected, theme::element_color(elem)) {
                    ctx.view_state.element_filter = if selected { None } else { Some(elem) };
                }
            }
        });
        ui.add_space(16.0);
    }

    if total_count == 0 {
        if draw_empty_collection(ui) {
            actions.open_library = true;
        }
        return;
    }

    if filtered_ids.is_empty() {
        if draw_empty_filter(ui) {
            ctx.view_state.status_filter = CharacterStatusFilter::All;
            ctx.view_state.element_filter = None;
        }
        return;
    }

    // Large cinematic 3:4 movie-poster grid (184..=244px, gap 18px).
    let avail_w = ui.available_width().max(184.0);
    let gap = 18.0_f32;
    let raw_cols = ((avail_w + gap) / 224.0).floor().max(1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "raw_cols >= 1.0 and bounded by viewport width"
    )]
    let cols = raw_cols as usize;
    #[expect(
        clippy::cast_precision_loss,
        reason = "column count is small and exact in f32"
    )]
    let card_w = ((avail_w - gap * (cols - 1) as f32) / cols as f32).clamp(184.0, 244.0);
    let card_h = (card_w * 4.0 / 3.0).round();

    for chunk in filtered_ids.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &char_id in chunk {
                if let Some(character) = chars.iter().find(|c| c.id == char_id) {
                    let event = draw_poster_card(
                        ui,
                        character,
                        ctx.images,
                        ctx.storage,
                        egui::vec2(card_w, card_h),
                    );
                    match event {
                        PosterCardEvent::None => {}
                        PosterCardEvent::OpenCharacter => {
                            actions.open_character_id = Some(char_id);
                        }
                        PosterCardEvent::SetAsProfile(cid) => {
                            actions.set_as_profile_char_id = Some(cid);
                        }
                    }
                }
            }
        });
        ui.add_space(gap);
    }
}

fn filter_pill(ui: &mut egui::Ui, label: &str, selected: bool, accent: Color32) -> bool {
    let fill = if selected {
        theme::with_alpha(accent, 42)
    } else {
        theme::GLASS_CARD
    };
    let stroke_color = if selected {
        theme::with_alpha(accent, 185)
    } else {
        theme::HAIRLINE_LIGHT
    };
    let text_color = if selected {
        accent
    } else {
        theme::TEXT_SECONDARY
    };

    let btn = egui::Button::new(
        egui::RichText::new(label)
            .size(12.0)
            .strong()
            .color(text_color),
    )
    .fill(fill)
    .stroke(Stroke::new(1.0, stroke_color))
    .corner_radius(CornerRadius::same(14));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn draw_empty_collection(ui: &mut egui::Ui) -> bool {
    let mut browse_clicked = false;
    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(32, 44))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("Your Collection Starts Clean")
                        .size(20.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(
                        "Browse the bundled Character Library to add characters with real artwork,\nascension materials, talent books, and weapon progression — 100% offline.",
                    )
                    .size(13.5)
                    .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(18.0);
                if ui
                    .add_sized([228.0, 38.0], theme::gold_button("Browse Character Library"))
                    .clicked()
                {
                    browse_clicked = true;
                }
            });
        });
    browse_clicked
}

fn draw_empty_filter(ui: &mut egui::Ui) -> bool {
    let mut reset_clicked = false;
    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(24, 28))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("No characters match this filter.")
                        .size(14.0)
                        .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(10.0);
                if ui.add(theme::subtle_button("Show All")).clicked() {
                    reset_clicked = true;
                }
            });
        });
    reset_clicked
}

enum PosterCardEvent {
    None,
    OpenCharacter,
    SetAsProfile(String),
}

fn draw_poster_card(
    ui: &mut egui::Ui,
    character: &CharacterPlan,
    images: &mut ImageCache,
    storage: &AppStorage,
    size: egui::Vec2,
) -> PosterCardEvent {
    let (slot_rect, card_resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let poster_id = ui.scope_id().with(("profile_poster", character.id));

    // Reserve optional "Set as Profile" pill hit rect when hovering card or pill itself.
    let profile_btn_rect = egui::Rect::from_min_size(
        egui::pos2(slot_rect.max.x - 94.0, slot_rect.min.y + 40.0),
        egui::vec2(84.0, 22.0),
    );
    let pointer_over_card = ui.rect_contains_pointer(slot_rect);
    let hover_t = ui
        .ctx()
        .animate_bool_responsive(poster_id, card_resp.hovered() || pointer_over_card);
    let card_rect = slot_rect.translate(egui::vec2(0.0, -3.0 * hover_t));
    let radius = CornerRadius::same(13);

    let elem_color = theme::element_color(character.element);
    let char_name = {
        let trimmed = character.name.trim();
        if trimmed.is_empty() {
            "Unnamed"
        } else {
            trimmed
        }
    };

    // Custom portrait_file overrides bundled catalog_poster_key.
    let portrait_tex = if ui.is_rect_visible(slot_rect) {
        character
            .portrait_file
            .as_deref()
            .and_then(|name| {
                images
                    .get_or_load(ui.ctx(), storage, name)
                    .map(|handle| (handle.id(), handle.resolution_vec2()))
            })
            .or_else(|| {
                character.catalog_poster_key.as_deref().and_then(|key| {
                    images
                        .get_or_load_catalog_lazy(ui.ctx(), key)
                        .map(|handle| (handle.id(), handle.resolution_vec2()))
                })
            })
    } else {
        None
    };
    let tint = theme::lerp_color(Color32::from_rgb(242, 242, 248), Color32::WHITE, hover_t);

    paint_character_card_base(
        ui,
        &CharacterCardFrame {
            rect: card_rect,
            radius,
            name: char_name,
            element: character.element,
            is_five_star: character.is_five_star,
            hover_t,
            tint,
            tex: portrait_tex,
            framing: character.effective_framing(embedded_catalog()),
        },
    );

    // Emerald-gold "Built" badge below top-left capsule (never obscures character face).
    if character.is_built {
        let built_rect = egui::Rect::from_min_size(
            egui::pos2(card_rect.min.x + 10.0, card_rect.min.y + 40.0),
            egui::vec2(62.0, 22.0),
        );
        ui.painter().rect_filled(
            built_rect,
            CornerRadius::same(11),
            Color32::from_rgba_unmultiplied(0x10, 0x26, 0x1D, 232),
        );
        ui.painter().rect_stroke(
            built_rect,
            CornerRadius::same(11),
            Stroke::new(
                1.0,
                theme::lerp_color(theme::STATUS_DONE, theme::ACCENT_GOLD, 0.35),
            ),
            StrokeKind::Inside,
        );
        let cx = built_rect.min.x + 11.0;
        let cy = built_rect.center().y;
        let check_stroke = Stroke::new(1.6, theme::STATUS_DONE);
        ui.painter().line_segment(
            [
                egui::pos2(cx - 3.0, cy + 0.2),
                egui::pos2(cx - 0.6, cy + 2.8),
            ],
            check_stroke,
        );
        ui.painter().line_segment(
            [
                egui::pos2(cx - 0.6, cy + 2.8),
                egui::pos2(cx + 3.8, cy - 2.8),
            ],
            check_stroke,
        );
        ui.painter().text(
            egui::pos2(built_rect.center().x + 6.0, built_rect.center().y),
            egui::Align2::CENTER_CENTER,
            "Built",
            egui::FontId::proportional(10.5),
            theme::lerp_color(theme::STATUS_DONE, theme::ACCENT_GOLD, 0.25),
        );
    }

    // Subtle "Set as Profile" pill button on hover for catalog-backed characters.
    let mut set_profile_clicked = false;
    if character.catalog_id.is_some() && hover_t > 0.08 {
        let shifted_btn = profile_btn_rect.translate(egui::vec2(0.0, -3.0 * hover_t));
        let btn_resp = ui.interact(
            shifted_btn,
            ui.scope_id().with(("profile_btn", character.id)),
            egui::Sense::click(),
        );
        let btn_alpha = alpha_unit(hover_t * 0.96);
        let btn_fill = if btn_resp.hovered() {
            theme::with_alpha(theme::ACCENT_GOLD, btn_alpha)
        } else {
            Color32::from_rgba_unmultiplied(0x10, 0x15, 0x22, alpha_unit(hover_t * 0.88))
        };
        let btn_text = if btn_resp.hovered() {
            Color32::from_rgb(0x14, 0x16, 0x1D)
        } else {
            theme::with_alpha(theme::ACCENT_GOLD, btn_alpha)
        };
        ui.painter()
            .rect_filled(shifted_btn, CornerRadius::same(11), btn_fill);
        ui.painter().rect_stroke(
            shifted_btn,
            CornerRadius::same(11),
            Stroke::new(1.0, theme::with_alpha(theme::HAIRLINE_GOLD, btn_alpha)),
            StrokeKind::Inside,
        );
        ui.painter().text(
            shifted_btn.center(),
            egui::Align2::CENTER_CENTER,
            "Set as Profile",
            egui::FontId::proportional(10.0),
            btn_text,
        );
        if btn_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if btn_resp
            .on_hover_text("Use this character's artwork for your profile")
            .clicked()
        {
            set_profile_clicked = true;
        }
    }

    // Bottom overlay metadata via new_child.
    let summary = character.progress_summary();
    let progress = display_progress(character);
    let pct = (progress * 100.0).clamp(0.0, 100.0);
    let bar_color = if character.is_built || progress >= 1.0 - f32::EPSILON {
        theme::STATUS_DONE
    } else {
        theme::lerp_color(elem_color, theme::ACCENT_GOLD, 0.25)
    };
    let target_line = format!(
        "Lv. {}→{} • {}/{}/{}",
        short_stage_num(character.targets.level_current),
        short_stage_num(character.targets.level_target),
        character.targets.normal.target,
        character.targets.skill.target,
        character.targets.burst.target,
    );
    let meta_line = if character.weapon_type == WeaponType::Unknown {
        target_line
    } else {
        format!("{} • {target_line}", character.weapon_type.label())
    };

    let bottom_h = if summary.hidden_group_count > 0 {
        92.0
    } else {
        72.0
    };
    let bottom_rect = egui::Rect::from_min_max(
        egui::pos2(card_rect.min.x + 12.0, card_rect.max.y - bottom_h - 11.0),
        egui::pos2(card_rect.max.x - 12.0, card_rect.max.y - 11.0),
    );
    let mut bottom_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(bottom_rect)
            .layout(egui::Layout::bottom_up(egui::Align::Min)),
    );
    bottom_ui.spacing_mut().item_spacing.y = 3.0;

    bottom_ui.horizontal(|ui| {
        let bar_w = (ui.available_width() - 36.0).max(40.0);
        ui.allocate_ui(egui::vec2(bar_w, 5.0), |ui| {
            theme::draw_progress_bar(ui, progress, bar_color, 5.0);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{pct:.0}%"))
                    .size(11.0)
                    .strong()
                    .color(bar_color),
            );
        });
    });

    if summary.hidden_group_count > 0 {
        theme::draw_pill_badge(
            &mut bottom_ui,
            &format!("{} TBD", summary.hidden_group_count),
            theme::STATUS_WARN,
        );
    }

    bottom_ui.add(
        egui::Label::new(
            egui::RichText::new(&meta_line)
                .size(11.2)
                .color(Color32::from_rgba_unmultiplied(0xDC, 0xE2, 0xEC, 215)),
        )
        .truncate(),
    );

    bottom_ui.add(
        egui::Label::new(
            egui::RichText::new(char_name)
                .size(16.0)
                .strong()
                .color(Color32::WHITE),
        )
        .truncate(),
    );

    // Border highlight (emerald-gold tint for built cards).
    let base_border = if character.is_built {
        theme::with_alpha(
            theme::lerp_color(theme::STATUS_DONE, theme::ACCENT_GOLD, 0.35),
            125,
        )
    } else {
        theme::HAIRLINE_LIGHT
    };
    let hover_border = if character.is_built {
        theme::lerp_color(theme::STATUS_DONE, theme::ACCENT_GOLD, 0.45)
    } else {
        theme::lerp_color(elem_color, theme::ACCENT_GOLD, 0.35)
    };
    let border_color = theme::lerp_color(base_border, hover_border, hover_t);
    ui.painter().rect_stroke(
        card_rect,
        radius,
        Stroke::new(1.0 + 0.7 * hover_t, border_color),
        StrokeKind::Inside,
    );

    if set_profile_clicked && let Some(cid) = character.catalog_id.clone() {
        return PosterCardEvent::SetAsProfile(cid);
    }

    if card_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if card_resp.clicked() {
        PosterCardEvent::OpenCharacter
    } else {
        PosterCardEvent::None
    }
}

fn collect_filtered_sorted_ids(chars: &[CharacterPlan], view: &LibraryViewState) -> Vec<u64> {
    let mut items: Vec<&CharacterPlan> = chars
        .iter()
        .filter(|c| {
            let status_ok = match view.status_filter {
                CharacterStatusFilter::All => true,
                CharacterStatusFilter::InProgress => !c.is_built,
                CharacterStatusFilter::Built => c.is_built,
            };
            let elem_ok = view.element_filter.is_none_or(|elem| c.element == elem);
            status_ok && elem_ok
        })
        .collect();

    match view.sort {
        CharacterSort::RecentlyAdded => {
            items.sort_by_key(|c| std::cmp::Reverse(c.id));
        }
        CharacterSort::NameAsc => {
            items.sort_by(|a, b| cmp_name_then_id(a, b));
        }
        CharacterSort::Rarity => {
            items.sort_by(|a, b| {
                b.is_five_star
                    .cmp(&a.is_five_star)
                    .then_with(|| cmp_name_then_id(a, b))
            });
        }
        CharacterSort::Element => {
            items.sort_by(|a, b| {
                element_sort_rank(a.element)
                    .cmp(&element_sort_rank(b.element))
                    .then_with(|| b.is_five_star.cmp(&a.is_five_star))
                    .then_with(|| cmp_name_then_id(a, b))
            });
        }
        CharacterSort::ProgressHigh => {
            items.sort_by(|a, b| {
                let pa = display_progress(a);
                let pb = display_progress(b);
                match pb.partial_cmp(&pa) {
                    Some(Ordering::Equal) | None => cmp_name_then_id(a, b),
                    Some(ord) => ord,
                }
            });
        }
        CharacterSort::ProgressLow => {
            items.sort_by(|a, b| {
                let pa = display_progress(a);
                let pb = display_progress(b);
                match pa.partial_cmp(&pb) {
                    Some(Ordering::Equal) | None => cmp_name_then_id(a, b),
                    Some(ord) => ord,
                }
            });
        }
    }

    items.into_iter().map(|c| c.id).collect()
}

fn display_progress(character: &CharacterPlan) -> f32 {
    if character.is_built {
        1.0
    } else {
        character.progress_summary().farmable_progress
    }
}

fn cmp_name_then_id(a: &CharacterPlan, b: &CharacterPlan) -> Ordering {
    theme::cmp_ignore_ascii_case(&a.name, &b.name).then_with(|| a.id.cmp(&b.id))
}

const fn element_sort_rank(element: Element) -> u8 {
    match element {
        Element::Pyro => 0,
        Element::Hydro => 1,
        Element::Anemo => 2,
        Element::Electro => 3,
        Element::Dendro => 4,
        Element::Cryo => 5,
        Element::Geo => 6,
        Element::Unknown => 7,
    }
}

const fn short_stage_num(stage: AscensionStage) -> &'static str {
    match stage {
        AscensionStage::Lv1 => "1",
        AscensionStage::Lv20 => "20",
        AscensionStage::Lv20Asc => "20+",
        AscensionStage::Lv40 => "40",
        AscensionStage::Lv40Asc => "40+",
        AscensionStage::Lv50 => "50",
        AscensionStage::Lv50Asc => "50+",
        AscensionStage::Lv60 => "60",
        AscensionStage::Lv60Asc => "60+",
        AscensionStage::Lv70 => "70",
        AscensionStage::Lv70Asc => "70+",
        AscensionStage::Lv80 => "80",
        AscensionStage::Lv80Asc => "80+",
        AscensionStage::Lv90 => "90",
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped unit float mapped cleanly to 0..=255"
)]
fn alpha_unit(t: f32) -> u8 {
    (t.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::MaterialGroupId;

    fn sample_chars() -> Vec<CharacterPlan> {
        let mut zhongli = CharacterPlan::new(1, "Zhongli".to_owned(), Element::Geo, true);
        zhongli.is_built = true;

        let mut ayaka = CharacterPlan::new(2, "Ayaka".to_owned(), Element::Cryo, true);
        // Satisfy Mora so Ayaka has higher progress than default zeroed plans.
        let ayaka_req = ayaka.requirements();
        for g in &mut ayaka.groups {
            if g.id == MaterialGroupId::Mora
                && let Some(slot) = g.slots.first_mut()
            {
                slot.owned = ayaka_req.mora;
            }
        }

        let bennett = CharacterPlan::new(3, "Bennett".to_owned(), Element::Pyro, false);

        let mut furina = CharacterPlan::new(4, "Furina".to_owned(), Element::Hydro, true);
        let furina_req = furina.requirements();
        for g in &mut furina.groups {
            if matches!(
                g.id,
                MaterialGroupId::Mora | MaterialGroupId::HerosWit | MaterialGroupId::CrownOfInsight
            ) {
                let needed = CharacterPlan::needed_for_group(&furina_req, g.id);
                for (slot, need) in g.slots.iter_mut().zip(needed) {
                    slot.owned = need;
                }
            }
        }

        vec![zhongli, ayaka, bennett, furina]
    }

    #[test]
    fn all_six_sort_modes_order_characters_accurately() {
        let chars = sample_chars();

        let ids = |sort| {
            collect_filtered_sorted_ids(
                &chars,
                &LibraryViewState {
                    sort,
                    ..LibraryViewState::default()
                },
            )
        };

        assert_eq!(ids(CharacterSort::RecentlyAdded), vec![4, 3, 2, 1]);
        assert_eq!(ids(CharacterSort::NameAsc), vec![2, 3, 4, 1]);
        assert_eq!(ids(CharacterSort::Rarity), vec![2, 4, 1, 3]);
        assert_eq!(ids(CharacterSort::Element), vec![3, 4, 2, 1]);
        assert_eq!(ids(CharacterSort::ProgressHigh), vec![1, 4, 2, 3]);
        assert_eq!(ids(CharacterSort::ProgressLow), vec![3, 2, 4, 1]);
    }

    #[test]
    fn status_filters_separate_in_progress_and_built_characters() {
        let chars = sample_chars();

        let built_ids = collect_filtered_sorted_ids(
            &chars,
            &LibraryViewState {
                status_filter: CharacterStatusFilter::Built,
                ..LibraryViewState::default()
            },
        );
        assert_eq!(built_ids, vec![1]);

        let active_ids = collect_filtered_sorted_ids(
            &chars,
            &LibraryViewState {
                status_filter: CharacterStatusFilter::InProgress,
                ..LibraryViewState::default()
            },
        );
        assert_eq!(active_ids, vec![4, 3, 2]);
    }
}
