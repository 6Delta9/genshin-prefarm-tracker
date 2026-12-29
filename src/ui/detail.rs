//! Main character detail view: header, level/talent targets, filters, and checklist.

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::catalog::{WeaponType, embedded_catalog};
use crate::domain::crafting::TierStatus;
use crate::domain::genshin_tables::AscensionStage;
use crate::domain::model::{
    ArtworkFraming, CharacterPlan, Element, MaterialGroup, MaterialGroupId, StarRarity,
    TalentTarget, TrackerState, format_number,
};
use crate::storage::AppStorage;
use crate::ui::builtin_icons::BuiltinIcon;
use crate::ui::cards;
use crate::ui::images::{
    DropTarget, ImageCache, ImageSlotAction, MaterialIconDisplay, draw_material_icon_button,
    open_external_url, pick_image_file,
};
use crate::ui::theme;

const INTERACTIVE_MAP_URL: &str = "https://act.hoyolab.com/ys/app/interactive-map/index.html";
const MATERIAL_COL_WIDTH: f32 = 190.0;

/// Checklist filter modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaterialFilter {
    #[default]
    All,
    FarmableNow,
    Remaining,
    HiddenTbd,
}

impl MaterialFilter {
    const ALL: [Self; 4] = [
        Self::All,
        Self::FarmableNow,
        Self::Remaining,
        Self::HiddenTbd,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::FarmableNow => "Farmable Now",
            Self::Remaining => "Remaining",
            Self::HiddenTbd => "Hidden / TBD",
        }
    }
}

/// Ephemeral UI state for the detail view.
#[derive(Debug)]
pub struct DetailViewState {
    pub filter: MaterialFilter,
    pub delete_confirm_id: Option<u64>,
    pub weapon_expanded: bool,
    pub framing_open_id: Option<u64>,
}

impl Default for DetailViewState {
    fn default() -> Self {
        Self {
            filter: MaterialFilter::default(),
            delete_confirm_id: None,
            weapon_expanded: true,
            framing_open_id: None,
        }
    }
}

/// Shared mutable references needed by the detail panel.
pub struct DetailContext<'a> {
    pub state: &'a mut TrackerState,
    pub images: &'a mut ImageCache,
    pub storage: &'a AppStorage,
    pub view_state: &'a mut DetailViewState,
    pub hovered_drop_target: &'a mut Option<DropTarget>,
    pub active_drop_target: Option<DropTarget>,
    pub dirty: &'a mut bool,
    pub last_error: &'a mut Option<String>,
}

/// Actions requested by the detail panel.
#[derive(Debug, Clone, Default)]
pub struct DetailActions {
    pub back_to_profile: bool,
    pub open_character_library: bool,
    pub open_settings: bool,
    pub open_weapon_picker: bool,
    pub set_as_profile_char_id: Option<String>,
    pub copied_material_name: Option<String>,
}

/// Renders the central detail panel and returns requested navigation or modal actions.
pub fn draw_detail_panel(ui: &mut egui::Ui, ctx: &mut DetailContext<'_>) -> DetailActions {
    let mut actions = DetailActions::default();

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ui, |ui| {
            let selected_catalog_id = {
                let profile = ctx.state.active_profile();
                profile.selected_id.and_then(|sid| {
                    profile
                        .characters
                        .iter()
                        .find(|c| c.id == sid)
                        .and_then(|c| c.catalog_id.clone())
                })
            };

            draw_top_nav_bar(ui, selected_catalog_id.as_deref(), &mut actions);
            ui.add_space(12.0);

            let (is_empty, selected_id, plan_idx, assigned_weapon_id) = {
                let profile = ctx.state.active_profile();
                let sid = profile.selected_id;
                let idx = sid.and_then(|id| profile.characters.iter().position(|c| c.id == id));
                let wid = idx.and_then(|i| profile.characters[i].assigned_weapon_id.clone());
                (profile.characters.is_empty(), sid, idx, wid)
            };

            if is_empty {
                actions.open_character_library = draw_empty_state(ui);
                return;
            }

            let Some(selected_id) = selected_id else {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        egui::RichText::new("Select a character from My Profile.")
                            .size(15.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                });
                return;
            };

            let Some(plan_idx) = plan_idx else {
                return;
            };

            // Migrate legacy v0.5 assigned weapon entries without a WeaponPlan seamlessly.
            if let Some(wid) = assigned_weapon_id.as_deref()
                && ctx.state.active_profile().weapon_plan(wid).is_none()
                && let Some(weapon) = embedded_catalog().find_weapon(wid)
            {
                ctx.state
                    .active_profile_mut()
                    .ensure_weapon_plan_from_catalog(weapon);
                *ctx.dirty = true;
            }

            let mut delete_confirmed = false;
            let mut pending_image_removals: Vec<String> = Vec::new();
            let mut unequip_weapon = false;

            egui::ScrollArea::vertical()
                .id_salt(("detail_scroll", ctx.state.active_profile_id, selected_id))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (char_id, char_element, current_weapon_id) = {
                        let plan = &mut ctx.state.active_profile_mut().characters[plan_idx];
                        delete_confirmed = draw_header_band(
                            ui,
                            plan,
                            ctx.images,
                            ctx.storage,
                            ctx.view_state,
                            ctx.hovered_drop_target,
                            ctx.active_drop_target,
                            ctx.dirty,
                            ctx.last_error,
                            &mut pending_image_removals,
                        );
                        (plan.id, plan.element, plan.assigned_weapon_id.clone())
                    };

                    ui.add_space(18.0);
                    draw_section_label(ui, "ASSIGNED WEAPON", 1.0);
                    let wpn_outcome = draw_weapon_section(
                        ui,
                        ctx.state.active_profile_mut(),
                        current_weapon_id.as_deref(),
                        ctx.view_state,
                        ctx.images,
                        ctx.storage,
                        ctx.dirty,
                        ctx.last_error,
                        &mut actions,
                        &mut pending_image_removals,
                    );
                    if wpn_outcome {
                        unequip_weapon = true;
                    }

                    ui.add_space(18.0);
                    draw_section_label(ui, "PROGRESSION TARGETS", 1.0);
                    {
                        let materials_scale =
                            TrackerState::clamp_materials_ui_scale(ctx.state.materials_ui_scale);
                        let plan = &mut ctx.state.active_profile_mut().characters[plan_idx];
                        draw_targets_strip(ui, plan, ctx.dirty);
                        ui.add_space(18.0);
                        draw_section_label(ui, "REQUIRED MATERIALS", materials_scale);
                        draw_filter_bar(ui, &mut ctx.view_state.filter, materials_scale);
                        ui.add_space(10.0 * materials_scale);

                        let req = plan.requirements();
                        let char_id_key = char_id.to_string();
                        let mut any_shown = false;

                        for (group_idx, group) in plan.groups.iter_mut().enumerate() {
                            let needed = CharacterPlan::needed_for_group(&req, group.id);
                            if needed.iter().all(|&n| n == 0) {
                                continue;
                            }

                            let eval = group.evaluate(&needed);
                            let visible_by_filter = match ctx.view_state.filter {
                                MaterialFilter::All => true,
                                MaterialFilter::FarmableNow => !group.hidden,
                                MaterialFilter::Remaining => !group.hidden && !eval.is_complete,
                                MaterialFilter::HiddenTbd => group.hidden,
                            };
                            if !visible_by_filter {
                                continue;
                            }

                            any_shown = true;
                            if let Some(copied) = draw_group_card(
                                ui,
                                GroupCardParams {
                                    char_id,
                                    id_prefix: ("chr", &char_id_key, group_idx),
                                    element: char_element,
                                    group_idx,
                                    group,
                                    needed: &needed,
                                    eval: &eval,
                                    allow_drop: true,
                                    ui_scale: materials_scale,
                                },
                                ctx.images,
                                ctx.storage,
                                ctx.hovered_drop_target,
                                ctx.active_drop_target,
                                ctx.dirty,
                                ctx.last_error,
                                &mut pending_image_removals,
                            ) {
                                actions.copied_material_name = Some(copied);
                            }
                            ui.add_space(16.0 * materials_scale);
                        }

                        if !any_shown {
                            egui::Frame::new()
                                .fill(theme::GLASS_CARD)
                                .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(egui::Margin::same(16))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(
                                            "No material groups match the current filter and targets.",
                                        )
                                        .color(theme::TEXT_SECONDARY),
                                    );
                                });
                        }
                    }
                });

            if unequip_weapon && ctx.state.active_profile_mut().unequip_weapon(selected_id) {
                *ctx.dirty = true;
            }

            if delete_confirmed {
                delete_character_with_assets(
                    ctx.state,
                    selected_id,
                    ctx.images,
                    ctx.storage,
                    ctx.view_state,
                    ctx.dirty,
                );
                actions.back_to_profile = true;
            }

            for old in pending_image_removals {
                ctx.images.evict(&old);
                if !ctx.state.is_image_referenced(&old) {
                    ctx.storage.delete_image_if_exists(&old);
                }
            }
        });

    actions
}

