//! Full offline visual Character Library browser with instant add and Set-as-Profile actions.

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::catalog::{CatalogCharacter, WeaponType, embedded_catalog};
use crate::domain::model::{Element, StarRarity, TrackerState};
use crate::ui::cards::{CharacterCardFrame, paint_character_card_base};
use crate::ui::images::ImageCache;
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

/// Rarity filter for the Character Library browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CatalogRarityFilter {
    #[default]
    All,
    FiveStar,
    FourStar,
}

impl CatalogRarityFilter {
    const ALL: [Self; 3] = [Self::All, Self::FiveStar, Self::FourStar];

    const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::FiveStar => "5★",
            Self::FourStar => "4★",
        }
    }

    const fn matches(self, is_five_star: bool) -> bool {
        match self {
            Self::All => true,
            Self::FiveStar => is_five_star,
            Self::FourStar => !is_five_star,
        }
    }

    const fn accent(self) -> Color32 {
        match self {
            Self::All => theme::ACCENT_GOLD,
            Self::FiveStar => theme::rarity_color(StarRarity::Five),
            Self::FourStar => theme::rarity_color(StarRarity::Four),
        }
    }
}

/// Sort ordering for the Character Library browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CatalogSort {
    #[default]
    Newest,
    NameAsc,
    RarityDesc,
}

impl CatalogSort {
    const ALL: [Self; 3] = [Self::Newest, Self::NameAsc, Self::RarityDesc];

    const fn label(self) -> &'static str {
        match self {
            Self::Newest => "Newest",
            Self::NameAsc => "Name",
            Self::RarityDesc => "Rarity",
        }
    }
}

/// Ephemeral filter/search/sort state for the Character Library view.
#[derive(Debug, Clone, Default)]
pub struct CharacterLibraryState {
    pub search: String,
    pub rarity: CatalogRarityFilter,
    pub element: Option<Element>,
    pub weapon_type: Option<WeaponType>,
    pub sort: CatalogSort,
}

impl CharacterLibraryState {
    fn has_active_filters(&self) -> bool {
        !self.search.trim().is_empty()
            || self.rarity != CatalogRarityFilter::All
            || self.element.is_some()
            || self.weapon_type.is_some()
    }

    fn reset_filters(&mut self) {
        self.search.clear();
        self.rarity = CatalogRarityFilter::All;
        self.element = None;
        self.weapon_type = None;
    }
}

/// Actions emitted by [`draw_character_library`].
#[derive(Debug, Clone, Default)]
pub struct CharacterLibraryActions {
    pub added_character_name: Option<String>,
    pub open_character_id: Option<u64>,
    pub open_custom_modal: bool,
    pub set_as_profile_char_id: Option<String>,
}

