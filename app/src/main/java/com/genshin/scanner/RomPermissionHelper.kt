package com.genshin.scanner

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings

/// 国产 ROM 权限管理辅助工具。
/// 提供直达厂商权限管理页和自启动管理页的 Intent。
object RomPermissionHelper {

    enum class RomBrand {
        XIAOMI,      // MIUI / HyperOS
        HUAWEI,      // EMUI / HarmonyOS
        OPPO,        // ColorOS
        VIVO,        // OriginOS
        SAMSUNG,
        OTHER
    }

    fun detectBrand(): RomBrand {
        val brand = Build.BRAND.lowercase()
        val manufacturer = Build.MANUFACTURER.lowercase()
        return when {
            brand.contains("xiaomi") || manufacturer.contains("xiaomi") -> RomBrand.XIAOMI
            brand.contains("huawei") || manufacturer.contains("huawei") -> RomBrand.HUAWEI
            brand.contains("oppo") || manufacturer.contains("oppo") -> RomBrand.OPPO
            brand.contains("vivo") || manufacturer.contains("vivo") ||
                    brand.contains("iqoo") -> RomBrand.VIVO
            brand.contains("samsung") || manufacturer.contains("samsung") -> RomBrand.SAMSUNG
            else -> RomBrand.OTHER
        }
    }

    /// 获取直达权限管理页的 Intent
    fun getPermissionIntent(context: Context): Intent {
        val pkg = context.packageName
        return when (detectBrand()) {
            RomBrand.XIAOMI -> {
                Intent("miui.intent.action.APP_PERM_EDITOR").apply {
                    setClassName(
                        "com.miui.securitycenter",
                        "com.miui.permcenter.permissions.AppPermissionsEditorActivity"
                    )
                    putExtra("extra_pkgname", pkg)
                }
            }
            RomBrand.HUAWEI -> {
                Intent().apply {
                    setClassName(
                        "com.huawei.systemmanager",
                        "com.huawei.permissionmanager.ui.MainActivity"
                    )
                }
            }
            RomBrand.OPPO -> {
                Intent().apply {
                    setClassName(
                        "com.coloros.safecenter",
                        "com.coloros.safecenter.permission.PermissionManagerActivity"
                    )
                }
            }
            RomBrand.VIVO -> {
                Intent().apply {
                    setClassName(
                        "com.iqoo.secure",
                        "com.iqoo.secure.MainActivity"
                    )
                }
            }
            else -> getAppSettingsIntent(context)
        }
    }

    /// 获取自启动管理页的 Intent
    fun getAutoStartIntent(context: Context): Intent {
        return when (detectBrand()) {
            RomBrand.XIAOMI -> {
                Intent().apply {
                    setClassName(
                        "com.miui.securitycenter",
                        "com.miui.permcenter.autostart.AutoStartManagementActivity"
                    )
                }
            }
            RomBrand.HUAWEI -> {
                Intent().apply {
                    setClassName(
                        "com.huawei.systemmanager",
                        "com.huawei.startupmgr.ui.StartupNormalAppListActivity"
                    )
                }
            }
            RomBrand.OPPO -> {
                Intent().apply {
                    setClassName(
                        "com.coloros.safecenter",
                        "com.coloros.safecenter.permission.startup.StartupAppListActivity"
                    )
                }
            }
            RomBrand.VIVO -> {
                Intent().apply {
                    setClassName(
                        "com.iqoo.secure",
                        "com.iqoo.secure.MainActivity"
                    )
                }
            }
            else -> getAppSettingsIntent(context)
        }
    }

    /// 获取应用详情页 Intent（兜底方案）
    fun getAppSettingsIntent(context: Context): Intent {
        return Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
            data = Uri.fromParts("package", context.packageName, null)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
    }

    /// 检查是否已授予悬浮窗权限
    fun hasOverlayPermission(context: Context): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            Settings.canDrawOverlays(context)
        } else true
    }

    /// 检查是否已豁免电池优化
    fun hasBatteryOptimizationExemption(context: Context): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            val powerManager = context.getSystemService(Context.POWER_SERVICE) as android.os.PowerManager
            powerManager.isIgnoringBatteryOptimizations(context.packageName)
        } else true
    }
}