fn draw_top_nav_bar(
    ui: &mut egui::Ui,
    selected_catalog_id: Option<&str>,
    actions: &mut DetailActions,
) {
    ui.horizontal(|ui| {
        if ui
            .add(theme::subtle_button("← Back to My Profile"))
            .clicked()
        {
            actions.back_to_profile = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(theme::subtle_button("Settings")).clicked() {
                actions.open_settings = true;
            }
            if ui
                .add(theme::subtle_button("Interactive Map"))
                .on_hover_text("Open the official HoYoLAB Teyvat Interactive Map in your browser")
                .clicked()
            {
                open_external_url(INTERACTIVE_MAP_URL);
            }
            if let Some(cid) = selected_catalog_id
                && ui
                    .add(theme::subtle_button("Set as Profile"))
                    .on_hover_text(
                        "Use this character's artwork for your Profile Avatar, Banner, or Wallpaper",
                    )
                    .clicked()
            {
                actions.set_as_profile_char_id = Some(cid.to_owned());
            }
        });
    });
}

fn draw_empty_state(ui: &mut egui::Ui) -> bool {
    let mut clicked = false;
    ui.centered_and_justified(|ui| {
        egui::Frame::new()
            .fill(theme::GLASS_CARD)
            .stroke(Stroke::new(1.0, theme::HAIRLINE_GOLD))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::same(28))
            .show(ui, |ui| {
                ui.set_max_width(460.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("No Characters Tracked Yet")
                            .size(20.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(16.0);
                    ui.label(
                        egui::RichText::new(
                            "Browse the bundled Character Library to add characters with their \
                             real artwork and materials, then track exact ascension, EXP, \
                             talent book, and Mora totals with 3:1 upward crafting.",
                        )
                        .size(13.0)
                        .color(theme::TEXT_SECONDARY),
                    );
                    ui.add_space(16.0);
                    if ui
                        .add_sized([210.0, 34.0], theme::gold_button("Open Character Library"))
                        .clicked()
                    {
                        clicked = true;
                    }
                });
            });
    });
    clicked
}

#[expect(
    clippy::too_many_arguments,
    reason = "Weapon section coordinates targets, progress bar, collapsible material cards, and copy/image actions"
)]
fn draw_weapon_section(
    ui: &mut egui::Ui,
    profile: &mut crate::domain::model::ProfileData,
    assigned_weapon_id: Option<&str>,
    view_state: &mut DetailViewState,
    images: &mut ImageCache,
    storage: &AppStorage,
    dirty: &mut bool,
    last_error: &mut Option<String>,
    actions: &mut DetailActions,
    pending_image_removals: &mut Vec<String>,
) -> bool {
    let mut unequip_clicked = false;
    let Some(wid) = assigned_weapon_id else {
        egui::Frame::new()
            .fill(theme::GLASS_CARD)
            .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Weapon: Unassigned")
                                .size(13.5)
                                .strong()
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(
                                "Optional — assign a matching weapon to track its ascension & ores.",
                            )
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::subtle_button("Assign Weapon")).clicked() {
                            actions.open_weapon_picker = true;
                        }
                    });
                });
            });
        return false;
    };

    let Some(wpn_plan) = profile.weapon_plan_mut(wid) else {
        return false;
    };

    let wpn_summary = wpn_plan.progress_summary();
    let wpn_req = wpn_plan.requirements();
    let wpn_pct = (wpn_summary.farmable_progress * 100.0).clamp(0.0, 100.0);

    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let _ = draw_material_icon_button(
                    ui,
                    images,
                    storage,
                    &MaterialIconDisplay {
                        rarity: wpn_plan.rarity,
                        fallback_label: rarity_fallback_label(wpn_plan.rarity),
                        builtin_icon: None,
                        filename: None,
                        catalog_key: Some(&wpn_plan.icon_key),
                        size: 44.0,
                        interactive: false,
                        drop_highlighted: false,
                        fixed_tooltip: None,
                    },
                );
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(&wpn_plan.name)
                                .size(14.5)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        theme::draw_pill_badge(
                            ui,
                            rarity_fallback_label(wpn_plan.rarity),
                            theme::rarity_color(wpn_plan.rarity),
                        );
                        ui.label(
                            egui::RichText::new(wpn_plan.weapon_type.label())
                                .size(11.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(format!("{wpn_pct:.0}%"))
                                .size(11.5)
                                .strong()
                                .color(if wpn_summary.farmable_progress >= 1.0 - f32::EPSILON {
                                    theme::STATUS_DONE
                                } else {
                                    theme::ACCENT_GOLD
                                }),
                        );
                    });
                    ui.add_space(2.0);
                    let bar_w = (ui.available_width() - 320.0).clamp(110.0, 260.0);
                    ui.allocate_ui(egui::vec2(bar_w, 8.0), |ui| {
                        theme::draw_progress_bar(
                            ui,
                            wpn_summary.farmable_progress,
                            if wpn_summary.farmable_progress >= 1.0 - f32::EPSILON {
                                theme::STATUS_DONE
                            } else {
                                theme::ACCENT_GOLD
                            },
                            6.0,
                        );
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let toggle_text = if view_state.weapon_expanded {
                        "Hide Materials"
                    } else {
                        "Show Materials"
                    };
                    if ui.add(theme::subtle_button(toggle_text)).clicked() {
                        view_state.weapon_expanded = !view_state.weapon_expanded;
                    }
                    if ui
                        .add(theme::subtle_button("Unequip"))
                        .on_hover_text("Unequip weapon (all tracked weapon progress is preserved)")
                        .clicked()
                    {
                        unequip_clicked = true;
                    }
                    if ui.add(theme::subtle_button("Change Weapon")).clicked() {
                        actions.open_weapon_picker = true;
                    }
                });
            });

            if !view_state.weapon_expanded {
                return;
            }

            ui.add_space(10.0);
            draw_weapon_targets_row(ui, wpn_plan, &wpn_req, dirty);
            ui.add_space(10.0);

            let wpn_id_key = wpn_plan.weapon_id.clone();
            let mut no_drop = None;
            let mut any_weapon_group = false;

            for (group_idx, group) in wpn_plan.groups.iter_mut().enumerate() {
                let needed = crate::domain::model::WeaponPlan::needed_for_group(&wpn_req, group.id);
                if needed.iter().all(|&n| n == 0) {
                    continue;
                }
                any_weapon_group = true;
                let eval = group.evaluate(&needed);
                if let Some(copied) = draw_group_card(
                    ui,
                    GroupCardParams {
                        char_id: 0,
                        id_prefix: ("wpn", &wpn_id_key, group_idx),
                        element: Element::Unknown,
                        group_idx,
                        group,
                        needed: &needed,
                        eval: &eval,
                        allow_drop: false,
                        ui_scale: 1.0,
                    },
                    images,
                    storage,
                    &mut no_drop,
                    None,
                    dirty,
                    last_error,
                    pending_image_removals,
                ) {
                    actions.copied_material_name = Some(copied);
                }
                ui.add_space(8.0);
            }

            if !any_weapon_group {
                ui.label(
                    egui::RichText::new(
                        "No materials required for the selected weapon level range.",
                    )
                    .size(12.0)
                    .color(theme::TEXT_SECONDARY),
                );
            }
        });

    unequip_clicked
}

