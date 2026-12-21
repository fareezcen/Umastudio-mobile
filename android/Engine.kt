package com.fareezcen.umastudio

import org.json.JSONArray
import org.json.JSONObject
import java.util.ArrayDeque

object Engine {
    init { System.loadLibrary("uma") }

    private external fun command(op: Int, data: ByteArray): ByteArray?
    external fun paint(width: Int, height: Int, camera: FloatArray, selected: Int,
                       wire: Boolean, pixels: IntArray): Boolean
    external fun pick(x: Int, y: Int): Int

    private fun call(op: Int, input: String = ""): String {
        val bytes = input.toByteArray(Charsets.UTF_8)
        require(bytes.size <= 65536) { "Project exceeds 64 KiB." }
        val result = String(command(op, bytes) ?: error("Could not read the project."), Charsets.UTF_8)
        require(!result.startsWith("!")) { result.drop(1) }
        return result
    }

    fun sample() = JSONArray(call(1))
    fun validate(json: String) = JSONArray(call(2, json))
    fun export(scene: JSONArray) = call(3, scene.toString())
    fun update(scene: JSONArray) { call(4, scene.toString()) }
}

class Project {
    var title = "Lighthouse Island"
    var objects = Engine.sample()
    var selected = 0
    val current: JSONObject? get() = objects.optJSONObject(selected)
    val undo = ArrayDeque<String>()
    val redo = ArrayDeque<String>()

    fun snapshot() = JSONObject().put("title", title).put("selected", selected)
        .put("objects", objects).toString()

    fun restore(text: String) {
        val state = JSONObject(text)
        val next = Engine.validate(state.getJSONArray("objects").toString())
        title = state.optString("title", "Untitled").take(40)
        objects = next
        selected = if (next.length() == 0) -1 else state.optInt("selected", 0).coerceIn(0, next.length()-1)
    }

    fun record() {
        if (undo.size >= 30) undo.removeFirst()
        undo.addLast(snapshot())
        redo.clear()
    }

    fun travel(back: Boolean) {
        val from = if (back) undo else redo
        val to = if (back) redo else undo
        if (from.isEmpty()) return
        to.addLast(snapshot())
        restore(from.removeLast())
    }
}

val shapes = linkedMapOf("box" to "Cube", "sphere" to "Sphere", "cylinder" to "Cylinder",
    "cone" to "Cone", "torus" to "Torus", "pyramid" to "Pyramid", "tower" to "Tower",
    "rock" to "Rock", "island" to "Island")

fun shape(key: String, position: FloatArray) = JSONObject()
    .put("shape", key).put("name", shapes[key]).put("color", "#A07FFF")
    .put("p", JSONArray(position)).put("r", JSONArray("[0,0,0]")).put("s", JSONArray("[1,1,1]"))

fun limit(axis: String, value: Double): Double {
    require(value.isFinite()) { "Enter a finite number." }
    return when(axis) {
        "s" -> value.coerceIn(0.01, 100.0)
        "r" -> value.coerceIn(-360.0, 360.0)
        else -> value.coerceIn(-100.0, 100.0)
    }
}