/// Renders the visual offline Character Library browser.
#[must_use]
pub fn draw_character_library(
    ui: &mut egui::Ui,
    state: &mut TrackerState,
    lib_state: &mut CharacterLibraryState,
    images: &mut ImageCache,
    dirty: &mut bool,
) -> CharacterLibraryActions {
    let mut actions = CharacterLibraryActions::default();
    let catalog = embedded_catalog();

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ui, |ui| {
            let added_count = catalog
                .characters
                .iter()
                .filter(|entry| state.contains_catalog_character(entry))
                .count();

            draw_header_bar(
                ui,
                catalog.characters.len(),
                added_count,
                lib_state,
                &mut actions,
            );

            ui.add_space(16.0);

            let filtered = collect_filtered_catalog(&catalog.characters, lib_state);
            let mut add_target: Option<&CatalogCharacter> = None;

            egui::ScrollArea::vertical()
                .id_salt("character_library_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if catalog.characters.is_empty() {
                        draw_message_card(
                            ui,
                            "Character catalog is empty.",
                            Some("+ Custom Character"),
                            &mut actions.open_custom_modal,
                        );
                        return;
                    }

                    if filtered.is_empty() {
                        let mut reset = false;
                        draw_message_card(
                            ui,
                            "No playable characters match your current filters.",
                            Some("Reset Filters"),
                            &mut reset,
                        );
                        if reset {
                            lib_state.reset_filters();
                        }
                        return;
                    }

                    // Responsive 3:4 poster grid (card_w clamped 164..=214, gap 16).
                    let avail_w = ui.available_width().max(164.0);
                    let gap = 16.0_f32;
                    let raw_cols = ((avail_w + gap) / 196.0).floor().max(1.0);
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
                    let card_w =
                        ((avail_w - gap * (cols - 1) as f32) / cols as f32).clamp(164.0, 214.0);
                    let card_h = (card_w * 4.0 / 3.0).round();

                    for chunk in filtered.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for &entry in chunk {
                                let existing_id = state.find_by_catalog_character(entry);
                                match draw_catalog_card(
                                    ui,
                                    entry,
                                    existing_id,
                                    images,
                                    egui::vec2(card_w, card_h),
                                ) {
                                    CatalogCardEvent::None => {}
                                    CatalogCardEvent::PrimaryAction => {
                                        if let Some(id) = existing_id {
                                            actions.open_character_id = Some(id);
                                        } else {
                                            add_target = Some(entry);
                                        }
                                    }
                                    CatalogCardEvent::SetAsProfile => {
                                        actions.set_as_profile_char_id = Some(entry.id.clone());
                                    }
                                }
                            }
                        });
                        ui.add_space(gap);
                    }

                    ui.add_space(12.0);
                });

            if let Some(entry) = add_target
                && state.add_from_catalog(entry).is_some()
            {
                *dirty = true;
                actions.added_character_name = Some(entry.name.clone());
            }
        });

    actions
}

fn draw_header_bar(
    ui: &mut egui::Ui,
    total_count: usize,
    added_count: usize,
    lib_state: &mut CharacterLibraryState,
    actions: &mut CharacterLibraryActions,
) {
    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Character Library")
                        .size(22.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(format!(
                        "{total_count} playable characters • {added_count} added"
                    ))
                    .size(12.5)
                    .color(theme::TEXT_SECONDARY),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(theme::subtle_button("+ Custom"))
                        .on_hover_text("Manually add an unannounced or custom character")
                        .clicked()
                    {
                        actions.open_custom_modal = true;
                    }
                    if lib_state.has_active_filters()
                        && ui.add(theme::subtle_button("Reset")).clicked()
                    {
                        lib_state.reset_filters();
                    }
                });
            });

            ui.add_space(12.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);

                let has_search = !lib_state.search.is_empty();
                let search_w = (ui.available_width() - 330.0).clamp(180.0, 320.0);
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
                                egui::TextEdit::singleline(&mut lib_state.search)
                                    .frame(egui::Frame::NONE)
                                    .hint_text("Search characters..."),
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
                                lib_state.search.clear();
                            }
                        });
                    });

                let wpn_label = lib_state
                    .weapon_type
                    .map_or("All Weapons", WeaponType::label);
                egui::ComboBox::from_id_salt("catalog_weapon_combo")
                    .selected_text(wpn_label)
                    .width(126.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut lib_state.weapon_type, None, "All Weapons");
                        for wt in WeaponType::ALL {
                            ui.selectable_value(&mut lib_state.weapon_type, Some(wt), wt.label());
                        }
                    });

                ui.label(
                    egui::RichText::new("Sort")
                        .size(12.0)
                        .color(theme::TEXT_MUTED),
                );
                egui::ComboBox::from_id_salt("catalog_sort_combo")
                    .selected_text(lib_state.sort.label())
                    .width(104.0)
                    .show_ui(ui, |ui| {
                        for sort in CatalogSort::ALL {
                            ui.selectable_value(&mut lib_state.sort, sort, sort.label());
                        }
                    });
            });

            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);

                for rf in CatalogRarityFilter::ALL {
                    if filter_pill(ui, rf.label(), lib_state.rarity == rf, rf.accent()) {
                        lib_state.rarity = rf;
                    }
                }

                ui.add_space(8.0);

                if filter_pill(
                    ui,
                    "All Elements",
                    lib_state.element.is_none(),
                    theme::ACCENT_GOLD,
                ) {
                    lib_state.element = None;
                }
                for elem in CONCRETE_ELEMENTS {
                    let selected = lib_state.element == Some(elem);
                    if filter_pill(ui, elem.label(), selected, theme::element_color(elem)) {
                        lib_state.element = if selected { None } else { Some(elem) };
                    }
                }
            });
        });
}

