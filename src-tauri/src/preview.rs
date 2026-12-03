// Local, read-only monitor preview. JPEG compresses frames before IPC.
#[cfg(windows)]
pub fn capture(x: i32, y: i32, sw: u32, sh: u32, cursor: bool) -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use jpeg_encoder::{ColorType, Encoder};
    use std::{mem::size_of, ptr::null_mut};
    use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};
    if sw == 0 || sh == 0 { return Err("Display unavailable".into()); }
    let scale = (1920.0 / sw as f64).min(1440.0 / sh as f64).min(1.0);
    let width = ((sw as f64 * scale).round() as i32).max(1);
    let height = ((sh as f64 * scale).round() as i32).max(1);
    let rgb = unsafe {
        let screen = GetDC(null_mut());
        if screen.is_null() { return Err("Desktop DC unavailable".into()); }
        let dc = CreateCompatibleDC(screen);
        if dc.is_null() { ReleaseDC(null_mut(), screen); return Err("Preview DC unavailable".into()); }
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height; // top-down
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB as _;
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            if !bitmap.is_null() { DeleteObject(bitmap); }
            DeleteDC(dc); ReleaseDC(null_mut(), screen); return Err("Preview bitmap unavailable".into());
        }
        let old = SelectObject(dc, bitmap);
        if old.is_null() || old as isize == -1 { DeleteObject(bitmap); DeleteDC(dc); ReleaseDC(null_mut(), screen); return Err("Preview bitmap selection failed".into()); }
        SetStretchBltMode(dc, HALFTONE as _);
        SetBrushOrgEx(dc, 0, 0, null_mut());
        let ok = StretchBlt(dc, 0, 0, width, height, screen, x, y, sw as i32, sh as i32, SRCCOPY | CAPTUREBLT);
        if ok != 0 && cursor {
            let mut ci: CURSORINFO = std::mem::zeroed();
            ci.cbSize = size_of::<CURSORINFO>() as u32;
            if GetCursorInfo(&mut ci) != 0 && ci.flags & CURSOR_SHOWING != 0 && !ci.hCursor.is_null() {
                let cx = ci.ptScreenPos.x - x; let cy = ci.ptScreenPos.y - y;
                if cx >= 0 && cy >= 0 && cx < sw as i32 && cy < sh as i32 {
                    let mut ii: ICONINFO = std::mem::zeroed();
                    if GetIconInfo(ci.hCursor, &mut ii) != 0 {
                        let px = ((cx as f64 - ii.xHotspot as f64) * scale).round() as i32;
                        let py = ((cy as f64 - ii.yHotspot as f64) * scale).round() as i32;
                        let cw = (GetSystemMetrics(SM_CXCURSOR) as f64 * scale).round().max(1.0) as i32;
                        let ch = (GetSystemMetrics(SM_CYCURSOR) as f64 * scale).round().max(1.0) as i32;
                        DrawIconEx(dc, px, py, ci.hCursor, cw, ch, 0, null_mut(), DI_NORMAL);
                        if !ii.hbmMask.is_null() { DeleteObject(ii.hbmMask); }
                        if !ii.hbmColor.is_null() { DeleteObject(ii.hbmColor); }
                    }
                }
            }
        }
        GdiFlush();
        let result = if ok != 0 {
            let len = width as usize * height as usize * 4;
            let bgra = std::slice::from_raw_parts(bits as *const u8, len);
            let mut rgb = Vec::with_capacity(width as usize * height as usize * 3);
            for p in bgra.chunks_exact(4) { rgb.extend_from_slice(&[p[2],p[1],p[0]]); }
            Ok(rgb)
        } else { Err("Desktop preview capture failed".to_string()) };
        SelectObject(dc, old); DeleteObject(bitmap); DeleteDC(dc); ReleaseDC(null_mut(), screen);
        result?
    };
    let mut jpg = Vec::new();
    let mut encoder = Encoder::new(&mut jpg, 94);
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_1_1);
    encoder.encode(&rgb, width as u16, height as u16, ColorType::Rgb).map_err(|e| e.to_string())?;
    Ok(STANDARD.encode(jpg))
}
#[cfg(not(windows))]
pub fn capture(_: i32, _: i32, _: u32, _: u32, _: bool) -> Result<String, String> { Err("Windows desktop preview only".into()) }
