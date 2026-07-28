use anyhow::Result;
use image::RgbImage;
use yas::cancel::CancelToken;
use yas::common::key::Key;
use yas::ocr::ImageToText;

use super::coord_scaler::CoordScaler;

/// 游戏控制器 trait，抽象桌面端和手机端的坐标控制逻辑。
///
/// 桌面端 `GenshinGameController` 实现此 trait（空 impl，方法签名已匹配）。
/// 手机端 `AndroidGenshinGameController` 独立实现，通过 window_info 查询坐标。
pub trait GenshinController {
    /// 点击指定坐标
    fn click_at(&mut self, x: f64, y: f64);

    /// 滚动指定量
    fn scroll(&mut self, amount: i32);

    /// 返回主界面（max_attempts 为最大尝试次数）
    fn return_to_main_ui(&mut self, max_attempts: u32);

    /// 判断当前是否在主世界（派蒙图标采样检测）
    fn is_likely_main_world(&self) -> bool;

    /// 获取屏幕尺寸
    fn get_screen_size(&self) -> (u32, u32);

    // --- 以下方法被 BackpackScanner 调用，通过 trait dispatch ---

    /// 按键（使用跨平台 Key 枚举，Desktop 端内部转换为 enigo::Key）
    fn key_press(&mut self, key: Key);

    /// 移动鼠标到指定坐标
    fn move_to(&mut self, base_x: f64, base_y: f64);

    /// 检查是否取消
    fn check_rmb(&self) -> bool;

    /// 截取完整游戏窗口
    fn capture_game(&self) -> Result<RgbImage>;

    /// 截取子区域
    fn capture_region(&self, base_x: f64, base_y: f64, base_w: f64, base_h: f64) -> Result<RgbImage>;

    /// OCR 区域
    fn ocr_region(&self, ocr_model: &dyn ImageToText<RgbImage>, rect: (f64, f64, f64, f64)) -> Result<String>;

    /// 确保面板稳定
    fn ensure_panel_stable(&mut self, pool_rect: (f64, f64, f64, f64), timeout_ms: u64) -> Result<()>;

    /// 等待面板加载完成
    fn wait_until_panel_loaded(&mut self, pool_rect: (f64, f64, f64, f64), timeout_ms: u64, initial_wait_ms: u64) -> Result<()>;

    /// 重置面板指纹
    fn reset_panel_fingerprint(&mut self);

    /// 聚焦游戏窗口
    fn focus_game_window(&mut self);

    /// 获取坐标缩放器
    fn scaler(&self) -> &CoordScaler;

    /// 设置取消令牌（桌面端有效，手机端为空操作）
    fn set_cancel_token(&mut self, _token: CancelToken) {}

    /// 获取取消令牌克隆
    fn cancel_token(&self) -> CancelToken { CancelToken::new() }

    /// 检查是否已取消（桌面端有效，手机端返回 false）
    fn is_cancelled(&self) -> bool { self.cancel_token().is_cancelled() }
}