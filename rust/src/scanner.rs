// rust/src/scanner.rs
//
// start_scan BoltFFI 入口函数。
// 采用适配器模式 + 闭包注入：
//   1. 将 BoltFFI #[export] PlatformControl 包装为 yas_core::platform::PlatformControl 适配器
//   2. 从适配器创建闭包，注入 AndroidGenshinGameController
//   3. 创建 AndroidCapturer（截图器）
//   4. 创建 BackpackScanner 并运行扫描
//   5. 返回 ScanResult
//
// 注意：此模块仅在 target_os = "android" 时编译。
// 在 lib.rs 中使用 #[cfg(target_os = "android")] 控制。

use std::sync::Arc;
use std::time::Instant;
use anyhow::Result;
use image::RgbImage;
use boltffi::export;
use crate::platform_bridge::{PlatformControl, ProgressCallback};
use crate::models::{ScanConfig, ScanResult, ScanError, ScanType, ScreenSize, PlatformKey};

// ─── 适配器：BoltFFI PlatformControl → yas_core::platform::PlatformControl ───

struct PlatformControlAdapter {
    inner: Arc<dyn PlatformControl>,
}

impl yas_core::platform::PlatformControl for PlatformControlAdapter {
    fn capture_screen(&self) -> Vec<u8> {
        self.inner.capture_screen()
    }

    fn click_at(&self, x: f64, y: f64) {
        self.inner.click_at(x, y)
    }

    fn scroll(&self, amount: i32) {
        self.inner.scroll(amount)
    }

    fn key_press(&self, key: yas_core::common::Key) {
        let mapped = match key {
            yas_core::common::Key::Escape => PlatformKey::Escape,
            yas_core::common::Key::Character('b') => PlatformKey::CharacterB,
            yas_core::common::Key::Character('c') => PlatformKey::CharacterC,
            yas_core::common::Key::Character('v') => PlatformKey::CharacterV,
            yas_core::common::Key::Tab => PlatformKey::Tab,
            yas_core::common::Key::Enter => PlatformKey::Enter,
            _ => return, // 未映射的键忽略
        };
        self.inner.key_press(mapped);
    }

    fn get_screen_size(&self) -> (u32, u32) {
        let s = self.inner.get_screen_size();
        (s.width, s.height)
    }
}

// ─── 扫描入口 ───

