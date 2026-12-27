//! Modal dialogs for custom characters, weapon picking, profile appearance, and profile management.

use std::path::PathBuf;

use egui::{Color32, CornerRadius, Stroke, StrokeKind};

use crate::domain::catalog::{CatalogWeapon, WeaponType, embedded_catalog};
use crate::domain::model::{Element, ProfileData, StarRarity, TrackerState};
use crate::storage::AppStorage;
use crate::ui::background::BackgroundCache;
use crate::ui::images::{
    AvatarDisplay, ImageCache, draw_avatar_or_placeholder, draw_cover_image_clipped,
    pick_image_file,
};
use crate::ui::theme;

/// Modal dialog for adding a custom or unannounced character manually.
#[derive(Debug, Clone)]
pub struct CustomCharacterModal {
    open: bool,
    just_opened: bool,
    name: String,
    element: Element,
    weapon_type: WeaponType,
    is_five_star: bool,
    portrait_source: Option<PathBuf>,
}

impl Default for CustomCharacterModal {
    fn default() -> Self {
        Self {
            open: false,
            just_opened: false,
            name: String::new(),
            element: Element::Unknown,
            weapon_type: WeaponType::Unknown,
            is_five_star: true,
            portrait_source: None,
        }
    }
}

impl CustomCharacterModal {
    /// Opens the modal reset to blank defaults.
    pub fn open_fresh(&mut self) {
        *self = Self {
            open: true,
            just_opened: true,
            ..Self::default()
        };
    }

    /// Renders the modal if open, returning the newly created character ID on submit.
    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        state: &mut TrackerState,
        storage: &AppStorage,
        dirty: &mut bool,
        last_error: &mut Option<String>,
    ) -> Option<u64> {
        if !self.open {
            return None;
        }

        let mut is_open = self.open;
        let mut submit = false;
        let mut cancel = false;

        egui::Window::new("Add Custom Character")
            .id(egui::Id::unique("custom_character_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .fade_in(false)
            .fade_out(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(380.0)
            .frame(modal_frame())
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("Character Name")
                        .size(12.5)
                        .color(theme::TEXT_SECONDARY),
                );
                let name_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.name)
                        .desired_width(f32::INFINITY)
                        .hint_text("e.g. Unannounced Unit..."),
                );
                if self.just_opened {
                    name_resp.request_focus();
                    self.just_opened = false;
                }
                if name_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Element")
                                .size(12.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                        egui::ComboBox::from_id_salt("custom_modal_element")
                            .selected_text(
                                egui::RichText::new(self.element.label())
                                    .color(theme::element_color(self.element)),
                            )
                            .show_ui(ui, |ui| {
                                for elem in Element::ALL {
                                    ui.selectable_value(
                                        &mut self.element,
                                        elem,
                                        egui::RichText::new(elem.label())
                                            .color(theme::element_color(elem)),
                                    );
                                }
                            });
                    });

                    ui.add_space(12.0);

                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Weapon")
                                .size(12.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                        egui::ComboBox::from_id_salt("custom_modal_weapon")
                            .selected_text(self.weapon_type.label())
                            .width(100.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.weapon_type,
                                    WeaponType::Unknown,
                                    "Unknown",
                                );
                                for wt in WeaponType::ALL {
                                    ui.selectable_value(&mut self.weapon_type, wt, wt.label());
                                }
                            });
                    });

                    ui.add_space(12.0);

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
                                    self.is_five_star,
                                    egui::RichText::new("5★").color(five_color),
                                )
                                .clicked()
                            {
                                self.is_five_star = true;
                            }
                            if ui
                                .selectable_label(
                                    !self.is_five_star,
                                    egui::RichText::new("4★").color(four_color),
                                )
                                .clicked()
                            {
                                self.is_five_star = false;
                            }
                        });
                    });
                });

                ui.add_space(10.0);

                ui.label(
                    egui::RichText::new("Portrait Photo (Optional, cropped to 3:4)")
                        .size(12.5)
                        .color(theme::TEXT_SECONDARY),
                );
                ui.horizontal(|ui| {
                    if ui.add(theme::subtle_button("Choose Photo...")).clicked()
                        && let Some(path) = pick_image_file()
                    {
                        self.portrait_source = Some(path);
                    }
                    if let Some(path) = &self.portrait_source {
                        let file_name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Selected");
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(file_name)
                                    .size(12.0)
                                    .color(theme::TEXT_PRIMARY),
                            )
                            .truncate(),
                        );
                        if ui.small_button("Clear").clicked() {
                            self.portrait_source = None;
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
                draw_modal_hairline(ui);
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_submit = !self.name.trim().is_empty();
                        if ui
                            .add_enabled(can_submit, theme::gold_button("Create Character"))
                            .clicked()
                        {
                            submit = true;
                        }
                        if ui.add(theme::subtle_button("Cancel")).clicked() {
                            cancel = true;
                        }
                    });
                });
            });

        if submit && !self.name.trim().is_empty() {
            let trimmed = self.name.trim().to_owned();
            let id = state.add_character(trimmed, self.element, self.is_five_star);
            if let Some(plan) = state
                .active_profile_mut()
                .characters
                .iter_mut()
                .find(|c| c.id == id)
            {
                plan.weapon_type = self.weapon_type;
                if let Some(src_path) = self.portrait_source.take() {
                    match storage.import_portrait_image(&src_path) {
                        Ok(filename) => {
                            plan.portrait_file = Some(filename);
                            *last_error = None;
                        }
                        Err(err) => {
                            *last_error = Some(err.to_string());
                        }
                    }
                }
            }
            *dirty = true;
            self.open = false;
            return Some(id);
        }

        if cancel || !is_open {
            self.open = false;
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum WeaponRarityFilter {
    #[default]
    All,
    Five,
    Four,
    Three,
}

impl WeaponRarityFilter {
    const ALL: [Self; 4] = [Self::All, Self::Five, Self::Four, Self::Three];

    const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Five => "5★",
            Self::Four => "4★",
            Self::Three => "3★",
        }
    }

    const fn matches(self, rarity: StarRarity) -> bool {
        match self {
            Self::All => true,
            Self::Five => matches!(rarity, StarRarity::Five),
            Self::Four => matches!(rarity, StarRarity::Four),
            Self::Three => matches!(rarity, StarRarity::Three),
        }
    }

    const fn accent(self) -> Color32 {
        match self {
            Self::All => theme::ACCENT_GOLD,
            Self::Five => theme::rarity_color(StarRarity::Five),
            Self::Four => theme::rarity_color(StarRarity::Four),
            Self::Three => theme::rarity_color(StarRarity::Three),
        }
    }
}

