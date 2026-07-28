#[cfg(target_os = "windows")]
use crate::capture::WindowsCapturer;
#[cfg(target_os = "windows")]
pub type GenericCapturer = WindowsCapturer;

#[cfg(all(target_os = "linux", feature = "capturer_libwayshot"))]
use crate::capture::LibwayshotCapturer;
#[cfg(all(target_os = "linux", feature = "capturer_libwayshot"))]
pub type GenericCapturer = LibwayshotCapturer;

#[cfg(all(
    target_os = "linux",
    feature = "capturer_screenshots",
    not(feature = "capturer_libwayshot")
))]
use crate::capture::ScreenshotsCapturer;
#[cfg(all(
    target_os = "linux",
    feature = "capturer_screenshots",
    not(feature = "capturer_libwayshot")
))]
pub type GenericCapturer = ScreenshotsCapturer;

/// Fallback when no platform capturer is available (e.g. host build for metadata extraction).
#[cfg(not(any(
    target_os = "windows",
    target_os = "android",
    all(target_os = "linux", feature = "capturer_libwayshot"),
    all(target_os = "linux", feature = "capturer_screenshots"),
)))]
pub struct GenericCapturer;

#[cfg(not(any(
    target_os = "windows",
    target_os = "android",
    all(target_os = "linux", feature = "capturer_libwayshot"),
    all(target_os = "linux", feature = "capturer_screenshots"),
)))]
impl GenericCapturer {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self)
    }
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "android",
    all(target_os = "linux", feature = "capturer_libwayshot"),
    all(target_os = "linux", feature = "capturer_screenshots"),
)))]
impl crate::capture::Capturer<image::RgbImage> for GenericCapturer {
    fn capture_rect(&self, _rect: crate::positioning::Rect<i32>) -> anyhow::Result<image::RgbImage> {
        anyhow::bail!("GenericCapturer fallback: no platform capturer available")
    }
}

// #[cfg(target_os = "macos")]
// pub type GenericCapturer =
