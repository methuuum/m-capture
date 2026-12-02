<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:171126,100:8758ed&height=220&section=header&text=M%20CAPTURE&fontSize=64&fontColor=ffffff&animation=fadeIn&desc=Capture%20Everything.%20Effortlessly.&descAlignY=72&descSize=18" width="100%" alt="M Capture" />

# M Capture — Lightweight Edition

**A modern Windows screen recorder. Less bulk. More focus.**

![Version](https://img.shields.io/badge/version-1.1.0-8b5cf6?style=for-the-badge)
![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-CE422B?style=for-the-badge&logo=rust&logoColor=white)

[Download](#-download) · [Features](#-features) · [Build](#-build-from-source) · [Releases](#-automated-releases) · [Roadmap](#-roadmap)

</div>

---

## ✨ Meet M Capture

M Capture is a minimal screen recording application designed for tutorials, presentations, demonstrations and everyday desktop capture. Version 1.1 replaces Electron with Tauri 2, retaining the Liquid Glass-inspired interface while reducing bundled runtime overhead.

## ⚡ Features

| Feature | Experience |
| :--- | :--- |
| 🖥️ Screen capture | Screen or window selection, subject to runtime support |
| 🎬 Recording quality | 720p, 1080p, 2K and 4K target settings |
| 🚀 Frame rate | 30 or 60 FPS target settings |
| 🎙️ Audio | Microphone and system audio controls |
| ⏯️ Recording controls | Start, pause, resume and stop |
| ⏱️ Live timer | Track recording duration |
| 📁 Native save dialog | Choose where to save your recording |
| 🎨 Liquid Glass UI | Dark and light appearance |
| 🔒 Local recording | No cloud upload required; no added watermark |
| 📦 Video formats | MP4 when supported, with WebM fallback |

## 📦 Download

Open the **Releases** section of this repository and download the Windows x64 NSIS `.exe` installer for the desired version. Run the installer and launch M Capture.

**Requirements:** Windows 10/11 x64 and Microsoft Edge WebView2 Runtime. If WebView2 is missing, the installer downloads it; internet access is required for that step. Recording is intended to work locally afterward.

## 🪶 Why Tauri?

| | v1.0 — Electron | v1.1 — Tauri |
| :--- | :--- | :--- |
| Desktop framework | Electron | Tauri 2 |
| Backend | Node.js | Rust |
| Web runtime | Bundled Chromium | Windows WebView2 |
| Installer | ~98 MB (previous build) | 5–15 MB target, not measured |
| Capture engine | MediaRecorder | WebView2 MediaRecorder |

The smaller installer target excludes the WebView2 runtime. Actual size, performance and supported capture features must be verified on Windows.

## 🛠 Tech Stack

![HTML](https://img.shields.io/badge/HTML5-E34F26?style=flat-square&logo=html5&logoColor=white)
![CSS](https://img.shields.io/badge/CSS3-1572B6?style=flat-square&logo=css3&logoColor=white)
![JavaScript](https://img.shields.io/badge/JavaScript-F7DF1E?style=flat-square&logo=javascript&logoColor=black)
![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust)
![GitHub Actions](https://img.shields.io/badge/GitHub_Actions-2088FF?style=flat-square&logo=githubactions&logoColor=white)

## 💻 Build from source

Install Node.js 22, Rust stable (MSVC toolchain), Visual Studio C++ Build Tools and WebView2 on Windows. Clone this repository, open its root directory, then run:

```bash
npm install
npm run build:windows -- --target x86_64-pc-windows-msvc
```

The NSIS installer is generated under:

```text
src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/
```

## 🚀 Automated releases

The included `.github/workflows/windows.yml` builds the Windows installer on demand or when a version tag matching `v*` is pushed. Tagged builds also publish the installer to GitHub Releases.

- Update the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`.
- Commit and push the changes.
- Create and push a new version tag, for example:

```bash
git tag v1.1.1
git push origin v1.1.1
```

For a manual build, open **Actions → Build Windows EXE (Tauri) → Run workflow**. Download the `M-Capture-Tauri-Windows` artifact after success.

## 🧪 Current status

Version 1.1 is a lightweight migration prototype. The Windows build and real recording behavior have not yet been independently verified. Screen capture, audio, codecs, resolution and frame rate depend on WebView2 and the device. Long recordings are buffered in memory; start with short clips. In-app automatic updates are not implemented yet.

## 🗺 Roadmap

- [x] Tauri 2 migration and Rust file-saving backend
- [x] GitHub Actions build and tagged release workflow
- [ ] Validate capture and installer on Windows
- [ ] Native Windows screen capture engine
- [ ] Selected-area capture and global shortcuts
- [ ] Streaming recording storage for long sessions
- [ ] Signed in-app automatic updates
- [ ] Hardware acceleration controls

---

<div align="center">

### Designed for simplicity. Built for everyday creativity.

**Developed by Methum TP**

[![GitHub](https://img.shields.io/badge/GitHub-methuuum-181717?style=for-the-badge&logo=github)](https://github.com/methuuum)

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:171126,100:8758ed&height=100&section=footer" width="100%" alt="" />

</div>
