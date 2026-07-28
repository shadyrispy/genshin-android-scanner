// rust/src/scanner.rs
//
// start_scan BoltFFI 入口函数。
// 采用适配器模式 + 闭包注入：
//   1. 将 BoltFFI #[export] PlatformControl 包装为 yas_core::platform::PlatformControl 适配器
//   2. 从适配器创建闭包，注入 AndroidGenshinGameController
//   3. 创建 AndroidCapturer（截图器）
//   4. 创建 OCR 模型（PP-OCRv6 tiny）和 MappingManager
//   5. 打开背包、扫描网格、OCR 识别圣遗物属性
//   6. 返回 GOOD JSON 格式的 ScanResult

use std::sync::Arc;
use boltffi::export;
use crate::platform_bridge::{PlatformControl, ProgressCallback};
use crate::models::{ScanConfig, ScanResult};

#[cfg(target_os = "android")]
use std::time::Instant;
#[cfg(target_os = "android")]
use anyhow::Result;
#[cfg(target_os = "android")]
use image::RgbImage;
#[cfg(target_os = "android")]
use crate::models::{ScanType, PlatformKey};
#[cfg(target_os = "android")]
use yas_core::common::key::Key as YasKey;
#[cfg(target_os = "android")]
use genshin_scanner::scanner::common::GenshinController;

// ─── 适配器：BoltFFI PlatformControl → yas_core::platform::PlatformControl ───

#[cfg(target_os = "android")]
struct PlatformControlAdapter {
    inner: Arc<dyn PlatformControl>,
}

