#!/usr/bin/env bash
#
# build.sh - 全自动构建脚本
#
# 步骤：
#   1. 交叉编译 Rust 为 Android arm64
#   2. 生成 BoltFFI Kotlin 绑定
#   3. 复制产物到 Android 项目
#   4. 构建 Android APK
#
# 前置条件：
#   - Android NDK (r26+) 已安装，ANDROID_NDK_HOME 环境变量已设置
#   - Rust 已安装 Android 目标：rustup target add aarch64-linux-android
#   - Rust 已安装 cargo-ndk：cargo install cargo-ndk
#   - BoltFFI CLI 已安装：cargo install boltffi-cli
#   - JDK 17+ 已安装
#   - Gradle 可在项目中执行
#
# 用法：
#   ./build.sh                    # 完整构建
#   ./build.sh --skip-rust        # 跳过 Rust 编译，只构建 Android
#   ./build.sh --skip-android     # 跳过 Android 构建
#   ./build.sh --release          # Release 构建（默认）

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$SCRIPT_DIR"
RUST_DIR="$PROJECT_ROOT/rust"
APP_DIR="$PROJECT_ROOT/app"
JNI_LIBS_DIR="$APP_DIR/src/main/jniLibs"
AARCH64_DIR="$JNI_LIBS_DIR/arm64-v8a"
KOTLIN_BINDING_DIR="$APP_DIR/src/main/java/com/genshin/scanner/rust"
DIST_DIR="$RUST_DIR/dist/android"

# ─── 1. 解析参数 ───
BUILD_RUST=true
BUILD_ANDROID=true
BUILD_TYPE="release"

for arg in "$@"; do
    case "$arg" in
        --skip-rust)    BUILD_RUST=false ;;
        --skip-android) BUILD_ANDROID=false ;;
        --release)      BUILD_TYPE="release" ;;
        --debug)        BUILD_TYPE="debug" ;;
        *)              echo "未知参数: $arg"; exit 1 ;;
    esac
done

echo "=========================================="
echo "  原神扫描器 - Android 构建脚本"
echo "=========================================="
echo "构建类型: $BUILD_TYPE"
echo "Rust 编译: $BUILD_RUST"
echo "Android 构建: $BUILD_ANDROID"
echo ""

# ─── 2. 交叉编译 Rust ───
if [ "$BUILD_RUST" = true ]; then
    echo "━━━ 步骤 1: Rust 交叉编译 (Android arm64) ━━━"

    cd "$RUST_DIR"

    # 检查目标
    if ! rustup target list --installed | grep -q "aarch64-linux-android"; then
        echo "添加目标: aarch64-linux-android"
        rustup target add aarch64-linux-android
    fi

    # 使用 cargo-ndk 编译
    if [ "$BUILD_TYPE" = "release" ]; then
        echo "运行: cargo ndk -t arm64-v8a -o $JNI_LIBS_DIR build --release"
        cargo ndk -t arm64-v8a -o "$JNI_LIBS_DIR" build --release
    else
        echo "运行: cargo ndk -t arm64-v8a -o $JNI_LIBS_DIR build"
        cargo ndk -t arm64-v8a -o "$JNI_LIBS_DIR" build
    fi

    echo "Rust 编译完成"
    echo ""

    # ─── 3. 生成 BoltFFI Kotlin 绑定 ───
    echo "━━━ 步骤 2: 生成 BoltFFI Kotlin 绑定 ━━━"

    cd "$RUST_DIR"
    mkdir -p "$DIST_DIR"

    echo "运行: boltffi generate kotlin --output $DIST_DIR"
    boltffi generate kotlin --output "$DIST_DIR"

    echo "BoltFFI 绑定生成完成"
    echo ""

    # ─── 4. 复制产物到 Android 项目 ───
    echo "━━━ 步骤 3: 复制产物 ━━━"

    # 复制 Kotlin 绑定
    mkdir -p "$KOTLIN_BINDING_DIR"
    if [ -f "$DIST_DIR/android/kotlin/com/genshin/scanner/rust/GenshinScannerBridge.kt" ]; then
        cp "$DIST_DIR/android/kotlin/com/genshin/scanner/rust/GenshinScannerBridge.kt" \
           "$KOTLIN_BINDING_DIR/GenshinScannerBridge.kt"
        echo "已复制 Kotlin 绑定: $KOTLIN_BINDING_DIR/GenshinScannerBridge.kt"
    else
        echo "警告: BoltFFI 绑定文件未生成，跳过复制"
    fi

    # 复制 .so 文件
    if [ -d "$AARCH64_DIR" ]; then
        echo "已复制 .so 文件:"
        ls -la "$AARCH64_DIR/"*.so 2>/dev/null || echo "  (无 .so 文件)"
    fi

    echo "产物复制完成"
    echo ""
fi

# ─── 5. 构建 Android APK ───
if [ "$BUILD_ANDROID" = true ]; then
    echo "━━━ 步骤 4: Android APK 构建 ━━━"

    cd "$PROJECT_ROOT"

    if [ "$BUILD_TYPE" = "release" ]; then
        echo "运行: ./gradlew assembleRelease"
        ./gradlew assembleRelease
        APK_PATH="$APP_DIR/build/outputs/apk/release/app-release.apk"
    else
        echo "运行: ./gradlew assembleDebug"
        ./gradlew assembleDebug
        APK_PATH="$APP_DIR/build/outputs/apk/debug/app-debug.apk"
    fi

    if [ -f "$APK_PATH" ]; then
        echo ""
        echo "━━━ 构建成功 ━━━"
        echo "APK 路径: $APK_PATH"
        ls -lh "$APK_PATH"
    else
        echo ""
        echo "━━━ 构建失败: APK 未生成 ━━━"
        exit 1
    fi
fi

echo ""
echo "=========================================="
echo "  构建完成"
echo "=========================================="