# 端到端验证清单 (E2E Checklist)

> 项目: genshin-android-scanner
> 版本: 0.1.0
> 最后更新: 2026-07-27

---

## 验证环境

- [ ] 真机: Android 12+ (推荐 OnePlus 12 / Xiaomi 14 / 任意 Android 模拟器)
- [ ] 原神: 已安装最新版本，背包内有圣遗物/武器/角色
- [ ] 开发者选项: USB 调试已开启
- [ ] ADB: 已连接 `adb devices` 可识别设备
- [ ] 存储: 模型文件已部署到 `/sdcard/Android/data/com.genshin.scanner/files/models/`

---

## 1. 构建验证

### 1.1 Rust 交叉编译
- [ ] `cargo ndk -t arm64-v8a -o app/src/main/jniLibs build --release` 成功
- [ ] 产物: `app/src/main/jniLibs/arm64-v8a/libgenshin_scanner.so` 存在
- [ ] 产物: `app/src/main/jniLibs/arm64-v8a/libgenshin_scanner_bridge_jni.so` 存在

### 1.2 BoltFFI 绑定生成
- [ ] `boltffi generate kotlin --output rust/dist/android` 成功
- [ ] 产物: `rust/dist/android/kotlin/com/genshin/scanner/rust/GenshinScannerBridge.kt` 存在
- [ ] 绑定已复制到 `app/src/main/java/com/genshin/scanner/rust/GenshinScannerBridge.kt`

### 1.3 Android APK 构建
- [ ] `./gradlew assembleDebug` 成功
- [ ] APK 路径: `app/build/outputs/apk/debug/app-debug.apk`
- [ ] APK 签名: 使用 debug 签名

### 1.4 一键构建脚本
- [ ] `./build.sh` 完整执行成功
- [ ] `./build.sh --skip-rust` 跳过 Rust 编译
- [ ] `./build.sh --skip-android` 跳过 Android 构建

---

## 2. 安装验证

### 2.1 APK 安装
- [ ] `adb install -r app/build/outputs/apk/debug/app-debug.apk` 成功
- [ ] 桌面出现"原神扫描器"图标

### 2.2 原生库加载
- [ ] `adb logcat | grep GenshinScanner` 无 UnsatisfiedLinkError
- [ ] 原生库版本匹配: `adb shell dumpsys package com.genshin.scanner` 显示版本号

---

## 3. 权限引导验证 (MainActivity)

### 3.1 权限状态显示
- [ ] 打开应用显示权限状态页面
- [ ] 无障碍服务状态正确显示（✓ 或 ✗）
- [ ] 悬浮窗权限状态正确显示
- [ ] 电池优化豁免状态正确显示
- [ ] 通知权限状态正确显示

### 3.2 无障碍服务引导
- [ ] 点击"无障碍服务"按钮，跳转到系统无障碍设置页
- [ ] 在无障碍设置中启用"原神扫描器"
- [ ] 返回应用后状态更新为 ✓

### 3.3 悬浮窗权限引导
- [ ] 点击"悬浮窗权限"按钮，跳转到悬浮窗权限设置页
- [ ] 开启悬浮窗权限
- [ ] 返回应用后状态更新为 ✓

### 3.4 电池优化豁免引导
- [ ] 点击"电池优化豁免"按钮，跳转到电池优化设置页
- [ ] 选择"不优化"（允许）
- [ ] 返回应用后状态更新为 ✓

### 3.5 通知权限引导
- [ ] 点击"通知权限"按钮，跳转到通知设置页
- [ ] 开启通知权限
- [ ] 返回应用后状态更新为 ✓

### 3.6 厂商 ROM 权限引导
- [ ] 点击"厂商权限管理"按钮，根据 ROM 品牌跳转对应页
- [ ] 开启"后台弹出界面"权限
- [ ] 开启"悬浮窗"权限（如 MIUI 有独立悬浮窗开关）
- [ ] 点击"自启动管理"按钮，跳转自启动设置页
- [ ] 开启自启动权限

### 3.7 启动按钮状态
- [ ] 所有权限未完成时，"启动扫描"按钮不可用
- [ ] 所有权限完成后，"启动扫描"按钮变为可用

---

## 4. 悬浮窗验证 (FloatingWindowService)

### 4.1 悬浮窗显示
- [ ] 点击"启动扫描"按钮，悬浮窗出现
- [ ] 悬浮窗显示状态文字
- [ ] 悬浮窗显示进度条
- [ ] 悬浮窗显示"开始"按钮
- [ ] 悬浮窗显示"停止"按钮

### 4.2 悬浮窗拖拽
- [ ] 长按或拖动悬浮窗，可自由移动位置
- [ ] 悬浮窗不会吸附到边缘
- [ ] 悬浮窗在屏幕旋转后位置正确

### 4.3 前台通知
- [ ] 通知栏显示"原神扫描器运行中"通知
- [ ] 通知无法滑动清除（ongoing）
- [ ] 通知通道名称为"悬浮窗状态"