#[cfg(target_os = "android")]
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

    fn key_press(&self, key: yas_core::common::key::Key) {
        let mapped = match key {
            yas_core::common::key::Key::Escape => PlatformKey::Escape,
            yas_core::common::key::Key::Character('b') => PlatformKey::CharacterB,
            yas_core::common::key::Key::Character('c') => PlatformKey::CharacterC,
            yas_core::common::key::Key::Character('v') => PlatformKey::CharacterV,
            yas_core::common::key::Key::Tab => PlatformKey::Tab,
            yas_core::common::key::Key::Enter => PlatformKey::Enter,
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
#[export]
pub fn start_scan(
    platform: Arc<dyn PlatformControl>,
    config: ScanConfig,
    progress: Arc<dyn ProgressCallback>,
) -> ScanResult {
    #[cfg(target_os = "android")]
    {
        android_start_scan(platform, config, progress)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (platform, config, progress);
        ScanResult {
            good_json: String::new(),
            items_scanned: 0,
            items_skipped: 0,
            duration_ms: 0,
        }
    }
}

// ─── Android 实现 ───

#[cfg(target_os = "android")]
fn android_start_scan(
    platform: Arc<dyn PlatformControl>,
    config: ScanConfig,
    progress: Arc<dyn ProgressCallback>,
) -> ScanResult {
    let start = Instant::now();

    // 1. 创建适配器
    let adapter = Arc::new(PlatformControlAdapter {
        inner: Arc::clone(&platform),
    }) as Arc<dyn yas_core::platform::PlatformControl>;

    let screen_size = adapter.get_screen_size();

    // 2. 加载 window_info 坐标数据
    progress.on_progress("load_window_info", 0, 0);
    let _window_info = match load_window_info(&config.model_dir) {
        Ok(wi) => wi,
        Err(e) => {
            let msg = format!("加载坐标数据失败: {}", e);
            progress.on_error(&msg);
            return ScanResult {
                good_json: String::new(),
                items_scanned: 0,
                items_skipped: 0,
                duration_ms: start.elapsed().as_millis() as u64,
            };
        }
    };

    // 3. 创建 AndroidGenshinGameController（闭包注入）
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

    let key_press_fn: Box<dyn FnMut(YasKey)> = Box::new(move |key| {
        adapter_for_key.key_press(key);
    });

    let capture_game_fn: Box<dyn Fn() -> Result<RgbImage>> = Box::new(move || {
        let rgba = adapter_for_capture_game.capture_screen();
        let (w, h) = adapter_for_capture_game.get_screen_size();
        let img = image::RgbaImage::from_raw(w, h, rgba)
            .ok_or_else(|| anyhow::anyhow!("截图数据尺寸不匹配: {}x{}", w, h))?;
        Ok(image::DynamicImage::ImageRgba8(img).to_rgb8())
    });

    let capture_region_fn: Box<dyn Fn(f64, f64, f64, f64) -> Result<RgbImage>> =
        Box::new(move |base_x, base_y, base_w, base_h| {
            let rgba = adapter_for_capture_region.capture_screen();
            let (screen_w, screen_h) = adapter_for_capture_region.get_screen_size();

            let left = (base_x * screen_w as f64) as u32;
            let top = (base_y * screen_h as f64) as u32;
            let width = (base_w * screen_w as f64).min((screen_w - left) as f64) as u32;
            let height = (base_h * screen_h as f64).min((screen_h - top) as f64) as u32;

            let img = image::RgbaImage::from_raw(screen_w, screen_h, rgba)
                .ok_or_else(|| anyhow::anyhow!("截图数据尺寸不匹配: {}x{}", screen_w, screen_h))?;

            let cropped = image::imageops::crop_imm(
                &image::DynamicImage::ImageRgba8(img),
                left,
                top,
                width,
                height,
            )
            .to_image();

            Ok(image::DynamicImage::ImageRgba8(cropped).to_rgb8())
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

    // 4. 创建 AndroidCapturer
    let _capturer = yas_core::capture::android_capturer::AndroidCapturer::new(
        Arc::clone(&adapter),
    );

    // 5. 初始化 OCR 模型（PP-OCRv6 tiny）
    progress.on_progress("init_ocr", 0, 0);
    let ocr_model = match genshin_scanner::scanner::common::ocr_factory::create_ocr_model("ppocrv6") {
        Ok(m) => m,
        Err(e) => {
            let msg = format!("OCR模型初始化失败: {}", e);
            progress.on_error(&msg);
            return ScanResult {
                good_json: String::new(),
                items_scanned: 0,
                items_skipped: 0,
                duration_ms: start.elapsed().as_millis() as u64,
            };
        }
    };

    // 6. 加载 MappingManager（嵌入式，无需网络）
    let mappings = match genshin_scanner::scanner::common::mappings::MappingManager::from_embedded_default() {
        Ok(m) => Arc::new(m),
        Err(e) => {
            let msg = format!("映射数据加载失败: {}", e);
            progress.on_error(&msg);
            return ScanResult {
                good_json: String::new(),
                items_scanned: 0,
                items_skipped: 0,
                duration_ms: start.elapsed().as_millis() as u64,
            };
        }
    };

    // 7. 禁用注解器（不写调试文件）
    genshin_scanner::scanner::common::annotator::init(false);

    // 8. 扫描配置
    let scan_config = genshin_scanner::scanner::artifact::GoodArtifactScannerConfig {
        continue_on_failure: true,
        ..Default::default()
    };
    let ocr_regions = genshin_scanner::scanner::artifact::ArtifactOcrRegions::new();

    // 9. 打开背包并进入对应标签页
    progress.on_progress("navigate", 0, 0);
    let tab = match config.scan_type {
        ScanType::Artifacts => "artifact",
        ScanType::Weapons => "weapon",
        ScanType::Characters => "character",
    };

    // 使用 open_backpack_to_tab 获取实际物品数量
    let total_count = match genshin_scanner::scanner::common::backpack_scanner::open_backpack_to_tab(
        &mut controller,
        tab,
        scan_config.open_delay,
        scan_config.delay_tab,
        ocr_model.as_ref(),
        scan_config.keep_five_star_filter,
        scan_config.dump_images,
    ) {
        Ok((count, _)) => count as usize,
        Err(e) => {
            // 回退：使用估算数量
            let msg = format!("打开背包失败，使用默认数量: {}", e);
            progress.on_error(&msg);
            150
        }
    };

    // 检查取消
    if platform.check_cancel() {
        progress.on_error("扫描已取消");
        return ScanResult {
            good_json: String::new(),
            items_scanned: 0,
            items_skipped: 0,
            duration_ms: start.elapsed().as_millis() as u64,
        };
    }

    // 10. 扫描网格 + OCR 识别
    progress.on_progress("scan", 0, total_count as u32);

    let grid_config = genshin_scanner::scanner::common::backpack_scanner::BackpackScanConfig {
        delay_scroll: scan_config.delay_scroll,
        panel_wait: genshin_scanner::scanner::common::backpack_scanner::PanelWaitMode::FixedDelay {
            delay_ms: 300,
        },
        extra_delay: 50,
        detail_panel_rect: None,
        grid_vote_schedule: genshin_scanner::scanner::common::grid_voter::GridVoteSchedule::for_page,
        probe_last_cell_per_page: false,
        detect_grid_duplicates: false,
    };

    let scaler = controller.scaler().clone();
    let mut artifacts: Vec<genshin_scanner::scanner::common::models::GoodArtifact> = Vec::new();
    let mut items_scanned: u32 = 0;
    let mut items_skipped: u32 = 0;
    let platform_for_cancel = Arc::clone(&platform);
    let mappings_ref = Arc::clone(&mappings);

    {
        let mut bp = genshin_scanner::scanner::common::backpack_scanner::BackpackScanner::new(
            &mut controller,
        );

        bp.scan_grid(total_count, &grid_config, 0, |_ctrl, event| {
            use genshin_scanner::scanner::common::backpack_scanner::{GridEvent, ScanAction};
            use genshin_scanner::scanner::artifact::{ArtifactScanResult, GoodArtifactScanner};

            match event {
                GridEvent::Item { idx, frame, .. } => {
                    items_scanned = idx as u32 + 1;
                    progress.on_progress("scan", items_scanned, total_count as u32);

                    // OCR 识别圣遗物属性
                    match GoodArtifactScanner::scan_single_artifact(
                        ocr_model.as_ref(),
                        ocr_model.as_ref(),
                        &frame,
                        &scaler,
                        &ocr_regions,
                        &mappings_ref,
                        &scan_config,
                        idx,
                        None,
                    ) {
                        Ok(ArtifactScanResult::Artifact(art)) => {
                            artifacts.push(art);
                        }
                        Ok(ArtifactScanResult::Skip) => {
                            items_skipped += 1;
                        }
                        Ok(ArtifactScanResult::Stop) => {
                            return ScanAction::Stop;
                        }
                        Err(e) => {
                            log::warn!("[android] 圣遗物 {} OCR失败: {}", idx, e);
                            items_skipped += 1;
                        }
                    }

                    // 检查取消
                    if platform_for_cancel.check_cancel() {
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

    // 11. 构建 GOOD JSON
    let good_export = genshin_scanner::scanner::common::models::GoodExport {
        format: "GOOD".to_string(),
        version: 1,
        source: "genshin-android-scanner".to_string(),
        characters: None,
        weapons: None,
        artifacts: Some(artifacts.clone()),
    };

    let good_json = serde_json::to_string(&good_export).unwrap_or_else(|_| String::new());

    progress.on_complete(&good_json);

    ScanResult {
        good_json,
        items_scanned,
        items_skipped,
        duration_ms,
    }
}

// ─── window_info 加载 ───

#[cfg(target_os = "android")]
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
