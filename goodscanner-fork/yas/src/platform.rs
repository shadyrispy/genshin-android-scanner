// goodscanner-fork/yas/src/platform.rs
//
// 平台控制抽象 trait，由 Android 适配器（AndroidCapturer、AndroidGenshinGameController、
// AndroidControl）委托调用。Kotlin 侧通过 BoltFFI 桥接实现此 trait 的方法。
//
// 此 trait 与 BoltFFI 桥接的 PlatformControl 一一对应，
// 适配器（rust/src/platform_bridge.rs）负责将 BoltFFI #[export] trait 转换为
// 本 trait 的 Arc<dyn PlatformControl>。

use crate::common::key::Key;

/// 平台控制抽象，屏蔽 Android/Kotlin 与 Rust 之间的调用边界。
pub trait PlatformControl: Send + Sync {
    /// 截取全屏，返回 RGBA 格式的像素字节
    fn capture_screen(&self) -> Vec<u8>;

    /// 点击指定坐标（屏幕百分比坐标 0.0~1.0）
    fn click_at(&self, x: f64, y: f64);

    /// 滚动指定量（正值为向下滚动）
    fn scroll(&self, amount: i32);

    /// 按键
    fn key_press(&self, key: Key);

    /// 获取屏幕尺寸
    fn get_screen_size(&self) -> (u32, u32);
}