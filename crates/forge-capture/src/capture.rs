//! Screen capture functionality

use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::Utc;
use forge_core::{ActionType, TutorialStep};
use image::{DynamicImage, ImageFormat, RgbaImage};
use screenshots::Screen;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::Instant;
use tracing::{debug, info};

/// Maximum width for thumbnail (for preview and base64)
const MAX_PREVIEW_WIDTH: u32 = 800;
/// JPEG quality for preview (0-100)
const JPEG_QUALITY: u8 = 75;
/// Minimum interval between captures in milliseconds
const MIN_CAPTURE_INTERVAL_MS: u128 = 800;

/// Screen capturer that takes screenshots
pub struct ScreenCapturer {
    output_dir: PathBuf,
    last_capture_time: Option<Instant>,
    last_image_hash: Option<u64>,
}

impl ScreenCapturer {
    pub fn new(output_dir: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&output_dir)
            .context("Failed to create output directory")?;
        Ok(Self {
            output_dir,
            last_capture_time: None,
            last_image_hash: None,
        })
    }

    /// Check if enough time has passed since last capture (debounce)
    pub fn should_capture(&self) -> bool {
        match self.last_capture_time {
            Some(last) => last.elapsed().as_millis() >= MIN_CAPTURE_INTERVAL_MS,
            None => true,
        }
    }

    /// Compute a simple perceptual hash of the image for deduplication
    fn compute_image_hash(image: &RgbaImage) -> u64 {
        // Simple average hash: resize to 8x8, convert to grayscale, compare to mean
        let small = image::imageops::resize(image, 8, 8, image::imageops::FilterType::Nearest);
        let gray: Vec<u8> = small.pixels().map(|p| {
            ((p[0] as u32 + p[1] as u32 + p[2] as u32) / 3) as u8
        }).collect();

        let mean: u32 = gray.iter().map(|&v| v as u32).sum::<u32>() / gray.len() as u32;

        let mut hash: u64 = 0;
        for (i, &val) in gray.iter().enumerate() {
            if (val as u32) > mean {
                hash |= 1 << i;
            }
        }
        hash
    }

    /// Calculate hamming distance between two hashes
    fn hash_distance(h1: u64, h2: u64) -> u32 {
        (h1 ^ h2).count_ones()
    }

    /// Check if image is similar to last captured (returns true if too similar)
    pub fn is_duplicate(&self, new_hash: u64) -> bool {
        match self.last_image_hash {
            Some(old_hash) => Self::hash_distance(old_hash, new_hash) < 5, // Less than 5 bits different
            None => false,
        }
    }

    /// Capture the primary monitor
    pub fn capture_primary(&mut self) -> Result<TutorialStep> {
        let screens = Screen::all()?;
        let primary = screens
            .into_iter()
            .find(|s| s.display_info.is_primary)
            .or_else(|| Screen::all().ok()?.into_iter().next())
            .context("No screen found")?;

        self.capture_screen_force(&primary, ActionType::Manual)
    }

    /// Capture primary for auto-capture (with deduplication)
    pub fn capture_primary_auto(&mut self) -> Result<TutorialStep> {
        // Check debounce
        if !self.should_capture() {
            return Err(anyhow::anyhow!("Too soon since last capture"));
        }

        let screens = Screen::all()?;
        let primary = screens
            .into_iter()
            .find(|s| s.display_info.is_primary)
            .or_else(|| Screen::all().ok()?.into_iter().next())
            .context("No screen found")?;

        self.capture_screen(&primary, ActionType::Click)
    }

    /// Capture a specific screen (with deduplication)
    pub fn capture_screen(&mut self, screen: &Screen, action_type: ActionType) -> Result<TutorialStep> {
        info!("Capturing screen: {:?}", screen.display_info);

        let image = screen.capture()?;
        let timestamp = Utc::now();
        let filename = format!("screenshot_{}.png", timestamp.format("%Y%m%d_%H%M%S_%3f"));
        let filepath = self.output_dir.join(&filename);

        // Convert to RgbaImage
        let rgba_image = RgbaImage::from_raw(
            image.width(),
            image.height(),
            image.into_raw(),
        ).context("Failed to create image from raw bytes")?;

        // Compute hash for deduplication
        let new_hash = Self::compute_image_hash(&rgba_image);
        if self.is_duplicate(new_hash) {
            debug!("Skipping duplicate screenshot");
            return Err(anyhow::anyhow!("Duplicate screenshot detected"));
        }

        // Save full resolution to file (use JPEG for faster saving)
        let filepath_jpg = self.output_dir.join(format!("screenshot_{}.jpg", timestamp.format("%Y%m%d_%H%M%S_%3f")));
        let dynamic_image = DynamicImage::ImageRgba8(rgba_image.clone());
        dynamic_image.save(&filepath_jpg)?;
        debug!("Screenshot saved to: {:?}", filepath_jpg);

        // Create smaller preview for base64 (much faster to encode/transfer)
        let base64_data = self.image_to_base64_optimized(&dynamic_image)?;

        // Update state
        self.last_capture_time = Some(Instant::now());
        self.last_image_hash = Some(new_hash);

        let mut step = TutorialStep::new(filepath_jpg.to_string_lossy().to_string());
        step.screenshot_base64 = Some(base64_data);
        step.action_type = action_type;
        step.timestamp = timestamp;

        Ok(step)
    }

    /// Capture without deduplication check (for manual capture)
    pub fn capture_screen_force(&mut self, screen: &Screen, action_type: ActionType) -> Result<TutorialStep> {
        // Reset dedup state so force capture always works
        self.last_image_hash = None;
        self.capture_screen(screen, action_type)
    }

    /// Capture with click position
    pub fn capture_with_click(&mut self, x: i32, y: i32, action_type: ActionType) -> Result<TutorialStep> {
        let mut step = self.capture_primary()?;
        step.click_position = Some((x, y));
        step.action_type = action_type;
        Ok(step)
    }

    /// Get all available screens
    pub fn list_screens() -> Result<Vec<ScreenInfo>> {
        let screens = Screen::all()?;
        Ok(screens
            .into_iter()
            .map(|s| ScreenInfo {
                name: format!("Display {}", s.display_info.id),
                width: s.display_info.width,
                height: s.display_info.height,
                is_primary: s.display_info.is_primary,
            })
            .collect())
    }

    /// Optimized base64 encoding: resize + JPEG for much smaller/faster output
    fn image_to_base64_optimized(&self, image: &DynamicImage) -> Result<String> {
        // Resize to max width while maintaining aspect ratio
        let resized = if image.width() > MAX_PREVIEW_WIDTH {
            let ratio = MAX_PREVIEW_WIDTH as f32 / image.width() as f32;
            let new_height = (image.height() as f32 * ratio) as u32;
            image.resize(MAX_PREVIEW_WIDTH, new_height, image::imageops::FilterType::Triangle)
        } else {
            image.clone()
        };

        // Encode as JPEG (much faster than PNG)
        let mut buffer = Cursor::new(Vec::new());
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buffer, JPEG_QUALITY);
        resized.write_with_encoder(encoder)?;
        Ok(STANDARD.encode(buffer.into_inner()))
    }
}

/// Information about a screen
#[derive(Debug, Clone, serde::Serialize)]
pub struct ScreenInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_screens() {
        let screens = ScreenCapturer::list_screens();
        assert!(screens.is_ok());
    }
}
