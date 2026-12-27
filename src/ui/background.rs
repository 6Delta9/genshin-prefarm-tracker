//! Cached full-window wallpaper engine with asynchronous Gaussian-like blur.

use std::sync::{Arc, mpsc};

use egui::{Color32, CornerRadius, TextureHandle, TextureOptions};
use image::imageops::FilterType;

use crate::domain::catalog::embedded_catalog;
use crate::domain::model::{BackgroundSettings, Element};
use crate::storage::AppStorage;
use crate::ui::{catalog_assets, images, theme};

/// Embedded default atmospheric wallpaper used when no custom wallpaper is configured.
pub const DEFAULT_WALLPAPER_JPG: &[u8] = include_bytes!("../../assets/default_wallpaper.jpg");

const MAX_WORKING_WIDTH: u32 = 960;
const MAX_WORKING_HEIGHT: u32 = 540;
const DEFAULT_BRIGHTNESS: f32 = 0.90;
const DEFAULT_OVERLAY_OPACITY: f32 = 0.35;

#[derive(Debug, Clone, PartialEq, Eq)]
enum SourceKey {
    DefaultWallpaper,
    CatalogCharacter(String),
    Custom(String),
}

impl SourceKey {
    fn texture_label(&self, blur_step: u8) -> String {
        match self {
            Self::DefaultWallpaper => format!("wallpaper:__default__:{blur_step}"),
            Self::CatalogCharacter(id) => format!("wallpaper:char:{id}:{blur_step}"),
            Self::Custom(name) => format!("wallpaper:custom:{name}:{blur_step}"),
        }
    }
}

type BlurJobResult = (SourceKey, u8, image::RgbaImage);

enum SourceImage {
    Loaded {
        key: SourceKey,
        working: Arc<image::RgbaImage>,
    },
    Failed {
        key: SourceKey,
    },
}

struct ActiveTexture {
    key: SourceKey,
    blur_step: u8,
    handle: TextureHandle,
}

/// Manages decoded wallpaper memory, background blur jobs, and GPU texture caching.
#[derive(Default)]
pub struct BackgroundCache {
    source: Option<SourceImage>,
    active_texture: Option<ActiveTexture>,
    pending_key: Option<(SourceKey, u8)>,
    result_rx: Option<mpsc::Receiver<BlurJobResult>>,
}

impl BackgroundCache {
    /// Clears cached source pixels, active GPU texture, and any in-flight blur subscription.
    pub fn invalidate(&mut self) {
        self.source = None;
        self.active_texture = None;
        self.pending_key = None;
        self.result_rx = None;
    }

    /// Paints the active wallpaper (custom or embedded default) onto the background layer.
    pub fn paint(
        &mut self,
        ctx: &egui::Context,
        rect: egui::Rect,
        storage: &AppStorage,
        settings: &BackgroundSettings,
    ) {
        if !rect.is_positive() {
            return;
        }

        let painter = ctx.layer_painter(egui::LayerId::background());
        let blur_step = quantize_blur(settings.blur_strength);
        let brightness = if settings.brightness.is_nan() {
            DEFAULT_BRIGHTNESS
        } else {
            settings.brightness.clamp(
                BackgroundSettings::MIN_BRIGHTNESS,
                BackgroundSettings::MAX_BRIGHTNESS,
            )
        };
        let overlay_opacity = if settings.overlay_opacity.is_nan() {
            DEFAULT_OVERLAY_OPACITY
        } else {
            settings.overlay_opacity.clamp(
                BackgroundSettings::MIN_OVERLAY_OPACITY,
                BackgroundSettings::MAX_OVERLAY_OPACITY,
            )
        };

        let key = if let Some(filename) = settings.wallpaper_file.as_deref() {
            SourceKey::Custom(filename.to_owned())
        } else if let Some(char_id) = settings.wallpaper_catalog_id.as_deref() {
            SourceKey::CatalogCharacter(char_id.to_owned())
        } else {
            SourceKey::DefaultWallpaper
        };

        self.poll_blur_result(ctx, &key);
        let target_ready = self
            .active_texture
            .as_ref()
            .is_some_and(|tex| tex.key == key && tex.blur_step == blur_step);
        if target_ready {
            // Release decoded CPU pixels once the matching GPU texture is active.
            self.source = None;
        } else {
            self.ensure_source_loaded(storage, &key);
            self.ensure_texture_target(ctx, &key, blur_step);
        }

        if let Some(active) = self.active_texture.as_ref().filter(|tex| tex.key == key) {
            paint_wallpaper_texture(&painter, rect, &active.handle, brightness, overlay_opacity);
        } else {
            paint_fallback_backdrop(&painter, rect, brightness, overlay_opacity);
        }
    }

