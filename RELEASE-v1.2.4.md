# M Capture v1.2.4 — Precision Update

**Sharper previews. Better control. A true desktop experience.**

- Native Windows Close button now exits the entire application rather than minimizing it to the tray. An unsaved-recording warning protects active captures.
- Upgraded Rust desktop preview: up to 1920 × 1440, high-quality downscaling and JPEG compression.
- Multi-monitor preview selection and refresh controls next to the preview.
- Choose source before recording or use Start to open the original system screen/window/tab picker. Available sources depend on WebView2.
- Added a mouse cursor capture preference in Recording Settings. Native preview honors it; video capture requires runtime support and warns before proceeding if cursor hiding cannot be verified.
- Preserved native Windows title bar, audio mixer, four themes, compact mode, tray access while minimized, and the original application identity.
- Split the interface into separate HTML, CSS and JavaScript files; Rust continues to power native Windows operations.

## Install
Download the Windows x64 installer after the GitHub Actions build succeeds. Close the previous Tauri version before upgrading. Back up recordings first.

Windows compilation and real recording verification are pending. The native preview is separate from WebView2 MediaRecorder. The monitor dropdown selects the idle preview; the system picker determines the actual recording source.

**Developed by [Methuuum](https://github.com/methuuum)**