/// Modal dialog for browsing and equipping a weapon (preserving per-weapon tracking progress).
#[derive(Debug, Clone, Default)]
pub struct WeaponPickerModal {
    open: bool,
    char_id: u64,
    weapon_type: WeaponType,
    search: String,
    rarity_filter: WeaponRarityFilter,
}

impl WeaponPickerModal {
    /// Opens the weapon picker filtered to `weapon_type` for `char_id`.
    pub fn open_for(&mut self, char_id: u64, weapon_type: WeaponType) {
        self.open = true;
        self.char_id = char_id;
        self.weapon_type = weapon_type;
        self.search.clear();
        self.rarity_filter = WeaponRarityFilter::All;
    }

    /// Renders the weapon picker modal if open, equipping or unequipping the character's weapon.
    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        state: &mut TrackerState,
        images: &mut ImageCache,
        dirty: &mut bool,
    ) {
        if !self.open {
            return;
        }

        let current_weapon_id = state
            .active_profile()
            .characters
            .iter()
            .find(|c| c.id == self.char_id)
            .and_then(|c| c.assigned_weapon_id.clone());

        let tracked_ids: Vec<String> = state
            .active_profile()
            .weapons
            .iter()
            .map(|w| w.weapon_id.clone())
            .collect();

        let mut is_open = self.open;
        let mut chosen_weapon: Option<Option<&'static CatalogWeapon>> = None;
        let mut close = false;

        let title = if self.weapon_type == WeaponType::Unknown {
            "Choose Weapon".to_owned()
        } else {
            format!("Choose {}", self.weapon_type.label())
        };

        egui::Window::new(title)
            .id(egui::Id::unique("weapon_picker_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .fade_in(false)
            .fade_out(false)
            .fixed_size(egui::vec2(470.0, 520.0))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .frame(modal_frame())
            .show(ctx, |ui| {
                // Search + rarity filter pills.
                ui.horizontal(|ui| {
                    let has_search = !self.search.is_empty();
                    let edit_w = if has_search {
                        (ui.available_width() - 32.0).max(120.0)
                    } else {
                        ui.available_width()
                    };
                    egui::Frame::new()
                        .fill(theme::GLASS_INPUT)
                        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.add_sized(
                                [edit_w - 20.0, 18.0],
                                egui::TextEdit::singleline(&mut self.search)
                                    .frame(egui::Frame::NONE)
                                    .hint_text("Search weapons..."),
                            );
                        });
                    if has_search
                        && ui
                            .add_sized([26.0, 30.0], theme::subtle_button("×"))
                            .on_hover_text("Clear search")
                            .clicked()
                    {
                        self.search.clear();
                    }
                });

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for rf in WeaponRarityFilter::ALL {
                        let selected = self.rarity_filter == rf;
                        let accent = rf.accent();
                        let btn = egui::Button::new(
                            egui::RichText::new(rf.label()).size(11.5).strong().color(
                                if selected {
                                    accent
                                } else {
                                    theme::TEXT_SECONDARY
                                },
                            ),
                        )
                        .fill(if selected {
                            theme::with_alpha(accent, 42)
                        } else {
                            theme::GLASS_CARD
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if selected {
                                theme::with_alpha(accent, 185)
                            } else {
                                theme::HAIRLINE_LIGHT
                            },
                        ))
                        .corner_radius(CornerRadius::same(12));
                        if ui.add(btn).clicked() {
                            self.rarity_filter = rf;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                current_weapon_id.is_some(),
                                theme::subtle_button("Unequip Weapon"),
                            )
                            .on_hover_text(
                                "Unequip from this character (keeps weapon progress saved)",
                            )
                            .clicked()
                        {
                            chosen_weapon = Some(None);
                        }
                    });
                });

                ui.add_space(10.0);
                draw_modal_hairline(ui);
                ui.add_space(8.0);

                let catalog = embedded_catalog();
                let mut candidates: Vec<&'static CatalogWeapon> =
                    if self.weapon_type == WeaponType::Unknown {
                        catalog.weapons.iter().collect()
                    } else {
                        catalog.weapons_for_type(self.weapon_type)
                    };

                let query = self.search.trim().to_ascii_lowercase();
                candidates.retain(|w| {
                    self.rarity_filter.matches(w.rarity)
                        && (query.is_empty() || w.name.to_ascii_lowercase().contains(&query))
                });
                candidates.sort_by(|a, b| {
                    rarity_rank(b.rarity)
                        .cmp(&rarity_rank(a.rarity))
                        .then_with(|| {
                            a.name
                                .to_ascii_lowercase()
                                .cmp(&b.name.to_ascii_lowercase())
                        })
                });

                egui::ScrollArea::vertical()
                    .id_salt("weapon_picker_scroll")
                    .max_height(352.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if candidates.is_empty() {
                            ui.add_space(20.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("No matching weapons found.")
                                        .size(13.0)
                                        .color(theme::TEXT_MUTED),
                                );
                            });
                            return;
                        }

                        for weapon in candidates {
                            let is_equipped = current_weapon_id.as_deref() == Some(&weapon.id);
                            let is_tracked = tracked_ids.iter().any(|id| id == &weapon.id);
                            if draw_weapon_row(ui, weapon, is_equipped, is_tracked, images) {
                                chosen_weapon = Some(Some(weapon));
                            }
                            ui.add_space(4.0);
                        }
                    });

                ui.add_space(10.0);
                draw_modal_hairline(ui);
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::subtle_button("Close")).clicked() {
                            close = true;
                        }
                    });
                });
            });

        if let Some(new_assignment) = chosen_weapon {
            match new_assignment {
                Some(weapon) => {
                    if state.assign_weapon(self.char_id, weapon) {
                        *dirty = true;
                    }
                }
                None => {
                    if state.unequip_weapon(self.char_id) {
                        *dirty = true;
                    }
                }
            }
            self.open = false;
        } else if close || !is_open {
            self.open = false;
        }
    }
}

