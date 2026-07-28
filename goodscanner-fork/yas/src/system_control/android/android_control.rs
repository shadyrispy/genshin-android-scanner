// goodscanner-fork/yas/src/system_control/android/android_control.rs

use std::sync::Arc;
use crate::platform::PlatformControl;
use crate::common::key::Key;

/// Android 平台的输入控制实现。
///
/// 所有操作委托给 PlatformControl 回调接口，
/// 最终由 Kotlin 侧的 AccessibilityService.dispatchGesture() 执行。
pub struct AndroidControl {
    platform: Arc<dyn PlatformControl>,
}

impl AndroidControl {
    pub fn new(platform: Arc<dyn PlatformControl>) -> Self {
        Self { platform }
    }

    pub fn click_at(&self, x: f64, y: f64) {
        self.platform.click_at(x, y);
    }

    pub fn scroll(&self, amount: i32) {
        self.platform.scroll(amount);
    }

    pub fn key_press(&self, key: Key) {
        self.platform.key_press(key);
    }

    pub fn get_screen_size(&self) -> (u32, u32) {
        self.platform.get_screen_size()
    }
}