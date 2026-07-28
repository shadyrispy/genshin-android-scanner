package com.genshin.scanner

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.widget.Button
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity

/// 主 Activity：权限引导向导 + 启动悬浮窗
///
/// 实现五步引导机制：
///   1. 无障碍服务 → 2. 悬浮窗权限 → 3. 电池优化豁免 → 4. 通知权限 → 5. 厂商 ROM 权限
class MainActivity : AppCompatActivity() {

    private lateinit var statusText: TextView
    private lateinit var permissionBtn: Button
    private lateinit var overlayBtn: Button
    private lateinit var batteryBtn: Button
    private lateinit var notificationBtn: Button
    private lateinit var romBtn: Button
    private lateinit var autoStartBtn: Button
    private lateinit var startBtn: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        statusText = findViewById(R.id.status_text)
        permissionBtn = findViewById(R.id.btn_accessibility)
        overlayBtn = findViewById(R.id.btn_overlay)
        batteryBtn = findViewById(R.id.btn_battery)
        notificationBtn = findViewById(R.id.btn_notification)
        romBtn = findViewById(R.id.btn_rom_permission)
        autoStartBtn = findViewById(R.id.btn_auto_start)
        startBtn = findViewById(R.id.btn_start)

        // 步骤 1: 无障碍服务
        permissionBtn.setOnClickListener {
            safeStartActivity(PermissionWizard.getAccessibilityIntent())
        }

        // 步骤 2: 悬浮窗权限
        overlayBtn.setOnClickListener {
            safeStartActivity(PermissionWizard.getOverlayIntent(this))
        }

        // 步骤 3: 电池优化豁免
        batteryBtn.setOnClickListener {
            safeStartActivity(PermissionWizard.getBatteryIntent(this))
        }

        // 步骤 4: 通知权限
        notificationBtn.setOnClickListener {
            val intent = PermissionWizard.getNotificationIntent(this)
            if (intent != null) {
                safeStartActivity(intent)
            } else {
                // Android 12 及以下无需通知权限
                Toast.makeText(this, "当前系统版本无需单独开启通知权限", Toast.LENGTH_SHORT).show()
            }
        }

        // 步骤 5: 厂商 ROM 权限引导
        romBtn.setOnClickListener {
            showRomPermissionDialog()
        }

        autoStartBtn.setOnClickListener {
            safeStartActivity(PermissionWizard.getAutoStartIntent(this))
        }

        // 启动扫描
        startBtn.setOnClickListener {
            val state = PermissionWizard.checkAll(this)
            if (state.allGranted) {
                startForegroundService(Intent(this, FloatingWindowService::class.java))
            } else {
                Toast.makeText(this, "请先完成所有权限授权", Toast.LENGTH_LONG).show()
            }
        }
    }

    override fun onResume() {
        super.onResume()
        updatePermissionStatus()
    }

    private fun updatePermissionStatus() {
        val state = PermissionWizard.checkAll(this)

        statusText.text = buildString {
            append("无障碍服务: ${if (state.accessibilityEnabled) "✓" else "✗"}\n")
            append("悬浮窗权限: ${if (state.overlayPermissionGranted) "✓" else "✗"}\n")
            append("电池优化豁免: ${if (state.batteryOptimizationIgnored) "✓" else "✗"}\n")
            append("通知权限: ${if (state.notificationEnabled) "✓" else "✗"}\n")
        }

        startBtn.isEnabled = state.allGranted
    }

    private fun showRomPermissionDialog() {
        val brand = RomPermissionHelper.detectBrand()
        AlertDialog.Builder(this)
            .setTitle("厂商权限管理")
            .setMessage("检测到 ${Build.BRAND} 设备 (${brand.name})，需要额外开启以下权限：\n\n" +
                    "1. 后台弹出界面\n2. 悬浮窗\n3. 自启动\n4. 电池无限制\n\n" +
                    "点击确定跳转到权限管理页")
            .setPositiveButton("确定") { _, _ ->
                val intent = PermissionWizard.getRomPermissionIntent(this)
                try {
                    startActivity(intent)
                } catch (e: Exception) {
                    startActivity(PermissionWizard.getAppSettingsIntent(this))
                }
            }
            .setNegativeButton("取消", null)
            .show()
    }

    /// 安全启动 Activity，捕获 ActivityNotFoundException
    private fun safeStartActivity(intent: Intent) {
        try {
            startActivity(intent)
        } catch (e: Exception) {
            Toast.makeText(this, "无法跳转，请手动前往设置", Toast.LENGTH_LONG).show()
            // 兜底：跳转到应用详情页
            safeStartActivity(PermissionWizard.getAppSettingsIntent(this))
        }
    }
}