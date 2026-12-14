package com.sparkvisuals.client

import android.app.Service
import android.hardware.display.DisplayManager
import android.content.Intent
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.Typeface
import android.view.Display
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.text.SpannableString
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.view.Gravity
import android.view.MotionEvent
import android.view.WindowManager
import android.widget.LinearLayout
import android.widget.TextView
import org.json.JSONArray
import java.util.Locale
import kotlin.math.sqrt

class HudOverlayService : Service() {
    private lateinit var windowManager: WindowManager
    private lateinit var overlayContext: android.content.Context
    private var hudView: LinearLayout? = null
    private lateinit var layoutParams: WindowManager.LayoutParams
    private lateinit var info: TextView
    private var titleView: TextView? = null
    private var closeView: TextView? = null
    private val handler = Handler(Looper.getMainLooper())
    private val refreshTask = object : Runnable {
        override fun run() {
            updateHudText()
            handler.postDelayed(this, refreshIntervalMs())
        }
    }

    override fun onCreate() {
        super.onCreate()
        val displayManager = getSystemService(DISPLAY_SERVICE) as DisplayManager
        val display = displayManager.getDisplay(Display.DEFAULT_DISPLAY)
        overlayContext = createDisplayContext(display)
            .createWindowContext(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY, null)
        windowManager = overlayContext.getSystemService(WINDOW_SERVICE) as WindowManager
        showHud()
        updateHudText()
        handler.postDelayed(refreshTask, refreshIntervalMs())
    }

