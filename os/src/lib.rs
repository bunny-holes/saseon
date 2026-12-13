//! The calls saseon's window makes to the system that Rust cannot make safe, kept apart so saseon itself forbids
//! `unsafe`. Each says why it is sound.

#![deny(unsafe_code)]

/// Asks Windows 11 to leave the corners of the window `hwnd` square. Windows 10 has no such choice and says so, which
/// changes nothing.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "DWM has no safe way to set a window's corner preference"
)]
pub fn square_corners(hwnd: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DwmSetWindowAttribute,
    };

    let preference = DWMWCP_DONOTROUND;
    // SAFETY: `hwnd` is the handle of a live window, and the attribute's value points to a live
    // `DWM_WINDOW_CORNER_PREFERENCE`, of the size passed, for the length of the call. The result, which says only
    // whether this Windows has the choice, is let go.
    unsafe {
        DwmSetWindowAttribute(
            hwnd as HWND,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            std::ptr::from_ref(&preference).cast(),
            size_of_val(&preference) as u32,
        );
    }
}
