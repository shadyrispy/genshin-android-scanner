package com.genshin.scanner

import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.util.Log
import android.view.accessibility.AccessibilityEvent

/// 无障碍服务，提供截图和手势注入能力。
/// 系统绑定服务，生命周期独立于 Activity。
///
/// 配置引用：res/xml/accessibility_service_config.xml
class ScanAccessibilityService : AccessibilityService() {

    companion object {
        private const val TAG = "ScanAccessibility"
        const val GENSHIN_PACKAGE = "com.miHoYo.GenshinImpact"
        const val GENSHIN_PACKAGE_HOYOVERSE = "com.HoYoverse.GenshinImpact"

        @Volatile
        var instance: ScanAccessibilityService? = null
            private set
    }

    /// PlatformControl 实现，供 Rust 回调
    val platformControl: PlatformControlImpl by lazy { PlatformControlImpl(this) }

    override fun onServiceConnected() {
        super.onServiceConnected()
        instance = this
        Log.i(TAG, "无障碍服务已连接")
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        if (event?.packageName != null) {
            Log.d(TAG, "窗口切换: ${event.packageName}")
        }
    }

    override fun onInterrupt() {
        Log.w(TAG, "无障碍服务被中断")
    }

    override fun onDestroy() {
        super.onDestroy()
        instance = null
        Log.i(TAG, "无障碍服务已销毁")
    }

    /// 检测原神是否在前台运行
    fun isGenshinInForeground(): Boolean {
        // 优先用 rootInActiveWindow
        try {
            val root = rootInActiveWindow
            if (root != null) {
                val pkg = root.packageName?.toString()
                if (pkg == GENSHIN_PACKAGE || pkg == GENSHIN_PACKAGE_HOYOVERSE) return true
            }
        } catch (_: Exception) {}

        // 兜底：遍历 windows
        try {
            windows?.forEach { window ->
                window.root?.packageName?.let { pkg ->
                    if (pkg == GENSHIN_PACKAGE || pkg == GENSHIN_PACKAGE_HOYOVERSE) return true
                }
            }
        } catch (_: Exception) {}

        return false
    }
}