fn draw_weapon_targets_row(
    ui: &mut egui::Ui,
    wpn_plan: &mut crate::domain::model::WeaponPlan,
    req: &crate::domain::weapon_tables::RequiredWeaponResources,
    dirty: &mut bool,
) {
    let wid = wpn_plan.weapon_id.as_str();
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new("Level")
                .size(12.0)
                .strong()
                .color(theme::TEXT_SECONDARY),
        );
        egui::ComboBox::from_id_salt(("wpn_lv_curr", wid))
            .width(92.0)
            .selected_text(wpn_plan.targets.level_current.label())
            .show_ui(ui, |ui| {
                for stage in AscensionStage::ALL {
                    if ui
                        .selectable_value(&mut wpn_plan.targets.level_current, stage, stage.label())
                        .changed()
                    {
                        if wpn_plan.targets.level_target < wpn_plan.targets.level_current {
                            wpn_plan.targets.level_target = wpn_plan.targets.level_current;
                        }
                        *dirty = true;
                    }
                }
            });
        ui.label("->");
        egui::ComboBox::from_id_salt(("wpn_lv_targ", wid))
            .width(92.0)
            .selected_text(wpn_plan.targets.level_target.label())
            .show_ui(ui, |ui| {
                for stage in AscensionStage::ALL {
                    if ui
                        .selectable_value(&mut wpn_plan.targets.level_target, stage, stage.label())
                        .changed()
                    {
                        if wpn_plan.targets.level_target < wpn_plan.targets.level_current {
                            wpn_plan.targets.level_current = wpn_plan.targets.level_target;
                        }
                        *dirty = true;
                    }
                }
            });

        ui.separator();

        if ui.small_button("Lv 80+").clicked() {
            wpn_plan.targets.level_target = AscensionStage::Lv80Asc;
            if wpn_plan.targets.level_current > wpn_plan.targets.level_target {
                wpn_plan.targets.level_current = wpn_plan.targets.level_target;
            }
            *dirty = true;
        }
        if ui.small_button("Lv 90").clicked() {
            wpn_plan.targets.level_target = AscensionStage::Lv90;
            *dirty = true;
        }

        ui.separator();

        ui.label(
            egui::RichText::new(format!(
                "{} EXP • {} Ores",
                format_number(req.exp),
                format_number(req.mystic_ores)
            ))
            .size(11.5)
            .color(theme::TEXT_SECONDARY),
        );
    });
}

fn draw_section_label(ui: &mut egui::Ui, label: &str, scale: f32) {
    ui.label(
        egui::RichText::new(label)
            .size(10.5 * scale)
            .strong()
            .color(theme::TEXT_MUTED),
    );
    ui.add_space(4.0 * scale);
}

