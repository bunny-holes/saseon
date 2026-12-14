//! A window that draws its own frame on Windows. DWM draws none of its own round it: no rounded corners, no border and
//! no shadow, all of which go round the window's rectangle. The window takes the shape its frame gives as its region,
//! so nothing of it shows past that shape and the pointer reaches what is behind. It resizes from the bands along the
//! inside of that shape, since the invisible border Windows keeps round a resizable window is outside it.
//!
//! The window's procedure is GPUI's. Saseon's stands in front of it for three messages: it answers a hit test on a
//! resize band itself and hands every other message on, so GPUI sees the window as before.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, TRUE, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMNCRP_DISABLED, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_NCRENDERING_POLICY,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, CreatePolygonRgn, DeleteObject, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, MonitorFromWindow, ScreenToClient, SetWindowRgn, WINDING,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, GWL_STYLE, GWLP_WNDPROC, GetClientRect, GetWindowLongPtrW,
    GetWindowRect, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT,
    HTTOPRIGHT, IsZoomed, SM_CXPADDEDBORDER, SM_CXSIZEFRAME, SetWindowLongPtrW, WM_NCDESTROY,
    WM_NCHITTEST, WM_WINDOWPOSCHANGED, WNDPROC, WS_THICKFRAME,
};

/// Where a window stands, as Windows has it, in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Where the client area starts, from the window's own top left corner. GPUI gives a resizable window's client
    /// area the top edge and leaves Windows' resize border at the left, the right and the bottom.
    pub origin: (i32, i32),
    /// The client area's width and height.
    pub size: (i32, i32),
    /// The window's dots per inch: 96 at a scale of 1.
    pub dpi: u32,
    /// Whether the window fills its screen: maximised, or its client area on the whole screen, as full screen is.
    pub fills_screen: bool,
    /// Whether Windows resizes the window from its edges.
    pub resizable: bool,
    /// How wide Windows makes the band along an edge that resizes a window at this dpi.
    pub band: i32,
}

/// The edge or corner a press resizes a window from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// The left edge.
    Left,
    /// The right edge.
    Right,
    /// The top edge.
    Top,
    /// The bottom edge.
    Bottom,
    /// The top left corner.
    TopLeft,
    /// The top right corner.
    TopRight,
    /// The bottom left corner.
    BottomLeft,
    /// The bottom right corner.
    BottomRight,
}

/// What a window that draws its own frame tells Windows.
pub trait OwnFrame {
    /// The window's shape: a polygon in the window's own physical pixels, from its top left corner.
    fn region(&self, place: &Place) -> Vec<(i32, i32)>;

    /// The edge a press at `at`, in physical pixels from the client area's top left corner, resizes the window from;
    /// `None` where the press is the app's.
    fn edge(&self, place: &Place, at: (i32, i32)) -> Option<Edge>;
}

/// A window of this thread that draws its own frame.
struct Owned {
    /// The procedure the window had before: GPUI's.
    previous: isize,
    frame: Rc<dyn OwnFrame>,
    /// The region given last. Each new region repaints the window, so the same one is not given twice.
    region: Vec<(i32, i32)>,
}

thread_local! {
    /// Windows calls a window's procedure on the thread that made the window, so each thread keeps its own.
    static OWNED: RefCell<HashMap<isize, Owned>> = RefCell::new(HashMap::new());
}

/// Hands the frame of the window `hwnd` to `frame`: DWM draws none of its own, the window takes `frame`'s region now
/// and whenever it moves, resizes, changes scale or fills its screen, and the bands `frame` names resize it. Called
/// again, it only takes the new `frame`.
#[expect(
    unsafe_code,
    reason = "a window's procedure is read and replaced only through GetWindowLongPtrW and SetWindowLongPtrW"
)]
pub fn own_frame(hwnd: isize, frame: Rc<dyn OwnFrame>) {
    let new = OWNED.with_borrow_mut(|owned| {
        if let Some(window) = owned.get_mut(&hwnd) {
            window.frame = frame;
            return false;
        }
        // SAFETY: `hwnd` is the handle of a live window of this thread; GWLP_WNDPROC reads its procedure and changes
        // nothing.
        let previous = unsafe { GetWindowLongPtrW(hwnd as HWND, GWLP_WNDPROC) };
        if previous == 0 {
            return false;
        }
        owned.insert(
            hwnd,
            Owned {
                previous,
                frame,
                region: Vec::new(),
            },
        );
        true
    });
    if new {
        draw_no_frame(hwnd);
        // SAFETY: `procedure` has the signature of a window procedure and lives as long as the program. It finds the
        // window's entry, put in above, and hands every message on to the procedure kept there.
        unsafe {
            SetWindowLongPtrW(
                hwnd as HWND,
                GWLP_WNDPROC,
                (procedure as *const () as usize).cast_signed(),
            );
        }
    }
    reshape(hwnd);
}

