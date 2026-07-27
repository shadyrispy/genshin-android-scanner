use boltffi::*;
use crate::models::{PlatformKey, ScreenSize};

/// 平台控制回调接口，由 Kotlin 实现。
/// Rust 通过此 trait 回调 Android AccessibilityService API。
/// BoltFFI 使用 JNI vtable 机制，零拷贝传递原始值。
#[export]
pub trait PlatformControl: Send + Sync {
    /// 截取全屏，返回 RGBA 像素字节（Vec<u8> → Kotlin ByteArray）
    fn capture_screen(&self) -> Vec<u8>;
    /// 点击指定坐标（f64 原始值直接传递，无序列化）
    fn click_at(&self, x: f64, y: f64);
    /// 滚动指定量
    fn scroll(&self, amount: i32);
    /// 按键（手机版映射为点击屏幕按钮坐标）
    fn key_press(&self, key: PlatformKey);
    /// 获取屏幕尺寸（返回 ScreenSize 结构体，BoltFFI 不支持元组）
    fn get_screen_size(&self) -> ScreenSize;
    /// 检查用户是否请求取消
    fn check_cancel(&self) -> bool;
}

/// 进度回调接口，由 Kotlin 实现。
/// Rust 在扫描过程中通过此接口报告进度。
#[export]
pub trait ProgressCallback: Send + Sync {
    /// 报告进度（&str 参数零拷贝借用，不分配新 String）
    fn on_progress(&self, stage: &str, current: u32, total: u32);
    /// 报告错误（非致命，扫描继续）
    fn on_error(&self, message: &str);
    /// 扫描完成，传入 GOOD JSON
    fn on_complete(&self, good_json: &str);
}