# M Capture v1.3.0 — Native Edition

**Capture Everything. Effortlessly.**

An experimental native Windows recording update replacing the WebView2 screen-sharing pipeline with Windows Graphics Capture and Media Foundation.

- Native H.264 MP4 output, written directly to disk.
- Display or application-window capture selection.
- WASAPI microphone and system audio capture with adjustable gains.
- Native cursor preference, pause/resume and stop controls.
- Existing M App Family branding, themes, native title bar and compact mode.
- Windows capture privacy indicators remain enabled.

Requires Windows x64 with WebView2, .NET Framework, Visual C++ x64 runtime and Media Foundation. The existing installer identifier is preserved. Individual browser-tab capture is not supported; window selection does not have a live thumbnail.

Windows recording, audio sync, upgrade and hardware encoding have not been verified. A successful CI build is not a runtime test.

**Developed by Methuuum**
