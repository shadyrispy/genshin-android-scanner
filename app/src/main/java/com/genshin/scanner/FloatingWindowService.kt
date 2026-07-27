package com.genshin.scanner

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.graphics.PixelFormat
import android.os.Build
import android.os.IBinder
import android.view.Gravity
import android.view.LayoutInflater
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.TextView
import androidx.core.app.NotificationCompat
import kotlinx.coroutines.*

/// 前台服务 + 悬浮窗。维持进程存活，显示扫描状态。
class FloatingWindowService : Service() {

    companion object {
        private const val NOTIFICATION_ID = 1001
        private const val CHANNEL_ID = "floating_window"
        const val ACTION_START_SCAN = "com.genshin.scanner.START_SCAN"
        const val ACTION_STOP_SCAN = "com.genshin.scanner.STOP_SCAN"

        @Volatile
        var instance: FloatingWindowService? = null
            private set

        var isRunning: Boolean = false
            private set
    }

    private lateinit var windowManager: WindowManager
    private var floatingView: View? = null
    private var statusText: TextView? = null
    private var startButton: Button? = null
    private var stopButton: Button? = null
    private val scope = CoroutineScope(Dispatchers.Main + SupervisorJob())
    private var scanJob: Job? = null

    override fun onCreate() {
        super.onCreate()
        instance = this
        windowManager = getSystemService(WINDOW_SERVICE) as WindowManager
        createNotificationChannel()
        startForeground(NOTIFICATION_ID, createNotification("原神扫描器运行中"))
        showFloatingWindow()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_START_SCAN -> startScan()
            ACTION_STOP_SCAN -> stopScan()
        }
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        super.onDestroy()
        instance = null
        isRunning = false
        scanJob?.cancel()
        scope.cancel()
        floatingView?.let { windowManager.removeView(it) }
    }

    /// 更新悬浮窗状态文本
    fun updateStatusText(text: String) {
        statusText?.text = text
        updateNotification("原神扫描器 - $text")
    }

    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID, "悬浮窗状态", NotificationManager.IMPORTANCE_LOW
            ).apply { setShowBadge(false) }
            val nm = getSystemService(NotificationManager::class.java)
            nm.createNotificationChannel(channel)
        }
    }

    private fun createNotification(text: String): Notification {
        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setContentTitle("原神扫描器")
            .setContentText(text)
            .setSmallIcon(android.R.drawable.ic_dialog_info)
            .setOngoing(true)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .build()
    }

    private fun updateNotification(text: String) {
        val nm = getSystemService(NotificationManager::class.java)
        nm.notify(NOTIFICATION_ID, createNotification(text))
    }

    private fun showFloatingWindow() {
        val inflater = getSystemService(LAYOUT_INFLATER_SERVICE) as LayoutInflater
        floatingView = inflater.inflate(android.R.layout.simple_list_item_2, null).apply {
            statusText = findViewById(android.R.id.text1)?.apply { text = "就绪" }
            findViewById<View>(android.R.id.text2)?.visibility = View.GONE

            val params = WindowManager.LayoutParams(
                WindowManager.LayoutParams.WRAP_CONTENT,
                WindowManager.LayoutParams.WRAP_CONTENT,
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O)
                    WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY
                else
                    WindowManager.LayoutParams.TYPE_PHONE,
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
                PixelFormat.TRANSLUCENT
            ).apply {
                gravity = Gravity.TOP or Gravity.START
                x = 100
                y = 200
            }

            // 拖拽
            setOnTouchListener { v, event ->
                if (event.action == MotionEvent.ACTION_MOVE) {
                    params.x = (event.rawX - v.width / 2).toInt()
                    params.y = (event.rawY - v.height / 2).toInt()
                    windowManager.updateViewLayout(v, params)
                }
                false
            }
        }

        floatingView?.let { windowManager.addView(it, getFloatingWindowParams()) }
    }

    private fun getFloatingWindowParams(): WindowManager.LayoutParams {
        return WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O)
                WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY
            else
                WindowManager.LayoutParams.TYPE_PHONE,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            x = 100
            y = 200
        }
    }

    private fun startScan() {
        if (isRunning) return
        isRunning = true
        val service = ScanAccessibilityService.instance
        val platform = service?.platformControl
        if (service == null || platform == null) {
            updateStatusText("错误：无障碍服务未运行")
            isRunning = false
            return
        }
        if (!service.isGenshinInForeground()) {
            updateStatusText("请在原神中打开背包")
            isRunning = false
            return
        }

        platform.resetCancel()
        updateStatusText("扫描中...")

        scanJob = scope.launch(Dispatchers.IO) {
            try {
                // 调用 Rust startScan（BoltFFI 生成的 API 使用 camelCase）
                // val result = GenshinScanner.startScan(platform, config, callback)
                updateStatusText("扫描完成")
            } catch (e: Exception) {
                updateStatusText("错误: ${e.message}")
            } finally {
                isRunning = false
            }
        }
    }

    private fun stopScan() {
        ScanAccessibilityService.instance?.platformControl?.requestCancel()
        scanJob?.cancel()
        isRunning = false
        updateStatusText("已停止")
    }
}