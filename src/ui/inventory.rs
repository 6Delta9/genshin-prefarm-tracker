//! Account-wide aggregated material inventory across active characters and equipped weapons.

use egui::{Color32, CornerRadius, Stroke};

use crate::domain::model::{
    InventoryAggregateItem, MaterialGroupId, TrackerState, format_number_u64,
};
use crate::storage::AppStorage;
use crate::ui::builtin_icons::BuiltinIcon;
use crate::ui::images::{ImageCache, MaterialIconDisplay, draw_material_icon_button};
use crate::ui::theme;

/// Category filter tabs for the aggregated Inventory view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InventoryCategory {
    #[default]
    All,
    Gems,
    Boss,
    Specialty,
    Common,
    Books,
    Weekly,
    Weapon,
    Universal,
}

impl InventoryCategory {
    const ALL: [Self; 9] = [
        Self::All,
        Self::Gems,
        Self::Boss,
        Self::Specialty,
        Self::Common,
        Self::Books,
        Self::Weekly,
        Self::Weapon,
        Self::Universal,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Gems => "Gems",
            Self::Boss => "Boss",
            Self::Specialty => "Specialty",
            Self::Common => "Common",
            Self::Books => "Books",
            Self::Weekly => "Weekly",
            Self::Weapon => "Weapon",
            Self::Universal => "EXP / Ore / Mora",
        }
    }

    const fn matches(self, group_id: MaterialGroupId) -> bool {
        match self {
            Self::All => true,
            Self::Gems => matches!(group_id, MaterialGroupId::ElementalGems),
            Self::Boss => matches!(group_id, MaterialGroupId::WorldBoss),
            Self::Specialty => matches!(group_id, MaterialGroupId::LocalSpecialty),
            Self::Common => matches!(group_id, MaterialGroupId::CommonDrops),
            Self::Books => matches!(group_id, MaterialGroupId::TalentBooks),
            Self::Weekly => matches!(group_id, MaterialGroupId::WeeklyBoss),
            Self::Weapon => matches!(
                group_id,
                MaterialGroupId::WeaponDomain
                    | MaterialGroupId::WeaponEliteDrops
                    | MaterialGroupId::WeaponCommonDrops
            ),
            Self::Universal => matches!(
                group_id,
                MaterialGroupId::HerosWit
                    | MaterialGroupId::MysticEnhancementOre
                    | MaterialGroupId::CrownOfInsight
                    | MaterialGroupId::Mora
            ),
        }
    }
}

/// Ephemeral filter state for the Inventory screen.
#[derive(Debug, Clone, Default)]
pub struct InventoryState {
    pub search: String,
    pub category: InventoryCategory,
    pub shortfall_only: bool,
}

