# M Capture v1.1 — Lightweight Edition

Tauri 2 + Rust + WebView2. Local screen recording with the original Liquid Glass UI.

## Build
Replace the Electron project files (including its workflow and package.json). Run **Build Windows EXE (Tauri)** in GitHub Actions, or install Node 22, Rust MSVC and Visual Studio C++ build tools on Windows and run `npm install` then `npm run build:windows`.

The NSIS installer downloads WebView2 only if missing. Screen recording uses WebView2 getDisplayMedia and MediaRecorder, not a native Rust capture engine. Actual screen/audio/codec support depends on runtime. Long recordings are buffered in memory; test short clips first. Windows build and capture have not been tested.

Developed by Methum TP.
