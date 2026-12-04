<div align="center">

<img src="docs/assets/m-capture-banner.webp" width="100%" alt="M Capture — The M App Family">

# M Capture
### NATIVE EDITION · v1.3.0
**Capture Everything. Effortlessly.**

![Version](https://img.shields.io/badge/version-1.3.0-e84fa7?style=for-the-badge) ![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?style=for-the-badge&logo=tauri) ![Rust](https://img.shields.io/badge/Rust-backend-orange?style=for-the-badge&logo=rust) ![Windows](https://img.shields.io/badge/Windows-x64-0078d4?style=for-the-badge) ![Native](https://img.shields.io/badge/Native-MP4-8b5cf6?style=for-the-badge)

[Download Releases](https://github.com/methuuum/m-capture/releases) · [Developer](https://github.com/methuuum)

</div>

## Native Edition

Windows Graphics Capture and Media Foundation via ScreenRecorderLib 6.6.0 replace browser screen sharing. Tauri/WebView2 remains the UI host. Windows recording privacy indicators remain enabled.

| Feature | Implementation |
|---|---|
| Recording | Direct local H.264 MP4, temporary file finalized to the chosen destination |
| Sources | Selected display or application window |
| Preview | Rust GDI display snapshots; no live window thumbnail |
| Audio | WASAPI default microphone and playback device; gain controls |
| Quality | Up to 4K and 60 FPS targets; hardware encoding requested |
| Cursor | Native cursor preference |
| UI | Existing themes, native title bar, compact mode and settings |
| Privacy | Local recording only |

## Install / upgrade

Windows x64 with Windows Graphics Capture support, .NET Framework 4.8 recommended, Visual C++ x64 redistributable, Media Foundation and WebView2. Close the previous version before installing. Existing NSIS installer identity is preserved. Back up recordings first.

## Build
```powershell
npm install
npm run build:windows -- --target x86_64-pc-windows-msvc
```

The native helper is built with NuGet and the .NET Framework compiler. The GitHub Actions workflow publishes an installer after a successful build. Actual recording, audio sync, installation and hardware encoding still require Windows runtime testing. Separate browser-tab capture is not supported.

## Signed updater (optional)


1. Run `npm install`, then `npm run tauri -- signer generate -w ~/.tauri/mcapture.key` locally. Keep the private key backed up and never commit it.
2. In GitHub Settings → Secrets and variables → Actions, create repository variable `UPDATER_PUBLIC_KEY` containing the public key file contents. Add secrets `TAURI_SIGNING_PRIVATE_KEY` (private key file contents) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (password, if used).
3. Build a tagged release. CI configures the public key and release endpoint, signs the installer and publishes latest.json. Install this signed build manually once, then Settings → Check & install update can retrieve future signed releases. Keep the same key for every version.
4. The endpoint must be publicly accessible; private GitHub repositories require a separate authenticated distribution design. Do not embed a GitHub token in the app.

Unsigned builds still produce normal installers; in-app updates are unavailable until configured. Signing is for update authenticity, not Windows Authenticode.


## Version history
- [v1.3.0 — Native Edition](RELEASE-v1.3.0.md)
- [v1.2.4 — Precision Update](RELEASE-v1.2.4.md)
- [v1.2.3 — Desktop Edition](RELEASE-v1.2.3.md)
- [v1.2.2 — Signature Edition](RELEASE-v1.2.2.md)
- [v1.2.1 — Startup Hotfix](RELEASE-v1.2.1.md)

**Developed by Methuuum**