/// Renders the account-wide aggregated Material Inventory panel.
pub fn draw_inventory_panel(
    ui: &mut egui::Ui,
    state: &TrackerState,
    inv_state: &mut InventoryState,
    images: &mut ImageCache,
    storage: &AppStorage,
) {
    let all_items = state.inventory_summary();
    let ready_count = all_items.iter().filter(|i| i.remaining == 0).count();
    let shortfall_count = all_items.len().saturating_sub(ready_count);
    let total_mora_remaining: u64 = all_items
        .iter()
        .filter(|i| i.group_id == MaterialGroupId::Mora)
        .map(|i| i.remaining)
        .sum();
    let total_ores_remaining: u64 = all_items
        .iter()
        .filter(|i| i.group_id == MaterialGroupId::MysticEnhancementOre)
        .map(|i| i.remaining)
        .sum();

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ui, |ui| {
            // Header card with title, full-width KPI row, and filters.
            egui::Frame::new()
                .fill(theme::GLASS_CARD)
                .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            egui::RichText::new("Inventory")
                                .size(22.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.label(
                            egui::RichText::new(
                                "Active materials needed across in-progress characters & equipped weapons (excludes Built characters)",
                            )
                            .size(12.5)
                            .color(theme::TEXT_SECONDARY),
                        );
                    });

                    ui.add_space(10.0);

                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(28.0, 8.0);
                        draw_mini_kpi(
                            ui,
                            "Materials",
                            &all_items.len().to_string(),
                            theme::TEXT_PRIMARY,
                        );
                        draw_mini_kpi(ui, "Ready", &ready_count.to_string(), theme::STATUS_DONE);
                        draw_mini_kpi(
                            ui,
                            "Shortfall",
                            &shortfall_count.to_string(),
                            if shortfall_count > 0 {
                                theme::STATUS_WARN
                            } else {
                                theme::STATUS_DONE
                            },
                        );
                        draw_mini_kpi(
                            ui,
                            "Mora Left",
                            &format_number_u64(total_mora_remaining),
                            theme::ACCENT_GOLD,
                        );
                        if total_ores_remaining > 0 {
                            draw_mini_kpi(
                                ui,
                                "Weapon Ores",
                                &format_number_u64(total_ores_remaining),
                                theme::STATUS_CRAFT,
                            );
                        }
                    });

                    ui.add_space(12.0);

                    // Search + Shortfall Only toggle.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(12.0, 8.0);
                        let has_search = !inv_state.search.is_empty();
                        let search_w = (ui.available_width() - 180.0).clamp(180.0, 340.0);
                        egui::Frame::new()
                            .fill(theme::GLASS_INPUT)
                            .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let inner_w = if has_search {
                                        (search_w - 42.0).max(90.0)
                                    } else {
                                        (search_w - 20.0).max(90.0)
                                    };
                                    ui.add_sized(
                                        [inner_w, 18.0],
                                        egui::TextEdit::singleline(&mut inv_state.search)
                                            .frame(egui::Frame::NONE)
                                            .hint_text("Search materials, weapons, or characters..."),
                                    );
                                    if has_search
                                        && ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new("×")
                                                        .size(13.0)
                                                        .color(theme::TEXT_SECONDARY),
                                                )
                                                .frame(false),
                                            )
                                            .on_hover_text("Clear search")
                                            .clicked()
                                    {
                                        inv_state.search.clear();
                                    }
                                });
                            });

                        ui.checkbox(&mut inv_state.shortfall_only, "Shortfall Only");
                    });

                    ui.add_space(10.0);

                    // Category filter pills.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                        for cat in InventoryCategory::ALL {
                            let selected = inv_state.category == cat;
                            let btn = egui::Button::new(
                                egui::RichText::new(cat.label())
                                    .size(11.5)
                                    .strong()
                                    .color(if selected {
                                        theme::ACCENT_GOLD
                                    } else {
                                        theme::TEXT_SECONDARY
                                    }),
                            )
                            .fill(if selected {
                                theme::with_alpha(theme::ACCENT_GOLD, 38)
                            } else {
                                theme::GLASS_INPUT
                            })
                            .stroke(Stroke::new(
                                1.0,
                                if selected {
                                    theme::HAIRLINE_GOLD
                                } else {
                                    theme::HAIRLINE_LIGHT
                                },
                            ))
                            .corner_radius(CornerRadius::same(13));
                            if ui.add(btn).clicked() {
                                inv_state.category = cat;
                            }
                        }
                    });
                });

            ui.add_space(14.0);

            if state.active_profile().characters.is_empty() {
                draw_empty_box(
                    ui,
                    "No characters tracked yet.",
                    "Add characters from the Character Library to see your combined farming needs here.",
                );
                return;
            }

            if all_items.is_empty() {
                draw_empty_box(
                    ui,
                    "All tracked characters are marked as Built.",
                    "Unmark a character as Built or add new characters from the Character Library to track active farming materials.",
                );
                return;
            }

            let query = inv_state.search.trim().to_ascii_lowercase();
            let filtered: Vec<&InventoryAggregateItem> = all_items
                .iter()
                .filter(|item| {
                    inv_state.category.matches(item.group_id)
                        && (!inv_state.shortfall_only || item.remaining > 0)
                        && (query.is_empty()
                            || item.name.to_ascii_lowercase().contains(&query)
                            || item.group_label.to_ascii_lowercase().contains(&query)
                            || item
                                .used_by
                                .iter()
                                .any(|u| u.to_ascii_lowercase().contains(&query)))
                })
                .collect();

            if filtered.is_empty() {
                draw_empty_box(
                    ui,
                    "No materials match your current filters.",
                    "Try clearing the search query, changing the category tab, or disabling Shortfall Only.",
                );
                return;
            }

            // Column headers aligned with rows.
            let compact = ui.available_width() < 680.0;
            if !compact {
                egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(egui::Margin::symmetric(14, 2))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("MATERIAL")
                                    .size(10.5)
                                    .strong()
                                    .color(theme::TEXT_MUTED),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_sized(
                                        [104.0, 14.0],
                                        egui::Label::new(
                                            egui::RichText::new("REMAINING")
                                                .size(10.5)
                                                .strong()
                                                .color(theme::TEXT_MUTED),
                                        ),
                                    );
                                    ui.add_sized(
                                        [104.0, 14.0],
                                        egui::Label::new(
                                            egui::RichText::new("REQUIRED")
                                                .size(10.5)
                                                .strong()
                                                .color(theme::TEXT_MUTED),
                                        ),
                                    );
                                    ui.add_sized(
                                        [104.0, 14.0],
                                        egui::Label::new(
                                            egui::RichText::new("OWNED")
                                                .size(10.5)
                                                .strong()
                                                .color(theme::TEXT_MUTED),
                                        ),
                                    );
                                },
                            );
                        });
                    });
                ui.add_space(4.0);
            }

            egui::ScrollArea::vertical()
                .id_salt("inventory_list_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for item in filtered {
                        draw_inventory_row(ui, item, compact, images, storage);
                        ui.add_space(6.0);
                    }
                    ui.add_space(12.0);
                });
        });
}

