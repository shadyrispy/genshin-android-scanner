package com.genshin.scanner

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.AccessibilityServiceInfo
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

        // 从 XML 配置加载 serviceInfo（由 AndroidManifest 的 meta-data 引用）
        // 代码中也可以设置，但 XML 配置更易于管理
        val info = AccessibilityServiceInfo().apply {
            eventTypes = AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED
            packageNames = arrayOf(GENSHIN_PACKAGE, GENSHIN_PACKAGE_HOYOVERSE)
            feedbackType = AccessibilityServiceInfo.FEEDBACK_GENERIC
            flags = AccessibilityServiceInfo.FLAG_REQUEST_FILTER_KEY_EVENTS or
                    AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS
            notificationTimeout = 100
        }
        serviceInfo = info
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        // 监听窗口变化，用于检测原神是否前台
        // 事件类型已在 XML 中配置为 typeWindowStateChanged
        if (event?.packageName != null) {
            val isGenshin = event.packageName == GENSHIN_PACKAGE ||
                    event.packageName == GENSHIN_PACKAGE_HOYOVERSE
            Log.d(TAG, "窗口切换: ${event.packageName} (原神=$isGenshin)")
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
        return windows?.any { window ->
            window.root?.packageName?.let { pkg ->
                pkg == GENSHIN_PACKAGE || pkg == GENSHIN_PACKAGE_HOYOVERSE
            } ?: false
        } ?: false
    }
}