use anyhow::Result;
use image::RgbImage;
use yas::common::key::Key;
use yas::ocr::ImageToText;

use crate::scanner::common::coord_scaler::CoordScaler;
use crate::scanner::common::GenshinController;

/// 手机端游戏控制器，通过闭包注入模式实现。
///
/// 使用方在构造时注入 click_fn、scroll_fn 等闭包，避免对 yas_core::platform::PlatformControl
/// 的编译期依赖，从而消除循环依赖问题。
///
/// 所有坐标参数使用 1920x1080 基准分辨率，通过内部 CoordScaler 缩放。
pub struct AndroidGenshinGameController {
    scaler: CoordScaler,
    screen_size: (u32, u32),
    click_fn: Box<dyn FnMut(f64, f64)>,
    scroll_fn: Box<dyn FnMut(i32)>,
    key_press_fn: Box<dyn FnMut(Key)>,
    capture_game_fn: Box<dyn Fn() -> Result<RgbImage>>,
    capture_region_fn: Box<dyn Fn(f64, f64, f64, f64) -> Result<RgbImage>>,
}

impl AndroidGenshinGameController {
    pub fn new(
        screen_size: (u32, u32),
        click_fn: Box<dyn FnMut(f64, f64)>,
        scroll_fn: Box<dyn FnMut(i32)>,
        key_press_fn: Box<dyn FnMut(Key)>,
        capture_game_fn: Box<dyn Fn() -> Result<RgbImage>>,
        capture_region_fn: Box<dyn Fn(f64, f64, f64, f64) -> Result<RgbImage>>,
    ) -> Self {
        let scaler = CoordScaler::new(screen_size.0, screen_size.1);
        Self {
            scaler,
            screen_size,
            click_fn,
            scroll_fn,
            key_press_fn,
            capture_game_fn,
            capture_region_fn,
        }
    }
}

impl GenshinController for AndroidGenshinGameController {
    fn click_at(&mut self, x: f64, y: f64) {
        (self.click_fn)(x, y);
    }

    fn scroll(&mut self, amount: i32) {
        (self.scroll_fn)(amount);
    }

    fn return_to_main_ui(&mut self, _max_attempts: u32) {
        // 手机端暂不实现返回主界面逻辑
    }

    fn is_likely_main_world(&self) -> bool {
        true // 占位：手机端暂不实现派蒙图标检测
    }

    fn get_screen_size(&self) -> (u32, u32) {
        self.screen_size
    }

    fn key_press(&mut self, key: Key) {
        (self.key_press_fn)(key);
    }

    fn move_to(&mut self, _base_x: f64, _base_y: f64) {
        // 手机端不需要单独 move→click 两步
    }

    fn check_rmb(&self) -> bool {
        false // 手机端无右键取消
    }

    fn capture_game(&self) -> Result<RgbImage> {
        (self.capture_game_fn)()
    }

    fn capture_region(&self, base_x: f64, base_y: f64, base_w: f64, base_h: f64) -> Result<RgbImage> {
        (self.capture_region_fn)(base_x, base_y, base_w, base_h)
    }

    fn ocr_region(&self, _ocr_model: &dyn ImageToText<RgbImage>, _rect: (f64, f64, f64, f64)) -> Result<String> {
        anyhow::bail!("ocr_region 未实现——使用外层 crate 的 OCR 流水线")
    }

    fn ensure_panel_stable(&mut self, _pool_rect: (f64, f64, f64, f64), _timeout_ms: u64) -> Result<()> {
        Ok(())
    }

    fn wait_until_panel_loaded(&mut self, _pool_rect: (f64, f64, f64, f64), _timeout_ms: u64, _initial_wait_ms: u64) -> Result<()> {
        Ok(())
    }

    fn reset_panel_fingerprint(&mut self) {}

    fn focus_game_window(&mut self) {}

    fn scaler(&self) -> &CoordScaler {
        &self.scaler
    }
}