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

    private fun send(op: Int, data: ByteArray): ByteArray {
        require(data.size <= MAX_FILE + 16) { "File exceeds 8 MiB." }
        val bytes = command(op, data) ?: error("Could not read the project.")
        if (bytes.firstOrNull() == '!'.code.toByte()) {
            throw IllegalArgumentException(String(bytes, Charsets.UTF_8).drop(1))
        }
        return bytes
    }

    private fun call(op: Int, input: String = "") =
        String(send(op, input.toByteArray()), Charsets.UTF_8)

    const val MAX_FILE = 8 * 1024 * 1024

    fun sample() = JSONArray(call(1))
    fun validate(json: String) = JSONArray(call(2, json))
    fun update(scene: JSONArray) { call(4, scene.toString()) }
    fun move(index: Int, o: JSONObject) {
        val values = JSONArray().put(o.getJSONArray("p")).put(o.getJSONArray("r")).put(o.getJSONArray("s"))
        call(5, "$index:$values")
    }

    // Extension and NUL precede the unmodified file bytes in the JNI message.
    fun importFile(ext: String, data: ByteArray): Pair<String,JSONArray> {
        require(ext.length in 1..10) { "Unknown extension." }
        val result = String(send(10, (ext+"\u0000").toByteArray()+data), Charsets.UTF_8)
        return result.substringBefore('\n') to JSONArray(result.substringAfter('\n'))
    }
    fun exportFile(ext: String, scene: String) =
        send(11, (ext+"\u0000").toByteArray()+scene.toByteArray())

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
        undo.addLast(snapshot())
        while (undo.size > 1 && (undo.size > 30 || undo.sumOf { it.length } > 4 * 1024 * 1024)) {
            undo.removeFirst()
        }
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
        "s" -> value.coerceIn(0.0001, 2000000.0)
        "r" -> value.coerceIn(-360.0, 360.0)
        else -> value.coerceIn(-1000000.0, 1000000.0)
    }
}
