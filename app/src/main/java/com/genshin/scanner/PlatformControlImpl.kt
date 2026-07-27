package com.genshin.scanner

import android.accessibilityservice.AccessibilityService
import android.graphics.Bitmap
import android.os.Build
import android.util.DisplayMetrics
import android.view.Display
import android.view.WindowManager
import com.genshin.scanner.rust.PlatformControl
import com.genshin.scanner.rust.ScreenSize
import com.genshin.scanner.rust.PlatformKey
import java.nio.ByteBuffer
import java.util.concurrent.atomic.AtomicBoolean

/// Kotlin 实现 PlatformControl trait，供 Rust 回调。
/// 所有操作委托给 ScanAccessibilityService 的 AccessibilityService API。
class PlatformControlImpl(private val service: AccessibilityService) : PlatformControl {

    private val cancelled = AtomicBoolean(false)

    /// 重置取消标志（扫描开始前调用）
    fun resetCancel() { cancelled.set(false) }

    /// 请求取消（用户点击"停止"时调用）
    fun requestCancel() { cancelled.set(true) }

    override fun captureScreen(): ByteArray {
        val bitmap = ScreenshotHelper.takeScreenshotSync(service)
        val buffer = ByteBuffer.allocate(bitmap.byteCount)
        bitmap.copyPixelsToBuffer(buffer)
        bitmap.recycle()
        return buffer.array()
    }

    override fun clickAt(x: Double, y: Double) {
        GestureHelper.clickAt(service, x.toFloat(), y.toFloat())
    }

    override fun scroll(amount: Int) {
        GestureHelper.scroll(service, amount)
    }

    override fun keyPress(key: PlatformKey) {
        // 手机版无键盘，映射为点击屏幕按钮坐标
        // TODO: 坐标采集后补全
    }

    override fun getScreenSize(): ScreenSize {
        val wm = service.getSystemService(WindowManager::class.java)
        val bounds = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            wm.currentWindowMetrics.bounds
        } else {
            val metrics = DisplayMetrics()
            wm.defaultDisplay.getMetrics(metrics)
            android.graphics.Rect(0, 0, metrics.widthPixels, metrics.heightPixels)
        }
        return ScreenSize(
            width = bounds.width().toUInt(),
            height = bounds.height().toUInt()
        )
    }

    override fun checkCancel(): Boolean = cancelled.get()
}