fn draw_weapon_row(
    ui: &mut egui::Ui,
    weapon: &CatalogWeapon,
    is_equipped: bool,
    is_tracked: bool,
    images: &mut ImageCache,
) -> bool {
    let rarity_color = theme::rarity_color(weapon.rarity);
    let row_id = ui.scope_id().with(("weapon_row", &weapon.id));
    let is_hovered = ui.data(|d| d.get_temp::<bool>(row_id).unwrap_or(false));
    let hover_t = ui.ctx().animate_bool_responsive(row_id, is_hovered);

    let bg = if is_equipped {
        theme::lerp_color(
            theme::GLASS_CARD_HOVER,
            theme::with_alpha(theme::STATUS_DONE, 48),
            0.22,
        )
    } else {
        theme::lerp_color(theme::GLASS_CARD, theme::GLASS_CARD_HOVER, hover_t)
    };
    let border = if is_equipped {
        theme::STATUS_DONE
    } else {
        theme::lerp_color(
            theme::HAIRLINE_LIGHT,
            theme::with_alpha(rarity_color, 180),
            hover_t,
        )
    };

    let frame_resp = egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(if is_equipped { 1.3 } else { 1.0 }, border))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                // 40x40 rarity-bordered weapon icon.
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                let icon_radius = CornerRadius::same(7);
                ui.painter().rect_filled(
                    icon_rect,
                    icon_radius,
                    theme::with_alpha(rarity_color, 30),
                );
                if let Some(handle) = if ui.is_rect_visible(icon_rect) {
                    images.get_or_load_catalog_lazy(ui.ctx(), &weapon.icon_key)
                } else {
                    None
                } {
                    draw_cover_image_clipped(
                        ui,
                        icon_rect.shrink(2.0),
                        CornerRadius::same(6),
                        handle.id(),
                        handle.resolution_vec2(),
                        false,
                        Color32::WHITE,
                    );
                }
                ui.painter().rect_stroke(
                    icon_rect,
                    icon_radius,
                    Stroke::new(1.2, theme::with_alpha(rarity_color, 180)),
                    StrokeKind::Inside,
                );

                ui.add_space(6.0);

                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&weapon.name)
                                .size(13.5)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        )
                        .truncate(),
                    );
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.label(
                            egui::RichText::new(rarity_stars(weapon.rarity))
                                .size(11.5)
                                .color(rarity_color),
                        );
                        ui.label(
                            egui::RichText::new(weapon.weapon_type.label())
                                .size(11.0)
                                .color(theme::TEXT_MUTED),
                        );
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if is_equipped {
                        theme::draw_pill_badge(ui, "Equipped", theme::STATUS_DONE);
                    } else if hover_t > 0.1 {
                        ui.label(
                            egui::RichText::new("Equip")
                                .size(11.5)
                                .strong()
                                .color(theme::ACCENT_GOLD),
                        );
                    }
                    if is_tracked && !is_equipped {
                        theme::draw_pill_badge(ui, "Tracked", theme::STATUS_CRAFT);
                    }
                });
            });
        });

    let click_resp = ui.interact(frame_resp.response.rect, row_id, egui::Sense::click());
    ui.data_mut(|d| d.insert_temp(row_id, click_resp.hovered()));
    if click_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    click_resp.clicked()
}

/// Modal dialog for applying a catalog character's artwork to the active profile appearance.
#[derive(Debug, Clone)]
pub struct ProfileAppearanceModal {
    open: bool,
    catalog_char_id: String,
    apply_avatar: bool,
    apply_banner: bool,
    apply_wallpaper: bool,
}

impl Default for ProfileAppearanceModal {
    fn default() -> Self {
        Self {
            open: false,
            catalog_char_id: String::new(),
            apply_avatar: true,
            apply_banner: true,
            apply_wallpaper: false,
        }
    }
}

impl ProfileAppearanceModal {
    /// Opens the appearance modal for the given catalog character ID.
    pub fn open_for(&mut self, catalog_char_id: String) {
        self.open = true;
        self.catalog_char_id = catalog_char_id;
        self.apply_avatar = true;
        self.apply_banner = true;
        self.apply_wallpaper = false;
    }

