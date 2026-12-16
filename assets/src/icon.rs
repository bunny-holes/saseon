//! The glyphs of the line language: [`IconName`], each by its name, and [`IconNamed`], what names a glyph, as GPUI Kit
//! has it, so a part takes an app's own icons as it takes saseon's.

use gpui::SharedString;

/// What names an SVG an asset source holds: GPUI Kit's trait. [`IconName`] is one; an app's own enum of its icons is
/// another, its paths given by its own asset source ([`Assets::with`](crate::Assets::with)).
///
/// ```
/// use saseon_assets::IconNamed;
///
/// #[derive(Clone, Copy)]
/// enum MyIcon {
///     Logo,
/// }
///
/// impl IconNamed for MyIcon {
///     fn path(self) -> gpui::SharedString {
///         match self {
///             Self::Logo => "my/logo.svg".into(),
///         }
///     }
/// }
/// ```
pub trait IconNamed {
    /// The path of the icon's SVG in the app's asset source.
    fn path(self) -> SharedString;
}

impl IconNamed for SharedString {
    fn path(self) -> SharedString {
        self
    }
}

impl IconNamed for &'static str {
    fn path(self) -> SharedString {
        self.into()
    }
}

/// A glyph of the line language: a 24-unit square of 1.25-unit square-capped strokes.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IconName {
    /// A Mac.
    Mac,
    /// A Windows PC.
    Windows,
    /// An arrow pointing up.
    ArrowUp,
    /// Boxes laid out on a grid.
    Layout,
    /// A link between two things.
    Link,
    /// The pointer.
    Cursor,
    /// A pulse line: something is alive.
    Pulse,
    /// A network port.
    Port,
    /// A padlock.
    Lock,
    /// Switched off.
    Off,
    /// The power symbol.
    Power,
    /// Settings.
    Settings,
    /// A log of lines.
    Log,
    /// A bin: remove.
    Trash,
    /// A cross: close.
    Close,
    /// Undo.
    Undo,
    /// A clipboard.
    Clipboard,
    /// A key of a keyboard.
    Keycap,
    /// A warning.
    Warn,
    /// Copy.
    Copy,
    /// Information.
    Info,
    /// A crosshair.
    Crosshair,
    /// Minimize a window.
    Minimize,
    /// Maximize a window.
    Maximize,
    /// Restore a window.
    Restore,
    /// A magnifier: search.
    Search,
    /// A star, hollow: not starred.
    Star,
    /// A star, filled: starred.
    StarFilled,
    /// A folder.
    Folder,
    /// Play.
    Play,
    /// Pause.
    Pause,
    /// A small picture in a larger one: picture in picture.
    Pip,
    /// Fill the screen.
    Fullscreen,
    /// Leave the full screen.
    ExitFullscreen,
    /// A speaker with its sound.
    Volume,
    /// A speaker, silenced.
    Mute,
    /// A gauge: how fast.
    Speed,
    /// A grid of small tiles.
    Grid,
    /// Rows of a list.
    List,
    /// One large tile.
    Large,
    /// Lines in order: sort.
    Sort,
    /// Fetch again.
    Refresh,
    /// An arrow into a tray: receive and keep.
    Download,
    /// A check mark: done, or chosen.
    Check,
    /// An eye: seen.
    Eye,
    /// An asterisk: every one.
    Asterisk,
    /// Two waves: alike.
    Similar,
    /// A spark: suggested.
    Spark,
    /// A heart: liked.
    Heart,
    /// Two arrows forward: skip ahead.
    Forward,
    /// Two arrows back: skip back.
    Rewind,
}

