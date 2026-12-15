//! Main character detail view: header, level/talent targets, filters, and checklist.

use egui::{Color32, CornerRadius, Stroke};

use crate::domain::crafting::TierStatus;
use crate::domain::genshin_tables::AscensionStage;
use crate::domain::model::{
    CharacterPlan, Element, MaterialGroup, MaterialGroupId, StarRarity, TalentTarget, TrackerState,
    format_number,
};
use crate::storage::AppStorage;
use crate::ui::builtin_icons::BuiltinIcon;
use crate::ui::images::{
    AvatarDisplay, DropTarget, ImageCache, ImageSlotAction, MaterialIconDisplay,
    draw_avatar_or_placeholder, draw_material_icon_button,
};
use crate::ui::theme;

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
#[derive(Debug, Default)]
pub struct DetailViewState {
    pub filter: MaterialFilter,
    pub delete_confirm_id: Option<u64>,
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

/// Renders the central detail panel and returns `true` if "+ Add Character" was clicked.
pub fn draw_detail_panel(ui: &mut egui::Ui, ctx: &mut DetailContext<'_>) -> bool {
    let mut open_add_modal = false;

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BG_BASE)
                .inner_margin(egui::Margin::same(18)),
        )
        .show(ui, |ui| {
            if ctx.state.characters.is_empty() {
                open_add_modal = draw_empty_state(ui);
                return;
            }

            let Some(selected_id) = ctx.state.selected_id else {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        egui::RichText::new("Select a character from the sidebar.")
                            .size(15.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                });
                return;
            };

            let Some(plan_idx) = ctx
                .state
                .characters
                .iter()
                .position(|c| c.id == selected_id)
            else {
                return;
            };

            let mut delete_confirmed = false;

            egui::ScrollArea::vertical()
                .id_salt(("detail_scroll", selected_id))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let plan = &mut ctx.state.characters[plan_idx];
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
                    );

                    ui.add_space(10.0);
                    draw_targets_strip(ui, plan, ctx.dirty);
                    ui.add_space(10.0);
                    draw_filter_bar(ui, &mut ctx.view_state.filter);
                    ui.add_space(6.0);
                    draw_photo_tip_banner(ui);
                    ui.add_space(16.0);

                    let req = plan.requirements();
                    let char_id = plan.id;
                    let element = plan.element;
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
                        draw_group_card(
                            ui,
                            GroupCardParams {
                                char_id,
                                element,
                                group_idx,
                                group,
                                needed: &needed,
                                eval: &eval,
                            },
                            ctx.images,
                            ctx.storage,
                            ctx.hovered_drop_target,
                            ctx.active_drop_target,
                            ctx.dirty,
                            ctx.last_error,
                        );
                        ui.add_space(16.0);
                    }

                    if !any_shown {
                        egui::Frame::new()
                            .fill(theme::BG_SURFACE)
                            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(8))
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
                });

            if delete_confirmed {
                delete_character_with_assets(
                    ctx.state,
                    selected_id,
                    ctx.images,
                    ctx.storage,
                    ctx.view_state,
                    ctx.dirty,
                );
            }
        });

    open_add_modal
}

