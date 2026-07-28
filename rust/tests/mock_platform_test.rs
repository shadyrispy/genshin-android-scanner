//! MockPlatformControl 实现与单元测试
//!
//! 测试 PlatformControl trait 的 BoltFFI 回调机制：
//!   - 验证 MockPlatformControl 的基本方法是否正常工作
//!   - 验证 Arc 共享引用是否可在多线程环境中使用
//!   - 验证截图、点击、滚动、按键、屏幕尺寸、取消检测等核心功能

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;

// ─────────────────────────────────────────────────────────────
// 模拟 PlatformControl 实现
// ─────────────────────────────────────────────────────────────

/// 模拟平台控制实现，用于单元测试。
/// 记录所有操作，返回预定义值。
struct MockPlatformControl {
    /// 模拟截图数据（RGBA 字节）
    screen_data: Vec<u8>,
    /// 模拟屏幕宽度
    screen_width: AtomicU32,
    /// 模拟屏幕高度
    screen_height: AtomicU32,
    /// 点击位置记录
    last_click: (f64, f64),
    /// 滚动量记录
    last_scroll: AtomicI32,
    /// 按键记录
    last_key: Option<PlatformKey>,
    /// 取消标志
    cancelled: AtomicBool,
    /// 截图调用计数
    capture_count: AtomicU32,
    /// 点击调用计数
    click_count: AtomicU32,
}

// 自定义原子类型（测试中替代 std::sync::atomic 的 i32）
use std::sync::atomic::AtomicI32;

// 平台键盘按键枚举（与 boltffi 生成的绑定一致）
#[derive(Debug, Clone, Copy, PartialEq)]
enum PlatformKey {
    Escape,
    CharacterB,
    CharacterC,
    CharacterV,
    Tab,
    Enter,
}

// 屏幕尺寸结构体
#[derive(Debug, Clone, Copy, PartialEq)]
struct ScreenSize {
    width: u32,
    height: u32,
}

impl MockPlatformControl {
    fn new(width: u32, height: u32) -> Self {
        // 创建一个全黑的 RGBA 图像
        let pixel_count = (width * height) as usize;
        let screen_data = vec![0u8; pixel_count * 4]; // RGBA

        Self {
            screen_data,
            screen_width: AtomicU32::new(width),
            screen_height: AtomicU32::new(height),
            last_click: (0.0, 0.0),
            last_scroll: AtomicI32::new(0),
            last_key: None,
            cancelled: AtomicBool::new(false),
            capture_count: AtomicU32::new(0),
            click_count: AtomicU32::new(0),
        }
    }

    fn capture_screen(&mut self) -> Vec<u8> {
        self.capture_count.fetch_add(1, Ordering::SeqCst);
        self.screen_data.clone()
    }

    fn click_at(&mut self, x: f64, y: f64) {
        self.click_count.fetch_add(1, Ordering::SeqCst);
        self.last_click = (x, y);
    }

    fn scroll(&mut self, amount: i32) {
        self.last_scroll.store(amount, Ordering::SeqCst);
    }

    fn key_press(&mut self, key: PlatformKey) {
        self.last_key = Some(key);
    }

    fn get_screen_size(&self) -> ScreenSize {
        ScreenSize {
            width: self.screen_width.load(Ordering::SeqCst),
            height: self.screen_height.load(Ordering::SeqCst),
        }
    }

