# UmaStudio Mobile

Build low-poly models on Android and export them to Blender. The editor runs offline using Rust compiled to WebAssembly, Three.js and Android System WebView.

<img src="downloads/mobile.png" alt="Lighthouse Island open in the UmaStudio mobile editor" width="260" align="right">

## Download v0.1.1

- [Android APK](https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.1.1/UmaStudio-0.1.1.apk) · 221 KiB
- [Release notes and checksums](https://github.com/fareezcen/Umastudio-mobile/releases/tag/v0.1.1)
- [Offline browser edition](https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.1.1/UmaStudio.html)
- [Lighthouse Island for Blender](https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.1.1/Lighthouse-Island.blend)

The universal APK targets Android 7.0 and later on 32-bit and 64-bit devices. It requires a GPU and WebView with WebGL and WebAssembly support. Update Android System WebView or Chrome if the editor fails to start. Physical 32-bit Android hardware has yet to be tested.

**Coming from the v0.1.0 debug APK?** Save your project as a `.uma.json` file outside the app before uninstalling it. The release uses a new signing certificate, so Android requires a fresh install. Open the APK, follow the Android installation prompts, then tap the project title and choose **Open JSON project**.

## Start modeling

1. Tap **Lighthouse Island** and choose **New project** or edit the sample directly.
2. Tap **Add** to insert a shape. Tap the model or use **Objects** to select an object.
3. Use Orbit, Move, Rotate, Scale or Pan in the left toolbar. Pinch to zoom or drag with two fingers to pan.
4. Use **Properties** to change a name, adjust an axis or pick a color. Tap the framing icon to see the whole scene.
5. Tap the download icon. Choose **UmaStudio project** to keep editing or **Blender model** to export visible objects. Only the most recent project is autosaved.

<br clear="right">

## Blender workflow

In desktop Blender, use **File → Import → Wavefront (.obj)**. The export contains triangulated meshes with transforms applied and RGB vertex colors. Importers vary in their support for OBJ vertex colors. The sample `Lighthouse-Island.blend` includes materials created from those colors.

UmaStudio edits basic shapes. Direct editing of Blender files, individual vertices, rigging and Blender rendering are outside this version's scope. Each project supports up to 128 objects, 64 KiB of JSON and 30 undo steps per session.

## ChatGPT and Codex

Open **AI Assistant → Copy prompt**. Paste the prompt into ChatGPT or Codex, add a description such as “a red and white rocket with three fins” and ask for a JSON array. Paste the response into UmaStudio, tap **Check JSON**, review the object names and count, then add or replace objects.

This is a manual copy-and-paste workflow. The editor does not send your project to an AI service, store API keys or execute generated code. External services require a connection and may require an account. Each response can include up to 64 objects.

## Build

Use Linux, Node.js 20+, npm, Rust 1.88+ and rustup. The HTML bundles Three.js and Lucide with their licenses.

```sh
rustup target add wasm32-unknown-unknown
npm ci
npm run build
```

Open `dist/assets/UmaStudio.html` in a compatible browser. For Android, install JDK 17 or 21, Android SDK Platform 35 and Build Tools 35.0.0. Set `ANDROID_HOME` to the absolute SDK path.

- `npm run apk` creates a development APK using a local debug key in `dist/`.
- `npm run apk:release` requires `UMA_KEYSTORE` and `UMA_PASSWORD_FILE` to point to private files outside the repository. Use the alias `umastudio` and the same password for the key and keystore. Back up both securely. Android requires the original signing key for updates.

## Verify

- `cargo test --locked` checks mesh integrity, winding, project validation, transformations and OBJ indices.
- `npm test` also builds the editor and runs touch and file tests using Python 3, Playwright and Chromium. Install Playwright in a virtual environment with `python -m pip install playwright` and install the browser with `python -m playwright install chromium` if needed.
- After `npm test`, run `blender -b --factory-startup --python-exit-code 1 --python tests/blender.py` in Blender 4.3 to import the exported OBJ, validate its meshes and colors, create materials and reopen the saved sample.
- Both Android build commands verify the APK signature and print the package metadata. Check downloaded files with `sha256sum -c SHA256SUMS` in the directory containing all three files.