impl IconName {
    /// Every icon, in the order they are declared.
    pub const ALL: [IconName; 51] = [
        IconName::Mac,
        IconName::Windows,
        IconName::ArrowUp,
        IconName::Layout,
        IconName::Link,
        IconName::Cursor,
        IconName::Pulse,
        IconName::Port,
        IconName::Lock,
        IconName::Off,
        IconName::Power,
        IconName::Settings,
        IconName::Log,
        IconName::Trash,
        IconName::Close,
        IconName::Undo,
        IconName::Clipboard,
        IconName::Keycap,
        IconName::Warn,
        IconName::Copy,
        IconName::Info,
        IconName::Crosshair,
        IconName::Minimize,
        IconName::Maximize,
        IconName::Restore,
        IconName::Search,
        IconName::Star,
        IconName::StarFilled,
        IconName::Folder,
        IconName::Play,
        IconName::Pause,
        IconName::Pip,
        IconName::Fullscreen,
        IconName::ExitFullscreen,
        IconName::Volume,
        IconName::Mute,
        IconName::Speed,
        IconName::Grid,
        IconName::List,
        IconName::Large,
        IconName::Sort,
        IconName::Refresh,
        IconName::Download,
        IconName::Check,
        IconName::Eye,
        IconName::Asterisk,
        IconName::Similar,
        IconName::Spark,
        IconName::Heart,
        IconName::Forward,
        IconName::Rewind,
    ];

