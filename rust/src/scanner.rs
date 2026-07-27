// rust/src/scanner.rs
//
// start_scan BoltFFI 入口函数。
// 采用闭包注入模式避免 yas/genshin 对外层 crate 的反向依赖。
// 参考：https://github.com/wormtql/yas 的 Android 适配器模式。

use std::sync::Arc;
use std::time::Instant;
use boltffi::export;
use crate::platform_bridge::{PlatformControl, ProgressCallback};
use crate::models::{ScanConfig, ScanResult, ScanError, ScanType};

/// 启动扫描。由 Kotlin 通过 JNI 调用。
///
/// # 参数
/// - `platform`: Kotlin 侧实现的平台控制回调（BoltFFI vtable 模式）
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

    // 1. 获取屏幕尺寸
    let screen = platform.get_screen_size();
    let screen_size = (screen.width, screen.height);

    // 2. 加载 window_info 坐标数据
    let window_info = load_window_info(&config.model_dir)
        .map_err(|e| ScanError::Generic {
            message: format!("加载坐标数据失败: {}", e),
        })?;

    // 3. 创建 Android 控制器 — 闭包注入 platform 回调
    //
    // 闭包模式避免 yas/genshin crate 直接依赖 BoltFFI #[export] trait，
    // 消除循环依赖。AndroidGenshinGameController 通过闭包调用
    // Kotlin 侧的 AccessibilityService.dispatchGesture()。
    let click_fn = Arc::new({
        let p = Arc::clone(&platform);
        move |x: f64, y: f64| p.click_at(x, y)
    });
    let scroll_fn = Arc::new({
        let p = Arc::clone(&platform);
        move |amount: i32| p.scroll(amount)
    });

    let controller = genshin_scanner::scanner::common::android::AndroidGenshinGameController::new(
        Arc::clone(&click_fn) as Arc<dyn Fn(f64, f64)>,
        Arc::clone(&scroll_fn) as Arc<dyn Fn(i32)>,
        window_info,
        screen_size,
    );

    // 4. 创建截图器 — 闭包注入截屏回调
    let capturer = yas_core::capture::android_capturer::AndroidCapturer::new(
        {
            let p = Arc::clone(&platform);
            move || p.capture_screen()
        },
        screen_size,
    );

    // 5. 创建 BackpackScanner 并运行
    let scanner = genshin_scanner::scanner::common::backpack_scanner::BackpackScanner::new(
        controller,
        capturer,
    );

    // 6. 执行扫描
    let result = scanner.run(
        || platform.check_cancel(),
        |stage, current, total| progress.on_progress(stage, current, total),
    )
    .map_err(|e| {
        if platform.check_cancel() {
            ScanError::Cancelled
        } else {
            ScanError::Generic {
                message: e.to_string(),
            }
        }
    })?;

    let good_json = serde_json::to_string_pretty(&result)
        .map_err(|e| ScanError::Generic {
            message: format!("JSON 序列化失败: {}", e),
        })?;

    progress.on_complete(&good_json);

    Ok(ScanResult {
        good_json,
        items_scanned: result.items.len() as u32,
        items_skipped: 0,
        duration_ms: start.elapsed().as_millis() as u64,
    })
}

/// 加载 window_info_mobile.json 坐标数据文件。
///
/// 从 model_dir 目录读取 window_info_mobile.json，
/// 解析为 WindowInfoRepository 供 AndroidGenshinGameController 使用。
fn load_window_info(model_dir: &str) -> anyhow::Result<yas_core::window_info::WindowInfoRepository> {
    let path = std::path::Path::new(model_dir).join("window_info_mobile.json");
    let data = std::fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!("读取 window_info_mobile.json 失败: {}", e))?;

    // 使用 load_window_info 宏解析 JSON 文件
    // window_info_mobile.json 的格式为 WindowInfoTemplatePerSize
    let template: yas_core::window_info::load_window_info::WindowInfoTemplatePerSize =
        serde_json::from_str(&data)
            .map_err(|e| anyhow::anyhow!("解析 window_info JSON 失败: {}", e))?;

    let mut repo = yas_core::window_info::WindowInfoRepository::new();
    template.inject_into_window_info_repo(&mut repo);
    Ok(repo)
}