#[expect(
    clippy::too_many_arguments,
    reason = "Header band coordinates character identity, framed portrait drop target, built toggle, framing sliders, and removal confirmation"
)]
fn draw_header_band(
    ui: &mut egui::Ui,
    plan: &mut CharacterPlan,
    images: &mut ImageCache,
    storage: &AppStorage,
    view_state: &mut DetailViewState,
    hovered_drop_target: &mut Option<DropTarget>,
    active_drop_target: Option<DropTarget>,
    dirty: &mut bool,
    last_error: &mut Option<String>,
    pending_image_removals: &mut Vec<String>,
) -> bool {
    let mut delete_confirmed = false;
    let char_id = plan.id;
    let portrait_target = DropTarget::CharacterPortrait(char_id);
    let summary = plan.progress_summary();
    let framing_open = view_state.framing_open_id == Some(char_id);

    let portrait_tex = plan
        .portrait_file
        .as_deref()
        .and_then(|filename| {
            images
                .get_or_load(ui.ctx(), storage, filename)
                .map(|handle| (handle.id(), handle.resolution_vec2()))
        })
        .or_else(|| {
            plan.catalog_poster_key.as_deref().and_then(|key| {
                images
                    .get_or_load_catalog(ui.ctx(), key)
                    .map(|handle| (handle.id(), handle.resolution_vec2()))
            })
        });

    let avail_w = ui.available_width();
    let hero_radius = CornerRadius::same(14);
    let hero_h_id = ui.scope_id().with(("hero_band_h", char_id));
    let fallback_h = if framing_open { 316.0 } else { 276.0 };
    let cached_h = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(hero_h_id))
        .unwrap_or(fallback_h);
    let banner_rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(avail_w, cached_h));

    // Paint rich elemental banner + cleanly proportioned right-side bust behind hero widgets.
    theme::paint_character_banner_backdrop(
        ui,
        banner_rect,
        hero_radius,
        plan.element,
        portrait_tex,
    );

    let frame_resp = egui::Frame::new()
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(hero_radius)
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ui.set_min_width((avail_w - 36.0).max(0.0));
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    let framing = plan.effective_framing(embedded_catalog());
                    let outcome = draw_framed_portrait_slot(
                        ui,
                        plan,
                        portrait_tex,
                        framing,
                        active_drop_target == Some(portrait_target),
                    );
                    if outcome.is_hovered {
                        *hovered_drop_target = Some(portrait_target);
                    }
                    apply_image_action(
                        &mut plan.portrait_file,
                        outcome.action,
                        true,
                        storage,
                        dirty,
                        last_error,
                        pending_image_removals,
                    );

                    ui.add_space(4.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(164.0, 22.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            let label = if framing_open {
                                "Done Framing"
                            } else {
                                "Adjust Framing"
                            };
                            let btn =
                                egui::Button::new(egui::RichText::new(label).size(11.0).color(
                                    if framing_open {
                                        theme::ACCENT_GOLD
                                    } else {
                                        theme::TEXT_SECONDARY
                                    },
                                ))
                                .fill(theme::with_alpha(theme::GLASS_CARD, 185))
                                .stroke(Stroke::new(
                                    1.0,
                                    if framing_open {
                                        theme::HAIRLINE_GOLD
                                    } else {
                                        theme::HAIRLINE_LIGHT
                                    },
                                ))
                                .corner_radius(CornerRadius::same(6));
                            if ui.add(btn).clicked() {
                                view_state.framing_open_id =
                                    if framing_open { None } else { Some(char_id) };
                            }
                        },
                    );
                });

                ui.add_space(18.0);

                ui.vertical(|ui| {
                    let right_reserve = if avail_w >= 860.0 && portrait_tex.is_some() {
                        (avail_w * 0.24).clamp(180.0, 250.0)
                    } else {
                        0.0
                    };
                    let content_w = (ui.available_width() - right_reserve).max(260.0);
                    ui.set_max_width(content_w);

                    let name_width = (content_w * 0.42).clamp(140.0, 240.0);
                    if content_w >= 500.0 {
                        ui.horizontal(|ui| {
                            draw_header_identity_controls(ui, plan, char_id, name_width, dirty);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    draw_delete_controls(
                                        ui,
                                        char_id,
                                        view_state,
                                        &mut delete_confirmed,
                                    );
                                    draw_built_toggle_button(ui, plan, dirty);
                                },
                            );
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            draw_header_identity_controls(ui, plan, char_id, name_width, dirty);
                            draw_built_toggle_button(ui, plan, dirty);
                            draw_delete_controls(ui, char_id, view_state, &mut delete_confirmed);
                        });
                    }

                    ui.add_space(20.0);

                    let (farmable_prog, total_prog, farmable_label, total_label, total_color) =
                        if plan.is_built {
                            (
                                1.0_f32,
                                1.0_f32,
                                "Farmable Now: 100% (Built)".to_owned(),
                                "Overall Total: 100%".to_owned(),
                                theme::STATUS_DONE,
                            )
                        } else {
                            let farmable_pct = format!(
                                "{:.0}%",
                                (summary.farmable_progress * 100.0).clamp(0.0, 100.0)
                            );
                            let total_pct = format!(
                                "{:.0}%",
                                (summary.total_progress * 100.0).clamp(0.0, 100.0)
                            );
                            (
                                summary.farmable_progress,
                                summary.total_progress,
                                format!(
                                    "Farmable Now: {farmable_pct} ({}/{} groups)",
                                    summary.farmable_done_groups, summary.farmable_total_groups
                                ),
                                format!("Overall Total: {total_pct}"),
                                theme::STATUS_CRAFT,
                            )
                        };

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(farmable_label)
                                .size(12.5)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        if !plan.is_built && summary.hidden_group_count > 0 {
                            theme::draw_pill_badge(
                                ui,
                                &format!("{} Hidden TBD", summary.hidden_group_count),
                                theme::STATUS_WARN,
                            );
                        }
                    });
                    ui.add_space(2.0);
                    theme::draw_progress_bar(
                        ui,
                        farmable_prog,
                        if farmable_prog >= 1.0 - f32::EPSILON {
                            theme::STATUS_DONE
                        } else {
                            theme::ACCENT_GOLD
                        },
                        8.0,
                    );

                    ui.add_space(12.0);

                    ui.label(
                        egui::RichText::new(total_label)
                            .size(11.5)
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.add_space(2.0);
                    theme::draw_progress_bar(ui, total_prog, total_color, 6.0);
                });
            });

            if framing_open {
                ui.add_space(10.0);
                let (sep_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .rect_filled(sep_rect, CornerRadius::ZERO, theme::HAIRLINE_LIGHT);
                ui.add_space(8.0);
                draw_framing_controls(ui, plan, dirty);
            }
        });

    let measured_h = frame_resp.response.rect.height();
    if (measured_h - cached_h).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(hero_h_id, measured_h));
        ui.ctx().request_repaint();
    }

    delete_confirmed
}

fn draw_framed_portrait_slot(
    ui: &mut egui::Ui,
    plan: &CharacterPlan,
    portrait_tex: Option<(egui::TextureId, egui::Vec2)>,
    framing: ArtworkFraming,
    drop_highlighted: bool,
) -> crate::ui::images::ImageSlotOutcome {
    let size = egui::vec2(164.0, 212.0);
    let radius = CornerRadius::same(12);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let is_hovered = response.hovered() || ui.rect_contains_pointer(rect);
    let hover_t = ui.ctx().animate_bool_responsive(response.id, is_hovered);

    theme::paint_element_card_backdrop(
        ui.painter(),
        rect,
        radius,
        plan.element,
        plan.is_five_star,
        hover_t,
    );

    if let Some((tex_id, tex_size)) = portrait_tex {
        let tint = if hover_t > 0.01 {
            theme::lerp_color(Color32::from_rgb(245, 247, 250), Color32::WHITE, hover_t)
        } else {
            Color32::WHITE
        };
        cards::paint_character_artwork_framed(ui, rect, radius, tex_id, tex_size, framing, tint);
    } else {
        let monogram: String = plan
            .name
            .trim()
            .chars()
            .filter(|c| !c.is_whitespace())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect();
        let display_mono = if monogram.is_empty() { "?" } else { &monogram };
        ui.painter().text(
            rect.center() - egui::vec2(0.0, 12.0),
            egui::Align2::CENTER_CENTER,
            display_mono,
            egui::FontId::proportional(36.0),
            theme::element_color(plan.element),
        );
        ui.painter().text(
            rect.center() + egui::vec2(0.0, 24.0),
            egui::Align2::CENTER_CENTER,
            "+ photo",
            egui::FontId::proportional(11.5),
            theme::TEXT_SECONDARY,
        );
    }

    let palette = theme::element_palette(plan.element);
    let (border_w, border_col) = if drop_highlighted || is_hovered {
        (2.0, theme::ACCENT_GOLD)
    } else {
        (1.3, theme::with_alpha(palette.glow, 145))
    };
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(border_w, border_col),
        StrokeKind::Inside,
    );

    let mut action = ImageSlotAction::None;
    if response.clicked()
        && let Some(path) = pick_image_file()
    {
        action = ImageSlotAction::Picked(path);
    } else if response.secondary_clicked() && plan.portrait_file.is_some() {
        action = ImageSlotAction::Cleared;
    }

    let tooltip = if plan.portrait_file.is_some() && plan.catalog_poster_key.is_some() {
        "Left-click to replace custom photo\nRight-click to revert to default artwork\nOr drag & drop an image file"
    } else if plan.catalog_poster_key.is_some() {
        "Left-click to set a custom photo override\nOr drag & drop an image file"
    } else {
        "Left-click to choose photo\nRight-click to clear\nOr drag & drop an image file"
    };
    response.on_hover_text(tooltip);

    crate::ui::images::ImageSlotOutcome { action, is_hovered }
}

fn draw_framing_controls(ui: &mut egui::Ui, plan: &mut CharacterPlan, dirty: &mut bool) {
    let mut framing = plan.effective_framing(embedded_catalog());
    let mut changed = false;

    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new("Framing:")
                .size(11.5)
                .strong()
                .color(theme::TEXT_SECONDARY),
        );

        ui.label(
            egui::RichText::new("Zoom")
                .size(11.5)
                .color(theme::TEXT_MUTED),
        );
        if ui
            .add(
                egui::Slider::new(
                    &mut framing.scale,
                    ArtworkFraming::MIN_SCALE..=ArtworkFraming::MAX_SCALE,
                )
                .custom_formatter(|v, _| format!("{v:.2}×")),
            )
            .changed()
        {
            changed = true;
        }

        ui.label(egui::RichText::new("X").size(11.5).color(theme::TEXT_MUTED));
        if ui
            .add(
                egui::Slider::new(
                    &mut framing.offset_x,
                    ArtworkFraming::MIN_OFFSET..=ArtworkFraming::MAX_OFFSET,
                )
                .custom_formatter(|v, _| format!("{:+.0}%", v * 100.0)),
            )
            .changed()
        {
            changed = true;
        }

        ui.label(egui::RichText::new("Y").size(11.5).color(theme::TEXT_MUTED));
        if ui
            .add(
                egui::Slider::new(
                    &mut framing.offset_y,
                    ArtworkFraming::MIN_OFFSET..=ArtworkFraming::MAX_OFFSET,
                )
                .custom_formatter(|v, _| format!("{:+.0}%", v * 100.0)),
            )
            .changed()
        {
            changed = true;
        }

        if ui
            .add_enabled(plan.art_framing.is_some(), theme::subtle_button("Reset"))
            .on_hover_text("Restore automatic character framing")
            .clicked()
        {
            plan.art_framing = None;
            *dirty = true;
        }
    });

    if changed {
        plan.art_framing = Some(framing.clamped());
        *dirty = true;
    }
}

