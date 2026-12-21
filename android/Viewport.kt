package com.fareezcen.umastudio

import android.content.Context
import android.graphics.*
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import kotlin.math.*

class Viewport(context: Context, val project: Project, val onChange: () -> Unit) : View(context) {
    private val brush = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private var buffer: Bitmap? = null
    private var colors = IntArray(0)
    private val density = resources.displayMetrics.density
    private var ratio = 1f
    private var yaw = .49f
    private var pitch = .37f
    private var span = 9.5f
    private var offsetX = 0f
    private var offsetY = 0f
    val center = FloatArray(3)
    var tool = "Orbit"
    var grid = true
    var wire = false
    var ready = false
    private var dirty = true
    private val unit get() = min(width, height) / span
    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private var lastX = 0f
    private var lastY = 0f
    private var gap = 0f
    private var dragging = false
    private var pinching = false
    private var modified = false

    init {
        contentDescription = "3D viewport"
        isClickable = true
    }

    fun update() {
        Engine.update(project.objects)
        redraw()
    }

    fun redraw() {
        dirty = true
        invalidate()
    }

    fun fit() {
        val lo = FloatArray(3) { Float.POSITIVE_INFINITY }
        val hi = FloatArray(3) { Float.NEGATIVE_INFINITY }
        for (i in 0 until project.objects.length()) {
            val item = project.objects.getJSONObject(i)
            if (item.optBoolean("hidden")) continue
            val pos = item.getJSONArray("p")
            val size = item.getJSONArray("s")
            for (k in 0..2) {
                val x = pos.getDouble(k).toFloat()
                val half = size.getDouble(k).toFloat() * .5f
                lo[k] = min(lo[k], x-half)
                hi[k] = max(hi[k], x+half)
            }
        }
        offsetX = 0f
        offsetY = 0f
        span = if (lo[0].isFinite()) .002f else 7f
        for (k in 0..2) {
            center[k] = if (lo[k].isFinite()) (hi[k]+lo[k])*.5f else 0f
            span = max(span, (hi[k]-lo[k])*1.46f)
        }
        redraw()
    }

    fun angle(a: Float, b: Float) {
        yaw = a
        pitch = b
        redraw()
    }

    fun zoom(factor: Float) {
        span = (span*factor).coerceIn(.0001f, 8000000f)
        redraw()
    }

    override fun onSizeChanged(w: Int, h: Int, oldW: Int, oldH: Int) {
        if (w < 2 || h < 2) return
        // Bound the native depth buffer and bitmap allocation even on 4K screens.
        ratio = min(1f, min(1180f / max(w,h), sqrt(640000f / (w.toFloat()*h))))
        val bw = max(2, (w*ratio).toInt())
        val bh = max(2, (h*ratio).toInt())
        buffer?.recycle()
        buffer = Bitmap.createBitmap(bw, bh, Bitmap.Config.ARGB_8888)
        colors = IntArray(bw*bh)
        dirty = true
    }

