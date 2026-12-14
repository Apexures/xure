use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};

/// Captures a desktop screen rectangle `(x, y, w, h)` into a top-down 32-bit BGRA buffer.
pub fn capture_screen_region(x: i32, y: i32, w: i32, h: i32) -> Result<(u32, u32, Vec<u8>), String> {
    if w <= 2 || h <= 2 {
        return Err("Capture region too small".into());
    }
    let width = w as u32;
    let height = h as u32;

    unsafe {
        let screen_dc = GetDC(HWND::default());
        if screen_dc.0.is_null() {
            return Err("GetDC failed".into());
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmp = CreateCompatibleBitmap(screen_dc, w, h);
        let old = SelectObject(mem_dc, bmp);

        let blit_ok = BitBlt(mem_dc, 0, 0, w, h, screen_dc, x, y, SRCCOPY);
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut buf = vec![0u8; (width * height * 4) as usize];
        let lines = GetDIBits(
            mem_dc,
            bmp,
            0,
            height,
            Some(buf.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        SelectObject(mem_dc, old);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem_dc);
        ReleaseDC(HWND::default(), screen_dc);

        if blit_ok.is_err() || lines == 0 {
            return Err("Screen capture failed".into());
        }

        // Ensure opaque alpha channel (0xFF) for WIC PNG & WinRT SoftwareBitmap
        for px in buf.chunks_exact_mut(4) {
            px[3] = 255;
        }

        Ok((width, height, buf))
    }
}

/// Extracts text from a top-down BGRA32 buffer completely offline using Windows WinRT OcrEngine.
pub fn recognize_text_offline(width: u32, height: u32, bgra: &[u8]) -> Result<String, String> {
    if width == 0 || height == 0 || bgra.len() < (width * height * 4) as usize {
        return Err("Invalid image buffer".into());
    }
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("Windows OCR engine unavailable: {e}"))?;

    let writer = DataWriter::new().map_err(|e| format!("DataWriter::new failed: {e}"))?;
    writer
        .WriteBytes(bgra)
        .map_err(|e| format!("WriteBytes failed: {e}"))?;
    let ibuf = writer
        .DetachBuffer()
        .map_err(|e| format!("DetachBuffer failed: {e}"))?;

    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &ibuf,
        BitmapPixelFormat::Bgra8,
        width as i32,
        height as i32,
        BitmapAlphaMode::Premultiplied,
    )
    .map_err(|e| format!("SoftwareBitmap failed: {e}"))?;

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("RecognizeAsync failed: {e}"))?
        .get()
        .map_err(|e| format!("OCR failed: {e}"))?;

    let mut lines = Vec::new();
    if let Ok(ocr_lines) = result.Lines() {
        let count = ocr_lines.Size().unwrap_or(0);
        for i in 0..count {
            if let Ok(line) = ocr_lines.GetAt(i) {
                if let Ok(t) = line.Text() {
                    lines.push(t.to_string());
                }
            }
        }
    }

    if lines.is_empty() {
        let fallback = result.Text().map(|s| s.to_string()).unwrap_or_default();
        Ok(fallback)
    } else {
        Ok(lines.join("\n"))
    }
}
