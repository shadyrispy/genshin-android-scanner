package com.genshin.scanner

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Intent
import android.util.Log
import android.view.accessibility.AccessibilityEvent

/// 无障碍服务，提供截图和手势注入能力。
/// 系统绑定服务，生命周期独立于 Activity。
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

        // 配置服务信息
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
        val pm = packageManager
        // 简单实现：通过 AccessibilityService 的窗口检测
        return windows?.any { window ->
            window.root?.packageName?.let { pkg ->
                pkg == GENSHIN_PACKAGE || pkg == GENSHIN_PACKAGE_HOYOVERSE
            } ?: false
        } ?: false
    }
}