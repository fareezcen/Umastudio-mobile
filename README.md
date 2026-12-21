# UmaStudio Mobile Super lightweight!

Import, edit and export low-poly models on Android for Blender, Roblox Studio and 3D printing. The editor runs offline. Kotlin provides the Android interface and Rust draws meshes directly into a bitmap. Opening the editor requires no WebView, WebGL, or WebAssembly.

<img src="downloads/mobile.png" alt="Lighthouse Island running in the Android editor" width="240" align="right">

## Android downloads · v0.3.0

**Install one APK.** For most people the [Universal APK](https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.3.0/UmaStudio-0.3.0-universal.apk) is the simplest choice.

| Download | Android CPU support |
|---|---|
| [Universal](https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.3.0/UmaStudio-0.3.0-universal.apk) | All four architectures |
| [32-bit](https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.3.0/UmaStudio-0.3.0-32bit.apk) | armeabi-v7a and x86 |
| [64-bit](https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.3.0/UmaStudio-0.3.0-64bit.apk) | arm64-v8a and x86_64 |

Requires Android 7.0 or later. Choose by Android OS architecture. A phone with a 64-bit chip can still run 32-bit Android.

**Updating v0.2.0** — Install over the existing app to keep your autosave.

**Updating v0.1.1** — Install the APK over the existing release. It uses the same signing certificate. To retrieve a previous local project, tap the title and choose **Recover v0.1.1 autosave**. This optional step uses WebView to read the old storage. Keep the old app data until recovery is complete.

**Updating the v0.1.0 debug APK** — Export projects to external files before uninstalling the debug build. Its certificate differs from the signed releases.