enum CatalogCardEvent {
    None,
    PrimaryAction,
    SetAsProfile,
}

fn draw_catalog_card(
    ui: &mut egui::Ui,
    entry: &CatalogCharacter,
    existing_id: Option<u64>,
    images: &mut ImageCache,
    size: egui::Vec2,
) -> CatalogCardEvent {
    let (slot_rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let card_id = ui.scope_id().with(("catalog_card", &entry.id));
    let pointer_over_card = ui.rect_contains_pointer(slot_rect);
    let hover_t = ui
        .ctx()
        .animate_bool_responsive(card_id, resp.hovered() || pointer_over_card);
    let card_rect = slot_rect.translate(egui::vec2(0.0, -3.0 * hover_t));
    let radius = CornerRadius::same(12);
    let is_added = existing_id.is_some();

    let elem_color = theme::element_color(entry.element);
    let tex = if ui.is_rect_visible(slot_rect) {
        images
            .get_or_load_catalog_lazy(ui.ctx(), &entry.poster_key)
            .map(|handle| (handle.id(), handle.resolution_vec2()))
    } else {
        None
    };
    let tint = if is_added {
        theme::lerp_color(Color32::from_rgb(220, 226, 234), Color32::WHITE, hover_t)
    } else {
        theme::lerp_color(Color32::from_rgb(242, 242, 248), Color32::WHITE, hover_t)
    };

    paint_character_card_base(
        ui,
        &CharacterCardFrame {
            rect: card_rect,
            radius,
            name: &entry.name,
            element: entry.element,
            is_five_star: entry.is_five_star,
            hover_t,
            tint,
            tex,
            framing: entry.default_framing(),
        },
    );

    // Status pill: crisp green "Added" badge if tracked, or hover gold "+ Add to My Characters".
    if is_added {
        let badge_rect = egui::Rect::from_center_size(
            egui::pos2(card_rect.center().x, card_rect.min.y + 49.0),
            egui::vec2(72.0, 22.0),
        );
        ui.painter().rect_filled(
            badge_rect,
            CornerRadius::same(11),
            Color32::from_rgba_unmultiplied(0x11, 0x26, 0x1D, 226),
        );
        ui.painter().rect_stroke(
            badge_rect,
            CornerRadius::same(11),
            Stroke::new(1.0, theme::STATUS_DONE),
            StrokeKind::Inside,
        );
        let cx = badge_rect.min.x + 12.0;
        let cy = badge_rect.center().y;
        let check_stroke = Stroke::new(1.7, theme::STATUS_DONE);
        ui.painter().line_segment(
            [
                egui::pos2(cx - 3.2, cy + 0.2),
                egui::pos2(cx - 0.6, cy + 3.0),
            ],
            check_stroke,
        );
        ui.painter().line_segment(
            [
                egui::pos2(cx - 0.6, cy + 3.0),
                egui::pos2(cx + 4.2, cy - 3.0),
            ],
            check_stroke,
        );
        ui.painter().text(
            egui::pos2(badge_rect.center().x + 6.0, badge_rect.center().y),
            egui::Align2::CENTER_CENTER,
            "Added",
            egui::FontId::proportional(10.5),
            theme::STATUS_DONE,
        );
    } else if hover_t > 0.05 {
        let alpha = alpha_unit(hover_t * 0.94);
        let pill_w = (card_rect.width() - 20.0).min(156.0);
        let pill_rect = egui::Rect::from_center_size(
            egui::pos2(card_rect.center().x, card_rect.center().y - 6.0),
            egui::vec2(pill_w, 26.0),
        );
        ui.painter().rect_filled(
            pill_rect,
            CornerRadius::same(13),
            theme::with_alpha(theme::ACCENT_GOLD, alpha),
        );
        ui.painter().text(
            pill_rect.center(),
            egui::Align2::CENTER_CENTER,
            "+ Add to My Characters",
            egui::FontId::proportional(10.8),
            Color32::from_rgba_unmultiplied(0x14, 0x16, 0x1D, alpha),
        );
    }

    // Subtle "Set as Profile" pill button on hover (checked BEFORE card click, never adds char!).
    let mut set_as_profile = false;
    if hover_t > 0.08 {
        let sp_rect = egui::Rect::from_min_size(
            egui::pos2(card_rect.max.x - 90.0, card_rect.max.y - 76.0),
            egui::vec2(80.0, 22.0),
        );
        let sp_resp = ui.interact(
            sp_rect,
            ui.scope_id().with(("catalog_set_profile", &entry.id)),
            egui::Sense::click(),
        );
        let btn_alpha = alpha_unit(hover_t * 0.96);
        let btn_fill = if sp_resp.hovered() {
            theme::with_alpha(theme::ACCENT_GOLD, btn_alpha)
        } else {
            Color32::from_rgba_unmultiplied(0x0E, 0x13, 0x20, alpha_unit(hover_t * 0.90))
        };
        let btn_text = if sp_resp.hovered() {
            Color32::from_rgb(0x14, 0x16, 0x1D)
        } else {
            theme::with_alpha(theme::ACCENT_GOLD, btn_alpha)
        };
        ui.painter()
            .rect_filled(sp_rect, CornerRadius::same(11), btn_fill);
        ui.painter().rect_stroke(
            sp_rect,
            CornerRadius::same(11),
            Stroke::new(1.0, theme::with_alpha(theme::HAIRLINE_GOLD, btn_alpha)),
            StrokeKind::Inside,
        );
        ui.painter().text(
            sp_rect.center(),
            egui::Align2::CENTER_CENTER,
            "Set as Profile",
            egui::FontId::proportional(9.8),
            btn_text,
        );
        if sp_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if sp_resp
            .on_hover_text("Apply artwork to your active profile (does not add character)")
            .clicked()
        {
            set_as_profile = true;
        }
    }

    // Right-click context menu on the card.
    resp.context_menu(|ui| {
        if ui.button("Set as Profile...").clicked() {
            set_as_profile = true;
            ui.close();
        }
    });

    // Bottom info: character name + weapon type via new_child.
    let bottom_rect = egui::Rect::from_min_max(
        egui::pos2(card_rect.min.x + 11.0, card_rect.max.y - 54.0),
        egui::pos2(card_rect.max.x - 11.0, card_rect.max.y - 10.0),
    );
    let mut bottom_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(bottom_rect)
            .layout(egui::Layout::bottom_up(egui::Align::Min)),
    );
    bottom_ui.spacing_mut().item_spacing.y = 2.0;
    bottom_ui.label(
        egui::RichText::new(entry.weapon_type.label())
            .size(11.0)
            .color(Color32::from_rgba_unmultiplied(0xD2, 0xDA, 0xE8, 215)),
    );
    bottom_ui.add(
        egui::Label::new(
            egui::RichText::new(&entry.name)
                .size(14.5)
                .strong()
                .color(Color32::WHITE),
        )
        .truncate(),
    );

    // Border highlight.
    let active_border = if is_added {
        theme::with_alpha(theme::STATUS_DONE, 180)
    } else {
        theme::lerp_color(elem_color, theme::ACCENT_GOLD, 0.4)
    };
    let border_col = if is_added {
        theme::lerp_color(
            theme::with_alpha(theme::STATUS_DONE, 110),
            active_border,
            hover_t,
        )
    } else {
        theme::lerp_color(theme::HAIRLINE_LIGHT, active_border, hover_t)
    };
    ui.painter().rect_stroke(
        card_rect,
        radius,
        Stroke::new(1.0 + 0.7 * hover_t, border_col),
        StrokeKind::Inside,
    );

    if set_as_profile {
        return CatalogCardEvent::SetAsProfile;
    }

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let clicked = if is_added {
        resp.on_hover_text(format!("Open {}'s tracker page", entry.name))
            .clicked()
    } else {
        resp.on_hover_text(format!("Add {} to My Characters", entry.name))
            .clicked()
    };
    if clicked {
        CatalogCardEvent::PrimaryAction
    } else {
        CatalogCardEvent::None
    }
}