    fn ensure_source_loaded(&mut self, storage: &AppStorage, key: &SourceKey) {
        let matches_current = match self.source.as_ref() {
            Some(SourceImage::Loaded { key: cur, .. } | SourceImage::Failed { key: cur }) => {
                cur == key
            }
            None => false,
        };
        if matches_current {
            return;
        }

        // Switching wallpapers invalidates stale textures and in-flight blur jobs.
        if self
            .active_texture
            .as_ref()
            .is_some_and(|tex| &tex.key != key)
        {
            self.active_texture = None;
        }
        self.pending_key = None;
        self.result_rx = None;

        self.source = Some(match load_working_copy(storage, key) {
            Some(working) => SourceImage::Loaded {
                key: key.clone(),
                working: Arc::new(working),
            },
            None => SourceImage::Failed { key: key.clone() },
        });
    }

    fn poll_blur_result(&mut self, ctx: &egui::Context, current_key: &SourceKey) {
        let recv_outcome = self
            .result_rx
            .as_ref()
            .map(std::sync::mpsc::Receiver::try_recv);

        match recv_outcome {
            Some(Ok((res_key, res_step, rgba))) => {
                self.pending_key = None;
                self.result_rx = None;
                if &res_key == current_key {
                    let handle = upload_rgba_texture(ctx, &res_key, res_step, &rgba);
                    self.active_texture = Some(ActiveTexture {
                        key: res_key,
                        blur_step: res_step,
                        handle,
                    });
                    self.source = None;
                }
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.pending_key = None;
                self.result_rx = None;
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => {}
        }
    }

    fn ensure_texture_target(&mut self, ctx: &egui::Context, key: &SourceKey, blur_step: u8) {
        let already_active = self
            .active_texture
            .as_ref()
            .is_some_and(|tex| &tex.key == key && tex.blur_step == blur_step);
        if already_active {
            return;
        }

        let Some(SourceImage::Loaded { working, .. }) = self.source.as_ref() else {
            return;
        };

        if blur_step == 0 {
            self.pending_key = None;
            self.result_rx = None;
            let handle = upload_rgba_texture(ctx, key, 0, working);
            self.active_texture = Some(ActiveTexture {
                key: key.clone(),
                blur_step: 0,
                handle,
            });
            self.source = None;
            return;
        }

        // Keep at most one in-flight blur job so rapid slider drags coalesce automatically.
        if self.pending_key.is_some() {
            return;
        }

        let working_clone = Arc::clone(working);
        let target_key = key.clone();
        let sigma = f32::from(blur_step) * 0.5;
        let worker_ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let blurred = blur_working_copy(&working_clone, sigma);
            let _ = tx.send((target_key, blur_step, blurred));
            worker_ctx.request_repaint();
        });

        self.pending_key = Some((key.clone(), blur_step));
        self.result_rx = Some(rx);
    }
}

fn load_working_copy(storage: &AppStorage, key: &SourceKey) -> Option<image::RgbaImage> {
    let img = match key {
        SourceKey::DefaultWallpaper => image::load_from_memory(DEFAULT_WALLPAPER_JPG).ok()?,
        SourceKey::CatalogCharacter(char_id) => {
            return compose_catalog_character_wallpaper(char_id);
        }
        SourceKey::Custom(filename) => {
            let path = storage.resolve_image_path(filename)?;
            image::open(&path).ok()?
        }
    };
    if img.width() == 0 || img.height() == 0 {
        return None;
    }

    let resized = if img.width() > MAX_WORKING_WIDTH || img.height() > MAX_WORKING_HEIGHT {
        img.resize(MAX_WORKING_WIDTH, MAX_WORKING_HEIGHT, FilterType::Triangle)
    } else {
        img
    };
    Some(resized.to_rgba8())
}

