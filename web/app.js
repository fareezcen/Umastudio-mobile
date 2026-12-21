import { viewport } from "./viewport.js";
import {
  createElement,
  ChevronDown,
  Undo2,
  Redo2,
  Sparkles,
  Download,
  Box,
  Grid2X2,
  Pentagon,
  Scan,
  ZoomIn,
  ZoomOut,
  Plus,
  Copy,
  Trash2,
  CircleHelp,
  Layers,
  X,
  SlidersHorizontal,
  Orbit,
  Move,
  Rotate3D,
  Scaling,
  Hand,
  Eye,
  EyeOff,
  Cone,
  Cylinder,
  Pyramid,
  Torus,
  Globe,
  Mountain,
  Hexagon,
  Save,
  FolderOpen,
  FilePlus2,
  Clipboard,
  ExternalLink,
  Check,
  House,
  ArrowUp,
  ArrowRight,
  Paintbrush,
} from "lucide";
const icons = {
  ChevronDown,
  Undo2,
  Redo2,
  Sparkles,
  Download,
  Box,
  Grid2X2,
  Pentagon,
  Scan,
  ZoomIn,
  ZoomOut,
  Plus,
  Copy,
  Trash2,
  CircleHelp,
  Layers,
  X,
  SlidersHorizontal,
  Orbit,
  Move,
  Rotate3D,
  Scaling,
  Hand,
  Eye,
  EyeOff,
  Cone,
  Cylinder,
  Pyramid,
  Torus,
  Globe,
  Mountain,
  Hexagon,
  Save,
  FolderOpen,
  FilePlus2,
  Clipboard,
  ExternalLink,
  Check,
  House,
  ArrowUp,
  ArrowRight,
  Paintbrush,
};
const shapes = {
  box: ["Cube", "Box"],
  sphere: ["Sphere", "Globe"],
  cylinder: ["Cylinder", "Cylinder"],
  cone: ["Cone", "Cone"],
  torus: ["Torus", "Torus"],
  pyramid: ["Pyramid", "Pyramid"],
  tower: ["Tower", "Cylinder"],
  rock: ["Rock", "Mountain"],
  island: ["Island", "Hexagon"],
};
const tools = {
  orbit: ["Orbit", "Orbit"],
  move: ["Move", "Move", "p"],
  rotate: ["Rotate", "Rotate3D", "r"],
  scale: ["Scale", "Scaling", "s"],
  pan: ["Pan", "Hand"],
};
const colors = [
  "#FF5849",
  "#FF994C",
  "#FFD05D",
  "#76CF89",
  "#3AC6DE",
  "#6394FF",
  "#A07FFF",
  "#F680AC",
  "#B68868",
  "#137966",
  "#263651",
  "#8593A6",
  "#FFF3DD",
  "#FFFFFF",
];
const $ = (id) => document.getElementById(id);
const el = (tag, parent, cls = "") => {
  let node = document.createElement(tag);
  node.className = cls;
  parent.append(node);
  return node;
};
function button(parent, label, icon, action, only = false, cls = "") {
  const b = el("button", parent, cls);
  b.title = label;
  b.setAttribute("aria-label", label);
  if (icon) b.append(createElement(icons[icon]));
  if (!only) el("span", b).textContent = label;
  b.onclick = action;
  return b;
}
document
  .querySelectorAll("[data-icon]")
  .forEach((e) => e.replaceWith(createElement(icons[e.dataset.icon])));
