import { build } from "esbuild";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
const read = (path) => readFileSync(path, "utf8");
const wasm = readFileSync(
  "target/wasm32-unknown-unknown/release/uma.wasm",
).toString("base64");
const bundle = await build({
  entryPoints: ["web/app.js"],
  bundle: true,
  minify: true,
  write: false,
  target: "chrome83",
  define: { UMA_WASM: JSON.stringify(wasm) },
});
const notices = ["three", "lucide"]
  .map((pkg) => read("node_modules/" + pkg + "/LICENSE"))
  .join("\n");
const html = read("web/index.html")
  .replace("/*style*/", () => read("web/style.css"))
  .replace("/*script*/", () =>
    bundle.outputFiles[0].text.replace(/<\/script/gi, "<\\/script"),
  )
  .replace("/*licenses*/", () => notices);
mkdirSync("dist/assets", { recursive: true });
writeFileSync("dist/assets/UmaStudio.html", html);
