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
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import androidx.core.app.NotificationCompat
import com.genshin.scanner.rust.ScanConfig
import com.genshin.scanner.rust.ScanType
import com.genshin.scanner.rust.ProgressCallback
import com.genshin.scanner.rust.startScan
import kotlinx.coroutines.*

/// 前台服务 + 悬浮窗。维持进程存活，显示扫描状态、进度条、开始/停止按钮。
class FloatingWindowService : Service() {

    companion object {
        private const val NOTIFICATION_ID = 1001
        private const val CHANNEL_ID = "floating_window"
        const val ACTION_START_SCAN = "com.genshin.scanner.START_SCAN"
        const val ACTION_STOP_SCAN = "com.genshin.scanner.STOP_SCAN"

        @Volatile
        var instance: FloatingWindowService? = null
            private set

        @Volatile
        var isRunning: Boolean = false
            private set
    }

    private lateinit var windowManager: WindowManager
    private var floatingView: View? = null
    private var container: LinearLayout? = null
    private var statusText: TextView? = null
    private var progressBar: ProgressBar? = null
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

    /// 更新进度条
    fun updateProgress(current: Int, total: Int) {
        progressBar?.let {
            if (total > 0) {
                it.max = total
                it.progress = current
            }
        }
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

    /// 构建悬浮窗视图（状态文字 + 进度条 + 开始/停止按钮）
    private fun showFloatingWindow() {
        // 创建根容器
        container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(16, 12, 16, 12)
            setBackgroundColor(android.graphics.Color.parseColor("#E0000000"))
            // 圆角需要 API 21+
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
                background = android.graphics.drawable.GradientDrawable().apply {
                    setColor(android.graphics.Color.parseColor("#E0000000"))
                    cornerRadius = 16f
                }
            }
        }

        // 状态文字
        statusText = TextView(this).apply {
            text = "就绪"
            setTextColor(android.graphics.Color.WHITE)
            textSize = 14f
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            )
        }
        container?.addView(statusText)

        // 进度条
        progressBar = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                android.view.ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { setMargins(0, 8, 0, 8) }
            max = 100
            progress = 0
        }
        container?.addView(progressBar)

        // 按钮行
        val buttonRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            )
        }

        startButton = Button(this).apply {
            text = "开始"
            setTextColor(android.graphics.Color.WHITE)
            setBackgroundColor(android.graphics.Color.parseColor("#FF4CAF50"))
            layoutParams = LinearLayout.LayoutParams(
                0,
                LinearLayout.LayoutParams.WRAP_CONTENT,
                1f
            ).apply { setMargins(0, 0, 8, 0) }
            setOnClickListener {
                startScan()
            }
        }
        buttonRow.addView(startButton)

        stopButton = Button(this).apply {
            text = "停止"
            setTextColor(android.graphics.Color.WHITE)
            setBackgroundColor(android.graphics.Color.parseColor("#FFF44336"))
            layoutParams = LinearLayout.LayoutParams(
                0,
                LinearLayout.LayoutParams.WRAP_CONTENT,
                1f
            ).apply { setMargins(8, 0, 0, 0) }
            setOnClickListener {
                stopScan()
            }
        }
        buttonRow.addView(stopButton)

        container?.addView(buttonRow)

        floatingView = container

        // 拖拽支持
        floatingView?.setOnTouchListener { v, event ->
            if (event.action == MotionEvent.ACTION_MOVE) {
                val params = v.layoutParams as WindowManager.LayoutParams
                params.x = (event.rawX - v.width / 2).toInt()
                params.y = (event.rawY - v.height / 2).toInt()
                windowManager.updateViewLayout(v, params)
            }
            false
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
        updateProgress(0, 100)

        scanJob = scope.launch(Dispatchers.IO) {
            try {
                val modelDir = filesDir.absolutePath
                val config = ScanConfig(ScanType.ARTIFACTS, "zh", modelDir)
                val callback = object : ProgressCallback {
                    override fun onProgress(stage: String, current: UInt, total: UInt) {
                        updateStatusText("扫描中: $stage ($current/$total)")
                        updateProgress(current.toInt(), total.toInt())
                    }
                    override fun onError(message: String) {
                        updateStatusText("错误: $message")
                    }
                    override fun onComplete(goodJson: String) {
                        updateStatusText("扫描完成")
                        updateProgress(100, 100)
                    }
                }
                val result = startScan(platform, config, callback)
                updateStatusText("扫描完成: ${result.itemsScanned} 项, 耗时 ${result.durationMs}ms")
                updateProgress(100, 100)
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
        updateProgress(0, 100)
    }
}