fn draw_inventory_row(
    ui: &mut egui::Ui,
    item: &InventoryAggregateItem,
    compact: bool,
    images: &mut ImageCache,
    storage: &AppStorage,
) {
    let rarity_color = theme::rarity_color(item.rarity);
    let satisfied = item.remaining == 0;
    let progress = if item.total_needed == 0 {
        1.0
    } else {
        #[expect(
            clippy::cast_precision_loss,
            reason = "visual progress bar ratio tolerates f32 precision"
        )]
        {
            (item.total_owned as f32 / item.total_needed as f32).clamp(0.0, 1.0)
        }
    };

    let rem_color = if satisfied {
        theme::STATUS_DONE
    } else if progress >= 0.5 {
        theme::STATUS_WARN
    } else {
        theme::STATUS_DANGER
    };

    let builtin_icon = BuiltinIcon::for_fixed_slot(
        item.group_id,
        item.element_for_fixed,
        item.slot_idx_for_fixed,
    );
    let used_by_text = if item.used_by.is_empty() {
        String::new()
    } else {
        format!("Used by: {}", item.used_by.join(", "))
    };

    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(
            1.0,
            if satisfied {
                theme::with_alpha(theme::STATUS_DONE, 90)
            } else {
                theme::HAIRLINE_LIGHT
            },
        ))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                let row_visible = ui.is_rect_visible(egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(ui.available_width(), 52.0),
                ));
                let _ = draw_material_icon_button(
                    ui,
                    images,
                    storage,
                    &MaterialIconDisplay {
                        rarity: item.rarity,
                        fallback_label: category_short(item.group_id),
                        builtin_icon,
                        filename: item.custom_image_file.as_deref(),
                        catalog_key: if row_visible {
                            item.catalog_icon_key.as_deref()
                        } else {
                            None
                        },
                        size: 44.0,
                        interactive: false,
                        drop_highlighted: false,
                        fixed_tooltip: Some(&item.name),
                    },
                );

                ui.add_space(6.0);

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let _ = theme::draw_copyable_material_name(
                            ui,
                            ("inv_copy", &item.key),
                            &item.name,
                            &item.name,
                            None,
                        );
                        theme::draw_pill_badge(ui, &item.group_label, rarity_color);
                    });
                    if !used_by_text.is_empty() {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&used_by_text)
                                    .size(11.5)
                                    .color(theme::TEXT_MUTED),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&used_by_text);
                    }
                    let bar_w = if compact {
                        ui.available_width().max(80.0)
                    } else {
                        (ui.available_width() - 330.0).clamp(100.0, 260.0)
                    };
                    ui.allocate_ui(egui::vec2(bar_w, 4.0), |ui| {
                        theme::draw_progress_bar(ui, progress, rem_color, 4.0);
                    });
                });

                if !compact {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        draw_qty_cell(
                            ui,
                            if satisfied {
                                "Done".to_owned()
                            } else {
                                format_number_u64(item.remaining)
                            },
                            rem_color,
                            true,
                        );
                        draw_qty_cell(
                            ui,
                            format_number_u64(item.total_needed),
                            theme::TEXT_SECONDARY,
                            false,
                        );
                        draw_qty_cell(
                            ui,
                            format_number_u64(item.total_owned),
                            theme::TEXT_PRIMARY,
                            false,
                        );
                    });
                }
            });

            if compact {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    draw_labeled_qty(
                        ui,
                        "Owned",
                        &format_number_u64(item.total_owned),
                        theme::TEXT_PRIMARY,
                    );
                    draw_labeled_qty(
                        ui,
                        "Required",
                        &format_number_u64(item.total_needed),
                        theme::TEXT_SECONDARY,
                    );
                    draw_labeled_qty(
                        ui,
                        "Remaining",
                        &if satisfied {
                            "Done".to_owned()
                        } else {
                            format_number_u64(item.remaining)
                        },
                        rem_color,
                    );
                });
            }
        });
}

