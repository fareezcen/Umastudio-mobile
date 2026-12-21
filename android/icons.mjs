import * as icons from "lucide";
import { writeFileSync } from "node:fs";
const names = "Move Orbit Rotate3D Scaling Hand Scan ZoomIn ZoomOut Undo2 Redo2 Upload Download Plus Layers SlidersHorizontal Sparkles ChevronDown";
function path([type,a]) {
  if(type==="path")return a.d;
  if(type==="line")return `M${a.x1} ${a.y1}L${a.x2} ${a.y2}`;
  if(type==="polyline")return "M"+a.points;
  if(type==="circle"){
    const r=Number(a.r);
    return `M${Number(a.cx)-r} ${a.cy}a${r} ${r} 0 1 0 ${2*r} 0a${r} ${r} 0 1 0 ${-2*r} 0`;
  }
  throw new Error(type);
}
for (const name of names.split(" ")) {
  const paths=icons[name][2].map(path).join(" ");
  writeFileSync(process.argv[2]+"/"+name.toLowerCase()+".xml",`
<vector xmlns:android="http://schemas.android.com/apk/res/android"
 android:width="21dp" android:height="21dp" android:viewportWidth="24" android:viewportHeight="24">
 <path android:pathData="${paths}" android:strokeColor="#E6E7F1"
 android:strokeWidth="1.8" android:strokeLineCap="round" android:strokeLineJoin="round"/>
</vector>`);
}