    /// The path a `svg()` element asks the asset source for: `icons/{name}.svg`.
    pub fn path(self) -> &'static str {
        match self {
            IconName::Mac => "icons/mac.svg",
            IconName::Windows => "icons/windows.svg",
            IconName::ArrowUp => "icons/arrow-up.svg",
            IconName::Layout => "icons/layout.svg",
            IconName::Link => "icons/link.svg",
            IconName::Cursor => "icons/cursor.svg",
            IconName::Pulse => "icons/pulse.svg",
            IconName::Port => "icons/port.svg",
            IconName::Lock => "icons/lock.svg",
            IconName::Off => "icons/off.svg",
            IconName::Power => "icons/power.svg",
            IconName::Settings => "icons/settings.svg",
            IconName::Log => "icons/log.svg",
            IconName::Trash => "icons/trash.svg",
            IconName::Close => "icons/close.svg",
            IconName::Undo => "icons/undo.svg",
            IconName::Clipboard => "icons/clipboard.svg",
            IconName::Keycap => "icons/keycap.svg",
            IconName::Warn => "icons/warn.svg",
            IconName::Copy => "icons/copy.svg",
            IconName::Info => "icons/info.svg",
            IconName::Crosshair => "icons/crosshair.svg",
            IconName::Minimize => "icons/minimize.svg",
            IconName::Maximize => "icons/maximize.svg",
            IconName::Restore => "icons/restore.svg",
            IconName::Search => "icons/search.svg",
            IconName::Star => "icons/star.svg",
            IconName::StarFilled => "icons/star-filled.svg",
            IconName::Folder => "icons/folder.svg",
            IconName::Play => "icons/play.svg",
            IconName::Pause => "icons/pause.svg",
            IconName::Pip => "icons/pip.svg",
            IconName::Fullscreen => "icons/fullscreen.svg",
            IconName::ExitFullscreen => "icons/exit-fullscreen.svg",
            IconName::Volume => "icons/volume.svg",
            IconName::Mute => "icons/mute.svg",
            IconName::Speed => "icons/speed.svg",
            IconName::Grid => "icons/grid.svg",
            IconName::List => "icons/list.svg",
            IconName::Large => "icons/large.svg",
            IconName::Sort => "icons/sort.svg",
            IconName::Refresh => "icons/refresh.svg",
            IconName::Download => "icons/download.svg",
            IconName::Check => "icons/check.svg",
            IconName::Eye => "icons/eye.svg",
            IconName::Asterisk => "icons/asterisk.svg",
            IconName::Similar => "icons/similar.svg",
            IconName::Spark => "icons/spark.svg",
            IconName::Heart => "icons/heart.svg",
            IconName::Forward => "icons/forward.svg",
            IconName::Rewind => "icons/rewind.svg",
        }
    }

    /// The SVG the icon draws.
    pub fn bytes(self) -> &'static [u8] {
        match self {
            IconName::Mac => include_bytes!("../icons/mac.svg"),
            IconName::Windows => include_bytes!("../icons/windows.svg"),
            IconName::ArrowUp => include_bytes!("../icons/arrow-up.svg"),
            IconName::Layout => include_bytes!("../icons/layout.svg"),
            IconName::Link => include_bytes!("../icons/link.svg"),
            IconName::Cursor => include_bytes!("../icons/cursor.svg"),
            IconName::Pulse => include_bytes!("../icons/pulse.svg"),
            IconName::Port => include_bytes!("../icons/port.svg"),
            IconName::Lock => include_bytes!("../icons/lock.svg"),
            IconName::Off => include_bytes!("../icons/off.svg"),
            IconName::Power => include_bytes!("../icons/power.svg"),
            IconName::Settings => include_bytes!("../icons/settings.svg"),
            IconName::Log => include_bytes!("../icons/log.svg"),
            IconName::Trash => include_bytes!("../icons/trash.svg"),
            IconName::Close => include_bytes!("../icons/close.svg"),
            IconName::Undo => include_bytes!("../icons/undo.svg"),
            IconName::Clipboard => include_bytes!("../icons/clipboard.svg"),
            IconName::Keycap => include_bytes!("../icons/keycap.svg"),
            IconName::Warn => include_bytes!("../icons/warn.svg"),
            IconName::Copy => include_bytes!("../icons/copy.svg"),
            IconName::Info => include_bytes!("../icons/info.svg"),
            IconName::Crosshair => include_bytes!("../icons/crosshair.svg"),
            IconName::Minimize => include_bytes!("../icons/minimize.svg"),
            IconName::Maximize => include_bytes!("../icons/maximize.svg"),
            IconName::Restore => include_bytes!("../icons/restore.svg"),
            IconName::Search => include_bytes!("../icons/search.svg"),
            IconName::Star => include_bytes!("../icons/star.svg"),
            IconName::StarFilled => include_bytes!("../icons/star-filled.svg"),
            IconName::Folder => include_bytes!("../icons/folder.svg"),
            IconName::Play => include_bytes!("../icons/play.svg"),
            IconName::Pause => include_bytes!("../icons/pause.svg"),
            IconName::Pip => include_bytes!("../icons/pip.svg"),
            IconName::Fullscreen => include_bytes!("../icons/fullscreen.svg"),
            IconName::ExitFullscreen => include_bytes!("../icons/exit-fullscreen.svg"),
            IconName::Volume => include_bytes!("../icons/volume.svg"),
            IconName::Mute => include_bytes!("../icons/mute.svg"),
            IconName::Speed => include_bytes!("../icons/speed.svg"),
            IconName::Grid => include_bytes!("../icons/grid.svg"),
            IconName::List => include_bytes!("../icons/list.svg"),
            IconName::Large => include_bytes!("../icons/large.svg"),
            IconName::Sort => include_bytes!("../icons/sort.svg"),
            IconName::Refresh => include_bytes!("../icons/refresh.svg"),
            IconName::Download => include_bytes!("../icons/download.svg"),
            IconName::Check => include_bytes!("../icons/check.svg"),
            IconName::Eye => include_bytes!("../icons/eye.svg"),
            IconName::Asterisk => include_bytes!("../icons/asterisk.svg"),
            IconName::Similar => include_bytes!("../icons/similar.svg"),
            IconName::Spark => include_bytes!("../icons/spark.svg"),
            IconName::Heart => include_bytes!("../icons/heart.svg"),
            IconName::Forward => include_bytes!("../icons/forward.svg"),
            IconName::Rewind => include_bytes!("../icons/rewind.svg"),
        }
    }
}

impl IconNamed for IconName {
    fn path(self) -> SharedString {
        SharedString::new_static(IconName::path(self))
    }
}
