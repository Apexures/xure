use std::path::Path;
use std::sync::Arc;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND, LPARAM, POINTL, WPARAM};
use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard,
    RemoveClipboardFormatListener, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{
    DoDragDrop, IDropSource, IDropSource_Impl, IDropTarget, IDropTarget_Impl, RegisterDragDrop,
    ReleaseStgMedium, RevokeDragDrop, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK,
    DROPEFFECT_MOVE,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{
    BHID_DataObject, DragAcceptFiles, DragFinish, DragQueryFileW, IShellItem,
    SHCreateItemFromParsingName, ShellExecuteW, HDROP,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, SW_SHOWNORMAL, WM_APP};

const CF_UNICODETEXT: u32 = 13;
const CF_DIB: u32 = 8;
const CF_HDROP: u32 = 15;

pub const WM_OLE_DRAG_STATE: u32 = WM_APP + 44;
pub const WM_OLE_FILES_DROPPED: u32 = WM_APP + 45;

static DROPPED_PATHS_QUEUE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn take_ole_dropped_files() -> Vec<String> {
    if let Ok(mut q) = DROPPED_PATHS_QUEUE.lock() {
        std::mem::take(&mut *q)
    } else {
        Vec::new()
    }
}

#[derive(Debug, Clone)]
pub struct ClipboardEntry {
    pub text: String,
    pub pinned: bool,
    pub hex_color: Option<(u8, u8, u8)>,
    /// Optional copied image `(width, height, top_down_bgra)` for Rich Image Clipboard!
    pub image_bgra: Option<Arc<(u32, u32, Vec<u8>)>>,
}

/// Parses `#RRGGBB`, `#RGB`, or `rgb(r, g, b)` strings for live color swatch previews in Clipboard History.
pub fn parse_color_preview(s: &str) -> Option<(u8, u8, u8)> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix('#') {
        if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some((r, g, b));
        } else if hex.len() == 3 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            return Some((r, g, b));
        }
    }
    let low = t.to_ascii_lowercase();
    if let Some(inner) = low.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
        let mut parts = inner.split(',').map(|p| p.trim().parse::<u8>().ok());
        let r = parts.next()??;
        let g = parts.next()??;
        let b = parts.next()??;
        return Some((r, g, b));
    }
    None
}

#[windows::core::implement(IDropTarget)]
struct NotchDropTarget {
    hwnd: isize,
}

impl IDropTarget_Impl for NotchDropTarget_Impl {
    fn DragEnter(
        &self,
        _pdataobj: Option<&IDataObject>,
        _grfkeystate: MODIFIERKEYS_FLAGS,
        _pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        unsafe {
            if !pdweffect.is_null() {
                *pdweffect = DROPEFFECT_COPY;
            }
            let _ = PostMessageW(HWND(self.hwnd as *mut _), WM_OLE_DRAG_STATE, WPARAM(1), LPARAM(0));
        }
        Ok(())
    }

    fn DragOver(
        &self,
        _grfkeystate: MODIFIERKEYS_FLAGS,
        _pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        unsafe {
            if !pdweffect.is_null() {
                *pdweffect = DROPEFFECT_COPY;
            }
        }
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        unsafe {
            let _ = PostMessageW(HWND(self.hwnd as *mut _), WM_OLE_DRAG_STATE, WPARAM(0), LPARAM(0));
        }
        Ok(())
    }

