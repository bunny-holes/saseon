//! A Windows picture of the gallery from the window's own pixels (`PrintWindow`), so nothing else on the screen is in
//! it.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::process::Command;
use std::ptr;
use std::thread::sleep;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
};
use windows_sys::Win32::Storage::Xps::{PW_CLIENTONLY, PrintWindow};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClientRect, GetWindowThreadProcessId, IsWindowVisible, PW_RENDERFULLCONTENT,
};
use windows_sys::core::BOOL;

use crate::Outcome;

/// Opens `app` in `look`, waits for its window, and writes the inside of the window to `path` as PNG.
pub(crate) fn picture(app: &Path, look: &str, path: &Path) -> Outcome {
    // Per-monitor aware, so the client rectangle is in the screen's pixels and the picture is not scaled.
    // SAFETY: a process-wide setting with a constant the API defines.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let mut child = Command::new(app)
        .env("SASEON_APPEARANCE", look)
        .spawn()
        .map_err(|error| format!("{}: {error}", app.display()))?;
    let taken = window_of(child.id())
        .ok_or_else(|| "the gallery opened no window in 30 seconds".to_owned());
    let taken = taken.and_then(|window| {
        sleep(Duration::from_secs(3));
        pixels(window)
    });
    let _ = child.kill();
    let _ = child.wait();
    let (width, height, rgba) = taken?;
    let file = File::create(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&rgba))
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// The visible window of the process `id`, once it has one, waiting up to 30 seconds.
fn window_of(id: u32) -> Option<HWND> {
    struct Search {
        id: u32,
        found: HWND,
    }
    unsafe extern "system" fn each(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: `search` is the `Search` `window_of` passes, alive for the whole of `EnumWindows`.
        let search = unsafe { &mut *(search as *mut Search) };
        let mut owner = 0;
        // SAFETY: `window` is the handle `EnumWindows` gives, and `owner` a place for its process id.
        unsafe { GetWindowThreadProcessId(window, &raw mut owner) };
        // SAFETY: as above.
        if owner == search.id && unsafe { IsWindowVisible(window) } != 0 {
            search.found = window;
            return 0;
        }
        1
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let mut search = Search {
            id,
            found: ptr::null_mut(),
        };
        // SAFETY: `each` reads `search` only while `EnumWindows` runs.
        unsafe { EnumWindows(Some(each), (&raw mut search) as LPARAM) };
        if !search.found.is_null() {
            return Some(search.found);
        }
        sleep(Duration::from_millis(250));
    }
    None
}

/// The inside of `window`, as its renderer drew it: width, height and RGBA rows from the top.
fn pixels(window: HWND) -> Result<(u32, u32, Vec<u8>), String> {
    let mut rect = RECT::default();
    // SAFETY: `window` is a live window handle and `rect` a place for its client rectangle.
    if unsafe { GetClientRect(window, &raw mut rect) } == 0 {
        return Err("GetClientRect failed".to_owned());
    }
    let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
    if width <= 0 || height <= 0 {
        return Err(format!("the window is {width} by {height}"));
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            // Negative: the rows run from the top, as PNG's do.
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    };
    // SAFETY: every handle made here is released below, and the bits are read only while the bitmap lives.
    unsafe {
        let screen = GetDC(ptr::null_mut());
        let memory = CreateCompatibleDC(screen);
        let mut bits = ptr::null_mut();
        let bitmap = CreateDIBSection(
            memory,
            &raw const info,
            DIB_RGB_COLORS,
            &raw mut bits,
            ptr::null_mut(),
            0,
        );
        let before = SelectObject(memory, bitmap);
        let printed = PrintWindow(window, memory, PW_CLIENTONLY | PW_RENDERFULLCONTENT);
        let length = (width * height * 4) as usize;
        let rgba = if printed != 0 && !bits.is_null() {
            // The bitmap is BGRA with no alpha written: turned to RGBA, opaque.
            let bgra = std::slice::from_raw_parts(bits.cast::<u8>(), length);
            Some(
                bgra.as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|&[blue, green, red, _]| [red, green, blue, 255])
                    .collect(),
            )
        } else {
            None
        };
        SelectObject(memory, before);
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(ptr::null_mut(), screen);
        rgba.map(|rgba| (width as u32, height as u32, rgba))
            .ok_or_else(|| "PrintWindow failed".to_owned())
    }
}
