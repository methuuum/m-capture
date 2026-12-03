<div align="center">

<img src="web/assets/m-capture-logo.png" width="110" alt="M Capture logo">

# M CAPTURE
### DESKTOP EDITION · v1.2.3
**Record beautifully. Create effortlessly.**

![Version](https://img.shields.io/badge/version-1.2.3-e84fa7?style=for-the-badge) ![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?style=for-the-badge&logo=tauri) ![Rust](https://img.shields.io/badge/Rust-backend-orange?style=for-the-badge&logo=rust) ![Windows](https://img.shields.io/badge/Windows-x64-0078d4?style=for-the-badge)

[Download Releases](https://github.com/methuuum/m-capture/releases) · [Developer](https://github.com/methuuum)

</div>

## Meet Desktop Edition
A compact Windows recorder with a glass-inspired interface and local-first capture. Tauri 2 uses the installed WebView2 runtime rather than bundling Chromium.

| Feature | v1.2.3 implementation |
|---|---|
| Appearance | Midnight Purple, Miami, Light Glass, AMOLED Black |
| Splash | Animated logo |
| Save | Native save dialog with a Save again action if cancelled; no recording library |
| Desktop preview | Primary display preview refreshed locally using Windows GDI at approximately 2 FPS; disable in Appearance |
| Layout | Fixed-height main window, no text selection or scrolling; top-right settings gear |
| Audio | Separate microphone (0–200%) and system gain (0–100%), live level meters during capture |
| Countdown | Optional 3-second countdown |
| Compact | Always-on-top compact main window, optional on recording start |
| Window | Native Windows title bar with minimize, maximize, drag and close-to-minimize behavior |
| Branding | Pink/violet M logo in the app, splash, Windows icon and documentation |
| Settings | Sliding blurred settings panel |
| Updater | User-confirmed signed update check/install, requires configuration |
| System tray | Restore minimized window; exit via Settings when idle |
| Capture | Screen picker, resolution/FPS targets, pause/resume, MP4 where supported, WebM fallback |

## Install / upgrade
Exit the old app via Settings → Exit app (including the tray instance), then run the new NSIS x64 installer. The v1.1 product name, identifier `com.methumtp.mcapture` and installer family are preserved for in-place upgrade. Back up recordings first. Electron v1.0 migration is not guaranteed. WebView2 may need internet on first installation. No actual installer has been built or tested in this environment.

## Build & release
```sh
npm install
npm run build:windows -- --target x86_64-pc-windows-msvc
```
Windows requires Rust MSVC, Microsoft C++ build tools, Node and WebView2. GitHub Actions can build without local installation. Replace the existing Tauri project files, including `.github/workflows/windows.yml`. Tag `v1.2.3` on the updated main branch to publish the EXE; manual workflow builds produce artifacts. Keep package.json, Cargo.toml and tauri.conf.json versions synchronized.

## Signed updater (optional)
1. Run `npm install`, then `npm run tauri -- signer generate -w ~/.tauri/mcapture.key` locally. Keep the private key backed up and never commit it.
2. In GitHub Settings → Secrets and variables → Actions, create repository variable `UPDATER_PUBLIC_KEY` containing the public key file contents. Add secrets `TAURI_SIGNING_PRIVATE_KEY` (private key file contents) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (password, if used).
3. Build a tagged release. CI configures the public key and release endpoint, signs the installer and publishes latest.json. Install this signed build manually once, then Settings → Check & install update can retrieve future signed releases. Keep the same key for every version.
4. The endpoint must be publicly accessible; private GitHub repositories require a separate authenticated distribution design. Do not embed a GitHub token in the app.

Unsigned builds still produce normal installers; in-app updates are unavailable until configured. Signing is for update authenticity, not Windows Authenticode.

## Limitations / validation
Recording uses WebView2 MediaRecorder. The separate idle preview uses native Rust/Win32 GDI snapshots; it is not a full-motion native video recorder. Start recording still opens the screen/window permission picker. Protected content may appear black and the app itself may be visible in the desktop preview. Actual screen sharing, audio availability, resolution, FPS and MP4 depend on runtime support. The floating mode is the compact main window, not a separate overlay excluded from capture. The library UI and its history writes have been removed; existing saved video files are untouched. Cancelled saves are held in memory until saved or the app process ends. Long recordings buffer in memory. JavaScript syntax and static configuration checked; Chromium navigation blocked by browser policy; Windows Rust build, preview, recording, upgrades, signing and tray behavior require testing. Installer size not measured.

## Roadmap
Native Windows capture engine · streaming writes · global shortcuts · separate capture-excluded overlay.

---
<div align="center">

**Developed by Methuuum**

[github.com/methuuum](https://github.com/methuuum)

</div>

## v1.2.1 startup hotfix
Unsigned builds skip updater initialization. Tray setup failures no longer abort startup. Splash has a fallback removal timer. Close controls minimize the window. Windows runtime verification pending.

## v1.2.2 — Signature Edition

- New pink/violet M brand icon, based on the approved logo artwork.
- Native Windows title bar restored; duplicate in-app window controls removed.
- Compact mode retained, with additional room and an explicit Restore button.
- The existing close-to-minimize behavior is retained; use Settings → Exit app to quit when idle.
- Previous startup hotfix and application identifier retained. Windows runtime verification is still pending.

## v1.2.3 — Desktop Edition

- Text selection and image dragging disabled in the app UI.
- Responsive, scroll-free capture window; only microphone and system audio gain controls remain beside the preview.
- Recording, appearance and app settings in the top-right gear drawer.
- Removed the recordings library; the native save dialog and retry action remain.
- Automatic low-resolution primary-monitor preview before recording, with a Settings switch.
- Native Windows title bar, signature logo and in-place upgrade identity retained.
- Updated screen capture constraints to avoid unsupported min/max constraints in the initial permission request.
