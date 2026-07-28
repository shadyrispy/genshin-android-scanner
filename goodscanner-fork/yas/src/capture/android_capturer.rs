// goodscanner-fork/yas/src/capture/android_capturer.rs

use crate::capture::Capturer;
use crate::positioning::Rect;
use anyhow::Result;
use image::RgbImage;
use std::sync::Arc;

/// 通过 PlatformControl 回调获取 Android 截图。
///
/// Kotlin 侧的 AccessibilityService.takeScreenshot() 返回全屏 RGBA 像素，
/// 此 struct 接收字节后按 Rect 裁剪返回指定区域的 RgbImage。
pub struct AndroidCapturer {
    platform: Arc<dyn crate::platform::PlatformControl>,
    screen_size: (u32, u32),
}

impl AndroidCapturer {
    pub fn new(platform: Arc<dyn crate::platform::PlatformControl>) -> Self {
        let screen_size = platform.get_screen_size();
        Self { platform, screen_size }
    }

    pub fn screen_size(&self) -> (u32, u32) {
        self.screen_size
    }
}

impl Capturer<RgbImage> for AndroidCapturer {
    fn capture_rect(&self, rect: Rect<i32>) -> Result<RgbImage> {
        let rgba = self.platform.capture_screen();
        let (w, h) = self.screen_size;

        // 将 RGBA 字节转换为 RgbImage
        let img = image::RgbaImage::from_raw(w, h, rgba.clone())
            .ok_or_else(|| anyhow::anyhow!("截图数据尺寸不匹配: {}x{} 但收到 {} 字节", w, h, rgba.len()))?;

        // 裁剪区域（Rect<i32> 允许负数，裁剪前 clamp 到有效范围）
        let left = rect.left.max(0) as u32;
        let top = rect.top.max(0) as u32;
        let width = (rect.width as u32).min(w.saturating_sub(left));
        let height = (rect.height as u32).min(h.saturating_sub(top));

        let cropped = image::imageops::crop_imm(
            &image::DynamicImage::ImageRgba8(img),
            left,
            top,
            width,
            height,
        )
        .to_image();

        Ok(image::DynamicImage::ImageRgba8(cropped).to_rgb8())
    }
}