    fn Drop(
        &self,
        pdataobj: Option<&IDataObject>,
        _grfkeystate: MODIFIERKEYS_FLAGS,
        _pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        unsafe {
            if !pdweffect.is_null() {
                *pdweffect = DROPEFFECT_COPY;
            }
            if let Some(obj) = pdataobj {
                let fmt = FORMATETC {
                    cfFormat: CF_HDROP as u16,
                    ptd: std::ptr::null_mut(),
                    dwAspect: DVASPECT_CONTENT.0,
                    lindex: -1,
                    tymed: TYMED_HGLOBAL.0 as u32,
                };
                if let Ok(mut stg) = obj.GetData(&fmt) {
                    let hdrop = HDROP(stg.u.hGlobal.0);
                    if !hdrop.0.is_null() {
                        let count = DragQueryFileW(hdrop, u32::MAX, None);
                        let mut paths = Vec::with_capacity(count as usize);
                        for i in 0..count {
                            let len = DragQueryFileW(hdrop, i, None);
                            if len > 0 {
                                let mut buf = vec![0u16; (len + 1) as usize];
                                let w = DragQueryFileW(hdrop, i, Some(&mut buf));
                                if w > 0 {
                                    paths.push(String::from_utf16_lossy(&buf[..w as usize]));
                                }
                            }
                        }
                        if !paths.is_empty() {
                            if let Ok(mut q) = DROPPED_PATHS_QUEUE.lock() {
                                q.extend(paths);
                            }
                            let _ = PostMessageW(
                                HWND(self.hwnd as *mut _),
                                WM_OLE_FILES_DROPPED,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                    ReleaseStgMedium(&mut stg);
                }
            }
            let _ = PostMessageW(HWND(self.hwnd as *mut _), WM_OLE_DRAG_STATE, WPARAM(0), LPARAM(0));
        }
        Ok(())
    }
}

pub fn register_clipboard_listener(hwnd: HWND) {
    unsafe {
        let _ = AddClipboardFormatListener(hwnd);
        DragAcceptFiles(hwnd, true);
        let target: IDropTarget = NotchDropTarget { hwnd: hwnd.0 as isize }.into();
        let _ = RegisterDragDrop(hwnd, &target);
    }
}

pub fn unregister_clipboard_listener(hwnd: HWND) {
    unsafe {
        let _ = RevokeDragDrop(hwnd);
        let _ = RemoveClipboardFormatListener(hwnd);
    }
}

unsafe fn open_clipboard_retry(hwnd: HWND) -> bool {
    for attempt in 0..5 {
        if OpenClipboard(hwnd).is_ok() {
            return true;
        }
        if attempt < 4 {
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
    }
    false
}

pub fn read_clipboard_text(hwnd: HWND) -> Option<String> {
    unsafe {
        if !open_clipboard_retry(hwnd) {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let max_units = (GlobalSize(hglobal) / 2).min(8192);
            let mut len = 0usize;
            // Bounded by actual HGLOBAL size (and 8192 UTF-16 cap) so non-null-terminated clipboard blobs never read OOB
            while len < max_units && *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

pub fn write_clipboard_text(hwnd: HWND, text: &str) -> bool {
    unsafe {
        if !open_clipboard_retry(hwnd) {
            return false;
        }
        let _ = EmptyClipboard();
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes_len = wide.len() * 2;
        let ok = if let Ok(hglobal) = GlobalAlloc(GMEM_MOVEABLE, bytes_len) {
            let ptr = GlobalLock(hglobal) as *mut u16;
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                let _ = GlobalUnlock(hglobal);
                if SetClipboardData(CF_UNICODETEXT, HANDLE(hglobal.0)).is_ok() {
                    true
                } else {
                    let _ = GlobalFree(hglobal);
                    false
                }
            } else {
                let _ = GlobalFree(hglobal);
                false
            }
        } else {
            false
        };
        let _ = CloseClipboard();
        ok
    }
}

/// Copies a top-down 32-bit BGRA image to the Windows clipboard as CF_DIB (bottom-up).
pub fn write_clipboard_bgra(hwnd: HWND, width: u32, height: u32, bgra: &[u8]) -> bool {
    if width == 0 || height == 0 || bgra.len() < (width * height * 4) as usize {
        return false;
    }
    unsafe {
        if !open_clipboard_retry(hwnd) {
            return false;
        }
        let _ = EmptyClipboard();

        let header_size = 40usize; // BITMAPINFOHEADER
        let pixel_bytes = (width * height * 4) as usize;
        let total = header_size + pixel_bytes;

        let ok = if let Ok(hglobal) = GlobalAlloc(GMEM_MOVEABLE, total) {
            let dst = GlobalLock(hglobal) as *mut u8;
            if !dst.is_null() {
                let mut hdr = [0u8; 40];
                hdr[0..4].copy_from_slice(&(40u32).to_le_bytes());
                hdr[4..8].copy_from_slice(&(width as i32).to_le_bytes());
                hdr[8..12].copy_from_slice(&(height as i32).to_le_bytes()); // positive = bottom-up
                hdr[12..14].copy_from_slice(&(1u16).to_le_bytes()); // planes
                hdr[14..16].copy_from_slice(&(32u16).to_le_bytes()); // bpp
                hdr[20..24].copy_from_slice(&(pixel_bytes as u32).to_le_bytes());
                std::ptr::copy_nonoverlapping(hdr.as_ptr(), dst, header_size);

                let row_bytes = (width * 4) as usize;
                let pixels_dst = dst.add(header_size);
                for y in 0..(height as usize) {
                    let src_row = &bgra[(height as usize - 1 - y) * row_bytes..][..row_bytes];
                    std::ptr::copy_nonoverlapping(src_row.as_ptr(), pixels_dst.add(y * row_bytes), row_bytes);
                }
                let _ = GlobalUnlock(hglobal);
                if SetClipboardData(CF_DIB, HANDLE(hglobal.0)).is_ok() {
                    true
                } else {
                    let _ = GlobalFree(hglobal);
                    false
                }
            } else {
                let _ = GlobalFree(hglobal);
                false
            }
        } else {
            false
        };
        let _ = CloseClipboard();
        ok
    }
}

pub fn extract_dropped_files(hdrop: HDROP) -> Vec<String> {
    unsafe {
        let count = DragQueryFileW(hdrop, u32::MAX, None);
        let mut files = Vec::with_capacity(count as usize);
        for i in 0..count {
            let len = DragQueryFileW(hdrop, i, None);
            if len > 0 {
                let mut buf = vec![0u16; (len + 1) as usize];
                let written = DragQueryFileW(hdrop, i, Some(&mut buf));
                if written > 0 {
                    files.push(String::from_utf16_lossy(&buf[..written as usize]));
                }
            }
        }
        DragFinish(hdrop);
        files
    }
}

pub fn open_path_in_shell(path: &str) {
    unsafe {
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let target: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        ShellExecuteW(
            HWND::default(),
            PCWSTR(op.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn reveal_in_explorer(path: &str) {
    unsafe {
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let exe: Vec<u16> = "explorer.exe\0".encode_utf16().collect();
        let args: Vec<u16> = format!("/select,\"{path}\"\0").encode_utf16().collect();
        ShellExecuteW(
            HWND::default(),
            PCWSTR(op.as_ptr()),
            PCWSTR(exe.as_ptr()),
            PCWSTR(args.as_ptr()),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

#[windows::core::implement(IDropSource)]
struct SimpleDropSource;

impl IDropSource_Impl for SimpleDropSource_Impl {
    fn QueryContinueDrag(
        &self,
        fescapepressed: windows::Win32::Foundation::BOOL,
        grfkeystate: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS,
    ) -> windows::core::HRESULT {
        const DRAGDROP_S_CANCEL: windows::core::HRESULT = windows::core::HRESULT(0x00040101u32 as i32);
        const DRAGDROP_S_DROP: windows::core::HRESULT = windows::core::HRESULT(0x00040100u32 as i32);
        if fescapepressed.as_bool() {
            return DRAGDROP_S_CANCEL;
        }
        // MK_LBUTTON = 0x0001
        if (grfkeystate.0 & 0x0001) == 0 {
            return DRAGDROP_S_DROP;
        }
        windows::Win32::Foundation::S_OK
    }

    fn GiveFeedback(&self, _dweffect: DROPEFFECT) -> windows::core::HRESULT {
        const DRAGDROP_S_USEDEFAULTCURSORS: windows::core::HRESULT =
            windows::core::HRESULT(0x00040102u32 as i32);
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

/// Starts a real Windows OLE drag-out operation so files on the Xure Shelf can be dropped directly into any app.
pub fn start_file_drag_out(path: &str) -> bool {
    if !Path::new(path).exists() {
        return false;
    }
    unsafe {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let Ok(item): Result<IShellItem, _> =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)
        else {
            return false;
        };
        let Ok(data_obj): Result<IDataObject, _> = item.BindToHandler(None, &BHID_DataObject) else {
            return false;
        };
        let drop_source: IDropSource = SimpleDropSource.into();
        let mut effect = DROPEFFECT(0);
        let hr = DoDragDrop(
            &data_obj,
            &drop_source,
            DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK,
            &mut effect,
        );
        hr.is_ok()
    }
}

/// Reads a 24-bit or 32-bit `CF_DIB` bitmap from the Windows clipboard into top-down premultiplied BGRA.
pub fn read_clipboard_image(hwnd: HWND) -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        if !open_clipboard_retry(hwnd) {
            return None;
        }
        let res = (|| {
            let handle = GetClipboardData(CF_DIB).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let total_sz = GlobalSize(hglobal);
            if total_sz < 44 {
                return None;
            }
            let ptr = GlobalLock(hglobal) as *const u8;
            if ptr.is_null() {
                return None;
            }
            let slice = std::slice::from_raw_parts(ptr, total_sz);
            let hdr_sz = u32::from_le_bytes(slice[0..4].try_into().ok()?) as usize;
            let w = i32::from_le_bytes(slice[4..8].try_into().ok()?);
            let h_raw = i32::from_le_bytes(slice[8..12].try_into().ok()?);
            let bpp = u16::from_le_bytes(slice[14..16].try_into().ok()?);
            let comp = u32::from_le_bytes(slice[16..20].try_into().ok()?);
            let top_down = h_raw < 0;
            let h = h_raw.unsigned_abs();
            let w_u = w.max(0) as u32;
            if hdr_sz < 40 || hdr_sz > total_sz || w_u == 0 || h == 0 || w_u > 3840 || h > 3840 || (bpp != 32 && bpp != 24) || (comp != 0 && comp != 3) {
                let _ = GlobalUnlock(hglobal);
                return None;
            }
            let pix_off = hdr_sz.checked_add(if comp == 3 && hdr_sz == 40 { 12 } else { 0 })?;
            let bytes_pp = (bpp / 8) as usize;
            let src_stride = ((w_u as usize * bytes_pp) + 3) & !3;
            let need_end = src_stride
                .checked_mul(h as usize)
                .and_then(|n| pix_off.checked_add(n));
            if need_end.map(|end| end > total_sz).unwrap_or(true) {
                let _ = GlobalUnlock(hglobal);
                return None;
            }
            // Downscale large images (>640px wide) to max 320px wide so Clipboard History uses tiny RAM!
            let scale = ((w_u as f32 / 320.0).max(h as f32 / 240.0)).max(1.0);
            let out_w = ((w_u as f32 / scale).round() as u32).max(1);
            let out_h = ((h as f32 / scale).round() as u32).max(1);
            let mut out = vec![0u8; (out_w * out_h * 4) as usize];
            for oy in 0..out_h {
                let sy = ((oy as f32 * scale) as u32).min(h - 1);
                let row_idx = if top_down { sy as usize } else { (h - 1 - sy) as usize };
                let row_base = pix_off + row_idx * src_stride;
                for ox in 0..out_w {
                    let sx = ((ox as f32 * scale) as u32).min(w_u - 1) as usize;
                    let si = row_base + sx * bytes_pp;
                    let di = ((oy * out_w + ox) * 4) as usize;
                    out[di] = slice[si];
                    out[di + 1] = slice[si + 1];
                    out[di + 2] = slice[si + 2];
                    out[di + 3] = 255;
                }
            }
            let _ = GlobalUnlock(hglobal);
            Some((out_w, out_h, out))
        })();
        let _ = CloseClipboard();
        res
    }
}

fn crc32_bytes(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Pure-Rust zero-dependency `.zip` bundler for 1-Click Shelf Batch Archive!
pub fn create_zip_from_files(paths: &[String], dest_zip: &Path) -> Result<String, String> {
    if paths.is_empty() {
        return Err("Empty shelf".into());
    }
    let mut archive: Vec<u8> = Vec::with_capacity(65536);
    let mut central_dir: Vec<u8> = Vec::new();
    let mut used_names = std::collections::HashSet::<String>::new();
    let mut count = 0u16;

    for p in paths {
        let Ok(data) = std::fs::read(p) else { continue };
        if data.len() > 256 * 1024 * 1024 {
            continue;
        }
        let base_name = Path::new(p)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("file_{count}"));
        let mut fname = base_name.clone();
        let mut dup = 2u32;
        while !used_names.insert(fname.to_ascii_lowercase()) {
            let p_obj = Path::new(&base_name);
            let stem = p_obj.file_stem().and_then(|s| s.to_str()).unwrap_or(&base_name);
            fname = if let Some(ext) = p_obj.extension().and_then(|e| e.to_str()) {
                format!("{stem}_{dup}.{ext}")
            } else {
                format!("{stem}_{dup}")
            };
            dup += 1;
        }
        let name_bytes = fname.as_bytes();
        let crc = crc32_bytes(&data);
        let sz = data.len() as u32;
        let local_offset = archive.len() as u32;

        // Local file header (PK\x03\x04)
        archive.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        archive.extend_from_slice(&20u16.to_le_bytes()); // version needed
        archive.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 flag
        archive.extend_from_slice(&0u16.to_le_bytes()); // Store (0)
        archive.extend_from_slice(&0u16.to_le_bytes()); // mtime
        archive.extend_from_slice(&0u16.to_le_bytes()); // mdate
        archive.extend_from_slice(&crc.to_le_bytes());
        archive.extend_from_slice(&sz.to_le_bytes());
        archive.extend_from_slice(&sz.to_le_bytes());
        archive.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(name_bytes);
        archive.extend_from_slice(&data);

        // Central directory header (PK\x01\x02)
        central_dir.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&0x0800u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&crc.to_le_bytes());
        central_dir.extend_from_slice(&sz.to_le_bytes());
        central_dir.extend_from_slice(&sz.to_le_bytes());
        central_dir.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u32.to_le_bytes());
        central_dir.extend_from_slice(&local_offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);
        count += 1;
    }

    if count == 0 {
        return Err("No readable files".into());
    }

    let cd_offset = archive.len() as u32;
    let cd_size = central_dir.len() as u32;
    archive.extend_from_slice(&central_dir);

    // End of central directory (PK\x05\x06)
    archive.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    archive.extend_from_slice(&0u16.to_le_bytes());
    archive.extend_from_slice(&0u16.to_le_bytes());
    archive.extend_from_slice(&count.to_le_bytes());
    archive.extend_from_slice(&count.to_le_bytes());
    archive.extend_from_slice(&cd_size.to_le_bytes());
    archive.extend_from_slice(&cd_offset.to_le_bytes());
    archive.extend_from_slice(&0u16.to_le_bytes());

    std::fs::write(dest_zip, &archive).map_err(|e| format!("Write ZIP failed: {e}"))?;
    Ok(dest_zip.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_rgb_color_swatches() {
        assert_eq!(parse_color_preview("#3B82F6"), Some((0x3B, 0x82, 0xF6)));
        assert_eq!(parse_color_preview("#f0a"), Some((0xFF, 0x00, 0xAA)));
        assert_eq!(parse_color_preview("rgb(16, 185, 129)"), Some((16, 185, 129)));
        assert_eq!(parse_color_preview("hello world"), None);
    }

    #[test]
    fn creates_valid_zip_archive() {
        let dir = std::env::temp_dir().join("xure_zip_test");
        let _ = std::fs::create_dir_all(&dir);
        let f1 = dir.join("note.txt");
        std::fs::write(&f1, b"Xure Notch ZIP test").unwrap();
        let zpath = dir.join("bundle.zip");
        let out = create_zip_from_files(&[f1.to_string_lossy().into_owned()], &zpath).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        assert!(bytes.starts_with(b"PK\x03\x04"));
        assert!(bytes.windows(4).any(|w| w == b"PK\x05\x06"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