fn draw_header_identity_controls(
    ui: &mut egui::Ui,
    plan: &mut CharacterPlan,
    char_id: u64,
    name_width: f32,
    dirty: &mut bool,
) {
    let is_catalog = plan.catalog_id.is_some();
    let elem_color = theme::element_color(plan.element);
    let (star_label, star_color) = if plan.is_five_star {
        ("5★", theme::rarity_color(StarRarity::Five))
    } else {
        ("4★", theme::rarity_color(StarRarity::Four))
    };

    if is_catalog {
        ui.label(
            egui::RichText::new(&plan.name)
                .size(22.0)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        theme::draw_pill_badge(ui, plan.element.label(), elem_color);
        theme::draw_pill_badge(ui, star_label, star_color);
    } else {
        let name_edit = egui::TextEdit::singleline(&mut plan.name)
            .desired_width(name_width)
            .font(egui::FontId::proportional(22.0));
        if ui.add(name_edit).changed() {
            *dirty = true;
        }

        egui::ComboBox::from_id_salt(("element_combo", char_id))
            .selected_text(egui::RichText::new(plan.element.label()).color(elem_color))
            .show_ui(ui, |ui| {
                for elem in Element::ALL {
                    let resp = ui.selectable_value(
                        &mut plan.element,
                        elem,
                        egui::RichText::new(elem.label()).color(theme::element_color(elem)),
                    );
                    if resp.changed() {
                        *dirty = true;
                    }
                }
            });

        if ui
            .add(
                egui::Button::new(egui::RichText::new(star_label).strong().color(star_color))
                    .stroke(Stroke::new(1.0, star_color)),
            )
            .clicked()
        {
            plan.is_five_star = !plan.is_five_star;
            *dirty = true;
        }
    }

    if plan.weapon_type != WeaponType::Unknown {
        theme::draw_pill_badge(ui, plan.weapon_type.label(), theme::TEXT_SECONDARY);
    }

    if plan.is_built {
        let built_color = theme::lerp_color(theme::STATUS_DONE, theme::ACCENT_GOLD, 0.35);
        theme::draw_pill_badge(ui, "Built", built_color);
    }
}

fn draw_built_toggle_button(ui: &mut egui::Ui, plan: &mut CharacterPlan, dirty: &mut bool) {
    if plan.is_built {
        let built_color = theme::lerp_color(theme::STATUS_DONE, theme::ACCENT_GOLD, 0.35);
        let btn = egui::Button::new(egui::RichText::new("Built ✓").strong().color(built_color))
            .fill(theme::with_alpha(built_color, 34))
            .stroke(Stroke::new(1.0, theme::with_alpha(built_color, 150)))
            .corner_radius(CornerRadius::same(6));
        if ui
            .add(btn)
            .on_hover_text("Click to mark as In Progress (all progress is preserved)")
            .clicked()
        {
            plan.is_built = false;
            *dirty = true;
        }
    } else if ui
        .add(theme::subtle_button("Mark as Built"))
        .on_hover_text(
            "Mark character as Built to exclude from Active KPIs & Inventory (all data is kept)",
        )
        .clicked()
    {
        plan.is_built = true;
        *dirty = true;
    }
}

fn draw_delete_controls(
    ui: &mut egui::Ui,
    char_id: u64,
    view_state: &mut DetailViewState,
    delete_confirmed: &mut bool,
) {
    if view_state.delete_confirm_id == Some(char_id) {
        if ui.button("Cancel").clicked() {
            view_state.delete_confirm_id = None;
        }
        if ui
            .add(
                egui::Button::new(
                    egui::RichText::new("Confirm")
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(theme::STATUS_DANGER),
            )
            .clicked()
        {
            *delete_confirmed = true;
        }
    } else if ui
        .button(egui::RichText::new("Remove").color(theme::STATUS_DANGER))
        .clicked()
    {
        view_state.delete_confirm_id = Some(char_id);
    }
}

fn draw_targets_strip(ui: &mut egui::Ui, plan: &mut CharacterPlan, dirty: &mut bool) {
    let char_id = plan.id;
    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Level")
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_SECONDARY),
                );
                egui::ComboBox::from_id_salt(("lv_curr", char_id))
                    .width(96.0)
                    .selected_text(plan.targets.level_current.label())
                    .show_ui(ui, |ui| {
                        for stage in AscensionStage::ALL {
                            if ui
                                .selectable_value(
                                    &mut plan.targets.level_current,
                                    stage,
                                    stage.label(),
                                )
                                .changed()
                            {
                                if plan.targets.level_target < plan.targets.level_current {
                                    plan.targets.level_target = plan.targets.level_current;
                                }
                                *dirty = true;
                            }
                        }
                    });
                ui.label("->");
                egui::ComboBox::from_id_salt(("lv_targ", char_id))
                    .width(96.0)
                    .selected_text(plan.targets.level_target.label())
                    .show_ui(ui, |ui| {
                        for stage in AscensionStage::ALL {
                            if ui
                                .selectable_value(
                                    &mut plan.targets.level_target,
                                    stage,
                                    stage.label(),
                                )
                                .changed()
                            {
                                if plan.targets.level_target < plan.targets.level_current {
                                    plan.targets.level_current = plan.targets.level_target;
                                }
                                *dirty = true;
                            }
                        }
                    });

                ui.separator();

                draw_talent_picker(ui, char_id, "Normal", &mut plan.targets.normal, dirty);
                draw_talent_picker(ui, char_id, "Skill", &mut plan.targets.skill, dirty);
                draw_talent_picker(ui, char_id, "Burst", &mut plan.targets.burst, dirty);
            });

            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Presets:")
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                );
                if ui.small_button("Lv 80+").clicked() {
                    plan.targets.level_target = AscensionStage::Lv80Asc;
                    if plan.targets.level_current > plan.targets.level_target {
                        plan.targets.level_current = plan.targets.level_target;
                    }
                    *dirty = true;
                }
                if ui.small_button("Lv 90").clicked() {
                    plan.targets.level_target = AscensionStage::Lv90;
                    *dirty = true;
                }
                if ui.small_button("1/9/9").clicked() {
                    plan.targets.normal = TalentTarget::new(1, 1);
                    plan.targets.skill.set_target(9);
                    plan.targets.burst.set_target(9);
                    *dirty = true;
                }
                if ui.small_button("8/8/8").clicked() {
                    set_all_talent_targets(&mut plan.targets, 8);
                    *dirty = true;
                }
                if ui.small_button("9/9/9").clicked() {
                    set_all_talent_targets(&mut plan.targets, 9);
                    *dirty = true;
                }
                if ui.small_button("10/10/10").clicked() {
                    set_all_talent_targets(&mut plan.targets, 10);
                    *dirty = true;
                }
            });
        });
}