/// 启动扫描。由 Kotlin 通过 JNI 调用（BoltFFI 生成绑定）。
///
/// # 参数
/// - `platform`: Kotlin 侧实现的平台控制回调
/// - `config`: 扫描配置（扫描类型、语言、模型目录）
/// - `progress`: Kotlin 侧实现的进度回调
///
/// # 返回值
/// - `Ok(ScanResult)`: 包含 GOOD JSON 格式的扫描结果
/// - `Err(ScanError)`: 扫描失败原因
#[export]
pub fn start_scan(
    platform: Arc<dyn PlatformControl>,
    config: ScanConfig,
    progress: Arc<dyn ProgressCallback>,
) -> Result<ScanResult, ScanError> {
    let start = Instant::now();

    // 1. 创建适配器，将 BoltFFI PlatformControl 包装为 yas_core::platform::PlatformControl
    let adapter = Arc::new(PlatformControlAdapter {
        inner: Arc::clone(&platform),
    }) as Arc<dyn yas_core::platform::PlatformControl>;

    let screen_size = adapter.get_screen_size();

    // 2. 加载 window_info 坐标数据
    progress.on_progress("load_window_info", 0, 0);
    let window_info = load_window_info(&config.model_dir)
        .map_err(|e| ScanError::Generic {
            message: format!("加载坐标数据失败: {}", e),
        })?;

    // 3. 创建 AndroidGenshinGameController（闭包注入）
    //
    // AndroidGenshinGameController 采用闭包注入模式，接收 6 个闭包：
    //   - click_fn: 点击坐标
    //   - scroll_fn: 滚动
    //   - key_press_fn: 按键（接收 enigo::Key，映射到 PlatformKey）
    //   - capture_game_fn: 截取全屏
    //   - capture_region_fn: 截取子区域
    let adapter_for_click = Arc::clone(&adapter);
    let adapter_for_scroll = Arc::clone(&adapter);
    let adapter_for_key = Arc::clone(&adapter);
    let adapter_for_capture_game = Arc::clone(&adapter);
    let adapter_for_capture_region = Arc::clone(&adapter);

    let click_fn: Box<dyn FnMut(f64, f64)> = Box::new(move |x, y| {
        adapter_for_click.click_at(x, y);
    });

    let scroll_fn: Box<dyn FnMut(i32)> = Box::new(move |amount| {
        adapter_for_scroll.scroll(amount);
    });

    let key_press_fn: Box<dyn FnMut(enigo::Key)> = Box::new(move |key| {
        let mapped = match key {
            enigo::Key::Escape => PlatformKey::Escape,
            enigo::Key::Tab => PlatformKey::Tab,
            enigo::Key::Return => PlatformKey::Enter,
            enigo::Key::Layout('b') => PlatformKey::CharacterB,
            enigo::Key::Layout('c') => PlatformKey::CharacterC,
            enigo::Key::Layout('v') => PlatformKey::CharacterV,
            _ => return,
        };
        adapter_for_key.key_press(mapped);
    });

    let capture_game_fn: Box<dyn Fn() -> Result<RgbImage>> = Box::new(move || {
        let rgba = adapter_for_capture_game.capture_screen();
        let (w, h) = adapter_for_capture_game.get_screen_size();
        let img = image::RgbaImage::from_raw(w, h, rgba)
            .ok_or_else(|| anyhow::anyhow!("截图数据尺寸不匹配: {}x{}", w, h))?;
        Ok(image::DynamicImage::ImageRgba(img).to_rgb8())
    });

    let capture_region_fn: Box<dyn Fn(f64, f64, f64, f64) -> Result<RgbImage>> =
        Box::new(move |base_x, base_y, base_w, base_h| {
            let rgba = adapter_for_capture_region.capture_screen();
            let (screen_w, screen_h) = adapter_for_capture_region.get_screen_size();

            // 将百分比坐标转换为像素坐标
            let left = (base_x * screen_w as f64) as u32;
            let top = (base_y * screen_h as f64) as u32;
            let width = (base_w * screen_w as f64).min((screen_w - left) as f64) as u32;
            let height = (base_h * screen_h as f64).min((screen_h - top) as f64) as u32;

            let img = image::RgbaImage::from_raw(screen_w, screen_h, rgba)
                .ok_or_else(|| anyhow::anyhow!("截图数据尺寸不匹配: {}x{}", screen_w, screen_h))?;

            let cropped = image::imageops::crop_imm(
                &image::DynamicImage::ImageRgba(img),
                left,
                top,
                width,
                height,
            )
            .to_image();

            Ok(image::DynamicImage::ImageRgba(cropped).to_rgb8())
        });

    let mut controller =
        genshin_scanner::scanner::common::android::AndroidGenshinGameController::new(
            screen_size,
            click_fn,
            scroll_fn,
            key_press_fn,
            capture_game_fn,
            capture_region_fn,
        );

    // 4. 创建 AndroidCapturer（截图器——用于 read_item_count 等操作）
    let _capturer = yas_core::capture::android_capturer::AndroidCapturer::new(
        Arc::clone(&adapter),
    );

    // 5. 打开背包并进入对应标签页
    progress.on_progress("navigate", 0, 0);
    let tab = match config.scan_type {
        ScanType::Artifacts => "artifact",
        ScanType::Weapons => "weapon",
        ScanType::Characters => "character",
    };

    // 使用 BackpackScanner 打开背包 + 选择标签
    {
        let mut bp = genshin_scanner::scanner::common::backpack_scanner::BackpackScanner::new(
            &mut controller,
        );
        bp.open_backpack(800);
        bp.select_tab(tab, 500);
    }

    // 检查取消
    if platform.check_cancel() {
        return Err(ScanError::Cancelled);
    }

    // 6. 扫描网格
    progress.on_progress("scan", 0, 0);

    // 估算总数（从配置中暂取固定值，后续可扩展为 OCR 读取）
    let estimated_total: usize = 150; // TODO: 通过 OCR 读取背包计数
    let scan_config = genshin_scanner::scanner::common::backpack_scanner::BackpackScanConfig {
        delay_scroll: 200,
        panel_wait: genshin_scanner::scanner::common::backpack_scanner::PanelWaitMode::FixedDelay {
            delay_ms: 300,
        },
        extra_delay: 50,
        detail_panel_rect: None,
        grid_vote_schedule: genshin_scanner::scanner::common::grid_voter::GridVoteSchedule::for_page,
        probe_last_cell_per_page: false,
        detect_grid_duplicates: false,
    };

    let mut items_scanned: u32 = 0;

    {
        let mut bp = genshin_scanner::scanner::common::backpack_scanner::BackpackScanner::new(
            &mut controller,
        );

        bp.scan_grid(estimated_total, &scan_config, 0, |ctrl, event| {
            use genshin_scanner::scanner::common::backpack_scanner::{GridEvent, ScanAction};

            match event {
                GridEvent::Item { idx, frame: _, .. } => {
                    items_scanned = idx as u32 + 1;
                    progress.on_progress("scan", items_scanned, estimated_total as u32);

                    // 检查取消
                    if ctrl.check_rmb() {
                        return ScanAction::Stop;
                    }
                    ScanAction::Continue
                }
                GridEvent::PageStarted { .. } => ScanAction::Continue,
                GridEvent::PageCompleted { .. } => ScanAction::Continue,
                GridEvent::PageScrolled => ScanAction::Continue,
            }
        });
    }

    let duration_ms = start.elapsed().as_millis() as u64;

    // 7. 构建结果
    // 注意：实际的 GOOD JSON 需要 OCR 流水线处理。
    // 此处先返回空 JSON 数组，后续集成 OCR 后补全。
    let good_json = serde_json::json!({
        "format": "GOOD",
        "version": 1,
        "source": "genshin-android-scanner",
        "items_scanned": items_scanned,
        "scan_type": format!("{:?}", config.scan_type),
    }).to_string();

    progress.on_complete(&good_json);

    Ok(ScanResult {
        good_json,
        items_scanned,
        items_skipped: 0,
        duration_ms,
    })
}

// ─── window_info 加载 ───

/// 加载 window_info_mobile.json 坐标数据文件。
///
/// 从 model_dir 目录读取 window_info_mobile.json，
/// 解析为 WindowInfoRepository 供 AndroidGenshinGameController 使用。
fn load_window_info(
    model_dir: &str,
) -> anyhow::Result<yas_core::window_info::WindowInfoRepository> {
    let path = std::path::Path::new(model_dir).join("window_info_mobile.json");
    let data = std::fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!("读取 window_info_mobile.json 失败: {}", e))?;

    let template: yas_core::window_info::load_window_info::WindowInfoTemplatePerSize =
        serde_json::from_str(&data)
            .map_err(|e| anyhow::anyhow!("解析 window_info JSON 失败: {}", e))?;

    let mut repo = yas_core::window_info::WindowInfoRepository::new();
    template.inject_into_window_info_repo(&mut repo);
    Ok(repo)
}