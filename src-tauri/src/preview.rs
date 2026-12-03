// Read-only, low-resolution primary desktop preview. No files or audio are captured.
#[cfg(windows)]
pub fn capture() -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::{mem::size_of, ptr::null_mut};
    use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN}};
    unsafe {
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        if sw <= 0 || sh <= 0 { return Err("No primary display".into()); }
        let width = sw.min(480);
        let height = ((sh as i64 * width as i64 / sw as i64) as i32).clamp(1, 720);
        let screen = GetDC(null_mut());
        if screen.is_null() { return Err("Desktop DC unavailable".into()); }
        let dc = CreateCompatibleDC(screen);
        if dc.is_null() { ReleaseDC(null_mut(), screen); return Err("Preview DC unavailable".into()); }
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = height;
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
        SetStretchBltMode(dc, COLORONCOLOR as _);
        let ok = StretchBlt(dc, 0, 0, width, height, screen, 0, 0, sw, sh, SRCCOPY | CAPTUREBLT);
        GdiFlush();
        let len = width as usize * height as usize * 4;
        let result = if ok != 0 {
            let mut bmp = Vec::with_capacity(54 + len);
            bmp.extend_from_slice(b"BM");
            bmp.extend_from_slice(&((54 + len) as u32).to_le_bytes());
            bmp.extend_from_slice(&[0;4]); bmp.extend_from_slice(&54u32.to_le_bytes());
            bmp.extend_from_slice(&40u32.to_le_bytes());
            bmp.extend_from_slice(&width.to_le_bytes()); bmp.extend_from_slice(&height.to_le_bytes());
            bmp.extend_from_slice(&1u16.to_le_bytes()); bmp.extend_from_slice(&32u16.to_le_bytes());
            bmp.extend_from_slice(&0u32.to_le_bytes()); bmp.extend_from_slice(&(len as u32).to_le_bytes());
            bmp.extend_from_slice(&[0;16]);
            bmp.extend_from_slice(std::slice::from_raw_parts(bits as *const u8, len));
            Ok(STANDARD.encode(bmp))
        } else { Err("Desktop preview capture failed".into()) };
        SelectObject(dc, old); DeleteObject(bitmap); DeleteDC(dc); ReleaseDC(null_mut(), screen);
        result
    }
}
#[cfg(not(windows))]
pub fn capture() -> Result<String, String> { Err("Windows desktop preview only".into()) }