    /// Renders the modal if open, returning a toast message when appearance is applied.
    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        state: &mut TrackerState,
        images: &mut ImageCache,
        bg_cache: &mut BackgroundCache,
        storage: &AppStorage,
        dirty: &mut bool,
    ) -> Option<String> {
        if !self.open {
            return None;
        }

        let Some(entry) = embedded_catalog().find_character(&self.catalog_char_id) else {
            self.open = false;
            return None;
        };

        let mut is_open = self.open;
        let mut apply = false;
        let mut cancel = false;

        let current_profile = state.active_profile().profile.clone();
        let display_name = {
            let trimmed = current_profile.display_name.trim();
            if trimmed.is_empty() {
                "Traveler".to_owned()
            } else {
                trimmed.to_owned()
            }
        };
        let subtitle = current_profile.subtitle.trim().to_owned();

        egui::Window::new("Set as Profile Appearance")
            .id(egui::Id::unique("profile_appearance_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .fade_in(false)
            .fade_out(false)
            .fixed_size(egui::vec2(520.0, 470.0))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .frame(modal_frame())
            .show(ctx, |ui| {
                // Header: selected character badges.
                let elem_color = theme::element_color(entry.element);
                let rarity_color = theme::rarity_color(if entry.is_five_star {
                    StarRarity::Five
                } else {
                    StarRarity::Four
                });
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&entry.name)
                            .size(18.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    theme::draw_pill_badge(
                        ui,
                        if entry.is_five_star { "5★" } else { "4★" },
                        rarity_color,
                    );
                    theme::draw_pill_badge(ui, entry.element.label(), elem_color);
                });

                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "Updates your active profile appearance only — does not add this character to My Characters.",
                    )
                    .size(12.0)
                    .color(theme::TEXT_SECONDARY),
                );

                ui.add_space(12.0);

                // Live Preview panel BEFORE saving.
                let preview_w = ui.available_width();
                let preview_h = 148.0;
                let preview_rect =
                    egui::Rect::from_min_size(ui.cursor().min, egui::vec2(preview_w, preview_h));
                let preview_radius = CornerRadius::same(12);

                if self.apply_banner {
                    let char_tex = images
                        .get_or_load_catalog(ui.ctx(), &entry.poster_key)
                        .map(|h| (h.id(), h.resolution_vec2()));
                    theme::paint_character_banner_backdrop(
                        ui,
                        preview_rect,
                        preview_radius,
                        entry.element,
                        char_tex,
                    );
                } else if let Some(banner_file) = current_profile.banner_file.as_deref()
                    && let Some(h) = images.get_or_load(ui.ctx(), storage, banner_file)
                {
                    draw_cover_image_clipped(
                        ui,
                        preview_rect,
                        preview_radius,
                        h.id(),
                        h.resolution_vec2(),
                        true,
                        Color32::WHITE,
                    );
                    theme::paint_horizontal_gradient(
                        ui.painter(),
                        preview_rect.shrink(1.0),
                        Color32::from_rgba_unmultiplied(0x0B, 0x0F, 0x18, 210),
                        Color32::from_rgba_unmultiplied(0x0B, 0x0F, 0x18, 100),
                    );
                } else if let Some(bid) = current_profile.banner_catalog_id.as_deref()
                    && let Some(bchar) = embedded_catalog().find_character(bid)
                {
                    let btex = images
                        .get_or_load_catalog(ui.ctx(), &bchar.poster_key)
                        .map(|h| (h.id(), h.resolution_vec2()));
                    theme::paint_character_banner_backdrop(
                        ui,
                        preview_rect,
                        preview_radius,
                        bchar.element,
                        btex,
                    );
                } else {
                    theme::paint_character_banner_backdrop(
                        ui,
                        preview_rect,
                        preview_radius,
                        Element::Geo,
                        None,
                    );
                }

                ui.painter().rect_stroke(
                    preview_rect,
                    preview_radius,
                    Stroke::new(1.0, theme::HAIRLINE_LIGHT),
                    StrokeKind::Inside,
                );

                // Overlay miniature avatar + profile name inside preview using new_child.
                let inner_preview = preview_rect.shrink2(egui::vec2(18.0, 20.0));
                let mut pv_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner_preview));
                pv_ui.horizontal(|ui| {
                    let (av_name, av_elem, av_file, av_fanart, av_key, av_default) =
                        if self.apply_avatar {
                            (
                                entry.name.as_str(),
                                entry.element,
                                None,
                                None,
                                Some(entry.poster_key.as_str()),
                                false,
                            )
                        } else {
                            let (e, af, aff, ck, def) = resolve_profile_avatar(&current_profile);
                            (display_name.as_str(), e, af, aff, ck, def)
                        };

                    let _ = draw_avatar_or_placeholder(
                        ui,
                        images,
                        storage,
                        &AvatarDisplay {
                            name: av_name,
                            element: av_elem,
                            filename: av_file,
                            fanart_filename: av_fanart,
                            catalog_key: av_key,
                            use_default_avatar: av_default,
                            size: egui::vec2(76.0, 76.0),
                            interactive: false,
                            drop_highlighted: false,
                        },
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("LIVE PREVIEW")
                                .size(10.0)
                                .strong()
                                .color(theme::ACCENT_GOLD),
                        );
                        ui.label(
                            egui::RichText::new(&display_name)
                                .size(20.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        if !subtitle.is_empty() {
                            ui.label(
                                egui::RichText::new(&subtitle)
                                    .size(12.0)
                                    .color(theme::TEXT_SECONDARY),
                            );
                        }
                    });
                });
                ui.advance_cursor_after_rect(preview_rect);

                ui.add_space(14.0);

                // Selection checkboxes.
                ui.label(
                    egui::RichText::new("Apply Artwork To:")
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(4.0);
                ui.checkbox(&mut self.apply_avatar, "Profile Avatar");
                ui.checkbox(&mut self.apply_banner, "Profile Banner");
                ui.checkbox(&mut self.apply_wallpaper, "Profile Wallpaper");

                if self.apply_wallpaper {
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "Background wallpaper will switch to {}'s element-themed artwork.",
                            entry.name
                        ))
                        .size(11.5)
                        .color(theme::ACCENT_GOLD),
                    );
                }

                ui.add_space(14.0);
                draw_modal_hairline(ui);
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let any_selected =
                            self.apply_avatar || self.apply_banner || self.apply_wallpaper;
                        if ui
                            .add_enabled(any_selected, theme::gold_button("Apply Appearance"))
                            .clicked()
                        {
                            apply = true;
                        }
                        if ui.add(theme::subtle_button("Cancel")).clicked() {
                            cancel = true;
                        }
                    });
                });
            });

        if apply && (self.apply_avatar || self.apply_banner || self.apply_wallpaper) {
            let mut old_files: Vec<String> = Vec::new();
            let mut applied_parts: Vec<&'static str> = Vec::new();
            {
                let profile = &mut state.active_profile_mut().profile;
                if self.apply_avatar {
                    profile.avatar_catalog_id = Some(entry.id.clone());
                    profile.avatar_fanart_file = None;
                    if let Some(old) = profile.avatar_file.take() {
                        old_files.push(old);
                    }
                    applied_parts.push("avatar");
                }
                if self.apply_banner {
                    profile.banner_catalog_id = Some(entry.id.clone());
                    if let Some(old) = profile.banner_file.take() {
                        old_files.push(old);
                    }
                    applied_parts.push("banner");
                }
                if self.apply_wallpaper {
                    profile.background.wallpaper_catalog_id = Some(entry.id.clone());
                    if let Some(old) = profile.background.wallpaper_file.take() {
                        old_files.push(old);
                    }
                    applied_parts.push("wallpaper");
                }
            }
            for old in old_files {
                if !state.is_image_referenced(&old) {
                    images.evict(&old);
                    storage.delete_image_if_exists(&old);
                }
            }
            if self.apply_wallpaper {
                bg_cache.invalidate();
            }
            *dirty = true;
            self.open = false;
            return Some(format!(
                "Applied {} as profile {}",
                entry.name,
                applied_parts.join(", ")
            ));
        }

        if cancel || !is_open {
            self.open = false;
        }
        None
    }
}

/// Actions emitted by [`ProfileManagerModal::draw`].
#[derive(Debug, Default)]
pub struct ProfileManagerActions {
    pub switched_profile: bool,
    pub toast: Option<String>,
    pub open_settings: bool,
}

/// Modal dialog for creating, switching, editing, and deleting local isolated profiles.
#[derive(Debug, Clone, Default)]
pub struct ProfileManagerModal {
    open: bool,
    new_name: String,
    new_subtitle: String,
    editing_id: Option<u64>,
    edit_name: String,
    edit_subtitle: String,
    delete_confirm_id: Option<u64>,
}

impl ProfileManagerModal {
    /// Opens the Profile Manager modal with cleared transient fields.
    pub fn open_fresh(&mut self) {
        self.open = true;
        self.new_name.clear();
        self.new_subtitle.clear();
        self.editing_id = None;
        self.delete_confirm_id = None;
    }

