# genshin-android-scanner APK 功能审查报告

> 审查日期: 2026-07-28
> APK: app-debug.apk (41MB, arm64-v8a)
> 对照文档: docs/e2e-checklist.md

---

## 构建状态

| 项 | 状态 | 备注 |
|---|---|---|
| Rust 交叉编译 | ✅ | libgenshin_scanner.so (aarch64), rustls TLS |
| BoltFFI .so | ✅ | libboltffi_core-535b91bf82a010c5.so |
| BoltFFI Kotlin 绑定 | ⚠️ | PlatformControl/ProgressCallback vtable 已生成，**start_scan 导出缺失** |
| Gradle APK 构建 | ✅ | Gradle 8.7, AGP 8.5.0, 阿里云镜像+代理 |
| APK 产物 | ✅ | 41MB, debug 签名 |

---

## 模块实现状态

### 1. 权限引导 (MainActivity) — ✅ 基本完成
- 无障碍/悬浮窗/电池/通知状态显示 ✓
- ROM 权限跳转 ✓
- 启动按钮 `isEnabled = allGranted` ✓
- **问题**: `safeStartActivity` 兜底递归调用自身，可能 StackOverflow

### 2. 悬浮窗 (FloatingWindowService) — ⚠️ UI 完成，扫描未接通
- 状态文字/进度条/开始停止按钮 ✓
- 拖拽/前台通知/ongoing ✓
- **问题**: `startScan()` 中 Rust 调用被注释（第 256-259 行），点击"开始"直接跳到"扫描完成"
- **问题**: 未实现 `ProgressCallback` 接口
- **问题**: 未处理屏幕旋转

### 3. 无障碍服务 (ScanAccessibilityService) — ✅ 基本完成
- 服务连接/原神前台检测 ✓
- **问题**: `onServiceConnected` 中代码覆盖 `serviceInfo`，可能丢失 XML 中 `canTakeScreenshot`/`canPerformGestures` 能力

### 4. 平台控制 (PlatformControlImpl) — ⚠️ keyPress 空实现
- captureScreen/clickAt/scroll/getScreenSize/checkCancel ✓
- **问题**: `keyPress` 是空 TODO（第 43-46 行）
- **问题**: ARGB_8888 与 Rust 期望 RGBA 字节序可能不一致

### 5. 手势 (GestureHelper) — ⚠️ scroll 忽略 amount
- clickAt ✓
- **问题**: `scroll(amount)` 完全忽略参数，方向距离固定
- **问题**: 未实现 `onCancelled` 回调

### 6. ROM 权限 (RomPermissionHelper) — ✅ 完整
- MIUI/EMUI/ColorOS/OriginOS/三星/兜底 ✓

### 7. Rust 扫描入口 (scanner.rs) — ⚠️ 框架完成，核心未完成
- PlatformControlAdapter/闭包注入/BackpackScanner ✓
- **问题**: GOOD JSON 是占位（无真实物品数组，OCR 未集成）
- **问题**: 扫描中取消失效（`ctrl.check_rmb()` 硬编码 false）
- **问题**: `estimated_total` 硬编码 150

### 8. BoltFFI 绑定 — ❌ start_scan 缺失
- PlatformControl vtable ✓
- ProgressCallback vtable ✓
- **start_scan 导出函数未生成到 Kotlin/JNI** — 这是阻断性问题

### 9. 单元测试 — ⚠️ 与真实 trait 脱钩
- 4 个测试存在 ✓
- **问题**: MockPlatformControl 未实现真实 `PlatformControl` trait（签名 `&mut self` vs `&self`）

### 10. build.sh — ⚠️ 路径 Bug
- **问题**: 绑定复制路径多余 `android/`，导致复制步骤永远跳过

---

## e2e 清单覆盖度

| 模块 | 通过 | 失败 | 跳过 |
|------|------|------|------|
| 构建 | 3/4 | 0 | 1 (绑定复制Bug) |
| 安装 | 待测 | - | - |
| 权限引导 | 6/7 | 0 | 1 (ROM状态不显示) |
| 悬浮窗 | 3/4 | 0 | 1 (旋转未处理) |
| 无障碍服务 | 2/4 | 0 | 2 (serviceInfo风险) |
| 扫描功能 | 0/5 | 3 | 2 |
| 厂商ROM | 5/5 | 0 | 0 |
| 性能 | 待测 | - | - |
| 回归测试 | 2/4 | 0 | 2 |

---

## 阻断性问题（必须修复）

1. **BoltFFI start_scan 绑定缺失** — 需重新运行 `boltffi generate kotlin` 生成 startScan 入口
2. **FloatingWindowService 扫描调用未接通** — 取消注释并实现 ProgressCallback
3. **scanner.rs 取消逻辑** — scan_grid 回调内改用 `platform.check_cancel()` 替代 `ctrl.check_rmb()`

## 次要问题

4. PlatformControlImpl.keyPress 空实现
5. GestureHelper.scroll 忽略 amount 参数
6. ScanAccessibilityService 覆盖 serviceInfo
7. build.sh 绑定复制路径 Bug
8. 单元测试与真实 trait 脱钩
9. GOOD JSON 占位（OCR 未集成）
