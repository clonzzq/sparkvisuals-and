package com.sparkvisuals.client

import android.app.Activity
import android.opengl.GLES20
import android.opengl.GLSurfaceView
import android.opengl.Matrix
import android.os.Bundle
import android.view.MotionEvent
import android.view.View
import android.widget.FrameLayout
import android.widget.TextView
import javax.microedition.khronos.egl.EGLConfig
import javax.microedition.khronos.opengles.GL10
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer

/**
 * Standalone renderer validation scene. It does not attach to or inspect Minecraft.
 */
class RendererActivity : Activity(), GLSurfaceView.Renderer {
    private lateinit var surface: GLSurfaceView
    @Volatile private var angleX = 22f
    @Volatile private var angleY = -28f
    private var previousX = 0f
    private var previousY = 0f
    private var program = 0
    private var positionHandle = 0
    private var colorHandle = 0
    private var mvpHandle = 0
    private val projection = FloatArray(16)
    private val view = FloatArray(16)
    private val model = FloatArray(16)
    private val vp = FloatArray(16)
    private val mvp = FloatArray(16)
    private lateinit var cube: FloatBuffer
    private lateinit var grid: FloatBuffer
    private var cubeCount = 0
    private var gridCount = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        surface = GLSurfaceView(this).apply {
            setEGLContextClientVersion(2)
            setRenderer(this@RendererActivity)
            renderMode = GLSurfaceView.RENDERMODE_CONTINUOUSLY
            setOnTouchListener { _, event -> handleDrag(event) }
        }
        val root = FrameLayout(this)
        root.addView(surface, FrameLayout.LayoutParams(-1, -1))
        val label = TextView(this).apply {
            text = "SPARKVISUALS • GLES TEST SCENE\nDrag to rotate • Not connected to Minecraft"
            setTextColor(0xffffffff.toInt())
            textSize = 12f
            setPadding(20, 20, 20, 20)
            setBackgroundColor(0xaa101014.toInt())
        }
        root.addView(label, FrameLayout.LayoutParams(-1, -2))
        setContentView(root)
    }

    override fun onResume() {
        super.onResume()
        if (::surface.isInitialized) surface.onResume()
    }

    override fun onPause() {
        if (::surface.isInitialized) surface.onPause()
        super.onPause()
    }

    private fun handleDrag(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> { previousX = event.x; previousY = event.y; return true }
            MotionEvent.ACTION_MOVE -> {
                val dx = event.x - previousX
                val dy = event.y - previousY
                previousX = event.x
                previousY = event.y
                angleY += dx * 0.6f
                angleX = (angleX + dy * 0.6f).coerceIn(-85f, 85f)
                return true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> return true
        }
        return false
    }

    override fun onSurfaceCreated(gl: GL10?, config: EGLConfig?) {
        GLES20.glClearColor(0.035f, 0.035f, 0.045f, 1f)
        GLES20.glEnable(GLES20.GL_DEPTH_TEST)
        val vertex = "attribute vec3 aPosition; attribute vec4 aColor; uniform mat4 uMvp; varying vec4 vColor; void main(){ gl_Position=uMvp*vec4(aPosition,1.0); vColor=aColor; }"
        val fragment = "precision mediump float; varying vec4 vColor; void main(){ gl_FragColor=vColor; }"
        val vertexShader = compile(GLES20.GL_VERTEX_SHADER, vertex)
        val fragmentShader = try {
            compile(GLES20.GL_FRAGMENT_SHADER, fragment)
        } catch (failure: Throwable) {
            GLES20.glDeleteShader(vertexShader)
            throw failure
        }
        program = GLES20.glCreateProgram()
        if (program == 0) {
            GLES20.glDeleteShader(vertexShader)
            GLES20.glDeleteShader(fragmentShader)
            throw IllegalStateException("GLES program allocation failed")
        }
        GLES20.glAttachShader(program, vertexShader)
        GLES20.glAttachShader(program, fragmentShader)
        GLES20.glLinkProgram(program)
        // Shader objects are no longer needed after linking; release them even
        // when the program fails to link so context recreation stays bounded.
        GLES20.glDeleteShader(vertexShader)
        GLES20.glDeleteShader(fragmentShader)
        val status = IntArray(1)
        GLES20.glGetProgramiv(program, GLES20.GL_LINK_STATUS, status, 0)
        if (status[0] == 0) {
            val log = GLES20.glGetProgramInfoLog(program)
            GLES20.glDeleteProgram(program)
            program = 0
            throw IllegalStateException("GLES program link failed: " + log)
        }
        positionHandle = GLES20.glGetAttribLocation(program, "aPosition")
        colorHandle = GLES20.glGetAttribLocation(program, "aColor")
        mvpHandle = GLES20.glGetUniformLocation(program, "uMvp")
        buildGeometry()
    }

    private fun compile(type: Int, source: String): Int {
        val shader = GLES20.glCreateShader(type)
        if (shader == 0) throw IllegalStateException("GLES shader allocation failed")
        GLES20.glShaderSource(shader, source)
        GLES20.glCompileShader(shader)
        val status = IntArray(1)
        GLES20.glGetShaderiv(shader, GLES20.GL_COMPILE_STATUS, status, 0)
        if (status[0] == 0) {
            val log = GLES20.glGetShaderInfoLog(shader)
            GLES20.glDeleteShader(shader)
            throw IllegalStateException("GLES shader compile failed: " + log)
        }
        return shader
    }

    private fun buildGeometry() {
        val vertices = ArrayList<Float>()
        val faces = arrayOf(
            floatArrayOf(-1f,-1f,1f, 1f,-1f,1f, 1f,1f,1f, -1f,1f,1f),
            floatArrayOf(1f,-1f,-1f, -1f,-1f,-1f, -1f,1f,-1f, 1f,1f,-1f),
            floatArrayOf(-1f,1f,1f, 1f,1f,1f, 1f,1f,-1f, -1f,1f,-1f),
            floatArrayOf(-1f,-1f,-1f, 1f,-1f,-1f, 1f,-1f,1f, -1f,-1f,1f),
            floatArrayOf(1f,-1f,1f, 1f,-1f,-1f, 1f,1f,-1f, 1f,1f,1f),
            floatArrayOf(-1f,-1f,-1f, -1f,-1f,1f, -1f,1f,1f, -1f,1f,-1f)
        )
        val colors = arrayOf(
            floatArrayOf(0.92f,0.18f,0.25f,1f), floatArrayOf(0.55f,0.08f,0.13f,1f),
            floatArrayOf(0.95f,0.32f,0.38f,1f), floatArrayOf(0.42f,0.07f,0.1f,1f),
            floatArrayOf(0.72f,0.12f,0.2f,1f), floatArrayOf(0.62f,0.1f,0.16f,1f)
        )
        val order = intArrayOf(0,1,2,0,2,3)
        for (f in faces.indices) for (idx in order) {
            val p = idx * 3
            repeat(3) { vertices.add(faces[f][p + it]) }
            repeat(4) { vertices.add(colors[f][it]) }
        }
        cube = buffer(vertices.toFloatArray())
        cubeCount = vertices.size / 7

        val lines = ArrayList<Float>()
        for (i in -5..5) {
            addVertex(lines, i.toFloat(), -1.05f, -5f, 0.25f,0.28f,0.32f,1f)
            addVertex(lines, i.toFloat(), -1.05f, 5f, 0.25f,0.28f,0.32f,1f)
            addVertex(lines, -5f, -1.05f, i.toFloat(), 0.25f,0.28f,0.32f,1f)
            addVertex(lines, 5f, -1.05f, i.toFloat(), 0.25f,0.28f,0.32f,1f)
        }
        grid = buffer(lines.toFloatArray())
        gridCount = lines.size / 7
    }

    private fun addVertex(out: MutableList<Float>, x: Float, y: Float, z: Float, r: Float, g: Float, b: Float, a: Float) {
        out.add(x); out.add(y); out.add(z); out.add(r); out.add(g); out.add(b); out.add(a)
    }

    private fun buffer(values: FloatArray): FloatBuffer =
        ByteBuffer.allocateDirect(values.size * 4).order(ByteOrder.nativeOrder()).asFloatBuffer().apply { put(values); position(0) }

    override fun onSurfaceChanged(gl: GL10?, width: Int, height: Int) {
        GLES20.glViewport(0, 0, width, height)
        Matrix.perspectiveM(projection, 0, 45f, width.toFloat() / height.coerceAtLeast(1), 0.1f, 100f)
    }

    override fun onDrawFrame(gl: GL10?) {
        GLES20.glClear(GLES20.GL_COLOR_BUFFER_BIT or GLES20.GL_DEPTH_BUFFER_BIT)
        GLES20.glUseProgram(program)
        Matrix.setLookAtM(view, 0, 0f, 2.8f, 7f, 0f, 0f, 0f, 0f, 1f, 0f)
        Matrix.multiplyMM(vp, 0, projection, 0, view, 0)

        // The ground grid belongs to the scene, not to the draggable cube model.
        GLES20.glUniformMatrix4fv(mvpHandle, 1, false, vp, 0)
        draw(grid, gridCount, GLES20.GL_LINES)

        Matrix.setIdentityM(model, 0)
        Matrix.rotateM(model, 0, angleX, 1f, 0f, 0f)
        Matrix.rotateM(model, 0, angleY, 0f, 1f, 0f)
        Matrix.multiplyMM(mvp, 0, vp, 0, model, 0)
        GLES20.glUniformMatrix4fv(mvpHandle, 1, false, mvp, 0)
        draw(cube, cubeCount, GLES20.GL_TRIANGLES)
    }

    private fun draw(data: FloatBuffer, count: Int, mode: Int) {
        data.position(0)
        GLES20.glEnableVertexAttribArray(positionHandle)
        GLES20.glEnableVertexAttribArray(colorHandle)
        GLES20.glVertexAttribPointer(positionHandle, 3, GLES20.GL_FLOAT, false, 28, data)
        data.position(3)
        GLES20.glVertexAttribPointer(colorHandle, 4, GLES20.GL_FLOAT, false, 28, data)
        GLES20.glDrawArrays(mode, 0, count)
        GLES20.glDisableVertexAttribArray(positionHandle)
        GLES20.glDisableVertexAttribArray(colorHandle)
    }
}