/// Composes a `960x540` atmospheric wallpaper featuring a bundled catalog character on the right.
fn compose_catalog_character_wallpaper(char_id: &str) -> Option<image::RgbaImage> {
    let catalog_char = embedded_catalog().find_character(char_id);
    let poster_key =
        catalog_char.map_or_else(|| format!("char:{char_id}"), |c| c.poster_key.clone());
    let element = catalog_char.map_or(Element::Unknown, |c| c.element);
    let palette = theme::element_palette(element);

    let bytes = catalog_assets::get_catalog_asset_bytes(&poster_key)?;
    let decoded = image::load_from_memory(bytes).ok()?;
    if decoded.width() == 0 || decoded.height() == 0 {
        return None;
    }

    let mut canvas = image::RgbaImage::new(MAX_WORKING_WIDTH, MAX_WORKING_HEIGHT);
    #[expect(clippy::cast_precision_loss, reason = "960 and 540 fit exactly in f32")]
    let (w_f, h_f) = (MAX_WORKING_WIDTH as f32, MAX_WORKING_HEIGHT as f32);

    let top_rgb = (
        f32::from(palette.top.r()),
        f32::from(palette.top.g()),
        f32::from(palette.top.b()),
    );
    let mid_rgb = (
        f32::from(palette.mid.r()),
        f32::from(palette.mid.g()),
        f32::from(palette.mid.b()),
    );
    let bot_rgb = (
        f32::from(palette.bottom.r()),
        f32::from(palette.bottom.g()),
        f32::from(palette.bottom.b()),
    );
    let glow_rgb = (
        f32::from(palette.glow.r()),
        f32::from(palette.glow.g()),
        f32::from(palette.glow.b()),
    );

    // Rich nocturnal elemental backdrop with a luminous halo behind the right-side portrait.
    for (x, y, pixel) in canvas.enumerate_pixels_mut() {
        #[expect(clippy::cast_precision_loss, reason = "dimensions <= 960")]
        let fx = x as f32;
        #[expect(clippy::cast_precision_loss, reason = "dimensions <= 540")]
        let fy = y as f32;
        let vt = (fy / h_f).clamp(0.0, 1.0);
        let ht = (fx / w_f).clamp(0.0, 1.0);

        let dark_mix = 0.22 + 0.42 * ht;
        let base_r = (top_rgb.0 * (1.0 - vt) + bot_rgb.0 * vt) * dark_mix + 11.0 * (1.0 - dark_mix);
        let base_g = (top_rgb.1 * (1.0 - vt) + bot_rgb.1 * vt) * dark_mix + 14.0 * (1.0 - dark_mix);
        let base_b = (top_rgb.2 * (1.0 - vt) + bot_rgb.2 * vt) * dark_mix + 22.0 * (1.0 - dark_mix);

        let mid_lift = ((1.0 - (vt - 0.38).abs() * 2.1).max(0.0)) * (0.10 + 0.24 * ht);
        let mut r = base_r + mid_rgb.0 * mid_lift;
        let mut g = base_g + mid_rgb.1 * mid_lift;
        let mut b = base_b + mid_rgb.2 * mid_lift;

        let dx = (fx - 710.0) / 340.0;
        let dy = (fy - 280.0) / 290.0;
        let dist2 = dx * dx + dy * dy;
        if dist2 < 1.0 {
            let glow = (1.0 - dist2) * (1.0 - dist2);
            r += glow_rgb.0 * 0.30 * glow;
            g += glow_rgb.1 * 0.30 * glow;
            b += glow_rgb.2 * 0.30 * glow;
        }

        *pixel = image::Rgba([to_u8_rounded(r), to_u8_rounded(g), to_u8_rounded(b), 255]);
    }

    // Scale 256x256 square bust cleanly on the right side without cropping heads or stretching.
    let target_box = 496_u32;
    let resized = decoded
        .resize(target_box, target_box, FilterType::Lanczos3)
        .to_rgba8();
    let art_w = resized.width();
    let art_h = resized.height();
    let origin_x = (MAX_WORKING_WIDTH.saturating_sub(art_w)).saturating_sub(36);
    let origin_y = MAX_WORKING_HEIGHT.saturating_sub(art_h);
    #[expect(clippy::cast_precision_loss, reason = "resized art_w <= 496")]
    let feather_w = (art_w as f32 * 0.14).max(1.0);

    for (sx, sy, src_px) in resized.enumerate_pixels() {
        let dx = origin_x.saturating_add(sx);
        let dy = origin_y.saturating_add(sy);
        if dx >= MAX_WORKING_WIDTH || dy >= MAX_WORKING_HEIGHT {
            continue;
        }

        let src_a = f32::from(src_px[3]) / 255.0;
        if src_a <= 0.001 {
            continue;
        }

        #[expect(clippy::cast_precision_loss, reason = "sx <= 496")]
        let left_fade = (sx as f32 / feather_w).clamp(0.0, 1.0);
        let smooth_fade = left_fade * left_fade * (3.0 - 2.0 * left_fade);
        let a = src_a * smooth_fade;

        let dst_px = canvas.get_pixel_mut(dx, dy);
        let out_r = f32::from(src_px[0]) * a + f32::from(dst_px[0]) * (1.0 - a);
        let out_g = f32::from(src_px[1]) * a + f32::from(dst_px[1]) * (1.0 - a);
        let out_b = f32::from(src_px[2]) * a + f32::from(dst_px[2]) * (1.0 - a);
        *dst_px = image::Rgba([
            to_u8_rounded(out_r),
            to_u8_rounded(out_g),
            to_u8_rounded(out_b),
            255,
        ]);
    }

    Some(canvas)
}