fn draw_empty_state(ui: &mut egui::Ui) -> bool {
    let mut clicked = false;
    ui.centered_and_justified(|ui| {
        egui::Frame::new()
            .fill(theme::BG_SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER_STRONG))
            .corner_radius(CornerRadius::same(12))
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
                            "Add a character to calculate exact Genshin Impact ascension, EXP, \
                             talent book, and Mora totals with 3:1 upward crafting.\n\n\
                             Unreleased or leak-era materials can be marked Hidden / TBD so your \
                             farmable pre-farm progress stays accurate.",
                        )
                        .size(13.0)
                        .color(theme::TEXT_SECONDARY),
                    );
                    ui.add_space(16.0);
                    if ui
                        .add_sized([180.0, 34.0], theme::gold_button("+ Add Character"))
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
    reason = "Header band coordinates character identity, portrait drop target, and delete confirmation"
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
) -> bool {
    let mut delete_confirmed = false;
    let char_id = plan.id;
    let portrait_target = DropTarget::CharacterPortrait(char_id);
    let summary = plan.progress_summary();

    egui::Frame::new()
        .fill(theme::BG_SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let outcome = draw_avatar_or_placeholder(
                    ui,
                    images,
                    storage,
                    &AvatarDisplay {
                        name: &plan.name,
                        element: plan.element,
                        filename: plan.portrait_file.as_deref(),
                        size: egui::vec2(114.0, 152.0),
                        interactive: true,
                        drop_highlighted: active_drop_target == Some(portrait_target),
                    },
                );
                if outcome.is_hovered {
                    *hovered_drop_target = Some(portrait_target);
                }
                apply_image_action(
                    &mut plan.portrait_file,
                    outcome.action,
                    true,
                    storage,
                    images,
                    dirty,
                    last_error,
                );

                ui.add_space(12.0);

                ui.vertical(|ui| {
                    let row_width = ui.available_width();
                    let name_width = (row_width * 0.34).clamp(150.0, 230.0);
                    if row_width >= 490.0 {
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
                                },
                            );
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            draw_header_identity_controls(ui, plan, char_id, name_width, dirty);
                            draw_delete_controls(ui, char_id, view_state, &mut delete_confirmed);
                        });
                    }

                    ui.add_space(16.0);

                    let farmable_pct = format!(
                        "{:.0}%",
                        (summary.farmable_progress * 100.0).clamp(0.0, 100.0)
                    );
                    let total_pct =
                        format!("{:.0}%", (summary.total_progress * 100.0).clamp(0.0, 100.0));

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Farmable Now: {farmable_pct} ({}/{} groups)",
                                summary.farmable_done_groups, summary.farmable_total_groups
                            ))
                            .size(12.0)
                            .color(theme::TEXT_SECONDARY),
                        );
                        if summary.hidden_group_count > 0 {
                            theme::draw_pill_badge(
                                ui,
                                &format!("{} Hidden TBD", summary.hidden_group_count),
                                theme::STATUS_WARN,
                            );
                        }
                    });
                    theme::draw_progress_bar(
                        ui,
                        summary.farmable_progress,
                        if summary.farmable_progress >= 1.0 - f32::EPSILON {
                            theme::STATUS_DONE
                        } else {
                            theme::ACCENT_GOLD
                        },
                        7.0,
                    );

                    ui.add_space(8.0);

                    ui.label(
                        egui::RichText::new(format!("Overall Total: {total_pct}"))
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                    );
                    theme::draw_progress_bar(ui, summary.total_progress, theme::STATUS_CRAFT, 5.0);
                });
            });
        });

    delete_confirmed
}

fn draw_header_identity_controls(
    ui: &mut egui::Ui,
    plan: &mut CharacterPlan,
    char_id: u64,
    name_width: f32,
    dirty: &mut bool,
) {
    let name_edit = egui::TextEdit::singleline(&mut plan.name)
        .desired_width(name_width)
        .font(egui::FontId::proportional(17.0));
    if ui.add(name_edit).changed() {
        *dirty = true;
    }

    let elem_color = theme::element_color(plan.element);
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

    let (star_label, star_color) = if plan.is_five_star {
        ("5★", theme::rarity_color(StarRarity::Five))
    } else {
        ("4★", theme::rarity_color(StarRarity::Four))
    };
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
        .button(egui::RichText::new("Delete").color(theme::STATUS_DANGER))
        .clicked()
    {
        view_state.delete_confirm_id = Some(char_id);
    }
}

fn draw_targets_strip(ui: &mut egui::Ui, plan: &mut CharacterPlan, dirty: &mut bool) {
    let char_id = plan.id;
    egui::Frame::new()
        .fill(theme::BG_SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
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

fn draw_filter_bar(ui: &mut egui::Ui, filter: &mut MaterialFilter) {
    ui.horizontal_wrapped(|ui| {
        for mode in MaterialFilter::ALL {
            let active = *filter == mode;
            let text = egui::RichText::new(mode.label())
                .size(12.0)
                .color(if active {
                    theme::ACCENT_GOLD
                } else {
                    theme::TEXT_SECONDARY
                });
            if ui.selectable_label(active, text).clicked() {
                *filter = mode;
            }
        }
    });
}

fn draw_photo_tip_banner(ui: &mut egui::Ui) {
    egui::Frame::new()
        .fill(theme::BG_SURFACE)
        .stroke(Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(0xD8, 0xB4, 0x6A, 85),
        ))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "Tip: Click any item icon without a picture (or the character portrait) to add your own photo, or drag & drop an image onto it. Right-click an image to clear it.",
                    )
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
        });
}