/// Gives the window `hwnd` its frame's region again, for a change Windows does not tell of: the frame's own cut.
pub fn reshape(hwnd: isize) {
    let Some(frame) =
        OWNED.with_borrow(|owned| owned.get(&hwnd).map(|window| window.frame.clone()))
    else {
        return;
    };
    let Some(place) = place(hwnd) else {
        return;
    };
    let region = frame.region(&place);
    // Kept before it is given: giving it sends the window messages that come back here.
    let changed = OWNED.with_borrow_mut(|owned| match owned.get_mut(&hwnd) {
        Some(window) if window.region != region => {
            window.region.clone_from(&region);
            true
        }
        _ => false,
    });
    if changed {
        set_region(hwnd, &region);
    }
}

/// Asks DWM to draw nothing round the window: no shadow, no border and no rounded corners. Turning off what DWM draws
/// outside the client area takes all three on every Windows; Windows 11 is also asked for square corners and no
/// border, in case it draws them on its own. Windows 10 lacks those two and says so, which changes nothing.
#[expect(
    unsafe_code,
    reason = "DWM has no safe way to set a window's attributes"
)]
fn draw_no_frame(hwnd: isize) {
    let attributes = [
        (DWMWA_NCRENDERING_POLICY, DWMNCRP_DISABLED.cast_unsigned()),
        (
            DWMWA_WINDOW_CORNER_PREFERENCE,
            DWMWCP_DONOTROUND.cast_unsigned(),
        ),
        (DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE),
    ];
    for (attribute, value) in attributes {
        // SAFETY: `hwnd` is the handle of a live window, and the value points to a live `u32`, of the size passed, for
        // the length of the call: each of these attributes is a 32-bit value. The result, which says only whether
        // this Windows has the attribute, is let go.
        unsafe {
            DwmSetWindowAttribute(
                hwnd as HWND,
                attribute.cast_unsigned(),
                std::ptr::from_ref(&value).cast(),
                size_of_val(&value) as u32,
            );
        }
    }
}

/// The window `hwnd`'s place now, or `None` when Windows does not say.
#[expect(
    unsafe_code,
    reason = "Windows tells a window's place only through calls that write to pointers"
)]
fn place(hwnd: isize) -> Option<Place> {
    let hwnd = hwnd as HWND;
    let mut window = RECT::default();
    let mut client = RECT::default();
    let mut origin = POINT::default();
    let mut monitor = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    // SAFETY: `hwnd` is the handle of a live window, and each pointer points to a live value of the type the call
    // writes, for the length of the call. MonitorFromWindow with MONITOR_DEFAULTTONEAREST always gives a monitor, and
    // GetMonitorInfoW is given the size of the MONITORINFO it writes.
    let (dpi, zoomed, style, on_monitor) = unsafe {
        if GetWindowRect(hwnd, &raw mut window) == 0
            || GetClientRect(hwnd, &raw mut client) == 0
            || ClientToScreen(hwnd, &raw mut origin) == 0
        {
            return None;
        }
        let on_monitor = GetMonitorInfoW(
            MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST),
            &raw mut monitor,
        ) != 0;
        (
            GetDpiForWindow(hwnd),
            IsZoomed(hwnd) != 0,
            GetWindowLongPtrW(hwnd, GWL_STYLE),
            on_monitor,
        )
    };
    let dpi = if dpi == 0 { 96 } else { dpi };
    let screen = monitor.rcMonitor;
    let full_screen = on_monitor
        && origin.x == screen.left
        && origin.y == screen.top
        && client.right == screen.right - screen.left
        && client.bottom == screen.bottom - screen.top;
    // SAFETY: GetSystemMetricsForDpi reads two numbers of the system's for a dpi and writes nothing.
    let band = unsafe {
        GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    };
    Some(Place {
        origin: (origin.x - window.left, origin.y - window.top),
        size: (client.right, client.bottom),
        dpi,
        fills_screen: zoomed || full_screen,
        resizable: (style as usize) & (WS_THICKFRAME as usize) != 0,
        band,
    })
}