fn filter_pill(ui: &mut egui::Ui, label: &str, selected: bool, accent: Color32) -> bool {
    let btn = egui::Button::new(egui::RichText::new(label).size(11.5).strong().color(
        if selected {
            accent
        } else {
            theme::TEXT_SECONDARY
        },
    ))
    .fill(if selected {
        theme::with_alpha(accent, 42)
    } else {
        theme::GLASS_INPUT
    })
    .stroke(Stroke::new(
        1.0,
        if selected {
            theme::with_alpha(accent, 185)
        } else {
            theme::HAIRLINE_LIGHT
        },
    ))
    .corner_radius(CornerRadius::same(13));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn draw_message_card(
    ui: &mut egui::Ui,
    message: &str,
    button_label: Option<&str>,
    button_clicked: &mut bool,
) {
    egui::Frame::new()
        .fill(theme::GLASS_CARD)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::symmetric(28, 36))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(message)
                        .size(14.5)
                        .color(theme::TEXT_SECONDARY),
                );
                if let Some(label) = button_label {
                    ui.add_space(12.0);
                    if ui.add(theme::subtle_button(label)).clicked() {
                        *button_clicked = true;
                    }
                }
            });
        });
}

fn collect_filtered_catalog<'a>(
    characters: &'a [CatalogCharacter],
    lib_state: &CharacterLibraryState,
) -> Vec<&'a CatalogCharacter> {
    let query = lib_state.search.trim().to_ascii_lowercase();
    let mut items: Vec<&CatalogCharacter> = characters
        .iter()
        .filter(|entry| {
            lib_state.rarity.matches(entry.is_five_star)
                && lib_state.element.is_none_or(|elem| entry.element == elem)
                && lib_state
                    .weapon_type
                    .is_none_or(|wt| entry.weapon_type == wt)
                && (query.is_empty()
                    || entry.name.to_ascii_lowercase().contains(&query)
                    || entry.element.label().to_ascii_lowercase().contains(&query)
                    || entry
                        .weapon_type
                        .label()
                        .to_ascii_lowercase()
                        .contains(&query))
        })
        .collect();

    match lib_state.sort {
        CatalogSort::Newest => {
            items.sort_by(|a, b| {
                b.release_ts
                    .cmp(&a.release_ts)
                    .then_with(|| b.is_five_star.cmp(&a.is_five_star))
                    .then_with(|| theme::cmp_ignore_ascii_case(&a.name, &b.name))
            });
        }
        CatalogSort::NameAsc => {
            items.sort_by(|a, b| theme::cmp_ignore_ascii_case(&a.name, &b.name));
        }
        CatalogSort::RarityDesc => {
            items.sort_by(|a, b| {
                b.is_five_star
                    .cmp(&a.is_five_star)
                    .then_with(|| theme::cmp_ignore_ascii_case(&a.name, &b.name))
            });
        }
    }

    items
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped unit float mapped cleanly to 0..=255"
)]
fn alpha_unit(t: f32) -> u8 {
    (t.clamp(0.0, 1.0) * 255.0).round() as u8
}