struct GroupCardParams<'a> {
    char_id: u64,
    element: Element,
    group_idx: usize,
    group: &'a mut MaterialGroup,
    needed: &'a [u32],
    eval: &'a crate::domain::crafting::GroupEvaluation,
}

#[expect(
    clippy::too_many_arguments,
    reason = "Coordinates group card rendering, image cache, storage, and drag-drop state"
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
) {
    let GroupCardParams {
        char_id,
        element,
        group_idx,
        group,
        needed,
        eval,
    } = params;

    egui::Frame::new()
        .fill(theme::BG_SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(fixed_name) = group.id.fixed_display_name(element) {
                    ui.label(
                        egui::RichText::new(fixed_name)
                            .size(14.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    if group.id == MaterialGroupId::ElementalGems && element == Element::Unknown {
                        ui.label(
                            egui::RichText::new("(select element above)")
                                .size(12.0)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                } else {
                    let name_edit = egui::TextEdit::singleline(&mut group.custom_name)
                        .desired_width(220.0)
                        .font(egui::FontId::proportional(14.0));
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
                theme::draw_pill_badge(ui, &status_text, status_color);

                let show_hide_toggle = group.hidden
                    || !group.id.is_fixed()
                    || (group.id == MaterialGroupId::ElementalGems && element == Element::Unknown);
                if show_hide_toggle {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let toggle_label = if group.hidden { "Unhide" } else { "Hide (TBD)" };
                        if ui.small_button(toggle_label).clicked() {
                            group.hidden = !group.hidden;
                            *dirty = true;
                        }
                    });
                }
            });

            ui.add_space(6.0);

            if group.hidden {
                draw_hidden_group_body(ui, group, needed, dirty);
                return;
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

                draw_tier_row(
                    ui,
                    TierRowParams {
                        group_id,
                        element,
                        slot_idx,
                        slot,
                        need,
                        tier_status,
                        drop_target,
                    },
                    images,
                    storage,
                    hovered_drop_target,
                    active_drop_target,
                    dirty,
                    last_error,
                );
            }
        });
}

fn draw_hidden_group_body(
    ui: &mut egui::Ui,
    group: &mut MaterialGroup,
    needed: &[u32],
    dirty: &mut bool,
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
                .size(12.0)
                .color(theme::TEXT_MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Unhide & Track").clicked() {
                group.hidden = false;
                *dirty = true;
            }
        });
    });
}

struct TierRowParams<'a> {
    group_id: MaterialGroupId,
    element: Element,
    slot_idx: usize,
    slot: &'a mut crate::domain::model::MaterialSlot,
    need: u32,
    tier_status: Option<TierStatus>,
    drop_target: DropTarget,
}

struct SlotImageCtx<'a> {
    images: &'a mut ImageCache,
    storage: &'a AppStorage,
    hovered_drop_target: &'a mut Option<DropTarget>,
    active_drop_target: Option<DropTarget>,
    dirty: &'a mut bool,
    last_error: &'a mut Option<String>,
}

#[expect(
    clippy::too_many_arguments,
    reason = "Tier row coordinates icon drop target, quantity input, steppers, and craft readout"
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
) {
    let TierRowParams {
        group_id,
        element,
        slot_idx,
        slot,
        need,
        tier_status,
        drop_target,
    } = params;

    let mut media = SlotImageCtx {
        images,
        storage,
        hovered_drop_target,
        active_drop_target,
        dirty,
        last_error,
    };

    if ui.available_width() < 640.0 {
        ui.horizontal(|ui| {
            draw_tier_icon_and_label(
                ui,
                group_id,
                element,
                slot_idx,
                slot,
                drop_target,
                &mut media,
            );
            draw_tier_readout(ui, slot.owned, need, tier_status);
        });
        ui.horizontal(|ui| {
            ui.add_space(46.0);
            draw_tier_controls(ui, group_id, &mut slot.owned, need, media.dirty);
        });
    } else {
        ui.horizontal(|ui| {
            draw_tier_icon_and_label(
                ui,
                group_id,
                element,
                slot_idx,
                slot,
                drop_target,
                &mut media,
            );
            draw_tier_controls(ui, group_id, &mut slot.owned, need, media.dirty);
            draw_tier_readout(ui, slot.owned, need, tier_status);
        });
    }
    ui.add_space(2.0);
}