### 4.4 悬浮窗关闭
- [ ] 点击返回键或关闭应用，悬浮窗仍存在
- [ ] 在通知栏中停止或销毁服务，悬浮窗消失

---

## 5. 无障碍服务验证 (ScanAccessibilityService)

### 5.1 服务连接
- [ ] `adb logcat | grep ScanAccessibility` 输出"无障碍服务已连接"
- [ ] 服务自动重连（杀掉进程后重新绑定）

### 5.2 原神前台检测
- [ ] 打开原神，`isGenshinInForeground()` 返回 true
- [ ] 切换到其他应用，`isGenshinInForeground()` 返回 false

### 5.3 截图功能
- [ ] `captureScreen()` 返回 RGBA 字节数组
- [ ] 截图尺寸与屏幕分辨率一致
- [ ] 截图超时处理（5秒超时返回异常）

### 5.4 手势注入
- [ ] `clickAt(x, y)` 成功触发点击
- [ ] `scroll(amount)` 成功触发滚动
- [ ] 手势延迟正常（不卡顿）

---

## 6. 扫描功能验证

### 6.1 开始扫描
- [ ] 在原神背包页面，点击"开始"按钮
- [ ] Rust `start_scan` 被调用（BoltFFI 回调）
- [ ] ProgressCallback.onProgress 被正确触发

### 6.2 扫描进度
- [ ] 悬浮窗进度条随扫描进度更新
- [ ] 状态文字显示当前阶段（"加载坐标数据"、"导航"、"扫描中..."等）
- [ ] 扫描过程中无 ANR

### 6.3 停止扫描
- [ ] 点击"停止"按钮，扫描立即停止
- [ ] `checkCancel()` 返回 true
- [ ] 状态文字显示"已停止"

### 6.4 扫描完成
- [ ] 扫描完成后，ProgressCallback.onComplete 被调用
- [ ] 返回 GOOD JSON 格式结果
- [ ] 悬浮窗状态文字显示"扫描完成"

### 6.5 扫码异常处理
- [ ] 截图失败时，返回错误消息
- [ ] 原神不在前台时，提示"请在原神中打开背包"
- [ ] 无障碍服务未运行时，提示"错误：无障碍服务未运行"

---

## 7. 厂商 ROM 兼容性验证

### 7.1 MIUI / HyperOS
- [ ] `detectBrand()` 返回 XIAOMI
- [ ] 权限页跳转到 `com.miui.securitycenter`
- [ ] 自启动页跳转到 `com.miui.permcenter.autostart`
- [ ] 悬浮窗权限在 MIUI 中可独立开启

### 7.2 EMUI / HarmonyOS
- [ ] `detectBrand()` 返回 HUAWEI
- [ ] 权限页跳转到 `com.huawei.systemmanager`
- [ ] 自启动页跳转到 `com.huawei.startupmgr`

### 7.3 ColorOS
- [ ] `detectBrand()` 返回 OPPO
- [ ] 权限页跳转到 `com.coloros.safecenter`
- [ ] 自启动页跳转到 `com.coloros.safecenter.permission.startup`

### 7.4 OriginOS
- [ ] `detectBrand()` 返回 VIVO
- [ ] 权限页跳转到 `com.iqoo.secure`
- [ ] 自启动页跳转到 `com.iqoo.secure`

### 7.5 其他 ROM
- [ ] `detectBrand()` 返回 OTHER
- [ ] 兜底跳转到应用详情页

---

## 8. 性能与稳定性

### 8.1 内存
- [ ] 悬浮窗服务内存占用 < 50MB
- [ ] 扫描过程中无内存泄漏
- [ ] 截图 Bitmap 正确回收

### 8.2 CPU
- [ ] 空闲状态 CPU 占用 < 1%
- [ ] 扫描过程中 CPU 占用正常

### 8.3 稳定性
- [ ] 连续扫描 5 次不崩溃
- [ ] 快速开关悬浮窗不崩溃
- [ ] 权限引导页面切换不崩溃
- [ ] 后台被杀后自动恢复

---

## 9. 回归测试

### 9.1 构建脚本
- [ ] `build.sh --release` 完整构建通过
- [ ] 产物包含所有预期的 .so 和 .kt 文件

### 9.2 Rust 单元测试
- [ ] `cargo test -p genshin-scanner-bridge --test mock_platform_test` 全部通过
- [ ] 测试 1: test_mock_platform_control_basic 通过
- [ ] 测试 2: test_mock_platform_control_arc_sharing 通过
- [ ] 测试 3: test_platform_key_mapping 通过
- [ ] 测试 4: test_cancel_flag_thread_safety 通过

---

## 验证结果汇总

| 模块 | 通过 | 失败 | 跳过 | 备注 |
|------|------|------|------|------|
| 构建 | / | / | / | |
| 安装 | / | / | / | |
| 权限引导 | / | / | / | |
| 悬浮窗 | / | / | / | |
| 无障碍服务 | / | / | / | |
| 扫描功能 | / | / | / | |
| 厂商 ROM | / | / | / | |
| 性能 | / | / | / | |
| 回归测试 | / | / | / | |

> 测试人: _______________
> 测试日期: _______________