    /// Renders the Profile Manager modal if open.
    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        state: &mut TrackerState,
        images: &mut ImageCache,
        bg_cache: &mut BackgroundCache,
        storage: &AppStorage,
        dirty: &mut bool,
    ) -> ProfileManagerActions {
        let mut actions = ProfileManagerActions::default();
        if !self.open {
            return actions;
        }

        let mut is_open = self.open;
        let mut close = false;
        let mut switch_to: Option<u64> = None;
        let mut delete_target: Option<u64> = None;
        let mut save_edit: Option<(u64, String, String)> = None;
        let mut create_new: Option<(String, String)> = None;

        let active_id = state.active_profile().id;
        let can_delete = state.profiles().len() > 1;
        let profiles_snapshot: Vec<ProfileData> = state.profiles().to_vec();

        egui::Window::new("Manage Profiles")
            .id(egui::Id::unique("profile_manager_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .fade_in(false)
            .fade_out(false)
            .fixed_size(egui::vec2(510.0, 540.0))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .frame(modal_frame())
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Each profile keeps its own characters, weapons, materials, and wallpaper.",
                    )
                    .size(12.0)
                    .color(theme::TEXT_SECONDARY),
                );

                ui.add_space(10.0);

                // Scrollable existing profiles list.
                egui::ScrollArea::vertical()
                    .id_salt("profile_manager_scroll")
                    .max_height(290.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for pdata in &profiles_snapshot {
                            let is_active = pdata.id == active_id;
                            let is_editing = self.editing_id == Some(pdata.id);
                            let confirming_delete = self.delete_confirm_id == Some(pdata.id);
                            let built_count =
                                pdata.characters.iter().filter(|c| c.is_built).count();
                            let char_count = pdata.characters.len();

                            egui::Frame::new()
                                .fill(if is_active {
                                    theme::lerp_color(
                                        theme::GLASS_CARD_HOVER,
                                        theme::with_alpha(theme::ACCENT_GOLD, 42),
                                        0.16,
                                    )
                                } else {
                                    theme::GLASS_CARD
                                })
                                .stroke(Stroke::new(
                                    if is_active { 1.3 } else { 1.0 },
                                    if is_active {
                                        theme::ACCENT_GOLD
                                    } else {
                                        theme::HAIRLINE_LIGHT
                                    },
                                ))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(12, 10))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());

                                    if is_editing {
                                        ui.label(
                                            egui::RichText::new("Edit Profile Name & Subtitle")
                                                .size(11.5)
                                                .strong()
                                                .color(theme::ACCENT_GOLD),
                                        );
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.edit_name)
                                                .desired_width(f32::INFINITY)
                                                .hint_text("Display Name"),
                                        );
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.edit_subtitle)
                                                .desired_width(f32::INFINITY)
                                                .hint_text("Subtitle"),
                                        );
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            let valid = !self.edit_name.trim().is_empty();
                                            if ui
                                                .add_enabled(valid, theme::gold_button("Save"))
                                                .clicked()
                                            {
                                                save_edit = Some((
                                                    pdata.id,
                                                    self.edit_name.trim().to_owned(),
                                                    self.edit_subtitle.trim().to_owned(),
                                                ));
                                            }
                                            if ui.add(theme::subtle_button("Cancel")).clicked() {
                                                self.editing_id = None;
                                            }
                                        });
                                        return;
                                    }

                                    ui.horizontal(|ui| {
                                        let (av_elem, av_file, av_fanart, av_key, av_default) =
                                            resolve_profile_avatar(&pdata.profile);
                                        let display_name = {
                                            let t = pdata.profile.display_name.trim();
                                            if t.is_empty() { "Traveler" } else { t }
                                        };
                                        let _ = draw_avatar_or_placeholder(
                                            ui,
                                            images,
                                            storage,
                                            &AvatarDisplay {
                                                name: display_name,
                                                element: av_elem,
                                                filename: av_file,
                                                fanart_filename: av_fanart,
                                                catalog_key: av_key,
                                                use_default_avatar: av_default,
                                                size: egui::vec2(48.0, 48.0),
                                                interactive: false,
                                                drop_highlighted: false,
                                            },
                                        );

                                        ui.add_space(6.0);

                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;
                                            ui.horizontal(|ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(display_name)
                                                            .size(14.0)
                                                            .strong()
                                                            .color(Color32::WHITE),
                                                    )
                                                    .truncate(),
                                                );
                                                if is_active {
                                                    theme::draw_pill_badge(
                                                        ui,
                                                        "Active",
                                                        theme::ACCENT_GOLD,
                                                    );
                                                }
                                            });
                                            if !pdata.profile.subtitle.trim().is_empty() {
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(
                                                            pdata.profile.subtitle.trim(),
                                                        )
                                                        .size(11.5)
                                                        .color(theme::TEXT_SECONDARY),
                                                    )
                                                    .truncate(),
                                                );
                                            }
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{char_count} chars • {built_count} built"
                                                ))
                                                .size(11.0)
                                                .color(theme::TEXT_MUTED),
                                            );
                                        });
                                    });

                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if !is_active
                                            && ui.add(theme::gold_button("Switch")).clicked()
                                        {
                                            switch_to = Some(pdata.id);
                                        }
                                        if ui.add(theme::subtle_button("Edit")).clicked() {
                                            self.editing_id = Some(pdata.id);
                                            self.edit_name.clone_from(&pdata.profile.display_name);
                                            self.edit_subtitle.clone_from(&pdata.profile.subtitle);
                                            self.delete_confirm_id = None;
                                        }

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if confirming_delete {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new(
                                                                    "Confirm Delete",
                                                                )
                                                                .strong()
                                                                .color(Color32::WHITE),
                                                            )
                                                            .fill(theme::STATUS_DANGER)
                                                            .stroke(Stroke::new(
                                                                1.0,
                                                                theme::STATUS_DANGER,
                                                            ))
                                                            .corner_radius(CornerRadius::same(6)),
                                                        )
                                                        .clicked()
                                                    {
                                                        delete_target = Some(pdata.id);
                                                    }
                                                    if ui
                                                        .add(theme::subtle_button("Cancel"))
                                                        .clicked()
                                                    {
                                                        self.delete_confirm_id = None;
                                                    }
                                                } else if ui
                                                    .add_enabled(
                                                        can_delete,
                                                        theme::subtle_button("Delete"),
                                                    )
                                                    .on_hover_text(if can_delete {
                                                        "Delete this local profile"
                                                    } else {
                                                        "At least one profile is required"
                                                    })
                                                    .clicked()
                                                {
                                                    self.delete_confirm_id = Some(pdata.id);
                                                }
                                            },
                                        );
                                    });
                                });

                            ui.add_space(6.0);
                        }
                    });

                ui.add_space(10.0);
                draw_modal_hairline(ui);
                ui.add_space(8.0);

                // Inline "+ New Profile" creator.
                ui.label(
                    egui::RichText::new("+ New Profile")
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_name)
                        .desired_width(f32::INFINITY)
                        .hint_text("Profile display name (e.g. Alt Account, Co-op)..."),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_subtitle)
                        .desired_width(f32::INFINITY)
                        .hint_text("Subtitle (optional)"),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    let can_create = !self.new_name.trim().is_empty();
                    if ui
                        .add_enabled(can_create, theme::gold_button("Create Profile"))
                        .clicked()
                    {
                        let sub = self.new_subtitle.trim();
                        let subtitle = if sub.is_empty() {
                            "Personal Progression Library".to_owned()
                        } else {
                            sub.to_owned()
                        };
                        create_new = Some((self.new_name.trim().to_owned(), subtitle));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::subtle_button("Close")).clicked() {
                            close = true;
                        }
                        if ui.add(theme::subtle_button("Open Settings")).clicked() {
                            actions.open_settings = true;
                            close = true;
                        }
                    });
                });
            });

        if let Some((pid, new_name, new_sub)) = save_edit {
            if let Some(target) = state.profiles.iter_mut().find(|p| p.id == pid) {
                target.profile.display_name = new_name;
                target.profile.subtitle = new_sub;
                *dirty = true;
            }
            self.editing_id = None;
        }

        if let Some(pid) = switch_to
            && state.switch_profile(pid)
        {
            bg_cache.invalidate();
            *dirty = true;
            actions.switched_profile = true;
            actions.toast = Some(format!(
                "Switched to {}",
                state.active_profile().profile.display_name
            ));
            self.open = false;
            return actions;
        }

        if let Some(del_id) = delete_target {
            let was_active = del_id == active_id;
            if let Some(removed) = state.delete_profile(del_id) {
                cleanup_unreferenced_profile_files(removed, state, images, storage);
                if was_active {
                    bg_cache.invalidate();
                    actions.switched_profile = true;
                }
                *dirty = true;
                actions.toast = Some("Deleted profile".to_owned());
            }
            self.delete_confirm_id = None;
        }

        if let Some((name, subtitle)) = create_new {
            let new_id = state.create_profile(name.clone(), subtitle);
            let _ = state.switch_profile(new_id);
            bg_cache.invalidate();
            *dirty = true;
            actions.switched_profile = true;
            actions.toast = Some(format!("Created & switched to {name}"));
            self.new_name.clear();
            self.new_subtitle.clear();
            self.open = false;
            return actions;
        }

        if close || !is_open {
            self.open = false;
        }
        actions
    }
}