    override fun onDraw(canvas: Canvas) {
        val bitmap = buffer ?: return
        if (dirty) {
            val camera = floatArrayOf(yaw, pitch, unit*ratio, center[0], center[1], center[2],
                offsetX*ratio, offsetY*ratio)
            if (!Engine.paint(bitmap.width,bitmap.height,camera,project.selected,wire,colors)) {
                brush.color = Color.WHITE
                brush.textSize = 15*density
                canvas.drawText("Could not draw this view. Tap Frame all.", 12*density,height/2f,brush)
                return
            }
            bitmap.setPixels(colors,0,bitmap.width,0,0,bitmap.width,bitmap.height)
            dirty = false
            if (!ready) {
                ready = true
                contentDescription = "3D editor ready"
            }
        }
        canvas.drawColor(0xff242834.toInt())
        if (grid) {
            brush.color = 0x237e89ad
            brush.strokeWidth = max(1f,density*.45f)
            val dx = width*.5f+offsetX
            val dy = height*.46f+offsetY+unit*center[1]*cos(pitch)
            val step = span/10
            val sy = sin(yaw)
            val cy = cos(yaw)
            val sp = sin(pitch)
            fun line(x: Float, z: Float, u: Float, v: Float) {
                canvas.drawLine(dx+unit*(cy*x-sy*z),dy+unit*sp*(sy*x+cy*z),
                    dx+unit*(cy*u-sy*v),dy+unit*sp*(sy*u+cy*v),brush)
            }
            if (abs(sp) > .08f) for (i in -44..44) {
                line(i*step,-span*5,i*step,span*5)
                line(-span*5,i*step,span*5,i*step)
            }
        }
        canvas.drawBitmap(bitmap,null,Rect(0,0,width,height),brush.apply { alpha=255 })
        // Project the XYZ triad with the same camera basis as Rust.
        val x = width - 42*density
        val y = 44*density
        val xAxis = floatArrayOf(cos(yaw),0f,-sin(yaw))
        val yAxis = floatArrayOf(sin(yaw)*sin(pitch),-cos(pitch),cos(yaw)*sin(pitch))
        val palette = intArrayOf(0xffff788c.toInt(),0xff79dba1.toInt(),0xff79adff.toInt())
        brush.strokeWidth = 1.8f*density
        brush.textSize = 10*density
        brush.textAlign = Paint.Align.CENTER
        for (i in 0..2) {
            val px=x+xAxis[i]*26*density
            val py=y+yAxis[i]*26*density
            brush.color = palette[i]
            canvas.drawLine(x,y,px,py,brush)
            canvas.drawCircle(px,py,8*density,brush)
            brush.color = 0xff15171e.toInt()
            canvas.drawText("XYZ"[i].toString(),px,py+3.5f*density,brush)
        }
    }

    private fun drag(dx: Float, dy: Float) {
        val obj = project.current
        if (tool == "Orbit") {
            yaw -= dx/density*.009f
            pitch = (pitch+dy/density*.009f).coerceIn(-1.57f,1.57f)
        } else if (tool == "Pan") {
            offsetX += dx
            offsetY += dy
        } else if (obj != null && !obj.optBoolean("hidden")) {
            if (!modified) project.record()
            modified = true
            val axis = when(tool) { "Move" -> "p"; "Rotate" -> "r"; else -> "s" }
            val vector = obj.getJSONArray(axis)
            val changes = floatArrayOf((cos(yaw)*dx+sin(yaw)*sin(pitch)*dy)/unit,
                -cos(pitch)*dy/unit,(-sin(yaw)*dx+cos(yaw)*sin(pitch)*dy)/unit)
            for (i in 0..2) {
                val original=vector.getDouble(i)
                val value = when(axis) {
                    "p" -> original+changes[i]
                    "r" -> original+floatArrayOf(dy,dx,0f)[i]/density
                    else -> original*exp(((dx-dy)/density*.008).coerceIn(-4.0,4.0))
                }
                vector.put(i,limit(axis, round(value*10000)/10000))
            }
            Engine.move(project.selected, obj)
        }
        redraw()
    }

    override fun onTouchEvent(e: MotionEvent): Boolean {
        val x=e.x
        val y=e.y
        when(e.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                lastX=x; lastY=y; modified=false; dragging=false; pinching=false
            }
            MotionEvent.ACTION_POINTER_DOWN, MotionEvent.ACTION_MOVE -> {
                if (e.pointerCount>=2) {
                    val mx=(x+e.getX(1))/2
                    val my=(y+e.getY(1))/2
                    val length=max(1f,hypot(x-e.getX(1),y-e.getY(1)))
                    if (pinching && e.actionMasked==MotionEvent.ACTION_MOVE) {
                        offsetX+=mx-lastX
                        offsetY+=my-lastY
                        zoom(gap/length)
                    }
                    pinching=true
                    lastX=mx; lastY=my; gap=length
                } else if (!pinching && (dragging || hypot(x-lastX,y-lastY)>slop)) {
                    dragging=true
                    drag(x-lastX,y-lastY)
                    lastX=x; lastY=y
                }
            }
            MotionEvent.ACTION_CANCEL, MotionEvent.ACTION_UP -> {
                if (!pinching && !dragging && e.actionMasked==MotionEvent.ACTION_UP) {
                    performClick()
                    val index=Engine.pick((x*ratio).toInt(),(y*ratio).toInt())
                    if (index in 0 until project.objects.length()) {
                        project.selected=index
                        redraw()
                    }
                }
                onChange()
            }
        }
        return true
    }
}