[Release notes](https://github.com/fareezcen/Umastudio-mobile/releases/tag/v0.3.0) · [Checksums](downloads/SHA256SUMS) · [Desktop Blender sample](downloads/Lighthouse-Island.blend) · [Offline browser edition](downloads/UmaStudio.html)

<br clear="right">

## Start modeling

1. Tap **Lighthouse Island** and choose **New project** or edit the sample directly.
2. Tap **Add** to insert a shape. Tap the model or use **Objects** to select an object.
3. Use Orbit, Move, Rotate, Scale or Pan in the left toolbar. Pinch to zoom or drag with two fingers to pan.
4. Use **Properties** to change a name, adjust an axis or pick a color, then tap **Apply**. Tap the framing icon to see the whole scene.
5. Save a copy from **Export → UmaStudio project** before switching projects. Only the most recent project is autosaved.

<br clear="right">

## Open and export models on Android

1. Tap **Import** (up arrow) or open the project menu and select **Import model or project**. Choose a file in Android’s file picker.
2. Check the object count, names and any conversion warnings. Choose **Add to scene** to merge or **Open as project** to replace the scene. **Undo** can reverse either choice.
3. Select a mesh to move, rotate, scale, duplicate, rename or recolor it.
4. Tap **Export** (down arrow), choose a format, then choose a location and tap **Save**. Model exports include visible objects. Save a **UmaStudio project** to preserve hidden objects and editable primitives.

Try the [pyramid OBJ](https://github.com/fareezcen/Umastudio-mobile/raw/v0.3.0/tests/fixtures/Pyramid.obj) and [lighthouse RBXM](https://github.com/fareezcen/Umastudio-mobile/raw/v0.3.0/tests/fixtures/Parts.rbxm) used in the Android tests.

| Open an OBJ | Review a Roblox model | Merge its Parts |
|:---:|:---:|:---:|
| <img src="downloads/obj.png" alt="Imported pyramid in the viewport" width="215"> | <img src="downloads/import.png" alt="Import dialog showing 76 objects in Parts.rbxm" width="215"> | <img src="downloads/roblox.png" alt="Simplified lighthouse with the pyramid in a 77-object scene" width="215"> |

### Supported formats

| File type | Import | Export | What transfers |
|---|:---:|:---:|---|
| GLB, glTF 2.0 | Yes | Yes | Static triangle meshes with names and object colors. Use GLB or embedded buffers, without Draco compression. |
| Wavefront OBJ | Yes | Yes | Geometry and object groups. Export includes RGB vertex colors. Other applications may ignore them. |
| FBX | Yes | — | Static mesh geometry. Choose GLB to export. |
| STL, PLY, OFF | Yes | Yes | A combined mesh. STL accepts ASCII and binary. Use ASCII or little-endian PLY with polygon faces. |
| Roblox RBXM, RBXMX | Yes | Yes | Basic Parts, names, transforms and colors. Export creates a model of anchored Parts. |
| Roblox RBXL, RBXLX | Yes | — | Extract supported Parts from small places. Save a selection as a model for larger places. |
| UmaStudio .uma.json | Yes | Yes | Editable scene, including imported meshes, transforms and visibility. |

**Blender** — For a `.blend` file, use **File → Export → glTF 2.0** in desktop Blender and choose **glTF Binary (.glb)**. To bring the edited file back, use **File → Import → glTF 2.0**. The [sample Blender project](downloads/Lighthouse-Island.blend) also demonstrates an OBJ workflow.

**Roblox Studio** — Save a selection as an RBXM or RBXMX file to edit blocks, balls, cylinders and wedges. The editor flattens the hierarchy. MeshParts, unions and corner wedges appear as bounding boxes. It ignores scripts, linked assets and terrain. Before a simplified Roblox export, the editor asks for confirmation. For custom mesh geometry, choose **GLB** or **OBJ** and use Studio’s 3D Importer.

**Mobile limits** — Each input file can be up to 8 MiB. A scene can contain 128 objects with up to 50,000 imported triangles and 150,000 imported vertices in total. The editor uses one color per object. Textures, external files, animation, rigs and vertex-level editing are unsupported. Undo keeps up to 30 changes, with a smaller history for large scenes.

## ChatGPT and Codex

Open **AI Assistant → Copy prompt**. Paste the prompt into ChatGPT or Codex, add a description such as “a red and white rocket with three fins” and ask for a JSON array. Paste the response into UmaStudio, tap **Check JSON**, review the object names and count, then add or replace objects.

This is a manual copy-and-paste workflow. The editor does not send your project to an AI service, store API keys or execute generated code. External services require a connection and may require an account. Each response can include up to 64 objects.

## Build Android APKs

Use Linux x86-64, Node.js 20+, npm, Rust 1.88 or later, JDK 21 and Kotlin CLI 2.1.21. Set `ANDROID_HOME` to the Android SDK with platform 35 and Build Tools 35.0.0, and `ANDROID_NDK_HOME` to NDK r27d. Ensure `kotlinc`, `java` and `keytool` are on PATH.

```sh
npm ci
rustup target add armv7-linux-androideabi aarch64-linux-android i686-linux-android x86_64-linux-android
npm run apk
```

The build places three debug APKs in `dist/`. The Android package uses JNI and bundles Lucide vector drawables. Its Rust libraries use 16 KiB ELF segment alignment.

For `npm run apk:release`, point `UMA_KEYSTORE` and `UMA_PASSWORD_FILE` to private files outside the repository. Use the alias `umastudio` and the same password for the key and keystore. Android requires the original signing key for updates.

## Test and verify

- Run `cargo test --locked` to test mesh integrity, rasterization, picking, depth ordering, validation and model conversions.
- Use the **Android installation and launch** workflow to install the signed APKs on Android 11 and 15 emulators. Select the ARM option to test an upgrade from v0.2.0 with Android native translation. The workflow checks the viewport, object creation, undo, properties, opening OBJ, writing GLB and merging RBXM.
- Check the APKs with `cd downloads && sha256sum -c SHA256SUMS`. The release certificate SHA-256 fingerprint is `5c200a60d08275ce1af14bca0b11b6a6326c1be82cd3f634da00466d8447cf8a`.

To test file compatibility with Blender 4.3, run the following from the repository root.

```sh
export UMA_FIXTURES="$(mktemp -d)"
blender -b --factory-startup --python-exit-code 1 --python tests/models.py
cargo test --locked
blender -b --factory-startup --python-exit-code 1 --python tests/models.py -- --verify
```

## Browser edition

The separate browser build uses WebAssembly and Three.js. The new model importers and additional export formats are Android-only. Install the Rust target with `rustup target add wasm32-unknown-unknown`, then run `npm run build` and open `dist/assets/UmaStudio.html`.

Run `npm test` with Python 3, Playwright and Chromium for browser touch and file tests. Then run `blender -b --factory-startup --python-exit-code 1 --python tests/blender.py` in Blender 4.3 to validate the resulting OBJ and save the sample.