fn set_all_talent_targets(targets: &mut crate::domain::model::CharacterTargets, level: u8) {
    targets.normal.set_target(level);
    targets.skill.set_target(level);
    targets.burst.set_target(level);
}

fn draw_talent_picker(
    ui: &mut egui::Ui,
    char_id: u64,
    label: &str,
    talent: &mut TalentTarget,
    dirty: &mut bool,
) {
    ui.label(
        egui::RichText::new(label)
            .size(12.0)
            .color(theme::TEXT_SECONDARY),
    );
    let mut curr = talent.current;
    egui::ComboBox::from_id_salt(("tal_c", char_id, label))
        .width(42.0)
        .selected_text(format!("{curr}"))
        .show_ui(ui, |ui| {
            for lvl in 1_u8..=10 {
                if ui
                    .selectable_value(&mut curr, lvl, format!("{lvl}"))
                    .changed()
                {
                    talent.set_current(curr);
                    *dirty = true;
                }
            }
        });
    ui.label("->");
    let mut targ = talent.target;
    egui::ComboBox::from_id_salt(("tal_t", char_id, label))
        .width(42.0)
        .selected_text(format!("{targ}"))
        .show_ui(ui, |ui| {
            for lvl in talent.current..=10 {
                if ui
                    .selectable_value(&mut targ, lvl, format!("{lvl}"))
                    .changed()
                {
                    talent.set_target(targ);
                    *dirty = true;
                }
            }
        });
}

fn draw_filter_bar(ui: &mut egui::Ui, filter: &mut MaterialFilter, scale: f32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0 * scale, 6.0 * scale);
        for mode in MaterialFilter::ALL {
            let active = *filter == mode;
            let fill = if active {
                theme::GLASS_CARD_HOVER
            } else {
                theme::with_alpha(theme::GLASS_CARD, 140)
            };
            let stroke = if active {
                Stroke::new(1.0, theme::HAIRLINE_GOLD)
            } else {
                Stroke::new(1.0, theme::HAIRLINE_LIGHT)
            };
            let text = egui::RichText::new(mode.label())
                .size(12.0 * scale)
                .strong()
                .color(if active {
                    theme::ACCENT_GOLD
                } else {
                    theme::TEXT_SECONDARY
                });
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "scaled corner radius is positive and bounded well below u8::MAX"
            )]
            let radius = (12.0 * scale).round().clamp(6.0, 24.0) as u8;
            let btn = egui::Button::new(text)
                .fill(fill)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(radius))
                .min_size(egui::vec2(0.0, 24.0 * scale));
            if ui.add(btn).clicked() {
                *filter = mode;
            }
        }
    });
}

struct GroupCardParams<'a> {
    char_id: u64,
    id_prefix: (&'static str, &'a str, usize),
    element: Element,
    group_idx: usize,
    group: &'a mut MaterialGroup,
    needed: &'a [u32],
    eval: &'a crate::domain::crafting::GroupEvaluation,
    allow_drop: bool,
    ui_scale: f32,
}

#[expect(
    clippy::too_many_arguments,
    reason = "Coordinates group card rendering, image cache, storage, copy action, and drag-drop state"
)]
fn draw_group_card(
    ui: &mut egui::Ui,
    params: GroupCardParams<'_>,
    images: &mut ImageCache,
    storage: &AppStorage,
    hovered_drop_target: &mut Option<DropTarget>,
    active_drop_target: Option<DropTarget>,
    dirty: &mut bool,
    last_error: &mut Option<String>,
    pending_image_removals: &mut Vec<String>,
) -> Option<String> {
    let GroupCardParams {
        char_id,
        id_prefix,
        element,
        group_idx,
        group,
        needed,
        eval,
        allow_drop,
        ui_scale,
    } = params;

    let s = if ui_scale.is_nan() {
        1.0
    } else {
        ui_scale.clamp(1.0, 1.75)
    };
    let icon_size = (38.0 * s).round();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "card inner margin is clamped cleanly within i8 range"
    )]
    let card_margin = (12.0 * s).round().clamp(10.0, 24.0) as i8;

    let mut copied_name = None;

    let card_fill = if !group.hidden && eval.is_complete {
        theme::GLASS_CARD_HOVER
    } else {
        theme::GLASS_CARD
    };
    let card_stroke = if !group.hidden && eval.is_complete {
        Stroke::new(1.0, theme::with_alpha(theme::STATUS_DONE, 90))
    } else {
        Stroke::new(1.0, theme::HAIRLINE_LIGHT)
    };

    egui::Frame::new()
        .fill(card_fill)
        .stroke(card_stroke)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(card_margin))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0 * s;
                if let Some(fixed_name) = group.id.fixed_display_name(element) {
                    ui.label(
                        egui::RichText::new(fixed_name)
                            .size(14.0 * s)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    if group.id == MaterialGroupId::ElementalGems && element == Element::Unknown {
                        ui.label(
                            egui::RichText::new("(select element above)")
                                .size(12.0 * s)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                } else {
                    let name_edit = egui::TextEdit::singleline(&mut group.custom_name)
                        .desired_width(220.0 * s)
                        .font(egui::FontId::proportional(14.0 * s));
                    if ui.add(name_edit).changed() {
                        *dirty = true;
                    }
                }

                let (status_text, status_color) = if group.hidden {
                    ("Hidden / TBD".to_owned(), theme::STATUS_WARN)
                } else if eval.is_complete && eval.uses_crafting {
                    ("Ready via Craft".to_owned(), theme::STATUS_CRAFT)
                } else if eval.is_complete {
                    ("Done".to_owned(), theme::STATUS_DONE)
                } else {
                    (
                        format!("{:.0}%", (eval.progress * 100.0).clamp(0.0, 100.0)),
                        theme::ACCENT_GOLD,
                    )
                };
                theme::draw_pill_badge_scaled(ui, &status_text, status_color, s);

                let show_hide_toggle = group.hidden
                    || !group.id.is_fixed()
                    || (group.id == MaterialGroupId::ElementalGems && element == Element::Unknown);
                if show_hide_toggle && allow_drop {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let toggle_label = if group.hidden { "Unhide" } else { "Hide (TBD)" };
                        let btn = egui::Button::new(
                            egui::RichText::new(toggle_label)
                                .size(12.0 * s)
                                .color(theme::TEXT_SECONDARY),
                        )
                        .fill(theme::GLASS_INPUT)
                        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                        .corner_radius(CornerRadius::same(6))
                        .min_size(egui::vec2(0.0, 24.0 * s));
                        if ui.add(btn).clicked() {
                            group.hidden = !group.hidden;
                            *dirty = true;
                        }
                    });
                }
            });

            ui.add_space(6.0 * s);

            if group.hidden {
                draw_hidden_group_body(ui, group, needed, dirty, s);
                return;
            }

            let wrap_threshold = 560.0 + 180.0 * s;
            let mat_col_w = (MATERIAL_COL_WIDTH * s).min((ui.available_width() * 0.30).max(170.0));
            if ui.available_width() >= wrap_threshold {
                ui.horizontal(|ui| {
                    ui.add_space(icon_size + 8.0 * s);
                    ui.allocate_ui_with_layout(
                        egui::vec2(mat_col_w, 16.0 * s),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(mat_col_w);
                            ui.label(
                                egui::RichText::new("Material")
                                    .size(11.0 * s)
                                    .color(theme::TEXT_MUTED),
                            );
                        },
                    );
                    ui.label(
                        egui::RichText::new("Owned")
                            .size(11.0 * s)
                            .color(theme::TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("Remaining / Status")
                                .size(11.0 * s)
                                .color(theme::TEXT_MUTED),
                        );
                        ui.add_space(16.0 * s);
                        ui.label(
                            egui::RichText::new("Owned / Required")
                                .size(11.0 * s)
                                .color(theme::TEXT_MUTED),
                        );
                    });
                });
                ui.add_space(3.0 * s);
            }

            let group_id = group.id;
            for (slot_idx, slot) in group.slots.iter_mut().enumerate() {
                let need = needed.get(slot_idx).copied().unwrap_or(0);
                let tier_status = eval.tiers.get(slot_idx).copied();
                let drop_target = DropTarget::MaterialSlot {
                    char_id,
                    group_idx,
                    slot_idx,
                };

                if let Some(copied) = draw_tier_row(
                    ui,
                    TierRowParams {
                        id_prefix,
                        group_id,
                        element,
                        slot_idx,
                        slot,
                        need,
                        tier_status,
                        drop_target,
                        allow_drop,
                        ui_scale: s,
                        mat_col_w,
                        wrap_threshold,
                    },
                    images,
                    storage,
                    hovered_drop_target,
                    active_drop_target,
                    dirty,
                    last_error,
                    pending_image_removals,
                ) {
                    copied_name = Some(copied);
                }
            }
        });

    copied_name
}

