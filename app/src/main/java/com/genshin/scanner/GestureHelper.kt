package com.genshin.scanner

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.graphics.Path
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

object GestureHelper {

    fun clickAt(service: AccessibilityService, x: Float, y: Float) {
        val path = Path().apply { moveTo(x, y) }
        val gesture = GestureDescription.Builder()
            .addStroke(GestureDescription.StrokeDescription(path, 0, 50))
            .build()
        val latch = CountDownLatch(1)
        service.dispatchGesture(gesture, object : AccessibilityService.GestureResultCallback() {
            override fun onCompleted(gestureDescription: GestureDescription) { latch.countDown() }
        }, null)
        latch.await(1, TimeUnit.SECONDS)
    }

    fun scroll(service: AccessibilityService, amount: Int) {
        val wm = service.getSystemService(android.view.WindowManager::class.java)
        val metrics = android.util.DisplayMetrics()
        wm.defaultDisplay.getMetrics(metrics)
        val midX = metrics.widthPixels / 2f
        val startY = metrics.heightPixels * 0.6f
        val endY = metrics.heightPixels * 0.4f

        val path = Path().apply {
            moveTo(midX, startY)
            lineTo(midX, endY)
        }
        val gesture = GestureDescription.Builder()
            .addStroke(GestureDescription.StrokeDescription(path, 0, 300))
            .build()
        val latch = CountDownLatch(1)
        service.dispatchGesture(gesture, object : AccessibilityService.GestureResultCallback() {
            override fun onCompleted(gestureDescription: GestureDescription) { latch.countDown() }
        }, null)
        latch.await(1, TimeUnit.SECONDS)
    }
}