let timer;
function toast(t) {
  $("toast").textContent = t;
  clearTimeout(timer);
  timer = setTimeout(() => ($("toast").textContent = ""), 2600);
}
const content = $("content");
function modal(title) {
  closePanels();
  $("shade").hidden = false;
  document.querySelector("#modal strong").textContent = title;
  content.replaceChildren();
  $("modal").scrollTop = 0;
}
function para(text) {
  el("p", content).textContent = text;
}
function closePanels() {
  $("shade").hidden = true;
  for (const id of ["objects", "props"]) $(id).classList.remove("open");
  for (const id of ["mobileObjects", "mobileProps"])
    $(id).classList.remove("active");
}
function panel(id) {
  const was = $(id).classList.contains("open");
  closePanels();
  if (!was) {
    $(id).classList.add("open");
    $(id === "objects" ? "mobileObjects" : "mobileProps").classList.add(
      "active",
    );
  }
}
for (const b of document.querySelectorAll(".close")) b.onclick = closePanels;
$("shade").onclick = (e) => {
  if (e.target === $("shade")) closePanels();
};
$("mobileObjects").onclick = () => panel("objects");
$("mobileProps").onclick = () => panel("props");
window.back = () => {
  if (!$("shade").hidden || document.querySelector("section.open")) {
    closePanels();
    return true;
  }
  return false;
};
function engine(wasm) {
  const encoder = new TextEncoder(),
    decoder = new TextDecoder();
  return (op, data = "") => {
    const bytes = encoder.encode(data);
    const p = wasm.reserve(bytes.length);
    if (!p) throw Error("Project exceeds 64 KiB.");
    new Uint8Array(wasm.memory.buffer, p, bytes.length).set(bytes);
    const len = wasm.run(op);
    const result = decoder.decode(
      new Uint8Array(wasm.memory.buffer, wasm.output(), len),
    );
    if (result.startsWith("!")) throw Error(result.slice(1));
    return op === 3 ? result : JSON.parse(result);
  };
}
async function init() {
  const { instance } = await WebAssembly.instantiate(
    Uint8Array.from(atob(UMA_WASM), (c) => c.charCodeAt(0)),
  );
  const rust = engine(instance.exports);
  let objects = rust(1),
    title = "Lighthouse Island",
    selected = 0,
    tool = "orbit",
    tab = "p",
    history = [],
    future = [],
    dirty = false;
  const key = "uma-v1";
  try {
    const saved = JSON.parse(localStorage.getItem(key));
    if (saved) {
      objects = rust(2, JSON.stringify(saved.objects));
      title = saved.title;
      selected = objects[saved.selected]
        ? saved.selected
        : objects.length
          ? 0
          : -1;
    }
  } catch {
    toast("Local storage is unavailable.");
  }
  const current = () => objects[selected];
  const snapshot = () => JSON.stringify({ objects, title, selected });
  function record() {
    history.push(snapshot());
    if (history.length > 30) history.shift();
    future = [];
  }
  function change(fn) {
    record();
    fn();
    refresh();
  }
  function undo(from, to) {
    if (!from.length) return;
    to.push(snapshot());
    const old = JSON.parse(from.pop());
    objects = old.objects;
    title = old.title;
    selected = old.selected;
    refresh();
    view.fit();
  }
  function save() {
    try {
      localStorage.setItem(key, snapshot());
    } catch {
      toast("Autosave failed. Export a copy of your project.");
    }
  }
  const limit = (n, axis) =>
    +Math.min(
      axis === "r" ? 360 : 100,
      Math.max(axis === "s" ? 0.01 : axis === "r" ? -360 : -100, n),
    ).toFixed(4);
  function transform(mode, delta, dx, dy, first) {
    const obj = current();
    if (!obj || obj.hidden) return;
    if (first) {
      record();
      dirty = true;
    }
    const k = tools[mode][2];
    obj[k] = obj[k].map((n, i) =>
      limit(
        k === "p"
          ? n + delta[i]
          : k === "r"
            ? n + [dy, dx, 0][i]
            : n * Math.exp((dx - dy) * 0.008),
        k,
      ),
    );
    view.sync(objects, selected);
    if (tab === k)
      document
        .querySelectorAll(".xyz input")
        .forEach((input, i) => (input.value = obj[k][i]));
  }
  function select(i) {
    if (i < 0) {
      closePanels();
      return;
    }
    selected = i;
    closePanels();
    refresh(false);
    $("list").children[i].scrollIntoView({ block: "nearest" });
  }
  window.addEventListener("pagehide", save);
  const view = viewport($("canvas"), (kind) => rust(0, kind), {
    tool: () => tool,
    select,
    dismiss: () => {
      if (document.querySelector("section.open")) {
        closePanels();
        return true;
      }
      return false;
    },
    transform,
    done: () => {
      if (dirty) {
        refresh();
        dirty = false;
      }
    },
  });
  function refresh(persist = true) {
    if (persist) save();
    view.sync(objects, selected);
    $("title").textContent = title;
    $("count").textContent = objects.length;
    $("undo").disabled = !history.length;
    $("redo").disabled = !future.length;
    $("duplicate").disabled = $("delete").disabled = !current();
    const list = $("list");
    list.replaceChildren();
    objects.forEach((o, i) => {
      const row = el("div", list, "item" + (selected === i ? " active" : ""));
      const b = button(row, o.name, shapes[o.shape][1], () => select(i));
      b.firstChild.style.color = o.color;
      if (o.hidden) b.style.opacity = 0.5;
      button(
        row,
        o.hidden ? "Show" : "Hide",
        o.hidden ? "EyeOff" : "Eye",
        () =>
          change(() => {
            if (o.hidden) delete o.hidden;
            else o.hidden = true;
          }),
        true,
      );
    });
    if (!objects.length) list.textContent = "Add an object to start.";
    const stats = $("stats");
    stats.replaceChildren();
    el("b", stats).textContent = current()?.name || "Empty project";
    const visible = objects.filter((x) => !x.hidden).length;
    stats.append(
      visible + (visible === 1 ? " visible object" : " visible objects"),
    );
    fields();
  }
  const setTab = (k) => {
    tab = k;
    fields();
  };
  function fields() {
    const f = $("fields"),
      o = current();
    f.replaceChildren();
    if (!o) {
      button(f, "Add object", "Plus", addMenu);
      return;
    }
    const row = el("div", f, "row"),
      input = el("input", row);
    input.id = "name";
    input.value = o.name;
    input.maxLength = 40;
    input.setAttribute("aria-label", "Object name");
    const rename = () => {
      const value = input.value.trim();
      if (value && !/[\x00-\x1f\x7f-\x9f]/.test(value) && value !== o.name)
        change(() => (o.name = value));
      else input.value = o.name;
    };
    input.onchange = rename;
    button(row, "Duplicate", "Copy", duplicate, true, "mobile");
    button(row, "Delete", "Trash2", remove, true, "mobile");
    const tabs = el("div", f, "tabs");
    for (const [k, name] of Object.entries({
      p: "Position",
      r: "Rotation °",
      s: "Scale",
    })) {
      button(
        tabs,
        name,
        null,
        () => setTab(k),
        false,
        k === tab ? "active" : "",
      );
    }
    const xyz = el("div", f, "xyz row");
    ["X", "Y", "Z"].forEach((axis, i) => {
      const label = el("label", xyz);
      label.style.color = ["#ff8797", "#85dca3", "#85adff"][i];
      label.textContent = axis;
      const field = el("input", label);
      field.type = "number";
      field.step = "any";
      field.value = o[tab][i];
      field.setAttribute("aria-label", axis);
      field.onchange = () => {
        if (!Number.isFinite(field.valueAsNumber)) {
          field.value = o[tab][i];
          return;
        }
        const val = limit(field.valueAsNumber, tab);
        if (val !== o[tab][i]) {
          record();
          o[tab][i] = val;
          view.sync(objects, selected);
          save();
          $("undo").disabled = false;
          $("redo").disabled = true;
        }
        field.value = val;
      };
    });
    el("h4", f).textContent = "Material color";
    const palette = el("div", f);
    palette.id = "colors";
    for (const color of colors) {
      const b = button(
        palette,
        color,
        null,
        () => change(() => (o.color = color)),
        true,
        color === o.color.toUpperCase() ? "active" : "",
      );
      b.style.background = color;
    }
    const col = el("label", f, "row");
    col.id = "color";
    el("i", col).style.background = o.color;
    const hex = el("input", col);
    hex.value = o.color;
    hex.maxLength = 7;
    hex.setAttribute("aria-label", "Color code");
    hex.onchange = () => {
      if (/^#[a-f0-9]{6}$/i.test(hex.value))
        change(() => (o.color = hex.value));
      else {
        hex.value = o.color;
        toast("Use the format #RRGGBB");
      }
    };
  }
  function setTool(k) {
    tool = k;
    document
      .querySelectorAll("#tools button")
      .forEach((b) => b.classList.toggle("active", b.id === k));
    if (tools[k][2]) setTab(tools[k][2]);
  }
  for (const [k, [label, icon]] of Object.entries(tools)) {
    button(
      $("tools"),
      label,
      icon,
      () => {
        setTool(k);
        toast(label);
      },
      true,
    ).id = k;
  }
  function insert(o) {
    if (objects.length >= 128) {
      toast("You have reached the 128-object limit.");
      return;
    }
    closePanels();
    change(() => {
      selected = objects.length;
      objects.push(o);
    });
    view.fit();
    setTool("move");
    toast("Drag to move " + o.name);
  }
  function addMenu() {
    modal("Add object");
    const panel = el("div", content, "shapes");
    for (const [kind, [name, icon]] of Object.entries(shapes)) {
      button(panel, name, icon, () => {
        const p = view.center().map((v) => limit(v, "p"));
        if (objects.length) {
          p[0] = limit(p[0] + 1.55, "p");
          p[2] = limit(p[2] + 1, "p");
        }
        insert({
          name,
          shape: kind,
          p,
          r: [0, 0, 0],
          s: [1, 1, 1],
          color: "#A07FFF",
        });
      });
    }
  }
  function duplicate() {
    if (!current()) return;
    const o = JSON.parse(JSON.stringify(current()));
    o.p[0] = limit(o.p[0] + 0.55, "p");
    delete o.hidden;
    insert(o);
  }
  function remove() {
    if (!current()) return;
    change(() => {
      objects.splice(selected, 1);
      selected = Math.min(selected, objects.length - 1);
    });
  }
  $("add").onclick = $("mobileAdd").onclick = $("plus").onclick = addMenu;
  $("duplicate").onclick = duplicate;
  $("delete").onclick = remove;
  $("undo").onclick = () => undo(history, future);
  $("redo").onclick = () => undo(future, history);
  $("fit").onclick = view.fit;
  $("in").onclick = () => view.zoom(0.8);
  $("out").onclick = () => view.zoom(1.25);
  $("grid").classList.add("active");
  $("grid").onclick = () =>
    $("grid").classList.toggle("active", view.toggleGrid());
  $("wire").onclick = () => {
    $("wire").classList.toggle("active", view.toggleWire());
    view.sync(objects, selected);
  };
  $("views").onclick = $("axes").onclick = () => {
    modal("Camera view");
    for (const [label, icon, a, e] of [
      ["Home", "House", 0.49, 0.37],
      ["Front", "Box", 0, 0],
      ["Top", "ArrowUp", 0, 1.5707],
      ["Right", "ArrowRight", Math.PI / 2, 0],
    ]) {
      button(content, label, icon, () => {
        closePanels();
        view.setAngle(a, e);
      });
    }
  };
  function load(data, name) {
    change(() => {
      objects = data;
      title = name;
      selected = objects.length ? 0 : -1;
    });
    setTool("orbit");
    view.setAngle(0.49, 0.37);
    closePanels();
  }
  function download(obj) {
    try {
      const data = obj
        ? rust(3, JSON.stringify(objects))
        : JSON.stringify(objects);
      const name =
        title.replace(/[^a-zA-Z0-9_-]/g, "_") + (obj ? ".obj" : ".uma.json");
      if (window.UmaAndroid) UmaAndroid.save(name, data);
      else {
        const a = document.createElement("a");
        a.href = URL.createObjectURL(
          new Blob([data], { type: "application/octet-stream" }),
        );
        a.download = name;
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 30000);
      }
      closePanels();
    } catch (e) {
      alert(e.message);
    }
  }
  $("export").onclick = () => {
    modal("Export");
    button(content, "Blender model (.obj)", "Box", () => download(true));
    button(content, "UmaStudio project (.uma.json)", "Save", () =>
      download(false),
    );
    para(
      "OBJ includes visible objects. Save a project file to keep all objects and their editable settings.",
    );
  };
  function importJson(s, name) {
    try {
      const data = rust(2, s);
      load(data, name.slice(0, 40) || "Project");
    } catch (e) {
      alert(e.message);
    }
  }
  function choose() {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".json,application/json";
    input.onchange = async () => {
      const f = input.files[0];
      if (!f) return;
      if (f.size > 65536) {
        alert("The file must be 64 KiB or smaller.");
        return;
      }
      try {
        importJson(await f.text(), f.name.replace(/(\.uma)?\.json$/i, ""));
      } catch {
        alert("Could not read the file.");
      }
    };
    input.click();
  }
  $("project").onclick = () => {
    modal("Project");
    const field = el("input", content);
    field.value = title;
    field.maxLength = 40;
    field.setAttribute("aria-label", "Project title");
    button(content, "Rename", "Check", () => {
      if (field.value.trim()) {
        change(() => (title = field.value.trim()));
        closePanels();
      }
    });
    button(content, "New project", "FilePlus2", () => load([], "Untitled"));
    button(content, "Open JSON project", "FolderOpen", choose);
    button(content, "Save project", "Save", () => download(false));
    button(content, "Lighthouse Island example", "House", () =>
      load(rust(1), "Lighthouse Island"),
    );
    para(
      "Only the latest project is saved automatically. Save a copy before switching projects.",
    );
  };
  function ai() {
    modal("AI Assistant");
    para(
      "Copy the prompt and add your idea in ChatGPT or Codex. Paste the JSON response below. Your current model stays on this device.",
    );
    const prompt =
      'Create a low-poly UmaStudio model. Return ONLY a JSON array with up to 64 objects and no Markdown. Use this format [{"name":"Body","shape":"box","color":"#A07FFF","p":[0,0,0],"r":[0,0,0],"s":[1,1,1]}]. Each object requires all six fields. Names must contain 1–40 characters. Choose a shape from ' +
      Object.keys(shapes).join(", ") +
      ". All shapes are centered with unit dimensions (torus height 0.24). Y points up. Use p for XYZ position from -100 to 100, r for XYZ rotation in degrees from -360 to 360, and s for XYZ scale from 0.01 to 100. Use #RRGGBB colors. My idea is ";
    button(content, "Copy prompt", "Clipboard", async () => {
      try {
        if (window.UmaAndroid) UmaAndroid.copy(prompt);
        else if (navigator.clipboard)
          await navigator.clipboard.writeText(prompt);
        else throw Error();
        message.textContent = "Prompt copied. Paste it into ChatGPT or Codex.";
      } catch {
        const t = el("textarea", content);
        t.value = prompt;
        t.focus();
        t.select();
      }
    });
    for (const app of ["ChatGPT", "Codex"])
      button(content, "Open " + app, "ExternalLink", () => {
        if (window.UmaAndroid) UmaAndroid.openAssistant(app === "Codex");
        else
          window.open(
            "https://chatgpt.com/" + (app === "Codex" ? "codex" : ""),
            "_blank",
            "noopener,noreferrer",
          );
      });
    const reply = el("textarea", content);
    reply.placeholder = "Paste a JSON array here…";
    reply.maxLength = 65536;
    const message = el("p", content);
    message.setAttribute("role", "alert");
    button(
      content,
      "Check JSON",
      "Check",
      () => {
        try {
          const items = rust(
            2,
            reply.value
              .trim()
              .replace(/^```(json)?/i, "")
              .replace(/```$/, ""),
          );
          if (!items.length || items.length > 64)
            throw Error("Use 1–64 objects.");
          modal("Apply AI model?");
          para(
            items.length +
              (items.length === 1 ? " object • " : " objects • ") +
              items
                .slice(0, 5)
                .map((x) => x.name)
                .join(", ") +
              (items.length > 5 ? "…" : ""),
          );
          para(
            "Replace your project or add these objects if space allows. You can undo this change.",
          );
          button(
            content,
            "Replace project",
            "Check",
            () => load(items, "AI model"),
            false,
            "primary",
          );
          if (objects.length + items.length <= 128)
            button(content, "Add to project", "Plus", () => {
              const n = objects.length;
              change(() => {
                objects.push(...items);
                selected = n;
              });
              view.fit();
              closePanels();
            });
        } catch (e) {
          message.textContent = e.message;
        }
      },
      false,
      "primary",
    );
  }
  $("ai").onclick = $("mobileAI").onclick = ai;
  $("help").onclick = () => {
    modal("Quick guide");
    para(
      "Tap an object to select it. Drag with Orbit to look around. Pinch to zoom or drag with two fingers to pan.",
    );
    para(
      "The left toolbar has Orbit, Move, Rotate, Scale and Pan, in that order. Select a tool and drag on the canvas. Use Properties for precise adjustments and colors.",
    );
    para(
      "Tap the title to manage projects or the download icon to export. In Blender, choose File → Import → Wavefront (.obj).",
    );
  };
  document.onkeydown = (e) => {
    if (e.key === "Escape") return closePanels();
    if (!$("shade").hidden || e.target.matches("input,textarea")) return;
    if (e.key === "Delete") remove();
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") {
      e.preventDefault();
      $(e.shiftKey ? "redo" : "undo").click();
    }
  };
  setTool("orbit");
  refresh(false);
  view.fit();
  $("loading").remove();
}
init().catch((e) => {
  console.error(e);
  $("loading").textContent =
    "Could not start the editor. Enable WebGL and update Android System WebView or Chrome.";
});