    private fun showHud() {
        val density = overlayContext.resources.displayMetrics.density
        val root = LinearLayout(overlayContext).apply {
            orientation = LinearLayout.VERTICAL
            setPadding((12*density).toInt(), (9*density).toInt(), (12*density).toInt(), (9*density).toInt())
            setBackgroundColor(Color.argb(225, 12, 12, 15))
        }
        val title = TextView(overlayContext).apply {
            text = "SPARKVISUALS • EXTERNAL HUD"
            textSize = 12f
            setTextColor(accentColor())
            typeface = Typeface.DEFAULT_BOLD
        }
        info = TextView(overlayContext).apply {
            textSize = 11f
            setTextColor(Color.WHITE)
            setPadding(0, (5*density).toInt(), 0, 0)
        }
        val close = TextView(overlayContext).apply {
            text = "×  CLOSE HUD"
            textSize = 10f
            setTextColor(accentColor())
            setPadding(0, (6*density).toInt(), 0, 0)
            setOnClickListener { stopSelf() }
        }
        titleView = title
        root.addView(title)
        root.addView(info)
        closeView = close
        root.addView(close)
        layoutParams = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            val saved = getSharedPreferences("sparkvisuals", MODE_PRIVATE)
            x = saved.getInt("hud_x", (16*density).toInt()).coerceAtLeast(0)
            y = saved.getInt("hud_y", (110*density).toInt()).coerceAtLeast(0)
        }
        title.setOnTouchListener(object : android.view.View.OnTouchListener {
            private var startX = 0
            private var startY = 0
            private var touchX = 0f
            private var touchY = 0f
            override fun onTouch(v: android.view.View, event: MotionEvent): Boolean {
                when (event.action) {
                    MotionEvent.ACTION_DOWN -> {
                        startX = layoutParams.x
                        startY = layoutParams.y
                        touchX = event.rawX
                        touchY = event.rawY
                        return true
                    }
                    MotionEvent.ACTION_MOVE -> {
                        val bounds = windowManager.currentWindowMetrics.bounds
                        val maxX = (bounds.width() - root.width).coerceAtLeast(0)
                        val maxY = (bounds.height() - root.height).coerceAtLeast(0)
                        layoutParams.x = (startX + (event.rawX - touchX).toInt()).coerceIn(0, maxX)
                        layoutParams.y = (startY + (event.rawY - touchY).toInt()).coerceIn(0, maxY)
                        windowManager.updateViewLayout(root, layoutParams)
                        return true
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        val bounds = windowManager.currentWindowMetrics.bounds
                        val maxX = (bounds.width() - root.width).coerceAtLeast(0)
                        val maxY = (bounds.height() - root.height).coerceAtLeast(0)
                        val fx = if (maxX > 0) layoutParams.x.toFloat() / maxX else 0f
                        val fy = if (maxY > 0) layoutParams.y.toFloat() / maxY else 0f
                        getSharedPreferences("sparkvisuals", MODE_PRIVATE).edit()
                            .putInt("hud_x", layoutParams.x)
                            .putInt("hud_y", layoutParams.y)
                            .putFloat("hud_x_fraction", fx.coerceIn(0f, 1f))
                            .putFloat("hud_y_fraction", fy.coerceIn(0f, 1f))
                            .apply()
                        return true
                    }
                }
                return false
            }
        })
        hudView = root
        windowManager.addView(root, layoutParams)
        root.post {
            val bounds = windowManager.currentWindowMetrics.bounds
            val maxX = (bounds.width() - root.width).coerceAtLeast(0)
            val maxY = (bounds.height() - root.height).coerceAtLeast(0)
            val prefs = getSharedPreferences("sparkvisuals", MODE_PRIVATE)
            val hasFractions = prefs.contains("hud_x_fraction") && prefs.contains("hud_y_fraction")
            val boundedX = if (hasFractions) {
                (prefs.getFloat("hud_x_fraction", 0f).coerceIn(0f, 1f) * maxX).toInt()
            } else layoutParams.x.coerceIn(0, maxX)
            val boundedY = if (hasFractions) {
                (prefs.getFloat("hud_y_fraction", 0f).coerceIn(0f, 1f) * maxY).toInt()
            } else layoutParams.y.coerceIn(0, maxY)
            layoutParams.x = boundedX
            layoutParams.y = boundedY
            windowManager.updateViewLayout(root, layoutParams)
            val fx = if (maxX > 0) boundedX.toFloat() / maxX else 0f
            val fy = if (maxY > 0) boundedY.toFloat() / maxY else 0f
            prefs.edit()
                .putInt("hud_x", boundedX).putInt("hud_y", boundedY)
                .putFloat("hud_x_fraction", fx.coerceIn(0f, 1f))
                .putFloat("hud_y_fraction", fy.coerceIn(0f, 1f))
                .apply()
        }
    }

    private fun updateHudText() {
        val prefs = getSharedPreferences("sparkvisuals", MODE_PRIVATE)
        val cx = prefs.getString("current_x", "")?.toDoubleOrNull()
        val cy = prefs.getString("current_y", "")?.toDoubleOrNull()
        val cz = prefs.getString("current_z", "")?.toDoubleOrNull()
        val coords = if (cx?.isFinite() == true && cy?.isFinite() == true && cz?.isFinite() == true) {
            "Manual XYZ: %.1f  %.1f  %.1f".format(Locale.US, cx, cy, cz)
        } else {
            "Coords: enter X/Y/Z in SparkVisuals → Markers"
        }
        var nearestColor: Int? = null
        val nearest = if (cx?.isFinite() == true && cz?.isFinite() == true) {
            try {
                val markers = JSONArray(prefs.getString("markers_json", "[]"))
                var nearestName: String? = null
                var nearestDistance = Double.POSITIVE_INFINITY
                for (i in 0 until markers.length()) {
                    val marker = markers.optJSONObject(i) ?: continue
                    if (!marker.optBoolean("enabled", true)) continue
                    val mx = marker.optDouble("x", Double.NaN)
                    val mz = marker.optDouble("z", Double.NaN)
                    if (!mx.isFinite() || !mz.isFinite()) continue
                    val dx = mx - cx
                    val dz = mz - cz
                    val distance = sqrt(dx * dx + dz * dz)
                    if (!distance.isFinite()) continue
                    if (distance < nearestDistance) {
                        nearestDistance = distance
                        nearestName = marker.optString("name", "Waypoint")
                        nearestColor = waypointColor(marker.optString("color", "Crimson"))
                    }
                }
                if (nearestName != null) {
                    "Nearest: $nearestName • %.1f blocks (X/Z)".format(Locale.US, nearestDistance)
                } else "Nearest: no valid enabled waypoints"
            } catch (_: Exception) {
                "Nearest: marker data unavailable"
            }
        } else "Nearest waypoint: enter finite current X/Z first"

        val fullText = "$coords\n$nearest\nManual data • external to Minecraft"
        val styled = SpannableString(fullText)
        nearestColor?.let { color ->
            val start = coords.length + 1
            val end = start + nearest.length
            if (start >= 0 && end <= styled.length) {
                styled.setSpan(ForegroundColorSpan(color), start, end, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
        }
        info.text = styled
        val accent = accentColor(prefs)
        titleView?.setTextColor(accent)
        closeView?.setTextColor(accent)
    }

    private fun refreshIntervalMs(): Long {
        val prefs = getSharedPreferences("sparkvisuals", MODE_PRIVATE)
        return prefs.getInt("overlay_refresh_ms", 2000).toLong().coerceIn(1000L, 5000L)
    }

    private fun accentColor(prefs: android.content.SharedPreferences = getSharedPreferences("sparkvisuals", MODE_PRIVATE)): Int =
        if (prefs.getBoolean("pref_theme", true)) Color.rgb(218, 35, 52) else Color.rgb(48, 155, 190)

    private fun waypointColor(name: String): Int = when (name) {
        "Crimson" -> Color.rgb(218, 35, 52)
        "Gold" -> Color.rgb(255, 195, 40)
        "Green" -> Color.rgb(70, 180, 90)
        "Blue" -> Color.rgb(65, 130, 220)
        "Purple" -> Color.rgb(170, 90, 220)
        "White" -> Color.WHITE
        else -> Color.WHITE
    }

    override fun onDestroy() {
        handler.removeCallbacks(refreshTask)
        hudView?.let { try { windowManager.removeView(it) } catch (_: Exception) {} }
        hudView = null
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