fn upload_rgba_texture(
    ctx: &egui::Context,
    key: &SourceKey,
    blur_step: u8,
    rgba: &image::RgbaImage,
) -> TextureHandle {
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    ctx.load_texture(
        key.texture_label(blur_step),
        color_image,
        TextureOptions::LINEAR,
    )
}

fn paint_wallpaper_texture(
    painter: &egui::Painter,
    rect: egui::Rect,
    handle: &TextureHandle,
    brightness: f32,
    overlay_opacity: f32,
) {
    let uv = images::compute_cover_uv(handle.resolution_vec2(), rect.size(), false);
    let tint_level = to_u8_rounded(brightness.clamp(0.25, 1.0) * 255.0);
    let tint = Color32::from_rgb(tint_level, tint_level, tint_level);
    painter.image(handle.id(), rect, uv, tint);

    if brightness > 1.0 {
        let wash_alpha = to_u8_rounded((brightness - 1.0).clamp(0.0, 0.25) * 220.0);
        if wash_alpha > 0 {
            painter.rect_filled(
                rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(255, 255, 255, wash_alpha),
            );
        }
    }

    let scrim_alpha = to_u8_rounded(overlay_opacity * 255.0);
    painter.rect_filled(
        rect,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(10, 13, 21, scrim_alpha),
    );

    // Subtle top and bottom edge vignettes keep chrome grounded against bright artwork.
    let top_h = (rect.height() * 0.22).clamp(48.0, 180.0).min(rect.height());
    let top_rect = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), top_h));
    theme::paint_vertical_gradient(
        painter,
        top_rect,
        Color32::from_rgba_unmultiplied(6, 9, 15, 110),
        Color32::from_rgba_unmultiplied(6, 9, 15, 0),
    );

    let bot_h = (rect.height() * 0.28).clamp(64.0, 220.0).min(rect.height());
    let bot_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.bottom() - bot_h),
        egui::vec2(rect.width(), bot_h),
    );
    theme::paint_vertical_gradient(
        painter,
        bot_rect,
        Color32::from_rgba_unmultiplied(6, 9, 15, 0),
        Color32::from_rgba_unmultiplied(6, 9, 15, 145),
    );
}