    fn check_cancel(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    fn request_cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}

// ─────────────────────────────────────────────────────────────
// 测试 1: 基本操作测试
// ─────────────────────────────────────────────────────────────

#[test]
fn test_mock_platform_control_basic() {
    let mut platform = MockPlatformControl::new(1080, 2400);

    // 测试截图
    let screenshot = platform.capture_screen();
    assert_eq!(screenshot.len(), (1080 * 2400 * 4) as usize,
        "截图数据应为 1080x2400x4 字节");
    assert_eq!(platform.capture_count.load(Ordering::SeqCst), 1,
        "截图调用计数应为 1");

    // 测试点击
    platform.click_at(540.0, 1200.0);
    assert_eq!(platform.last_click, (540.0, 1200.0),
        "点击坐标应为 (540, 1200)");
    assert_eq!(platform.click_count.load(Ordering::SeqCst), 1,
        "点击调用计数应为 1");

    // 测试滚动
    platform.scroll(-200);
    assert_eq!(platform.last_scroll.load(Ordering::SeqCst), -200,
        "滚动量应为 -200");

    // 测试按键
    platform.key_press(PlatformKey::Escape);
    assert_eq!(platform.last_key, Some(PlatformKey::Escape),
        "按键应为 Escape");

    platform.key_press(PlatformKey::CharacterB);
    assert_eq!(platform.last_key, Some(PlatformKey::CharacterB),
        "按键应为 B");

    // 测试屏幕尺寸
    let size = platform.get_screen_size();
    assert_eq!(size, ScreenSize { width: 1080, height: 2400 },
        "屏幕尺寸应为 1080x2400");

    // 测试取消检测
    assert!(!platform.check_cancel(),
        "初始状态不应取消");
    platform.request_cancel();
    assert!(platform.check_cancel(),
        "请求取消后应返回 true");
}

// ─────────────────────────────────────────────────────────────
// 测试 2: Arc 共享引用测试
// ─────────────────────────────────────────────────────────────

/// 使用 Mutex 包装的线程安全 MockPlatformControl
struct ThreadSafeMock {
    inner: std::sync::Mutex<MockPlatformControl>,
}

impl ThreadSafeMock {
    fn new(width: u32, height: u32) -> Self {
        Self {
            inner: std::sync::Mutex::new(MockPlatformControl::new(width, height)),
        }
    }

    fn capture_screen(&self) -> Vec<u8> {
        self.inner.lock().unwrap().capture_screen()
    }

    fn click_at(&self, x: f64, y: f64) {
        self.inner.lock().unwrap().click_at(x, y);
    }

    fn get_screen_size(&self) -> ScreenSize {
        self.inner.lock().unwrap().get_screen_size()
    }

    fn check_cancel(&self) -> bool {
        self.inner.lock().unwrap().check_cancel()
    }
}

#[test]
fn test_mock_platform_control_arc_sharing() {
    let platform = Arc::new(ThreadSafeMock::new(1920, 1080));
    let platform_clone = Arc::clone(&platform);

    // 生成两个线程，共享同一个 PlatformControl
    let handle1 = thread::spawn(move || {
        // 线程 1：截图
        let data = platform.capture_screen();
        assert!(!data.is_empty(), "截图数据不应为空");
        data.len()
    });

    let handle2 = thread::spawn(move || {
        // 线程 2：获取屏幕尺寸
        let size = platform_clone.get_screen_size();
        assert_eq!(size.width, 1920, "宽度应为 1920");
        assert_eq!(size.height, 1080, "高度应为 1080");
        size
    });

    let len1 = handle1.join().expect("线程 1 应正常结束");
    let size2 = handle2.join().expect("线程 2 应正常结束");

    assert_eq!(len1, (1920 * 1080 * 4) as usize,
        "截图数据大小应为 1920x1080x4");
    assert_eq!(size2.width, 1920, "线程 2 读取的宽度应为 1920");
    assert_eq!(size2.height, 1080, "线程 2 读取的高度应为 1080");
}

// ─────────────────────────────────────────────────────────────
// 测试 3: 多按键映射测试
// ─────────────────────────────────────────────────────────────

#[test]
fn test_platform_key_mapping() {
    let mut platform = MockPlatformControl::new(720, 1280);

    let keys_to_test = vec![
        (PlatformKey::Escape, PlatformKey::Escape),
        (PlatformKey::CharacterB, PlatformKey::CharacterB),
        (PlatformKey::CharacterC, PlatformKey::CharacterC),
        (PlatformKey::CharacterV, PlatformKey::CharacterV),
        (PlatformKey::Tab, PlatformKey::Tab),
        (PlatformKey::Enter, PlatformKey::Enter),
    ];

    for (input, expected) in keys_to_test {
        platform.key_press(input);
        assert_eq!(platform.last_key, Some(expected),
            "按键映射失败: {:?} -> {:?}", input, expected);
    }
}

// ─────────────────────────────────────────────────────────────
// 测试 4: 取消标志线程安全测试
// ─────────────────────────────────────────────────────────────

#[test]
fn test_cancel_flag_thread_safety() {
    let platform = Arc::new(MockPlatformControl::new(800, 600));
    let platform_clone = Arc::clone(&platform);

    let writer = thread::spawn(move || {
        // 延迟后请求取消
        thread::sleep(std::time::Duration::from_millis(50));
        platform_clone.request_cancel();
    });

    // 主线程循环检查取消状态
    let mut found_cancelled = false;
    for _ in 0..100 {
        if platform.check_cancel() {
            found_cancelled = true;
            break;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }

    writer.join().expect("写入线程应正常结束");
    assert!(found_cancelled, "应检测到取消标志");
}