fn draw_qty_cell(ui: &mut egui::Ui, value: String, color: Color32, bold: bool) {
    let mut text = egui::RichText::new(value).size(13.5).color(color);
    if bold {
        text = text.strong();
    }
    ui.add_sized([104.0, 20.0], egui::Label::new(text));
}

fn draw_labeled_qty(ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.label(
            egui::RichText::new(label)
                .size(10.0)
                .color(theme::TEXT_MUTED),
        );
        ui.label(egui::RichText::new(value).size(12.5).strong().color(color));
    });
}

fn draw_mini_kpi(ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.set_min_width(68.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.add(
            egui::Label::new(
                egui::RichText::new(label)
                    .size(10.5)
                    .color(theme::TEXT_MUTED),
            )
            .wrap_mode(egui::TextWrapMode::Extend),
        );
        ui.add(
            egui::Label::new(egui::RichText::new(value).size(16.0).strong().color(color))
                .wrap_mode(egui::TextWrapMode::Extend),
        );
    });
}

fn draw_empty_box(ui: &mut egui::Ui, title: &str, body: &str) {
    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(28, 38))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(16.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(body)
                        .size(13.0)
                        .color(theme::TEXT_SECONDARY),
                );
            });
        });
}

const fn category_short(group_id: MaterialGroupId) -> &'static str {
    match group_id {
        MaterialGroupId::ElementalGems => "Gem",
        MaterialGroupId::WorldBoss => "Boss",
        MaterialGroupId::LocalSpecialty => "Spec",
        MaterialGroupId::CommonDrops | MaterialGroupId::WeaponCommonDrops => "Drop",
        MaterialGroupId::TalentBooks => "Book",
        MaterialGroupId::WeeklyBoss => "Week",
        MaterialGroupId::WeaponDomain => "W.Dom",
        MaterialGroupId::WeaponEliteDrops => "Elite",
        MaterialGroupId::HerosWit => "EXP",
        MaterialGroupId::MysticEnhancementOre => "Ore",
        MaterialGroupId::CrownOfInsight => "Crn",
        MaterialGroupId::Mora => "Mora",
    }
}
