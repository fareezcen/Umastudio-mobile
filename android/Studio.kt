package com.fareezcen.umastudio

import android.app.*
import android.content.*
import android.graphics.*
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.*
import android.text.TextUtils
import android.text.InputType
import android.text.InputFilter
import android.view.*
import android.widget.*
import org.json.*
import kotlin.math.*

private const val OPEN = 1
private const val SAVE = 2
private const val INK = 0xff15171e.toInt()
private const val PANEL = 0xff252835.toInt()
private const val ACCENT = 0xff805bef.toInt()
private const val MUTED = 0xffbdc3d4.toInt()
private const val MATCH = -1
private const val WRAP = -2

class Studio : Activity() {
    private lateinit var project: Project
    private lateinit var view: Viewport
    private lateinit var heading: TextView
    private lateinit var status: TextView
    private lateinit var undo: TextView
    private lateinit var redo: TextView
    private val tools = mutableMapOf<String,TextView>()
    private val prefs by lazy { getSharedPreferences("studio", MODE_PRIVATE) }
    private var pending: ByteArray? = null
    private var dialog: Dialog? = null
    private val fontScale get() = resources.displayMetrics.density
    private fun dp(x: Int) = (x * fontScale).roundToInt()
    private fun toast(s: String) = Toast.makeText(this,s,Toast.LENGTH_SHORT).show()
    private fun guarded(action: () -> Unit) {
        try { action() } catch(e: Exception) {
            toast(if (e is IllegalArgumentException) e.message ?: "Invalid value." else "Could not read the project.")
        }
    }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.statusBarColor = INK
        window.navigationBarColor = INK
        try {
            project = Project()
            val saved = prefs.getString("scene",null)
            if (saved != null) guarded { project.restore(saved) }
            buildUi()
            refresh(true)
        } catch (error: LinkageError) {
            setContentView(label("This APK cannot load the 3D engine. Install the Universal APK for your device.",16))
        }
    }

    private fun background(color: Int, corner: Int = 10) = GradientDrawable().apply {
        setColor(color)
        cornerRadius = dp(corner).toFloat()
    }

    private fun label(value: String, size: Int = 14) = TextView(this).apply {
        text = value
        textSize = size.toFloat()
        gravity = Gravity.CENTER
        setTextColor(Color.WHITE)
        setPadding(dp(5),dp(4),dp(5),dp(4))
    }

    private fun column() = LinearLayout(this).apply { orientation=LinearLayout.VERTICAL }
    private fun row() = LinearLayout(this).apply { gravity=Gravity.CENTER_VERTICAL }
    private fun LinearLayout.cell(child: View, height: Int=46, width: Int=0, weight: Float=if(width==0) 1f else 0f) {
        addView(child,LinearLayout.LayoutParams(if(width>0)dp(width) else width,if(height>0)dp(height) else height,weight))
    }

    private fun icon(name: String) = getDrawable(resources.getIdentifier(name,"drawable",packageName))!!.mutate()

    private fun button(name: String, graphic: String?=null, color: Int=Color.TRANSPARENT,
                       caption: Boolean=false, action: () -> Unit) = label(if(graphic==null||caption)name else "",if(caption)11 else 14).apply {
        contentDescription = name
        setSingleLine()
        ellipsize=TextUtils.TruncateAt.END
        background = background(color)
        if (graphic!=null) {
            val d=icon(graphic)
            d.setBounds(0,0,dp(21),dp(21))
            if (caption) {
                compoundDrawablePadding=dp(4)
                setCompoundDrawables(null,d,null,null)
            } else {
                // Center a single icon using a top drawable with no text line.
                textSize=0f
                setCompoundDrawables(null,d,null,null)
            }
        }
        isFocusable=true
        setOnClickListener { guarded(action) }
    }

    private fun buildUi() {
        val root=column().apply { setBackgroundColor(INK) }
        if(Build.VERSION.SDK_INT>=35) {
            root.setOnApplyWindowInsetsListener { v, insets ->
                val bars = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout() or WindowInsets.Type.ime())
                v.setPadding(bars.left,bars.top,bars.right,bars.bottom)
                WindowInsets.CONSUMED
            }
        }
        val bar=row().apply { setPadding(dp(6),0,dp(8),0) }
        heading=button("Project menu") { projects() }.apply {
            gravity=Gravity.CENTER_VERTICAL
            typeface=Typeface.DEFAULT_BOLD
            val logo=icon("icon")
            logo.setBounds(0,0,dp(32),dp(32))
            setCompoundDrawables(logo,null,icon("chevrondown").apply{setBounds(0,0,dp(15),dp(15))},null)
            compoundDrawablePadding=dp(4)
        }
        bar.cell(heading)
        undo=button("Undo","undo2") { project.travel(true); refresh(true) }
        redo=button("Redo","redo2") { project.travel(false); refresh(true) }
        bar.cell(undo,44,44)
        bar.cell(redo,44,44)
        bar.cell(button("Import","upload"){open()},44,44)
        bar.cell(button("Export","download",ACCENT){exports()},40,42)
        root.cell(bar,56,MATCH)

        val stage=FrameLayout(this)
        view=Viewport(this,project) { sync() }
        stage.addView(view,FrameLayout.LayoutParams(MATCH,MATCH))
        fun overlay(v: View, where: Int) {
            val p=FrameLayout.LayoutParams(WRAP,WRAP,where)
            p.setMargins(dp(8),dp(9),dp(8),dp(9))
            stage.addView(v,p)
        }
        overlay(button("  Orthographic  ▾",color=INK){camera()},Gravity.START or Gravity.TOP)
        val left=column().apply{background=background(INK,13);setPadding(dp(3),dp(3),dp(3),dp(3))}
        for((name,graphic) in listOf("Orbit" to "orbit","Move" to "move","Rotate" to "rotate3d","Scale" to "scaling","Pan" to "hand")) {
            val b=button(name,graphic){ selectTool(name);toast(name) }
            tools[name]=b
            left.cell(b,38,38)
        }
        overlay(left,Gravity.START or Gravity.CENTER_VERTICAL)
        selectTool("Orbit")
        val right=column().apply{background=background(INK,13)}
        right.cell(button("Frame all","scan"){view.fit()},41,41)
        right.cell(button("Zoom in","zoomin"){view.zoom(.8f)},41,41)
        right.cell(button("Zoom out","zoomout"){view.zoom(1.25f)},41,41)
        overlay(right,Gravity.END or Gravity.CENTER_VERTICAL)
        status=label("",12).apply{
            maxWidth=dp(235)
            maxLines=2
            ellipsize=TextUtils.TruncateAt.END
            gravity=Gravity.START
            setTextColor(0xffeaebfa.toInt())
        }
        overlay(status,Gravity.START or Gravity.BOTTOM)
        overlay(button("  ?  ",color=INK){help()},Gravity.END or Gravity.BOTTOM)
        root.cell(stage,0,MATCH,1f)
        val bottom=row()
        bottom.cell(button("Add","plus",caption=true){add()},58)
        bottom.cell(button("Objects","layers",caption=true){objects()},58)
        bottom.cell(button("Properties","slidershorizontal",caption=true){properties()},58)
        bottom.cell(button("AI Assistant","sparkles",caption=true){assistant()}.apply{setTextColor(0xffc0a7ff.toInt())},58)
        root.cell(bottom,64,MATCH)
        setContentView(root)
    }

    private fun selectTool(name: String) {
        view.tool=name
        tools.forEach { (key,value) -> value.background=background(if(key==name) ACCENT else INK) }
    }

    private fun sync() {
        heading.text=project.title
        val count=(0 until project.objects.length()).count { !project.objects.getJSONObject(it).optBoolean("hidden") }
        val name=project.current?.optString("name") ?: "Empty project"
        status.text="$name\n$count visible " + if (count==1) "object" else "objects"
        undo.isEnabled=project.undo.isNotEmpty()
        redo.isEnabled=project.redo.isNotEmpty()
        for (b in listOf(undo,redo)) b.alpha=if (b.isEnabled) 1f else .35f
        prefs.edit().putString("scene",project.snapshot()).apply()
    }
    private fun refresh(fit: Boolean=false) {
        view.update()
        if (fit) view.fit()
        sync()
    }

    private fun close() { dialog?.dismiss(); dialog=null }
    private fun sheet(title: String, content: LinearLayout.() -> Unit) {
        close()
        val d=Dialog(this,android.R.style.Theme_Material_Dialog_NoActionBar)
        dialog=d
        val box=column().apply { setPadding(dp(15),dp(8),dp(15),dp(18)) }
        val top=row()
        top.cell(label(title,18).apply { typeface=Typeface.DEFAULT_BOLD; gravity=Gravity.START or Gravity.CENTER_VERTICAL })
        top.cell(button("×"){close()}.apply {textSize=22f;contentDescription="Close"},44,44)
        box.addView(top)
        content(box)
        val scroll=ScrollView(this)
        scroll.addView(box)
        d.setContentView(scroll)
        d.window?.apply {
            setBackgroundDrawable(background(0xff191c25.toInt(),18))
            setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
        }
        d.show()
        d.window?.setLayout(min(dp(430),resources.displayMetrics.widthPixels-dp(20)),WRAP)
    }

    private fun LinearLayout.choice(name: String, primary: Boolean=false, action: ()->Unit) {
        cell(button(name,color=if(primary) ACCENT else Color.TRANSPARENT){
            close()
            action()
        }.apply{ if(!primary)gravity=Gravity.START or Gravity.CENTER_VERTICAL },46,MATCH)
    }
    private fun LinearLayout.note(text: String) {
        addView(label(text,14).apply { gravity=Gravity.START;setTextColor(MUTED);setLineSpacing(dp(4).toFloat(),1f) })
    }
    private fun field(initial: String, hintText: String) = EditText(this).apply {
        setText(initial)
        hint=hintText
        contentDescription=hintText
        setSingleLine()
        setTextColor(Color.WHITE)
        textSize=15f
    }

    private fun projects() = sheet("Project") {
        val name=field(project.title,"Project title")
        addView(name)
        choice("Rename") {
            project.record()
            project.title=name.text.toString().trim().take(40).ifEmpty{"Untitled"}
            sync()
        }
        choice("New project"){ load(JSONArray(),"Untitled") }
        choice("Import model or project"){ open() }
        choice("Save project"){ save("json") }
        choice("Lighthouse Island example"){ load(Engine.sample(),"Lighthouse Island") }
        choice("Recover v0.1.1 autosave"){ recoverPrevious() }
        note("Only the last project is saved automatically. Export a copy before switching projects.")
    }

    private fun load(items: JSONArray,title: String) {
        project.record()
        project.objects=items
        project.selected=if(items.length()==0) -1 else 0
        project.title=title.take(40)
        selectTool("Orbit")
        view.angle(.49f,.37f)
        refresh(true)
    }

    private fun camera() = sheet("Camera view") {
        choice("Home"){ view.angle(.49f,.37f);view.fit() }
        choice("Front"){view.angle(0f,0f)}
        choice("Top"){view.angle(0f,1.5707f)}
        choice("Right"){view.angle(1.57f,0f)}
        choice(if(view.grid)"Hide grid" else "Show grid"){view.grid=!view.grid;view.redraw()}
        choice(if(view.wire)"Solid" else "Wireframe"){view.wire=!view.wire;view.redraw()}
    }

    private fun add() = sheet("Add object") {
        for (keys in shapes.keys.chunked(3)) {
            val line=row()
            for (key in keys) {
                line.cell(button(shapes.getValue(key),color=PANEL){
                    val p=view.center.copyOf()
                    if (project.objects.length()>0) {
                        p[0]=(p[0]+1.55f).coerceIn(-1000000f,1000000f)
                        p[2]=(p[2]+1f).coerceIn(-1000000f,1000000f)
                    }
                    insert(shape(key,p))
                },54)
            }
            addView(line)
        }
    }
    private fun insert(item: JSONObject) {
        require(project.objects.length()<128){"The project already has 128 objects."}
        close()
        append(JSONArray().put(item))
        selectTool("Move")
    }

    private fun objects() = sheet("Objects (${project.objects.length()})") {
        for(i in 0 until project.objects.length()) {
            val item=project.objects.getJSONObject(i)
            val line=row()
            line.cell(button(item.getString("name"),color=if(i==project.selected) ACCENT else INK){
                project.selected=i
                close()
                refresh()
            }.apply {
                gravity=Gravity.START or Gravity.CENTER_VERTICAL
                val dot=background(Color.parseColor(item.getString("color")),8)
                dot.setBounds(0,0,dp(14),dp(14))
                setCompoundDrawables(dot,null,null,null)
                compoundDrawablePadding=dp(10)
            })
            line.cell(button(if (item.optBoolean("hidden"))"Show" else "Hide"){
                project.record()
                item.put("hidden",!item.optBoolean("hidden"))
                close()
                refresh()
            },46,70)
            addView(line)
        }
        choice("Add object",true){add()}
    }

    private fun properties() {
        val item=project.current ?: return add()
        sheet("Properties") {
            val name=field(item.getString("name"),"Object name")
            addView(name)
            val axes=linkedMapOf<String,List<EditText>>()
            for((key,title) in listOf("p" to "Position","r" to "Rotation °","s" to "Scale")) {
                note(title)
                val line=row()
                axes[key]=(0..2).map { i ->
                    val axis="XYZ"[i].toString()
                    line.cell(label(axis,12).apply{setTextColor(intArrayOf(0xffff8094.toInt(),0xff76d899.toInt(),0xff7eaeff.toInt())[i])},44,20)
                    val n=field(item.getJSONArray(key).getString(i),"$title $axis")
                    n.inputType=InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL or InputType.TYPE_NUMBER_FLAG_SIGNED
                    line.cell(n)
                    n
                }
                addView(line)
            }
            note("Material color")
            val hex=field(item.getString("color"),"#RRGGBB")
            val palette=listOf("FF5849","FF994C","FFD05D","76CF89","3AC6DE","6394FF","A07FFF",
                "F680AC","B68868","137966","263651","8593A6","FFF3DD","FFFFFF")
            for(colors in palette.chunked(7)){
                val line=row()
                for(color in colors) line.cell(button("",color=Color.parseColor("#$color")){
                    hex.setText("#$color")
                }.apply{contentDescription="#$color"},34)
                addView(line)
            }
            addView(hex)
            fun applyEdits() {
                val copy=JSONObject(item.toString()).put("name",name.text.toString().trim()).put("color",hex.text.toString().trim())
                axes.forEach { (key,fields) ->
                    val v=JSONArray()
                    for(f in fields) v.put(limit(key,f.text.toString().replace(',','.').toDoubleOrNull()
                        ?: throw IllegalArgumentException("Check the numbers.")))
                    copy.put(key,v)
                }
                val next=Engine.validate(JSONArray().put(copy).toString()).getJSONObject(0)
                project.record()
                project.objects.put(project.selected,next)
                close()
                refresh()
            }
            cell(button("Apply",color=ACCENT){applyEdits()},46,MATCH)
            val line=row()
            line.cell(button("Duplicate"){
                val duplicate=JSONObject(item.toString())
                val pos=duplicate.getJSONArray("p")
                pos.put(0,limit("p",pos.getDouble(0)+.55))
                duplicate.remove("hidden")
                insert(duplicate)
            })
            line.cell(button("Delete"){
                project.record()
                project.objects.remove(project.selected)
                project.selected=min(project.selected,project.objects.length()-1)
                close()
                refresh()
            }.apply{setTextColor(0xffff8094.toInt())})
            addView(line)
        }
    }

    private fun exports() = sheet("Export") {
        choice("Blender model (.obj)"){ save("obj") }
        choice("Binary glTF (.glb)"){ save("glb") }
        choice("Embedded glTF (.gltf)"){ save("gltf") }
        choice("3D printing (.stl)"){ save("stl") }
        choice("Polygon mesh (.ply)"){ save("ply") }
        choice("Object File Format (.off)"){ save("off") }
        choice("Roblox model (.rbxm)"){ roblox("rbxm") }
        choice("Roblox XML model (.rbxmx)"){ roblox("rbxmx") }
        choice("UmaStudio project (.uma.json)"){ save("json") }
        note("Export visible objects or save the whole project to keep editing. GLB keeps mesh geometry, names and object colors.")
    }

    private fun roblox(ext: String) {
        val simple=setOf("box","sphere","cylinder","wedge")
        val count=(0 until project.objects.length()).count {
            val o=project.objects.getJSONObject(it)
            !o.optBoolean("hidden") && o.getString("shape") !in simple
        }
        if(count==0) return save(ext)
        sheet("Simplify for Roblox?") {
            note("$count shapes cannot be stored as basic Roblox Parts. Towers become cylinders. Other custom shapes and meshes become bounding boxes. To keep the mesh, use GLB or OBJ in Studio’s 3D Importer.")
            choice("Keep geometry as GLB",true){save("glb")}
            choice("Export simplified Parts (.$ext)"){save(ext)}
        }
    }

    private fun open() {
        startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("*/*")
            .putExtra(android.provider.DocumentsContract.EXTRA_INITIAL_URI,
                Uri.parse("content://com.android.externalstorage.documents/document/primary%3ADownload")),OPEN)
    }

    private fun save(ext: String) {
        val projectText=project.objects.toString()
        val suffix=if(ext=="json")".uma.json" else ".$ext"
        val file=project.title.replace(Regex("[^a-zA-Z0-9_-]"),"_")+suffix
        convert("Preparing $suffix…", { Engine.exportFile(ext, projectText) }) { bytes ->
            pending=bytes
            startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                .setType(if(ext=="json")"application/json" else "application/octet-stream")
                .putExtra(Intent.EXTRA_TITLE,file),SAVE)
        }
    }

    // Keep file reads, native codecs and writes off the UI thread. The old scene
    // stays intact until the user selects Add or Open in the preview.
    private fun <T> convert(title: String, work: () -> T, success: (T) -> Unit) {
        sheet(title) { note("Processing locally on this device.") }
        val progress=dialog
        progress?.setCancelable(false)
        Thread {
            val result=runCatching(work)
            runOnUiThread {
                if(isDestroyed || isFinishing || progress!=dialog) return@runOnUiThread
                close()
                result.onSuccess { value -> guarded { success(value) } }.onFailure { err ->
                    sheet("File error") {
                        note(if(err is IllegalArgumentException) err.message ?: "Unsupported file."
                            else "Could not access this file. Choose a smaller local model or another location.")
                        choice("OK",true){}
                    }
                }
            }
        }.start()
    }

    private fun preview(name: String, info: String, items: JSONArray) {
        sheet("Import model") {
            note(name)
            note("Objects (${items.length()})   " + (0 until min(4,items.length())).joinToString {
                items.getJSONObject(it).getString("name")
            })
            if(info.isNotBlank())note(info)
            if(items.length()>0 && project.objects.length()+items.length()<=128) {
                choice("Add to scene",true) { append(items) }
            }
            choice("Open as project") {
                load(items,name.substringBeforeLast('.').removeSuffix(".uma").ifEmpty{"Imported model"})
            }
            note("Opening a project replaces the current scene. Tap Undo to go back.")
        }
    }

    private fun append(items: JSONArray) {
        val next=JSONArray()
        for (source in listOf(project.objects,items)) {
            for(i in 0 until source.length()) next.put(source.getJSONObject(i))
        }
        Engine.validate(next.toString())
        project.record()
        project.selected=project.objects.length()
        project.objects=next
        refresh(true)
    }

    private fun readModel(file: Uri): Triple<String,String,JSONArray> {
        val column=android.provider.OpenableColumns.DISPLAY_NAME
        val name=contentResolver.query(file,arrayOf(column),null,null,null)?.use {
            if(it.moveToFirst())it.getString(0) else null
        } ?: file.lastPathSegment ?: "model"
        val ext=name.substringAfterLast('.', "").lowercase(java.util.Locale.ROOT)
        val data=java.io.ByteArrayOutputStream()
        val buf=ByteArray(32768)
        checkNotNull(contentResolver.openInputStream(file)).use {
            while(true) {
                val n=it.read(buf)
                if(n<=0)break
                require(data.size()+n<=Engine.MAX_FILE){"Choose a model up to 8 MiB."}
                data.write(buf,0,n)
            }
        }
        val (info,items)=Engine.importFile(ext,data.toByteArray())
        return Triple(name,info,items)
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode,resultCode,data)
        val file=data?.data
        val export=pending
        pending=null
        if(resultCode!=RESULT_OK||file==null||file.scheme!="content")return
        if(requestCode==SAVE) {
            convert("Saving file…", {
                requireNotNull(export){"Export interrupted. Please try again."}
                checkNotNull(contentResolver.openOutputStream(file,"wt")).use{it.write(export)}
            }) { toast("File saved.") }
        } else if(requestCode==OPEN) {
            convert("Reading model…", { readModel(file) }) { (name,info,items) ->
                preview(name,info,items)
            }
        }
    }

    // The old origin is only opened when explicitly recovering a 0.1.1 project.
    // No network, file access, JavaScript bridge or 3D renderer is required.
    private fun recoverPrevious() {
        val legacy=try { android.webkit.WebView(this) } catch(e: Exception) {
            toast("The previous version's browser storage is unavailable.");return
        }
        legacy.settings.apply {
            javaScriptEnabled=true
            domStorageEnabled=true
            blockNetworkLoads=true
            allowFileAccess=false
            allowContentAccess=false
        }
        var done=false
        fun finishRecovery(json: String?) {
            if(done)return
            done=true
            legacy.destroy()
            if(isDestroyed)return
            if(json==null || json=="null") {toast("No previous autosave found.");return}
            guarded {
                val old=JSONObject(JSONTokener(json).nextValue() as String)
                val scene=Engine.validate(old.getJSONArray("objects").toString())
                load(scene,old.optString("title","Recovered project"))
                toast("Project recovered. Undo to return.")
            }
        }
        legacy.webViewClient=object: android.webkit.WebViewClient() {
            override fun onPageFinished(web: android.webkit.WebView,url:String) {
                if(!done) web.evaluateJavascript("localStorage.getItem('uma-v1')"){finishRecovery(it)}
            }
        }
        view.postDelayed({finishRecovery(null)},5000)
        legacy.loadDataWithBaseURL("https://uma.invalid/","<html></html>","text/html","UTF-8",null)
    }

    private fun assistant() {
        sheet("AI Assistant") {
            note("Copy the prompt, add your idea in ChatGPT or Codex, then paste the JSON response here. Your project stays on your device.")
            cell(button("Copy prompt",color=PANEL){
                val prompt="""Design a low-poly UmaStudio model. Return only a JSON array of 1–64 objects. Use this exact format [{"name":"Body","shape":"box","color":"#A07FFF","p":[0,0,0],"r":[0,0,0],"s":[1,1,1]}]. Names must have 1–40 characters. Use a shape from ${shapes.keys.joinToString()}. Shapes are centered, Y up, unit dimensions except torus height 0.24. Use XYZ position p from -100 to 100, rotation r in degrees from -360 to 360 and scale s from 0.01 to 100. Use #RRGGBB colors. My idea is """
                getSystemService(ClipboardManager::class.java)!!.setPrimaryClip(ClipData.newPlainText("UmaStudio",prompt))
                toast("Prompt copied.")
            },46,MATCH)
            val line=row()
            for(app in listOf("ChatGPT","Codex"))line.cell(button("Open $app"){
                val url=if(app=="ChatGPT")"https://chatgpt.com/" else "https://chatgpt.com/codex"
                startActivity(Intent(Intent.ACTION_VIEW,Uri.parse(url)))
            })
            addView(line)
            val input=EditText(this@Studio).apply {
                hint="Paste a JSON array here"
                textSize=14f
                minLines=3
                maxLines=6
                filters=arrayOf(InputFilter.LengthFilter(65536))
            }
            addView(input)
            cell(button("Check JSON",color=ACCENT){
                val scene=Engine.validate(input.text.toString().trim().removePrefix("```json").removePrefix("```").removeSuffix("```").trim())
                require(scene.length() in 1..64){"Use 1–64 objects."}
                sheet("Apply AI model?") {
                    note("Objects (${scene.length()})   " + (0 until min(5,scene.length())).joinToString { scene.getJSONObject(it).getString("name") })
                    if (project.objects.length()+scene.length()<=128) choice("Add to project",true) {
                        append(scene)
                    }
                    choice("Replace project"){load(scene,"AI model")}
                }
            },46,MATCH)
        }
    }

    private fun help() = sheet("Quick guide") {
        note("Tap a shape to select it. Drag to orbit, pinch to zoom or move two fingers to pan.")
        note("Choose Orbit, Move, Rotate, Scale or Pan from the left toolbar. Drag on the canvas. Use Properties to enter exact values and colors.")
        note("Tap Import (up arrow) for OBJ, FBX, GLB, embedded glTF, STL, PLY, OFF, Roblox model or place files, and UmaStudio projects. Tap the down arrow to export.")
        note("Import limits are 8 MiB, 128 objects, 50,000 imported triangles and 150,000 imported vertices. Materials are simplified to one color per object.")
        note("UmaStudio 0.3.0 • Kotlin + Rust • ${if(Process.is64Bit()) 64 else 32}-bit")
    }
}