fn draw_hidden_group_body(
    ui: &mut egui::Ui,
    group: &mut MaterialGroup,
    needed: &[u32],
    dirty: &mut bool,
    scale: f32,
) {
    let parts: Vec<String> = group
        .slots
        .iter()
        .zip(needed.iter().copied())
        .filter(|(_, need)| *need > 0)
        .map(|(slot, need)| format!("{} {}", format_number(need), slot.label))
        .collect();
    let summary_text = format!("Standard need: {}", parts.join(" • "));

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(summary_text)
                .size(12.0 * scale)
                .color(theme::TEXT_MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn = egui::Button::new(
                egui::RichText::new("Unhide & Track")
                    .size(12.0 * scale)
                    .color(theme::TEXT_PRIMARY),
            )
            .fill(theme::GLASS_INPUT)
            .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
            .corner_radius(CornerRadius::same(6))
            .min_size(egui::vec2(0.0, 24.0 * scale));
            if ui.add(btn).clicked() {
                group.hidden = false;
                *dirty = true;
            }
        });
    });
}

struct TierRowParams<'a> {
    id_prefix: (&'static str, &'a str, usize),
    group_id: MaterialGroupId,
    element: Element,
    slot_idx: usize,
    slot: &'a mut crate::domain::model::MaterialSlot,
    need: u32,
    tier_status: Option<TierStatus>,
    drop_target: DropTarget,
    allow_drop: bool,
    ui_scale: f32,
    mat_col_w: f32,
    wrap_threshold: f32,
}

struct SlotImageCtx<'a> {
    images: &'a mut ImageCache,
    storage: &'a AppStorage,
    hovered_drop_target: &'a mut Option<DropTarget>,
    active_drop_target: Option<DropTarget>,
    dirty: &'a mut bool,
    last_error: &'a mut Option<String>,
    pending_image_removals: &'a mut Vec<String>,
}

#[expect(
    clippy::too_many_arguments,
    reason = "Tier row coordinates icon drop target, copyable label, quantity input, steppers, and craft readout"
)]
fn draw_tier_row(
    ui: &mut egui::Ui,
    params: TierRowParams<'_>,
    images: &mut ImageCache,
    storage: &AppStorage,
    hovered_drop_target: &mut Option<DropTarget>,
    active_drop_target: Option<DropTarget>,
    dirty: &mut bool,
    last_error: &mut Option<String>,
    pending_image_removals: &mut Vec<String>,
) -> Option<String> {
    let TierRowParams {
        id_prefix,
        group_id,
        element,
        slot_idx,
        slot,
        need,
        tier_status,
        drop_target,
        allow_drop,
        ui_scale: s,
        mat_col_w,
        wrap_threshold,
    } = params;

    let icon_size = (38.0 * s).round();

    let mut media = SlotImageCtx {
        images,
        storage,
        hovered_drop_target,
        active_drop_target,
        dirty,
        last_error,
        pending_image_removals,
    };

    let mut copied_name = None;
    if ui.available_width() < wrap_threshold {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0 * s;
            copied_name = draw_tier_icon_and_label(
                ui,
                id_prefix,
                group_id,
                element,
                slot_idx,
                slot,
                drop_target,
                allow_drop,
                s,
                mat_col_w,
                &mut media,
            );
            draw_tier_readout(ui, slot.owned, need, tier_status, s);
        });
        ui.horizontal(|ui| {
            ui.add_space(icon_size + 8.0 * s);
            draw_tier_controls(ui, group_id, &mut slot.owned, need, media.dirty, s);
        });
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0 * s;
            copied_name = draw_tier_icon_and_label(
                ui,
                id_prefix,
                group_id,
                element,
                slot_idx,
                slot,
                drop_target,
                allow_drop,
                s,
                mat_col_w,
                &mut media,
            );
            draw_tier_controls(ui, group_id, &mut slot.owned, need, media.dirty, s);
            draw_tier_readout(ui, slot.owned, need, tier_status, s);
        });
    }
    ui.add_space(4.0 * s);
    copied_name
}

#[expect(
    clippy::too_many_arguments,
    reason = "Coordinates material icon slot, optional drag-drop override, and copyable label"
)]
fn draw_tier_icon_and_label(
    ui: &mut egui::Ui,
    id_prefix: (&'static str, &str, usize),
    group_id: MaterialGroupId,
    element: Element,
    slot_idx: usize,
    slot: &mut crate::domain::model::MaterialSlot,
    drop_target: DropTarget,
    allow_drop: bool,
    scale: f32,
    mat_col_w: f32,
    media: &mut SlotImageCtx<'_>,
) -> Option<String> {
    let icon_size = (38.0 * scale).round();
    let fallback = rarity_fallback_label(slot.rarity);
    let is_fixed = group_id.is_fixed();
    let interactive = !is_fixed && allow_drop;
    let builtin_icon = BuiltinIcon::for_fixed_slot(group_id, element, slot_idx);
    let outcome = draw_material_icon_button(
        ui,
        media.images,
        media.storage,
        &MaterialIconDisplay {
            rarity: slot.rarity,
            fallback_label: fallback,
            builtin_icon,
            filename: if is_fixed {
                None
            } else {
                slot.image_file.as_deref()
            },
            catalog_key: if is_fixed {
                None
            } else {
                slot.catalog_icon_key.as_deref()
            },
            size: icon_size,
            interactive,
            drop_highlighted: interactive && media.active_drop_target == Some(drop_target),
            fixed_tooltip: if is_fixed {
                Some("Fixed Genshin icon")
            } else {
                None
            },
        },
    );
    if interactive {
        if outcome.is_hovered {
            *media.hovered_drop_target = Some(drop_target);
        }
        apply_image_action(
            &mut slot.image_file,
            outcome.action,
            false,
            media.storage,
            media.dirty,
            media.last_error,
            media.pending_image_removals,
        );
    }

    let copy_name = canonical_material_copy_name(group_id, element, &slot.label);
    let mut copied = None;
    ui.allocate_ui_with_layout(
        egui::vec2(mat_col_w, 24.0 * scale),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(mat_col_w);
            copied = theme::draw_copyable_material_name_scaled(
                ui,
                ("mat_copy", id_prefix, slot_idx),
                &slot.label,
                &copy_name,
                Some((mat_col_w - 4.0).max(80.0)),
                scale,
            );
        },
    );
    copied
}

