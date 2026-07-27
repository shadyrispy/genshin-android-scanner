package com.genshin.scanner

import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.widget.Button
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.NotificationManagerCompat

/// 主 Activity：权限引导 + 文件导入导出 + 扫描结果展示
class MainActivity : AppCompatActivity() {

    private lateinit var statusText: TextView
    private lateinit var permissionBtn: Button
    private lateinit var overlayBtn: Button
    private lateinit var batteryBtn: Button
    private lateinit var notificationBtn: Button
    private lateinit var startBtn: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        statusText = findViewById(R.id.status_text)
        permissionBtn = findViewById(R.id.btn_accessibility)
        overlayBtn = findViewById(R.id.btn_overlay)
        batteryBtn = findViewById(R.id.btn_battery)
        notificationBtn = findViewById(R.id.btn_notification)
        startBtn = findViewById(R.id.btn_start)

        permissionBtn.setOnClickListener {
            startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            })
        }

        overlayBtn.setOnClickListener {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION).apply {
                    data = Uri.parse("package:$packageName")
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                })
            }
        }

        batteryBtn.setOnClickListener {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS).apply {
                    data = Uri.parse("package:$packageName")
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                })
            }
        }

        notificationBtn.setOnClickListener {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                requestPermissions(arrayOf(android.Manifest.permission.POST_NOTIFICATIONS), 100)
            }
        }

        startBtn.setOnClickListener {
            if (checkAllPermissions()) {
                // 启动悬浮窗服务
                startForegroundService(Intent(this, FloatingWindowService::class.java))
            } else {
                Toast.makeText(this, "请先完成所有权限授权", Toast.LENGTH_LONG).show()
            }
        }

        // 厂商 ROM 权限引导
        findViewById<Button>(R.id.btn_rom_permission).setOnClickListener {
            showRomPermissionDialog()
        }
        findViewById<Button>(R.id.btn_auto_start).setOnClickListener {
            RomPermissionHelper.getAutoStartIntent(this).let { intent ->
                try { startActivity(intent) }
                catch (e: Exception) { startActivity(RomPermissionHelper.getAppSettingsIntent(this)) }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        updatePermissionStatus()
    }

    private fun updatePermissionStatus() {
        val accessibilityOk = checkAccessibilityService()
        val overlayOk = RomPermissionHelper.hasOverlayPermission(this)
        val batteryOk = RomPermissionHelper.hasBatteryOptimizationExemption(this)
        val notificationOk = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU)
            NotificationManagerCompat.from(this).areNotificationsEnabled()
        else true

        statusText.text = buildString {
            append("无障碍服务: ${if (accessibilityOk) "✓" else "✗"}\n")
            append("悬浮窗权限: ${if (overlayOk) "✓" else "✗"}\n")
            append("电池优化豁免: ${if (batteryOk) "✓" else "✗"}\n")
            append("通知权限: ${if (notificationOk) "✓" else "✗"}\n")
        }

        startBtn.isEnabled = accessibilityOk && overlayOk && batteryOk && notificationOk
    }

    private fun checkAccessibilityService(): Boolean {
        val am = getSystemService(ACCESSIBILITY_SERVICE) as android.view.accessibility.AccessibilityManager
        return am.getEnabledAccessibilityServiceList(
            android.accessibilityservice.AccessibilityServiceInfo.FEEDBACK_GENERIC
        ).any { it.resolveInfo.serviceInfo.packageName == packageName }
    }

    private fun checkAllPermissions(): Boolean {
        return checkAccessibilityService() &&
                RomPermissionHelper.hasOverlayPermission(this) &&
                RomPermissionHelper.hasBatteryOptimizationExemption(this) &&
                (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
                        NotificationManagerCompat.from(this).areNotificationsEnabled())
    }

    private fun showRomPermissionDialog() {
        AlertDialog.Builder(this)
            .setTitle("厂商权限管理")
            .setMessage("检测到 ${Build.BRAND} ROM，需要额外开启以下权限：\n\n" +
                    "1. 后台弹出界面\n2. 悬浮窗\n3. 自启动\n4. 电池无限制\n\n" +
                    "点击确定跳转到权限管理页")
            .setPositiveButton("确定") { _, _ ->
                RomPermissionHelper.getPermissionIntent(this).let { intent ->
                    try { startActivity(intent) }
                    catch (e: Exception) { startActivity(RomPermissionHelper.getAppSettingsIntent(this)) }
                }
            }
            .setNegativeButton("取消", null)
            .show()
    }
}