fn draw_tier_icon_and_label(
    ui: &mut egui::Ui,
    group_id: MaterialGroupId,
    element: Element,
    slot_idx: usize,
    slot: &mut crate::domain::model::MaterialSlot,
    drop_target: DropTarget,
    media: &mut SlotImageCtx<'_>,
) {
    let fallback = rarity_fallback_label(slot.rarity);
    let is_fixed = group_id.is_fixed();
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
            size: 38.0,
            interactive: !is_fixed,
            drop_highlighted: !is_fixed && media.active_drop_target == Some(drop_target),
            fixed_tooltip: if is_fixed {
                Some("Fixed Genshin icon")
            } else {
                None
            },
        },
    );
    if !is_fixed {
        if outcome.is_hovered {
            *media.hovered_drop_target = Some(drop_target);
        }
        apply_image_action(
            &mut slot.image_file,
            outcome.action,
            false,
            media.storage,
            media.images,
            media.dirty,
            media.last_error,
        );
    }

    ui.allocate_ui_with_layout(
        egui::vec2(130.0, 24.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&slot.label)
                        .size(13.0)
                        .color(theme::TEXT_PRIMARY),
                )
                .truncate(),
            );
        },
    );
}

fn draw_tier_controls(
    ui: &mut egui::Ui,
    group_id: MaterialGroupId,
    owned: &mut u32,
    need: u32,
    dirty: &mut bool,
) {
    let speed = if group_id == MaterialGroupId::Mora {
        1_000.0
    } else {
        1.0
    };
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

    draw_steppers(ui, group_id, owned, dirty);

    if ui
        .small_button("✓")
        .on_hover_text("Set owned to exact needed")
        .clicked()
    {
        *owned = need;
        *dirty = true;
    }
}

fn draw_tier_readout(ui: &mut egui::Ui, owned: u32, need: u32, tier_status: Option<TierStatus>) {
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
                        "+{} craft, -{} short",
                        format_number(status.crafted_from_below),
                        format_number(status.shortfall)
                    ),
                    theme::STATUS_WARN,
                )
            } else {
                (
                    format!("-{} short", format_number(status.shortfall)),
                    theme::TEXT_MUTED,
                )
            };

            ui.label(
                egui::RichText::new(craft_text)
                    .size(11.5)
                    .color(craft_color),
            );
            ui.add_space(10.0);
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
            .size(12.5)
            .strong()
            .color(count_color),
        );
    });
}

fn draw_steppers(ui: &mut egui::Ui, group_id: MaterialGroupId, owned: &mut u32, dirty: &mut bool) {
    let steps: &[(&str, i32)] = match group_id {
        MaterialGroupId::Mora => &[
            ("-50k", -50_000),
            ("+50k", 50_000),
            ("+100k", 100_000),
            ("+500k", 500_000),
        ],
        MaterialGroupId::HerosWit => &[("-1", -1), ("+1", 1), ("+10", 10), ("+50", 50)],
        _ => &[("-1", -1), ("+1", 1), ("+5", 5)],
    };

    for &(label, delta) in steps {
        if ui.small_button(label).clicked() {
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
    images: &mut ImageCache,
    dirty: &mut bool,
    last_error: &mut Option<String>,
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
                        images.evict(&old);
                        storage.delete_image_if_exists(&old);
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
                images.evict(&old);
                storage.delete_image_if_exists(&old);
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
            storage.delete_image_if_exists(&portrait);
        }
        for group in removed.groups {
            for slot in group.slots {
                if let Some(img) = slot.image_file {
                    images.evict(&img);
                    storage.delete_image_if_exists(&img);
                }
            }
        }
        *dirty = true;
    }
    view_state.delete_confirm_id = None;
}