fn canonical_material_copy_name(
    group_id: MaterialGroupId,
    element: Element,
    label: &str,
) -> String {
    match group_id {
        MaterialGroupId::ElementalGems => {
            if element == Element::Unknown {
                label.to_owned()
            } else {
                format!("{} {label}", element.gem_family_name())
            }
        }
        MaterialGroupId::HerosWit => "Hero's Wit".to_owned(),
        MaterialGroupId::CrownOfInsight => "Crown of Insight".to_owned(),
        MaterialGroupId::Mora => "Mora".to_owned(),
        MaterialGroupId::MysticEnhancementOre => "Mystic Enhancement Ore".to_owned(),
        _ => label.to_owned(),
    }
}

fn draw_tier_controls(
    ui: &mut egui::Ui,
    group_id: MaterialGroupId,
    owned: &mut u32,
    need: u32,
    dirty: &mut bool,
    scale: f32,
) {
    let speed = if group_id == MaterialGroupId::Mora {
        1_000.0
    } else {
        1.0
    };
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::proportional(13.0 * scale),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::proportional(12.5 * scale),
        );
        style.spacing.interact_size = egui::vec2(52.0 * scale, 26.0 * scale);
        style.spacing.item_spacing.x = 6.0 * scale;

        if ui
            .add(
                egui::DragValue::new(owned)
                    .range(0..=99_999_999)
                    .speed(speed),
            )
            .changed()
        {
            *dirty = true;
        }

        draw_steppers(ui, group_id, owned, dirty, scale);

        let done_btn = egui::Button::new(
            egui::RichText::new("✓")
                .size(12.5 * scale)
                .strong()
                .color(theme::STATUS_DONE),
        )
        .fill(theme::with_alpha(theme::STATUS_DONE, 26))
        .stroke(Stroke::new(1.0, theme::with_alpha(theme::STATUS_DONE, 120)))
        .corner_radius(CornerRadius::same(6))
        .min_size(egui::vec2(30.0 * scale, 26.0 * scale));
        if ui
            .add(done_btn)
            .on_hover_text("Set owned to exact needed")
            .clicked()
        {
            *owned = need;
            *dirty = true;
        }
    });
}

fn draw_tier_readout(
    ui: &mut egui::Ui,
    owned: u32,
    need: u32,
    tier_status: Option<TierStatus>,
    scale: f32,
) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if let Some(status) = tier_status {
            let (craft_text, craft_color) = if status.is_satisfied {
                if status.crafted_from_below > 0 {
                    (
                        format!("+{} crafted", format_number(status.crafted_from_below)),
                        theme::STATUS_CRAFT,
                    )
                } else {
                    ("OK".to_owned(), theme::STATUS_DONE)
                }
            } else if status.crafted_from_below > 0 {
                (
                    format!(
                        "+{} craft, {} rem",
                        format_number(status.crafted_from_below),
                        format_number(status.shortfall)
                    ),
                    theme::STATUS_WARN,
                )
            } else {
                (
                    format!("{} rem", format_number(status.shortfall)),
                    theme::TEXT_MUTED,
                )
            };

            ui.label(
                egui::RichText::new(craft_text)
                    .size(11.5 * scale)
                    .color(craft_color),
            );
            ui.add_space(10.0 * scale);
        }

        let count_color = if tier_status.is_some_and(|t| t.is_satisfied) {
            theme::STATUS_DONE
        } else {
            theme::TEXT_PRIMARY
        };
        ui.label(
            egui::RichText::new(format!(
                "{} / {}",
                format_number(owned),
                format_number(need)
            ))
            .size(12.5 * scale)
            .strong()
            .color(count_color),
        );
    });
}

fn draw_steppers(
    ui: &mut egui::Ui,
    group_id: MaterialGroupId,
    owned: &mut u32,
    dirty: &mut bool,
    scale: f32,
) {
    let steps: &[(&str, i32)] = match group_id {
        MaterialGroupId::Mora => &[
            ("-50k", -50_000),
            ("+50k", 50_000),
            ("+100k", 100_000),
            ("+500k", 500_000),
        ],
        MaterialGroupId::HerosWit => &[("-1", -1), ("+1", 1), ("+10", 10), ("+50", 50)],
        MaterialGroupId::MysticEnhancementOre => {
            &[("-10", -10), ("+10", 10), ("+50", 50), ("+100", 100)]
        }
        _ => &[("-1", -1), ("+1", 1), ("+5", 5)],
    };

    for &(label, delta) in steps {
        let btn = egui::Button::new(
            egui::RichText::new(label)
                .size(12.5 * scale)
                .strong()
                .color(theme::TEXT_PRIMARY),
        )
        .fill(theme::GLASS_INPUT)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(6))
        .min_size(egui::vec2(30.0 * scale, 26.0 * scale));
        if ui.add(btn).clicked() {
            if delta < 0 {
                *owned = owned.saturating_sub(delta.unsigned_abs());
            } else {
                *owned = owned.saturating_add(delta.unsigned_abs());
            }
            *dirty = true;
        }
    }
}

const fn rarity_fallback_label(rarity: StarRarity) -> &'static str {
    match rarity {
        StarRarity::One => "1★",
        StarRarity::Two => "2★",
        StarRarity::Three => "3★",
        StarRarity::Four => "4★",
        StarRarity::Five => "5★",
    }
}

fn apply_image_action(
    slot_file: &mut Option<String>,
    action: ImageSlotAction,
    is_portrait: bool,
    storage: &AppStorage,
    dirty: &mut bool,
    last_error: &mut Option<String>,
    pending_image_removals: &mut Vec<String>,
) {
    match action {
        ImageSlotAction::None => {}
        ImageSlotAction::Picked(path) => {
            let result = if is_portrait {
                storage.import_portrait_image(&path)
            } else {
                storage.import_image(&path)
            };
            match result {
                Ok(new_filename) => {
                    if let Some(old) = slot_file.replace(new_filename) {
                        pending_image_removals.push(old);
                    }
                    *dirty = true;
                    *last_error = None;
                }
                Err(err) => {
                    *last_error = Some(err.to_string());
                }
            }
        }
        ImageSlotAction::Cleared => {
            if let Some(old) = slot_file.take() {
                pending_image_removals.push(old);
                *dirty = true;
            }
        }
    }
}

fn delete_character_with_assets(
    state: &mut TrackerState,
    char_id: u64,
    images: &mut ImageCache,
    storage: &AppStorage,
    view_state: &mut DetailViewState,
    dirty: &mut bool,
) {
    if let Some(removed) = state.remove_character(char_id) {
        if let Some(portrait) = removed.portrait_file {
            images.evict(&portrait);
            if !state.is_image_referenced(&portrait) {
                storage.delete_image_if_exists(&portrait);
            }
        }
        for group in removed.groups {
            for slot in group.slots {
                if let Some(img) = slot.image_file {
                    images.evict(&img);
                    if !state.is_image_referenced(&img) {
                        storage.delete_image_if_exists(&img);
                    }
                }
            }
        }
        *dirty = true;
    }
    view_state.delete_confirm_id = None;
}