fn paint_fallback_backdrop(
    painter: &egui::Painter,
    rect: egui::Rect,
    brightness: f32,
    overlay_opacity: f32,
) {
    theme::paint_default_celestial_backdrop(painter, rect, brightness);
    let alpha = to_u8_rounded((overlay_opacity - 0.20).clamp(0.0, 0.70) * 140.0);
    if alpha > 0 {
        painter.rect_filled(
            rect,
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(8, 10, 16, alpha),
        );
    }
}

fn quantize_blur(sigma: f32) -> u8 {
    if sigma.is_nan() {
        return 0;
    }
    let scaled = (sigma.clamp(0.0, 24.0) * 2.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0.0..=24.0 and doubled, guaranteed within 0..=48"
    )]
    {
        scaled as u8
    }
}

fn blur_working_copy(working: &image::RgbaImage, sigma: f32) -> image::RgbaImage {
    if sigma <= 0.0 || sigma.is_nan() {
        return working.clone();
    }
    image::imageops::fast_blur(working, sigma)
}

fn to_u8_rounded(value: f32) -> u8 {
    if value.is_nan() {
        return 0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "value is rounded and clamped to 0.0..=255.0"
    )]
    {
        value.round().clamp(0.0, 255.0) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn default_wallpaper_jpg_decodes_cleanly() {
        let Ok(img) = image::load_from_memory(DEFAULT_WALLPAPER_JPG) else {
            panic!("embedded DEFAULT_WALLPAPER_JPG failed to decode");
        };
        assert!(img.width() > 0 && img.height() > 0);
        assert_eq!((img.width(), img.height()), (1600, 900));
    }

    #[test]
    fn compose_catalog_character_wallpaper_produces_canvas() {
        let Some(first) = embedded_catalog().characters.first() else {
            panic!("embedded catalog must include at least one character");
        };
        let Some(composed) = compose_catalog_character_wallpaper(&first.id) else {
            panic!("expected catalog character wallpaper composition to succeed");
        };
        assert_eq!(
            composed.dimensions(),
            (MAX_WORKING_WIDTH, MAX_WORKING_HEIGHT)
        );
    }

    #[test]
    fn quantize_blur_clamps_and_rounds_half_steps() {
        assert_eq!(quantize_blur(0.0), 0);
        assert_eq!(quantize_blur(8.0), 16);
        assert_eq!(quantize_blur(8.25), 17);
        assert_eq!(quantize_blur(24.0), 48);
        assert_eq!(quantize_blur(-5.0), 0);
        assert_eq!(quantize_blur(99.0), 48);
        assert_eq!(quantize_blur(f32::NAN), 0);
    }

    #[test]
    fn invalidate_clears_cached_state() {
        let img = RgbaImage::from_pixel(4, 4, Rgba([20, 40, 80, 255]));
        let (_tx, rx) = mpsc::channel();
        let mut cache = BackgroundCache {
            source: Some(SourceImage::Loaded {
                key: SourceKey::Custom("wall.png".to_owned()),
                working: Arc::new(img),
            }),
            active_texture: None,
            pending_key: Some((SourceKey::Custom("wall.png".to_owned()), 16)),
            result_rx: Some(rx),
        };

        cache.invalidate();

        assert!(cache.source.is_none());
        assert!(cache.active_texture.is_none());
        assert!(cache.pending_key.is_none());
        assert!(cache.result_rx.is_none());
    }

    #[test]
    fn blur_working_copy_preserves_dimensions() {
        let mut img = RgbaImage::from_pixel(24, 16, Rgba([10, 20, 30, 255]));
        img.put_pixel(12, 8, Rgba([250, 220, 140, 255]));

        let blurred = blur_working_copy(&img, 3.0);
        assert_eq!(blurred.dimensions(), (24, 16));
        assert_ne!(blurred.get_pixel(12, 8), img.get_pixel(12, 8));

        let unblurred = blur_working_copy(&img, 0.0);
        assert_eq!(unblurred.dimensions(), (24, 16));
        assert_eq!(unblurred.get_pixel(12, 8), img.get_pixel(12, 8));
    }
}