fn cleanup_unreferenced_profile_files(
    removed: ProfileData,
    state: &TrackerState,
    images: &mut ImageCache,
    storage: &AppStorage,
) {
    let mut files: Vec<String> = Vec::new();
    if let Some(f) = removed.profile.avatar_file {
        files.push(f);
    }
    if let Some(f) = removed.profile.banner_file {
        files.push(f);
    }
    if let Some(f) = removed.profile.background.wallpaper_file {
        files.push(f);
    }
    for ch in removed.characters {
        if let Some(f) = ch.portrait_file {
            files.push(f);
        }
        for group in ch.groups {
            for slot in group.slots {
                if let Some(f) = slot.image_file {
                    files.push(f);
                }
            }
        }
    }
    for wpn in removed.weapons {
        for group in wpn.groups {
            for slot in group.slots {
                if let Some(f) = slot.image_file {
                    files.push(f);
                }
            }
        }
    }

    for filename in files {
        if !state.is_image_referenced(&filename) {
            images.evict(&filename);
            storage.delete_image_if_exists(&filename);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum AvatarSelection {
    Default,
    FanArt(String),
    CustomCurrent,
}

/// Modal dialog with a dedicated **Fan Art** tab featuring the bundled default profile picture
/// (`assets/profile.jpg`), reusable local Fan Art gallery, and custom per-profile uploads.
#[derive(Debug, Clone)]
pub struct ProfileAvatarPickerModal {
    open: bool,
    selection: AvatarSelection,
}

impl Default for ProfileAvatarPickerModal {
    fn default() -> Self {
        Self {
            open: false,
            selection: AvatarSelection::Default,
        }
    }
}

impl ProfileAvatarPickerModal {
    /// Opens the Fan Art avatar picker initialized from the active profile's current avatar.
    pub fn open_fresh(&mut self, profile: &crate::domain::model::UserProfile) {
        self.open = true;
        self.selection = if profile.avatar_file.is_some() {
            AvatarSelection::CustomCurrent
        } else if let Some(ref fan) = profile.avatar_fanart_file {
            AvatarSelection::FanArt(fan.clone())
        } else {
            AvatarSelection::Default
        };
    }

    /// Renders the Fan Art avatar picker modal if open, returning a toast on change.
    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        state: &mut TrackerState,
        images: &mut ImageCache,
        storage: &AppStorage,
        dirty: &mut bool,
        last_error: &mut Option<String>,
    ) -> Option<String> {
        if !self.open {
            return None;
        }

        let current_profile = state.active_profile().profile.clone();
        let fanart_files = storage.list_fanart_images();
        let mut is_open = self.open;
        let mut save_action: Option<AvatarSelection> = None;
        let mut upload_custom: Option<PathBuf> = None;
        let mut import_fanart_paths: Vec<PathBuf> = Vec::new();
        let mut delete_fanart: Option<String> = None;
        let mut cancel = false;

        egui::Window::new("Choose Profile Avatar")
            .id(egui::Id::unique("profile_avatar_picker_modal"))
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .fade_in(false)
            .fade_out(false)
            .fixed_size(egui::vec2(640.0, 580.0))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .frame(modal_frame())
            .show(ctx, |ui| {
                // Dedicated Fan Art tab header.
                let bundled_fanart = &crate::ui::builtin_icons::BUNDLED_FANART;
                ui.horizontal(|ui| {
                    theme::draw_pill_badge(
                        ui,
                        &format!("Fan Art ({})", 1 + bundled_fanart.len() + fanart_files.len()),
                        theme::ACCENT_GOLD,
                    );
                    ui.label(
                        egui::RichText::new("Offline profile pictures • independent per profile")
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                    );
                });

                ui.add_space(10.0);

                // Top live preview strip (96×96 preview + actions).
                egui::Frame::new()
                    .fill(theme::GLASS_CARD)
                    .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (pv_label, pv_badge, pv_file, pv_fanart, pv_default) =
                                match &self.selection {
                                    AvatarSelection::Default => (
                                        "Default Avatar".to_owned(),
                                        "Bundled Artwork",
                                        None,
                                        None,
                                        true,
                                    ),
                                    AvatarSelection::FanArt(name) => {
                                        if let Some(art) =
                                            crate::ui::builtin_icons::find_bundled_fanart(name)
                                        {
                                            (
                                                art.label.to_owned(),
                                                "Bundled Fan Art",
                                                None,
                                                Some(name.as_str()),
                                                false,
                                            )
                                        } else {
                                            (
                                                "Fan Art Portrait".to_owned(),
                                                "Local Fan Art",
                                                None,
                                                Some(name.as_str()),
                                                false,
                                            )
                                        }
                                    }
                                    AvatarSelection::CustomCurrent => (
                                        "Custom Upload".to_owned(),
                                        "Profile Image",
                                        current_profile.avatar_file.as_deref(),
                                        None,
                                        current_profile.avatar_file.is_none(),
                                    ),
                                };

                            let _ = draw_avatar_or_placeholder(
                                ui,
                                images,
                                storage,
                                &AvatarDisplay {
                                    name: &pv_label,
                                    element: Element::Geo,
                                    filename: pv_file,
                                    fanart_filename: pv_fanart,
                                    catalog_key: None,
                                    use_default_avatar: pv_default,
                                    size: egui::vec2(96.0, 96.0),
                                    interactive: false,
                                    drop_highlighted: false,
                                },
                            );

                            ui.add_space(12.0);

                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 5.0;
                                ui.label(
                                    egui::RichText::new(pv_label)
                                        .size(17.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                                theme::draw_pill_badge(ui, pv_badge, theme::ACCENT_GOLD);
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
                                    if ui
                                        .add(theme::gold_button("+ Add Fan Art..."))
                                        .on_hover_text(
                                            "Import one or more local fan art images into your reusable offline Fan Art library",
                                        )
                                        .clicked()
                                    {
                                        import_fanart_paths =
                                            crate::ui::images::pick_image_files();
                                    }
                                    if ui
                                        .add(theme::subtle_button("Upload Custom Image..."))
                                        .on_hover_text("Use a custom image for this profile only")
                                        .clicked()
                                        && let Some(path) = pick_image_file()
                                    {
                                        upload_custom = Some(path);
                                    }
                                });
                            });
                        });
                    });

                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(
                        "Includes the Twilight Lumine default + 14 bundled fan art portraits. Add more local portraits anytime using + Add Fan Art above.",
                    )
                    .size(11.0)
                    .color(theme::TEXT_MUTED),
                );
                ui.add_space(10.0);

                // Responsive scrollable grid with ~15% larger tiles (84×84).
                let cell_size = 84.0_f32;
                let gap = 12.0_f32;
                let avail_w = ui.available_width().max(cell_size);
                let raw_cols = ((avail_w + gap) / (cell_size + gap)).floor().max(1.0);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "raw_cols >= 1.0 and bounded by modal width"
                )]
                let cols = raw_cols as usize;

                let mut tiles: Vec<Option<String>> =
                    Vec::with_capacity(1 + bundled_fanart.len() + fanart_files.len());
                tiles.push(None); // Tile 0: bundled default profile.jpg
                for art in bundled_fanart {
                    tiles.push(Some(format!(
                        "{}{}",
                        crate::ui::builtin_icons::BUNDLED_FANART_PREFIX,
                        art.id
                    )));
                }
                for name in &fanart_files {
                    tiles.push(Some(name.clone()));
                }

                egui::ScrollArea::vertical()
                    .id_salt("avatar_picker_fanart_scroll")
                    .max_height(310.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for chunk in tiles.chunks(cols) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for tile in chunk {
                                    let is_selected = match tile {
                                        None => self.selection == AvatarSelection::Default,
                                        Some(name) => {
                                            self.selection == AvatarSelection::FanArt(name.clone())
                                        }
                                    };
                                    let (rect, resp) = ui.allocate_exact_size(
                                        egui::vec2(cell_size, cell_size),
                                        egui::Sense::click(),
                                    );
                                    let radius = CornerRadius::same(12);
                                    let tile_id = match tile {
                                        None => ui.scope_id().with("fanart_default_tile"),
                                        Some(name) => ui.scope_id().with(("fanart_tile", name)),
                                    };
                                    let hover_t =
                                        ui.ctx().animate_bool_responsive(tile_id, resp.hovered());

                                    ui.painter().rect_filled(rect, radius, theme::BG_INPUT);

                                    let visible = ui.is_rect_visible(rect);
                                    let tex_info = if visible {
                                        match tile {
                                            None => images
                                                .get_or_load_default_avatar(ui.ctx())
                                                .map(|h| (h.id(), h.resolution_vec2())),
                                            Some(name) => images
                                                .get_or_load_fanart(ui.ctx(), storage, name)
                                                .map(|h| (h.id(), h.resolution_vec2())),
                                        }
                                    } else {
                                        None
                                    };

                                    if let Some((tex_id, tex_size)) = tex_info {
                                        draw_cover_image_clipped(
                                            ui,
                                            rect.shrink(1.5),
                                            CornerRadius::same(11),
                                            tex_id,
                                            tex_size,
                                            true,
                                            Color32::WHITE,
                                        );
                                    }

                                    let (border_w, border_col) = if is_selected {
                                        (2.4, theme::ACCENT_GOLD)
                                    } else if hover_t > 0.05 {
                                        (
                                            1.5,
                                            theme::lerp_color(
                                                theme::HAIRLINE_LIGHT,
                                                theme::ACCENT_GOLD,
                                                hover_t,
                                            ),
                                        )
                                    } else {
                                        (1.0, theme::HAIRLINE_LIGHT)
                                    };
                                    ui.painter().rect_stroke(
                                        rect,
                                        radius,
                                        Stroke::new(border_w, border_col),
                                        StrokeKind::Inside,
                                    );
                                    if is_selected {
                                        ui.painter().rect_stroke(
                                            rect.expand(1.5),
                                            CornerRadius::same(13),
                                            Stroke::new(
                                                1.0,
                                                theme::with_alpha(theme::ACCENT_GOLD, 110),
                                            ),
                                            StrokeKind::Outside,
                                        );
                                    }

                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    let bundled_art = tile.as_deref().and_then(
                                        crate::ui::builtin_icons::find_bundled_fanart,
                                    );
                                    let tip = match (tile, bundled_art) {
                                        (None, _) => {
                                            "Twilight Lumine (Default built-in artwork)".to_owned()
                                        }
                                        (Some(_), Some(art)) => {
                                            format!("{} — Bundled Fan Art", art.label)
                                        }
                                        (Some(name), None) => {
                                            format!("{name}\nRight-click to remove from gallery")
                                        }
                                    };
                                    if resp.clone().on_hover_text(tip).clicked() {
                                        self.selection = match tile {
                                            None => AvatarSelection::Default,
                                            Some(name) => AvatarSelection::FanArt(name.clone()),
                                        };
                                    }
                                    if let Some(name) = tile
                                        && bundled_art.is_none()
                                    {
                                        resp.context_menu(|ui| {
                                            if ui.button("Remove from Fan Art").clicked() {
                                                delete_fanart = Some(name.clone());
                                                ui.close();
                                            }
                                        });
                                    }
                                }
                            });
                            ui.add_space(gap);
                        }
                    });

                ui.add_space(10.0);
                draw_modal_hairline(ui);
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.add(theme::subtle_button("Use Default")).clicked() {
                        save_action = Some(AvatarSelection::Default);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::gold_button("Save Avatar")).clicked() {
                            save_action = Some(self.selection.clone());
                        }
                        if ui.add(theme::subtle_button("Cancel")).clicked() {
                            cancel = true;
                        }
                    });
                });
            });

        if !import_fanart_paths.is_empty() {
            let mut imported_last: Option<String> = None;
            let mut count = 0_usize;
            for path in import_fanart_paths {
                match storage.import_fanart_image(&path) {
                    Ok(name) => {
                        imported_last = Some(name);
                        count += 1;
                        *last_error = None;
                    }
                    Err(err) => {
                        *last_error = Some(err.to_string());
                    }
                }
            }
            if let Some(name) = imported_last {
                self.selection = AvatarSelection::FanArt(name);
                return Some(format!("Added {count} image(s) to Fan Art library"));
            }
        }

        if let Some(name) = delete_fanart
            && !name.starts_with(crate::ui::builtin_icons::BUNDLED_FANART_PREFIX)
        {
            if state.is_fanart_referenced(&name) {
                for p in &mut state.profiles {
                    if p.profile.avatar_fanart_file.as_deref() == Some(name.as_str()) {
                        p.profile.avatar_fanart_file = None;
                    }
                }
                *dirty = true;
            }
            images.evict_fanart(&name);
            storage.delete_fanart_if_exists(&name);
            if self.selection == AvatarSelection::FanArt(name) {
                self.selection = AvatarSelection::Default;
            }
            return Some("Removed image from Fan Art library".to_owned());
        }

        if let Some(path) = upload_custom {
            match storage.import_image(&path) {
                Ok(filename) => {
                    let old_opt = {
                        let profile = &mut state.active_profile_mut().profile;
                        profile.avatar_catalog_id = None;
                        profile.avatar_fanart_file = None;
                        profile.avatar_file.replace(filename)
                    };
                    if let Some(old) = old_opt
                        && !state.is_image_referenced(&old)
                    {
                        images.evict(&old);
                        storage.delete_image_if_exists(&old);
                    }
                    *dirty = true;
                    *last_error = None;
                    self.open = false;
                    return Some("Updated custom profile avatar".to_owned());
                }
                Err(err) => {
                    *last_error = Some(err.to_string());
                }
            }
        }

        if let Some(choice) = save_action {
            let toast = match choice {
                AvatarSelection::Default => {
                    let old_opt = {
                        let profile = &mut state.active_profile_mut().profile;
                        profile.avatar_catalog_id = None;
                        profile.avatar_fanart_file = None;
                        profile.avatar_file.take()
                    };
                    if let Some(old) = old_opt
                        && !state.is_image_referenced(&old)
                    {
                        images.evict(&old);
                        storage.delete_image_if_exists(&old);
                    }
                    "Switched to default profile avatar".to_owned()
                }
                AvatarSelection::FanArt(name) => {
                    let old_opt = {
                        let profile = &mut state.active_profile_mut().profile;
                        profile.avatar_catalog_id = None;
                        profile.avatar_fanart_file = Some(name);
                        profile.avatar_file.take()
                    };
                    if let Some(old) = old_opt
                        && !state.is_image_referenced(&old)
                    {
                        images.evict(&old);
                        storage.delete_image_if_exists(&old);
                    }
                    "Updated profile avatar from Fan Art library".to_owned()
                }
                AvatarSelection::CustomCurrent => "Kept current custom profile avatar".to_owned(),
            };
            *dirty = true;
            self.open = false;
            return Some(toast);
        }

        if cancel || !is_open {
            self.open = false;
        }
        None
    }
}

