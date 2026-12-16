//! A menu the system draws, popped up over a window: `AppKit`'s on macOS, Win32's on Windows. It can reach past the
//! window's edge, which a menu drawn in the window cannot.

/// A row of a menu the system draws.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Entry {
    /// A line between groups.
    Separator,
    /// A command, counted among the commands of every level in order, depth first: the count is what
    /// [`pop_up`] gives back when it is chosen.
    Item {
        /// Its words.
        label: String,
        /// Whether it can be chosen.
        enabled: bool,
        /// Whether a check stands beside it.
        checked: bool,
        /// A picture beside it, SVG or any format the system reads, tinted as the words are (macOS only).
        image: Option<Vec<u8>>,
    },
    /// A row that opens another menu.
    Submenu {
        /// Its words.
        label: String,
        /// Whether it opens.
        enabled: bool,
        /// The rows of the menu it opens.
        entries: Vec<Entry>,
    },
}

impl Entry {
    /// A command.
    #[must_use]
    pub fn item(
        label: impl Into<String>,
        enabled: bool,
        checked: bool,
        image: Option<Vec<u8>>,
    ) -> Self {
        Self::Item {
            label: label.into(),
            enabled,
            checked,
            image,
        }
    }

    /// A row that opens `entries`.
    #[must_use]
    pub fn submenu(label: impl Into<String>, enabled: bool, entries: Vec<Self>) -> Self {
        Self::Submenu {
            label: label.into(),
            enabled,
            entries,
        }
    }
}

/// Pops `entries` up at `at`, in points from the top left of the `AppKit` view whose address is `view` (the one
/// `raw-window-handle` gives for a GPUI window), and waits until it closes. Gives back the count of the command chosen
/// (see [`Entry::Item`]), or nothing. A view not among the app's windows' shows nothing.
#[cfg(target_os = "macos")]
#[must_use]
pub fn pop_up(view: usize, entries: &[Entry], at: (f64, f64)) -> Option<usize> {
    mac::pop_up(view, entries, at)
}

/// Pops `entries` up at `at`, in pixels from the top left of the client area of the window `hwnd`, and waits until it
/// closes. Gives back the count of the command chosen (see [`Entry::Item`]), or nothing.
#[cfg(windows)]
#[must_use]
pub fn pop_up(hwnd: isize, entries: &[Entry], at: (i32, i32)) -> Option<usize> {
    win::pop_up(hwnd, entries, at)
}

#[cfg(target_os = "macos")]
mod mac {
    #![expect(
        unsafe_code,
        reason = "AppKit's target and action, and an Objective-C class to receive the choice, are set only through unsafe methods"
    )]

    use std::cell::Cell;

    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject};
    use objc2::{AllocAnyThread as _, DefinedClass, MainThreadMarker, define_class, msg_send, sel};
    use objc2_app_kit::{NSApplication, NSImage, NSMenu, NSMenuItem, NSView};
    use objc2_foundation::{NSData, NSPoint, NSSize, NSString};

    use super::Entry;

    /// The side a picture is drawn at beside the words: `AppKit` draws it at its own size otherwise.
    const IMAGE_SIDE: f64 = 16.;

    /// What the target keeps: the tag of the command chosen, or -1.
    struct Chosen {
        tag: Cell<isize>,
    }

    define_class!(
        // SAFETY: `NSObject` has no subclassing rules, and the class adds one method of the signature its selector
        // says, which `AppKit` calls with the menu item that was chosen.
        #[unsafe(super(NSObject))]
        #[name = "SaseonMenuTarget"]
        #[ivars = Chosen]
        struct Target;

        impl Target {
            #[unsafe(method(choose:))]
            fn choose(&self, item: &NSMenuItem) {
                self.ivars().tag.set(item.tag());
            }
        }
    );

    impl Target {
        fn new() -> Retained<Self> {
            let this = Self::alloc().set_ivars(Chosen { tag: Cell::new(-1) });
            // SAFETY: `init` is `NSObject`'s initialiser, called once on the object just allocated.
            unsafe { msg_send![super(this), init] }
        }
    }

    pub(super) fn pop_up(view: usize, entries: &[Entry], at: (f64, f64)) -> Option<usize> {
        let main_thread = MainThreadMarker::new()?;
        // The view is found among the app's windows by its address, which needs no `unsafe` and keeps a view that is
        // gone from being read.
        let view: Retained<NSView> = NSApplication::sharedApplication(main_thread)
            .windows()
            .iter()
            .find_map(|window| {
                let content = window.contentView()?;
                std::iter::once(content.clone())
                    .chain(content.subviews().iter())
                    .find(|candidate| std::ptr::from_ref::<NSView>(candidate) as usize == view)
            })?;
        let target = Target::new();
        let mut count = 0;
        let menu = build(entries, &target, main_thread, &mut count);
        // AppKit counts up from the bottom of an unflipped view.
        let height = view.bounds().size.height;
        let y = if view.isFlipped() {
            at.1
        } else {
            height - at.1
        };
        menu.popUpMenuPositioningItem_atLocation_inView(None, NSPoint::new(at.0, y), Some(&view));
        usize::try_from(target.ivars().tag.get()).ok()
    }

    fn build(
        entries: &[Entry],
        target: &Target,
        main_thread: MainThreadMarker,
        count: &mut usize,
    ) -> Retained<NSMenu> {
        let menu = NSMenu::new(main_thread);
        menu.setAutoenablesItems(false);
        for entry in entries {
            match entry {
                Entry::Separator => menu.addItem(&NSMenuItem::separatorItem(main_thread)),
                Entry::Item {
                    label,
                    enabled,
                    checked,
                    image,
                } => {
                    let item = NSMenuItem::new(main_thread);
                    item.setTitle(&NSString::from_str(label));
                    item.setEnabled(*enabled);
                    if *checked {
                        item.setState(1);
                    }
                    if let Some(image) = image.as_deref().and_then(|bytes| {
                        NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))
                    }) {
                        image.setSize(NSSize::new(IMAGE_SIDE, IMAGE_SIDE));
                        image.setTemplate(true);
                        item.setImage(Some(&image));
                    }
                    if *enabled {
                        item.setTag(isize::try_from(*count).unwrap_or(isize::MAX));
                        let receiver: &AnyObject = target;
                        // SAFETY: the target answers `choose:`, and it outlives the menu: `pop_up` holds it until the
                        // menu has closed.
                        unsafe {
                            item.setTarget(Some(receiver));
                            item.setAction(Some(sel!(choose:)));
                        }
                    }
                    *count += 1;
                    menu.addItem(&item);
                }
                Entry::Submenu {
                    label,
                    enabled,
                    entries,
                } => {
                    let item = NSMenuItem::new(main_thread);
                    item.setTitle(&NSString::from_str(label));
                    item.setEnabled(*enabled);
                    item.setSubmenu(Some(&build(entries, target, main_thread, count)));
                    menu.addItem(&item);
                }
            }
        }
        menu
    }
}

