//! A picture of a window from its own pixels (`PrintWindow`), so nothing else on the screen is in it: how
//! `cargo xtask shots windows` takes the gallery's Windows pictures.

use std::ptr;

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

/// The inside of a window, as its renderer drew it.
pub struct Picture {
    /// Its width in the screen's pixels.
    pub width: u32,
    /// Its height in the screen's pixels.
    pub height: u32,
    /// Its pixels, RGBA, rows from the top, opaque.
    pub rgba: Vec<u8>,
}

/// Makes this process per-monitor aware, so a window's client rectangle is in the screen's pixels and its picture is
/// not scaled.
#[expect(
    unsafe_code,
    reason = "a process-wide setting, given a constant the API defines"
)]
pub fn per_monitor_pixels() {
    // SAFETY: the call takes no pointer; the constant is one of the contexts it accepts.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// The visible top-level window of the process `id`, if it has one now.
#[expect(
    unsafe_code,
    reason = "EnumWindows calls back with a pointer to a search that lives on this function's stack"
)]
pub fn window_of(id: u32) -> Option<isize> {
    struct Search {
        id: u32,
        found: HWND,
    }
    unsafe extern "system" fn each(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: `search` is the `Search` below, alive and not otherwise borrowed while `EnumWindows` runs.
        let search = unsafe { &mut *(search as *mut Search) };
        let mut owner = 0;
        // SAFETY: `window` is a handle `EnumWindows` gives, and `owner` a place for its process id.
        unsafe { GetWindowThreadProcessId(window, &raw mut owner) };
        // SAFETY: as above; a window that has gone since is only not visible.
        if owner == search.id && unsafe { IsWindowVisible(window) } != 0 {
            search.found = window;
            return 0;
        }
        1
    }
    let mut search = Search {
        id,
        found: ptr::null_mut(),
    };
    // SAFETY: `each` reads `search` only while `EnumWindows` runs, which returns before `search` goes.
    unsafe { EnumWindows(Some(each), (&raw mut search) as LPARAM) };
    (!search.found.is_null()).then_some(search.found as isize)
}

/// The inside of the window `hwnd`, as its renderer drew it (`PW_CLIENTONLY | PW_RENDERFULLCONTENT`).
#[expect(
    unsafe_code,
    reason = "GDI hands out a device context and a bitmap whose pixels are read through a raw pointer"
)]
pub fn picture(hwnd: isize) -> Result<Picture, String> {
    let window = hwnd as HWND;
    let mut rect = RECT::default();
    // SAFETY: `rect` is a place for the client rectangle; a handle that is not a window makes the call fail.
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
            // Negative: the rows run from the top, as a PNG's do.
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    };
    // SAFETY: every handle made here is released before the block ends, and the bits are read, as many as the
    // 32-bit bitmap of `width` by `height` holds, only while the bitmap lives.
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
        let rgba = (printed != 0 && !bits.is_null()).then(|| {
            // BGRA with no alpha written: turned to RGBA, opaque.
            std::slice::from_raw_parts(bits.cast::<u8>(), (width * height * 4) as usize)
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|&[blue, green, red, _]| [red, green, blue, 255])
                .collect()
        });
        SelectObject(memory, before);
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(ptr::null_mut(), screen);
        rgba.map(|rgba| Picture {
            width: width as u32,
            height: height as u32,
            rgba,
        })
        .ok_or_else(|| "PrintWindow failed".to_owned())
    }
}