fn resolve_profile_avatar(
    profile: &crate::domain::model::UserProfile,
) -> (Element, Option<&str>, Option<&str>, Option<&str>, bool) {
    if let Some(file) = profile.avatar_file.as_deref() {
        return (Element::Geo, Some(file), None, None, false);
    }
    if let Some(fan) = profile.avatar_fanart_file.as_deref() {
        return (Element::Geo, None, Some(fan), None, false);
    }
    if let Some(cid) = profile.avatar_catalog_id.as_deref()
        && let Some(entry) = embedded_catalog().find_character(cid)
    {
        return (
            entry.element,
            None,
            None,
            Some(entry.poster_key.as_str()),
            false,
        );
    }
    (Element::Geo, None, None, None, true)
}

const fn rarity_rank(rarity: StarRarity) -> u8 {
    match rarity {
        StarRarity::Five => 5,
        StarRarity::Four => 4,
        StarRarity::Three => 3,
        StarRarity::Two => 2,
        StarRarity::One => 1,
    }
}

const fn rarity_stars(rarity: StarRarity) -> &'static str {
    match rarity {
        StarRarity::Five => "★★★★★",
        StarRarity::Four => "★★★★",
        StarRarity::Three => "★★★",
        StarRarity::Two => "★★",
        StarRarity::One => "★",
    }
}

fn modal_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::GLASS_MODAL)
        .stroke(Stroke::new(1.0, theme::HAIRLINE_LIGHT))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
}

fn draw_modal_hairline(ui: &mut egui::Ui) {
    let width = ui.available_width().max(8.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme::HAIRLINE_LIGHT);
}