#[cfg(windows)]
mod win {
    #![expect(
        unsafe_code,
        reason = "Win32's menus are made, shown and destroyed only through unsafe functions"
    )]

    use windows_sys::Win32::Foundation::{HWND, POINT};
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP,
        MF_SEPARATOR, MF_STRING, SetForegroundWindow, TPM_LEFTALIGN, TPM_RETURNCMD,
        TPM_RIGHTBUTTON, TPM_TOPALIGN, TrackPopupMenuEx,
    };

    use super::Entry;

    /// A menu Win32 made, destroyed with what it holds when dropped.
    struct Menu(HMENU);

    impl Drop for Menu {
        fn drop(&mut self) {
            // SAFETY: the menu was made by `CreatePopupMenu` and is destroyed once; a submenu appended to it is
            // destroyed with it and was handed over (`into_raw`), so it is not destroyed again.
            unsafe {
                DestroyMenu(self.0);
            }
        }
    }

    impl Menu {
        fn into_raw(self) -> HMENU {
            let menu = self.0;
            std::mem::forget(self);
            menu
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn build(entries: &[Entry], count: &mut usize) -> Option<Menu> {
        // SAFETY: `CreatePopupMenu` takes nothing and gives a new menu or null.
        let menu = unsafe { CreatePopupMenu() };
        if menu.is_null() {
            return None;
        }
        let menu = Menu(menu);
        for entry in entries {
            match entry {
                Entry::Separator => {
                    // SAFETY: a separator takes no words.
                    unsafe {
                        AppendMenuW(menu.0, MF_SEPARATOR, 0, std::ptr::null());
                    }
                }
                Entry::Item {
                    label,
                    enabled,
                    checked,
                    ..
                } => {
                    *count += 1;
                    let mut flags = MF_STRING;
                    if !enabled {
                        flags |= MF_GRAYED;
                    }
                    if *checked {
                        flags |= MF_CHECKED;
                    }
                    let words = wide(label);
                    // SAFETY: the words end in a nul and live through the call, which copies them. The id is the
                    // command's count from one, as 0 is what `TrackPopupMenuEx` gives when nothing is chosen.
                    unsafe {
                        AppendMenuW(menu.0, flags, *count, words.as_ptr());
                    }
                }
                Entry::Submenu {
                    label,
                    enabled,
                    entries,
                } => {
                    let Some(submenu) = build(entries, count) else {
                        continue;
                    };
                    let mut flags = MF_POPUP | MF_STRING;
                    if !enabled {
                        flags |= MF_GRAYED;
                    }
                    let words = wide(label);
                    // SAFETY: the words end in a nul and live through the call; the submenu goes to the menu, which
                    // destroys it with itself.
                    unsafe {
                        AppendMenuW(menu.0, flags, submenu.into_raw() as usize, words.as_ptr());
                    }
                }
            }
        }
        Some(menu)
    }

    pub(super) fn pop_up(hwnd: isize, entries: &[Entry], at: (i32, i32)) -> Option<usize> {
        let window = hwnd as HWND;
        let mut count = 0;
        let menu = build(entries, &mut count)?;
        let mut point = POINT { x: at.0, y: at.1 };
        // SAFETY: the window is GPUI's, alive while it pops a menu up; the point is a local.
        unsafe {
            ClientToScreen(window, &raw mut point);
            // Win32 asks for the window to be forward, or the menu stays open when a press lands outside it.
            SetForegroundWindow(window);
        }
        // SAFETY: the menu and the window are alive; with `TPM_RETURNCMD` the call gives the id chosen, or 0, and
        // sends the window no command.
        let chosen = unsafe {
            TrackPopupMenuEx(
                menu.0,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
                point.x,
                point.y,
                window,
                std::ptr::null(),
            )
        };
        usize::try_from(chosen).ok()?.checked_sub(1)
    }
}
