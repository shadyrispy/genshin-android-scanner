package com.genshin.scanner

import android.accessibilityservice.AccessibilityService
import android.graphics.Bitmap
import android.os.Build
import android.view.Display
import androidx.annotation.RequiresApi
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

@RequiresApi(Build.VERSION_CODES.R)
object ScreenshotHelper {

    fun takeScreenshotSync(service: AccessibilityService): Bitmap {
        var result: Bitmap? = null
        val latch = CountDownLatch(1)

        service.takeScreenshot(
            Display.DEFAULT_DISPLAY,
            service.mainExecutor
        ) { res ->
            if (res.status == AccessibilityService.TakeScreenshotCallback.SUCCESS) {
                val hardwareBitmap = res.bitmap
                result = hardwareBitmap.copy(Bitmap.Config.ARGB_8888, false)
                hardwareBitmap.recycle()
            }
            latch.countDown()
        }

        latch.await(5, TimeUnit.SECONDS)
        return result ?: throw RuntimeException("截图超时或失败")
    }
}