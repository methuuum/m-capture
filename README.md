<div align="center">

# ◉ M C A P T U R E

### Capture Everything. Effortlessly.

**A modern, minimal screen recorder for Windows.**

![Version](https://img.shields.io/badge/Version-1.0.0-8B5CF6?style=for-the-badge)
![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge&logo=windows)
![Electron](https://img.shields.io/badge/Electron-Desktop-47848F?style=for-the-badge&logo=electron&logoColor=white)
![Status](https://img.shields.io/badge/Status-Initial%20Release-8B5CF6?style=for-the-badge)

[Download](../../releases) · [Features](#features) · [Getting Started](#getting-started) · [Roadmap](#roadmap)

</div>

---

## Meet M Capture

M Capture brings screen recording into a clean, modern desktop experience. Designed for tutorials, presentations, demonstrations and everyday creativity, it combines straightforward controls with a Liquid Glass-inspired interface.

## Features

| Feature | Description |
| :--- | :--- |
| 🖥️ Screen capture | Record an entire display or selected window |
| 🎥 Recording quality | Choose resolution targets from 720p up to 4K |
| ⚡ Frame rate | Select 30 or 60 FPS targets |
| 🎙️ Audio controls | Toggle microphone and system audio independently |
| ⏸️ Recording controls | Start, pause, resume and stop |
| 👁️ Live preview | Preview the selected capture source |
| 🎨 Modern interface | Liquid Glass-inspired design with light and dark themes |
| 💾 Local storage | Choose where to save your recordings |
| 🔒 Privacy | Local recording without a cloud upload requirement |
| ✨ Clean output | No added watermark |

## Getting Started

### Windows installation

1. Open the [Releases page](../../releases).
2. Download `M-Capture-Setup-1.0.0.exe` once a release is published.
3. Run the installer and launch M Capture.
4. Select your recording settings and click **Start Recording**.
5. Choose a screen or window, then stop and save the recording.

If no release is available yet, use the GitHub Actions build artifact or build locally.

### Keyboard shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Alt + R` | Start / Stop recording |
| `Alt + P` | Pause / Resume recording |

Shortcuts work while the application is focused.

## Technology Stack

![Electron](https://img.shields.io/badge/Electron-191970?style=flat-square&logo=electron)
![JavaScript](https://img.shields.io/badge/JavaScript-F7DF1E?style=flat-square&logo=javascript&logoColor=black)
![HTML5](https://img.shields.io/badge/HTML5-E34F26?style=flat-square&logo=html5&logoColor=white)
![CSS3](https://img.shields.io/badge/CSS3-1572B6?style=flat-square&logo=css3)
![GitHub Actions](https://img.shields.io/badge/GitHub_Actions-2088FF?style=flat-square&logo=githubactions&logoColor=white)

## Development

Requirements: Windows x64 and Node.js 22 for the installer build.

```bash
npm install
npm start
```

Build a Windows installer:

```bash
npm run build:windows
```

The installer is generated in `dist/`.

### GitHub Actions

Open **Actions → Build Windows EXE → Run workflow**. After a successful build, download the `M-Capture-Windows` artifact. Pushing a version tag such as `v1.0.0` triggers publication to GitHub Releases.

## Roadmap

- [x] Screen and window recording
- [x] Audio controls and live preview
- [x] Dark and light themes
- [ ] Selected-area capture
- [ ] Floating recording toolbar
- [ ] Global keyboard shortcuts
- [ ] System tray controls
- [ ] Hardware encoder controls
- [ ] Improved memory management for long recordings

## Current Limitations

MP4 availability depends on Chromium encoder support; WebM is the fallback. Resolution and FPS are targets rather than guaranteed output. System audio availability depends on the selected source and capture support. Recordings are buffered in memory, so very long sessions may consume substantial RAM. The installer is unsigned and may trigger Windows SmartScreen. Windows recording and installer builds still require verification.

## Author

**Developed by Methum TP**

[![GitHub](https://img.shields.io/badge/GitHub-methuuum-181717?style=for-the-badge&logo=github)](https://github.com/methuuum)

---

<div align="center">

**Made for creators. Built with passion.**

M Capture · 2026

</div>
