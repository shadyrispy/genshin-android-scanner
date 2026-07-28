package com.genshin.scanner

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.app.NotificationManagerCompat

/// 权限状态数据类
data class PermissionState(
    val accessibilityEnabled: Boolean = false,
    val overlayPermissionGranted: Boolean = false,
    val batteryOptimizationIgnored: Boolean = false,
    val notificationEnabled: Boolean = false
) {
    val allGranted: Boolean
        get() = accessibilityEnabled &&
                overlayPermissionGranted &&
                batteryOptimizationIgnored &&
                notificationEnabled

    val grantedCount: Int
        get() = listOf(
            accessibilityEnabled,
            overlayPermissionGranted,
            batteryOptimizationIgnored,
            notificationEnabled
        ).count { it }
}

/// 权限引导工具类，提供统一的权限检查与 Intent 构造方法
object PermissionWizard {

    /// 检查所有权限状态
    fun checkAll(context: Context): PermissionState {
        return PermissionState(
            accessibilityEnabled = isAccessibilityServiceEnabled(context),
            overlayPermissionGranted = RomPermissionHelper.hasOverlayPermission(context),
            batteryOptimizationIgnored = RomPermissionHelper.hasBatteryOptimizationExemption(context),
            notificationEnabled = isNotificationEnabled(context)
        )
    }

    /// 检查无障碍服务是否已启用
    fun isAccessibilityServiceEnabled(context: Context): Boolean {
        val am = context.getSystemService(Context.ACCESSIBILITY_SERVICE) as
                android.view.accessibility.AccessibilityManager
        return am.getEnabledAccessibilityServiceList(
            android.accessibilityservice.AccessibilityServiceInfo.FEEDBACK_GENERIC
        ).any { it.resolveInfo.serviceInfo.packageName == context.packageName }
    }

    /// 检查是否已豁免电池优化
    fun isBatteryOptimizationIgnored(context: Context): Boolean {
        return RomPermissionHelper.hasBatteryOptimizationExemption(context)
    }

    /// 获取无障碍设置 Intent
    fun getAccessibilityIntent(): Intent {
        return Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
    }

    /// 获取悬浮窗权限 Intent
    fun getOverlayIntent(context: Context): Intent {
        return Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION).apply {
            data = Uri.parse("package:${context.packageName}")
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
    }

    /// 获取电池优化豁免 Intent
    fun getBatteryIntent(context: Context): Intent {
        return Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS).apply {
            data = Uri.parse("package:${context.packageName}")
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
    }

    /// 获取通知权限 Intent
    fun getNotificationIntent(context: Context): Intent? {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            return Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).apply {
                putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
        }
        return null
    }

    /// 获取厂商权限管理 Intent
    fun getRomPermissionIntent(context: Context): Intent {
        return RomPermissionHelper.getPermissionIntent(context)
    }

    /// 获取自启动管理 Intent
    fun getAutoStartIntent(context: Context): Intent {
        return RomPermissionHelper.getAutoStartIntent(context)
    }

    /// 获取应用详情页 Intent（兜底方案）
    fun getAppSettingsIntent(context: Context): Intent {
        return RomPermissionHelper.getAppSettingsIntent(context)
    }

    /// 检查通知权限
    private fun isNotificationEnabled(context: Context): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            NotificationManagerCompat.from(context).areNotificationsEnabled()
        } else true
    }
}