/// Gives the window `hwnd` the region `corners` encloses.
#[expect(
    unsafe_code,
    reason = "GDI makes a region and Windows takes it only through raw handles"
)]
fn set_region(hwnd: isize, corners: &[(i32, i32)]) {
    let points: Vec<POINT> = corners.iter().map(|&(x, y)| POINT { x, y }).collect();
    let Ok(count) = i32::try_from(points.len()) else {
        return;
    };
    // SAFETY: `points` holds `count` points and lives for the length of the call.
    let region = unsafe { CreatePolygonRgn(points.as_ptr(), count, WINDING) };
    if region.is_null() {
        return;
    }
    // SAFETY: `hwnd` is the handle of a live window and `region` a region just made. Once SetWindowRgn takes it,
    // Windows owns it; when it does not, it is still this function's, and is deleted once, here.
    unsafe {
        if SetWindowRgn(hwnd as HWND, region, TRUE) == 0 {
            DeleteObject(region);
        }
    }
}

/// The edge under the pointer that `lparam` of a `WM_NCHITTEST` gives, in screen coordinates.
#[expect(
    unsafe_code,
    reason = "Windows turns screen coordinates into a window's only through a call that writes to a pointer"
)]
fn edge_at(hwnd: isize, frame: &dyn OwnFrame, lparam: LPARAM) -> Option<Edge> {
    let place = place(hwnd)?;
    // The coordinates are two signed 16-bit numbers, x low; a screen to the left of or above the main one is negative.
    let mut at = POINT {
        x: i32::from(((lparam & 0xFFFF) as u16).cast_signed()),
        y: i32::from((((lparam >> 16) & 0xFFFF) as u16).cast_signed()),
    };
    // SAFETY: `hwnd` is the handle of a live window and `at` a live POINT the call writes, for the length of the call.
    if unsafe { ScreenToClient(hwnd as HWND, &raw mut at) } == 0 {
        return None;
    }
    frame.edge(&place, (at.x, at.y))
}

/// What Windows calls a press on `edge`.
fn hit(edge: Edge) -> LRESULT {
    let code = match edge {
        Edge::Left => HTLEFT,
        Edge::Right => HTRIGHT,
        Edge::Top => HTTOP,
        Edge::Bottom => HTBOTTOM,
        Edge::TopLeft => HTTOPLEFT,
        Edge::TopRight => HTTOPRIGHT,
        Edge::BottomLeft => HTBOTTOMLEFT,
        Edge::BottomRight => HTBOTTOMRIGHT,
    };
    LRESULT::try_from(code).expect("a hit-test code is a small number")
}

/// Saseon's procedure, in front of GPUI's: answers where the edges are, gives the region again once the window has
/// moved or resized, and forgets the window once it is gone. Every message but a hit test on a band goes on to GPUI's.
#[expect(
    unsafe_code,
    reason = "Windows calls a window procedure as an unsafe extern function, and hands a message on only through one"
)]
unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let key = hwnd as isize;
    // Nothing is borrowed while a message goes on: GPUI's procedure may call back into this one. A message that comes
    // as the thread ends, once its windows are forgotten, goes to Windows' own procedure.
    let found = OWNED.try_with(|owned| {
        owned
            .borrow()
            .get(&key)
            .map(|window| (window.previous, window.frame.clone()))
    });
    let Some((previous, frame)) = found.ok().flatten() else {
        // SAFETY: Windows calls a procedure only with the arguments of a message for a live window.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    // SAFETY: `previous` is what GetWindowLongPtrW gave for GWLP_WNDPROC, a window procedure's address, not zero.
    let previous = unsafe { std::mem::transmute::<isize, WNDPROC>(previous) };
    // SAFETY: the window's previous procedure is handed the message Windows gave this one, as it would have been.
    let pass = || unsafe { CallWindowProcW(previous, hwnd, message, wparam, lparam) };
    match message {
        WM_NCHITTEST => edge_at(key, &*frame, lparam).map_or_else(pass, hit),
        WM_WINDOWPOSCHANGED => {
            // GPUI hears of the new size first, then the region follows it.
            let answer = pass();
            reshape(key);
            answer
        }
        WM_NCDESTROY => {
            let answer = pass();
            let _ = OWNED.try_with(|owned| owned.borrow_mut().remove(&key));
            answer
        }
        _ => pass(),
    }
}
