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

/// Nothing, once for each name it is given: what counts them.
macro_rules! unit {
    ($name:tt) => {
        ()
    };
}

/// Declares [`IconName`]: the enum as written below, saseon's glyphs and GPUI Kit's names for them, and after them
/// Lucide's glyphs from [`lucide!`], with the tables that tell the two apart.
macro_rules! icon_name {
    (
        $(#[$meta:meta])*
        pub enum IconName {
            $($(#[$doc:meta])* $drawn:ident,)*
        }
        lucide {
            $($lucide:ident => $file:literal,)*
        }
    ) => {
        $(#[$meta])*
        pub enum IconName {
            $($(#[$doc])* $drawn,)*
            $(
                #[doc = concat!(
                    "Lucide's `", $file, "` in the line's stroke, a glyph saseon has not drawn: ",
                    "[`AllAssets`](crate::AllAssets) and [`icon_assets!`](crate::icon_assets) hold it."
                )]
                $lucide,
            )*
        }

        impl IconName {
            /// Every name, in the order declared: saseon's, then Lucide's.
            const NAMES: [IconName; [$(unit!($drawn)),*].len() + [$(unit!($file)),*].len()] =
                [$(IconName::$drawn,)* $(IconName::$lucide,)*];

            /// Lucide's glyphs, in the files' order.
            pub(crate) const LUCIDE: [IconName; [$(unit!($file)),*].len()] = [$(IconName::$lucide),*];

            /// The path of a Lucide glyph; empty for saseon's own.
            const fn lucide_path(self) -> &'static str {
                match self {
                    $(IconName::$lucide => concat!("icons/", $file, ".svg"),)*
                    _ => "",
                }
            }

            /// The SVG of a Lucide glyph; empty for saseon's own.
            const fn lucide_bytes(self) -> &'static [u8] {
                match self {
                    $(IconName::$lucide => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/lucide/", $file, ".svg")),)*
                    _ => &[],
                }
            }
        }
    };
}

#[macro_use]
mod lucide;

lucide! {
/// A glyph by its name: GPUI Kit's catalog, every one of its names. saseon draws its own glyphs in the line language,
/// a 24-unit square of 1.25-unit square-capped strokes ([`IconName::DRAWN`]), GPUI Kit's names for them among them;
/// the rest of Kit's catalog, Lucide's glyphs, keep Lucide's lines in the line's stroke.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IconName {
    /// A Mac.
    Mac,
    /// A Windows PC.
    Windows,
    /// An arrow pointing up.
    ArrowUp,
    /// An arrow pointing down.
    ArrowDown,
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
    /// A microphone: speak.
    Mic,
    /// A square: stop.
    Square,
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
    /// An eye struck through: hidden.
    EyeOff,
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
    /// A chevron pointing down: opens below.
    ChevronDown,
    /// A chevron pointing up: closes, or more.
    ChevronUp,
    /// Two chevrons, up and down: opens both ways.
    ChevronsUpDown,
    /// A chevron pointing left: back, or the one before.
    ChevronLeft,
    /// A chevron pointing right: on, or the one after.
    ChevronRight,
    /// A plus: add, or one more.
    Plus,
    /// A minus: take away, or one fewer.
    Minus,
    /// Three quarters of a ring: busy.
    Loader,
    /// A page of days: a date.
    Calendar,
    /// A clock: a time.
    Clock,
    /// A head and shoulders: a person.
    User,
    /// A tray: nothing in it yet.
    Inbox,
    /// Three dots: more.
    Ellipsis,
    /// Three lines: a menu, or a side bar.
    Menu,
    /// A frame with a bar at its left: the side bar.
    PanelLeft,
    /// Two rows of dots: what a hand takes to drag.
    Grip,
    /// An arrow out of a box: opens outside the app.
    ExternalLink,
    /// A large A and a small one: the size of text.
    ALargeSmall,
    /// An arrow pointing left: back.
    ArrowLeft,
    /// An arrow pointing right: on.
    ArrowRight,
    /// A ring struck through: not allowed.
    Ban,
    /// An empty battery.
    Battery,
    /// A battery with a bolt in it: charging.
    BatteryCharging,
    /// A full battery.
    BatteryFull,
    /// A battery with little left.
    BatteryLow,
    /// A battery half full.
    BatteryMedium,
    /// A battery with a mark in it: something is wrong with it.
    BatteryWarning,
    /// A bell: a notice.
    Bell,
    /// An open book: to read.
    BookOpen,
    /// A machine's head: an assistant.
    Bot,
    /// A building: an organisation.
    Building2,
    /// A capital and a small letter: the case counts.
    CaseSensitive,
    /// A pie with a slice out: shares of a whole.
    ChartPie,
    /// A ring with a mark in it: look.
    CircleAlert,
    /// A ring with a check in it: done, or well.
    CircleCheck,
    /// A person in a ring: an account.
    CircleUser,
    /// A ring with a cross in it: failed, or clear.
    CircleX,
    /// A chip with its pins: a processor.
    Cpu,
    /// A key pointing left with a cross in it: delete back.
    Delete,
    /// Three dots, one over another: more.
    EllipsisVertical,
    /// A page with its corner folded: a file.
    File,
    /// A page of lines: a document.
    FileText,
    /// An open folder.
    FolderOpen,
    /// Four lines crossing: a frame.
    Frame,
    /// A card with others behind it: a stack.
    GalleryVerticalEnd,
    /// GPUI Kit's name for a code host's mark: saseon draws no brand, so it is a branching line.
    Github,
    /// A globe: the world, or a language.
    Globe,
    /// A drive: storage.
    HardDrive,
    /// A heart struck through: no longer liked.
    HeartOff,
    /// Four panes of two sizes: a dashboard.
    LayoutDashboard,
    /// A folded map.
    Map,
    /// A stick of memory: its chips and its pins.
    MemoryStick,
    /// A crescent moon: the dark look.
    Moon,
    /// Three boxes joined: a network.
    Network,
    /// A painter's palette: colour.
    Palette,
    /// A frame with a bar at its foot: the bottom panel.
    PanelBottom,
    /// The bottom panel, with a chevron to open it.
    PanelBottomOpen,
    /// The side bar, with a chevron to close it.
    PanelLeftClose,
    /// The side bar, with a chevron to open it.
    PanelLeftOpen,
    /// A frame with a bar at its right: the right panel.
    PanelRight,
    /// The right panel, with a chevron to close it.
    PanelRightClose,
    /// The right panel, with a chevron to open it.
    PanelRightOpen,
    /// An arrow turning back to the right: do again.
    Redo,
    /// Two boxes and the arrows between them: replace.
    Replace,
    /// Two strokes in a corner: what a hand takes to resize.
    ResizeCorner,
    /// An arrow up and bars growing: from the least.
    SortAscending,
    /// An arrow down and bars shrinking: from the most.
    SortDescending,
    /// A prompt in a box: a terminal.
    SquareTerminal,
    /// A star struck through: no longer starred.
    StarOff,
    /// A sun: the light look.
    Sun,
    /// A thumb down: not liked.
    ThumbsDown,
    /// A thumb up: liked.
    ThumbsUp,
    /// Two letters over a bracket: the whole word.
    WholeWord,
    /// GPUI Kit's name for the minus. It draws [`IconName::Minus`].
    Dash,
    /// GPUI Kit's name for the folder. It draws [`IconName::Folder`].
    FolderClosed,
    /// GPUI Kit's name for the crosshair: to inspect. It draws [`IconName::Crosshair`].
    Inspector,
    /// GPUI Kit's name for the loader. It draws [`IconName::Loader`].
    LoaderCircle,
    /// GPUI Kit's name for the refresh. It draws [`IconName::Refresh`].
    RefreshCw,
    /// GPUI Kit's name for the refresh: turn clockwise. It draws [`IconName::Refresh`].
    RotateCw,
    /// GPUI Kit's name for the redo. It draws [`IconName::Redo`].
    Redo2,
    /// GPUI Kit's name for the settings. It draws [`IconName::Settings`].
    Settings2,
    /// GPUI Kit's name for the filled star. It draws [`IconName::StarFilled`].
    StarFill,
    /// GPUI Kit's name for the warning. It draws [`IconName::Warn`].
    TriangleAlert,
    /// GPUI Kit's name for the undo. It draws [`IconName::Undo`].
    Undo2,
    /// GPUI Kit's name for the close: the window's. It draws [`IconName::Close`].
    WindowClose,
    /// GPUI Kit's name for the maximize: the window's. It draws [`IconName::Maximize`].
    WindowMaximize,
    /// GPUI Kit's name for the minimize: the window's. It draws [`IconName::Minimize`].
    WindowMinimize,
    /// GPUI Kit's name for the restore: the window's. It draws [`IconName::Restore`].
    WindowRestore,
    /// A line climbing to the right: going up.
    TrendingUp,
    /// A line falling to the right: going down.
    TrendingDown,
    /// A disk cut at a corner: keep what was made.
    Save,
    /// A frame with a hill and a sun: a picture.
    Image,
    /// An at sign: someone named.
    AtSign,
    /// GPUI Kit's name for the spark. It draws [`IconName::Spark`].
    Sparkles,
}
}

impl IconName {
    /// Every name, as GPUI Kit's `IconName::ALL` has it: saseon's glyphs, GPUI Kit's names for them, then Lucide's.
    pub const ALL: &'static [IconName] = &IconName::NAMES;

    /// Every glyph saseon draws, in the order they are declared: GPUI Kit's names for a glyph saseon already draws
    /// are not among them, nor Lucide's glyphs.
    pub const DRAWN: [IconName; 133] = [
        IconName::Mac,
        IconName::Windows,
        IconName::ArrowUp,
        IconName::ArrowDown,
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
        IconName::Mic,
        IconName::Square,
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
        IconName::EyeOff,
        IconName::Asterisk,
        IconName::Similar,
        IconName::Spark,
        IconName::Heart,
        IconName::Forward,
        IconName::Rewind,
        IconName::ChevronDown,
        IconName::ChevronUp,
        IconName::ChevronsUpDown,
        IconName::ChevronLeft,
        IconName::ChevronRight,
        IconName::Plus,
        IconName::Minus,
        IconName::Loader,
        IconName::Calendar,
        IconName::Clock,
        IconName::User,
        IconName::Inbox,
        IconName::Ellipsis,
        IconName::Menu,
        IconName::PanelLeft,
        IconName::Grip,
        IconName::ExternalLink,
        IconName::ALargeSmall,
        IconName::ArrowLeft,
        IconName::ArrowRight,
        IconName::Ban,
        IconName::Battery,
        IconName::BatteryCharging,
        IconName::BatteryFull,
        IconName::BatteryLow,
        IconName::BatteryMedium,
        IconName::BatteryWarning,
        IconName::Bell,
        IconName::BookOpen,
        IconName::Bot,
        IconName::Building2,
        IconName::CaseSensitive,
        IconName::ChartPie,
        IconName::CircleAlert,
        IconName::CircleCheck,
        IconName::CircleUser,
        IconName::CircleX,
        IconName::Cpu,
        IconName::Delete,
        IconName::EllipsisVertical,
        IconName::File,
        IconName::FileText,
        IconName::FolderOpen,
        IconName::Frame,
        IconName::GalleryVerticalEnd,
        IconName::Github,
        IconName::Globe,
        IconName::HardDrive,
        IconName::HeartOff,
        IconName::LayoutDashboard,
        IconName::Map,
        IconName::MemoryStick,
        IconName::Moon,
        IconName::Network,
        IconName::Palette,
        IconName::PanelBottom,
        IconName::PanelBottomOpen,
        IconName::PanelLeftClose,
        IconName::PanelLeftOpen,
        IconName::PanelRight,
        IconName::PanelRightClose,
        IconName::PanelRightOpen,
        IconName::Redo,
        IconName::Replace,
        IconName::ResizeCorner,
        IconName::SortAscending,
        IconName::SortDescending,
        IconName::SquareTerminal,
        IconName::StarOff,
        IconName::Sun,
        IconName::ThumbsDown,
        IconName::ThumbsUp,
        IconName::WholeWord,
        IconName::TrendingUp,
        IconName::TrendingDown,
        IconName::Save,
        IconName::Image,
        IconName::AtSign,
    ];

    /// The path a `svg()` element asks the asset source for: `icons/{name}.svg`.
    pub const fn path(self) -> &'static str {
        match self {
            IconName::Mac => "icons/mac.svg",
            IconName::Windows => "icons/windows.svg",
            IconName::ArrowUp => "icons/arrow-up.svg",
            IconName::ArrowDown => "icons/arrow-down.svg",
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
            IconName::Mic => "icons/mic.svg",
            IconName::Square => "icons/square.svg",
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
            IconName::EyeOff => "icons/eye-off.svg",
            IconName::Asterisk => "icons/asterisk.svg",
            IconName::Similar => "icons/similar.svg",
            IconName::Spark => "icons/spark.svg",
            IconName::Heart => "icons/heart.svg",
            IconName::Forward => "icons/forward.svg",
            IconName::Rewind => "icons/rewind.svg",
            IconName::ChevronDown => "icons/chevron-down.svg",
            IconName::ChevronUp => "icons/chevron-up.svg",
            IconName::ChevronsUpDown => "icons/chevrons-up-down.svg",
            IconName::ChevronLeft => "icons/chevron-left.svg",
            IconName::ChevronRight => "icons/chevron-right.svg",
            IconName::Plus => "icons/plus.svg",
            IconName::Minus => "icons/minus.svg",
            IconName::Loader => "icons/loader.svg",
            IconName::Calendar => "icons/calendar.svg",
            IconName::Clock => "icons/clock.svg",
            IconName::User => "icons/user.svg",
            IconName::Inbox => "icons/inbox.svg",
            IconName::Ellipsis => "icons/ellipsis.svg",
            IconName::Menu => "icons/menu.svg",
            IconName::PanelLeft => "icons/panel-left.svg",
            IconName::Grip => "icons/grip.svg",
            IconName::ExternalLink => "icons/external-link.svg",
            IconName::ALargeSmall => "icons/a-large-small.svg",
            IconName::ArrowLeft => "icons/arrow-left.svg",
            IconName::ArrowRight => "icons/arrow-right.svg",
            IconName::Ban => "icons/ban.svg",
            IconName::Battery => "icons/battery.svg",
            IconName::BatteryCharging => "icons/battery-charging.svg",
            IconName::BatteryFull => "icons/battery-full.svg",
            IconName::BatteryLow => "icons/battery-low.svg",
            IconName::BatteryMedium => "icons/battery-medium.svg",
            IconName::BatteryWarning => "icons/battery-warning.svg",
            IconName::Bell => "icons/bell.svg",
            IconName::BookOpen => "icons/book-open.svg",
            IconName::Bot => "icons/bot.svg",
            IconName::Building2 => "icons/building-2.svg",
            IconName::CaseSensitive => "icons/case-sensitive.svg",
            IconName::ChartPie => "icons/chart-pie.svg",
            IconName::CircleAlert => "icons/circle-alert.svg",
            IconName::CircleCheck => "icons/circle-check.svg",
            IconName::CircleUser => "icons/circle-user.svg",
            IconName::CircleX => "icons/circle-x.svg",
            IconName::Cpu => "icons/cpu.svg",
            IconName::Delete => "icons/delete.svg",
            IconName::EllipsisVertical => "icons/ellipsis-vertical.svg",
            IconName::File => "icons/file.svg",
            IconName::FileText => "icons/file-text.svg",
            IconName::FolderOpen => "icons/folder-open.svg",
            IconName::Frame => "icons/frame.svg",
            IconName::GalleryVerticalEnd => "icons/gallery-vertical-end.svg",
            IconName::Github => "icons/github.svg",
            IconName::Globe => "icons/globe.svg",
            IconName::HardDrive => "icons/hard-drive.svg",
            IconName::HeartOff => "icons/heart-off.svg",
            IconName::LayoutDashboard => "icons/layout-dashboard.svg",
            IconName::Map => "icons/map.svg",
            IconName::MemoryStick => "icons/memory-stick.svg",
            IconName::Moon => "icons/moon.svg",
            IconName::Network => "icons/network.svg",
            IconName::Palette => "icons/palette.svg",
            IconName::PanelBottom => "icons/panel-bottom.svg",
            IconName::PanelBottomOpen => "icons/panel-bottom-open.svg",
            IconName::PanelLeftClose => "icons/panel-left-close.svg",
            IconName::PanelLeftOpen => "icons/panel-left-open.svg",
            IconName::PanelRight => "icons/panel-right.svg",
            IconName::PanelRightClose => "icons/panel-right-close.svg",
            IconName::PanelRightOpen => "icons/panel-right-open.svg",
            IconName::Redo => "icons/redo.svg",
            IconName::Replace => "icons/replace.svg",
            IconName::ResizeCorner => "icons/resize-corner.svg",
            IconName::SortAscending => "icons/sort-ascending.svg",
            IconName::SortDescending => "icons/sort-descending.svg",
            IconName::SquareTerminal => "icons/square-terminal.svg",
            IconName::StarOff => "icons/star-off.svg",
            IconName::Sun => "icons/sun.svg",
            IconName::ThumbsDown => "icons/thumbs-down.svg",
            IconName::ThumbsUp => "icons/thumbs-up.svg",
            IconName::WholeWord => "icons/whole-word.svg",
            IconName::Dash => IconName::Minus.path(),
            IconName::FolderClosed => IconName::Folder.path(),
            IconName::Inspector => IconName::Crosshair.path(),
            IconName::LoaderCircle => IconName::Loader.path(),
            IconName::RefreshCw | IconName::RotateCw => IconName::Refresh.path(),
            IconName::Redo2 => IconName::Redo.path(),
            IconName::Settings2 => IconName::Settings.path(),
            IconName::StarFill => IconName::StarFilled.path(),
            IconName::TriangleAlert => IconName::Warn.path(),
            IconName::Undo2 => IconName::Undo.path(),
            IconName::WindowClose => IconName::Close.path(),
            IconName::WindowMaximize => IconName::Maximize.path(),
            IconName::WindowMinimize => IconName::Minimize.path(),
            IconName::WindowRestore => IconName::Restore.path(),
            IconName::TrendingUp => "icons/trending-up.svg",
            IconName::TrendingDown => "icons/trending-down.svg",
            IconName::Save => "icons/save.svg",
            IconName::Image => "icons/image.svg",
            IconName::AtSign => "icons/at-sign.svg",
            IconName::Sparkles => IconName::Spark.path(),
            _ => self.lucide_path(),
        }
    }

    /// The SVG the icon draws.
    pub const fn bytes(self) -> &'static [u8] {
        match self {
            IconName::Mac => include_bytes!("../icons/mac.svg"),
            IconName::Windows => include_bytes!("../icons/windows.svg"),
            IconName::ArrowUp => include_bytes!("../icons/arrow-up.svg"),
            IconName::ArrowDown => include_bytes!("../icons/arrow-down.svg"),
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
            IconName::Mic => include_bytes!("../icons/mic.svg"),
            IconName::Square => include_bytes!("../icons/square.svg"),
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
            IconName::EyeOff => include_bytes!("../icons/eye-off.svg"),
            IconName::Asterisk => include_bytes!("../icons/asterisk.svg"),
            IconName::Similar => include_bytes!("../icons/similar.svg"),
            IconName::Spark => include_bytes!("../icons/spark.svg"),
            IconName::Heart => include_bytes!("../icons/heart.svg"),
            IconName::Forward => include_bytes!("../icons/forward.svg"),
            IconName::Rewind => include_bytes!("../icons/rewind.svg"),
            IconName::ChevronDown => include_bytes!("../icons/chevron-down.svg"),
            IconName::ChevronUp => include_bytes!("../icons/chevron-up.svg"),
            IconName::ChevronsUpDown => include_bytes!("../icons/chevrons-up-down.svg"),
            IconName::ChevronLeft => include_bytes!("../icons/chevron-left.svg"),
            IconName::ChevronRight => include_bytes!("../icons/chevron-right.svg"),
            IconName::Plus => include_bytes!("../icons/plus.svg"),
            IconName::Minus => include_bytes!("../icons/minus.svg"),
            IconName::Loader => include_bytes!("../icons/loader.svg"),
            IconName::Calendar => include_bytes!("../icons/calendar.svg"),
            IconName::Clock => include_bytes!("../icons/clock.svg"),
            IconName::User => include_bytes!("../icons/user.svg"),
            IconName::Inbox => include_bytes!("../icons/inbox.svg"),
            IconName::Ellipsis => include_bytes!("../icons/ellipsis.svg"),
            IconName::Menu => include_bytes!("../icons/menu.svg"),
            IconName::PanelLeft => include_bytes!("../icons/panel-left.svg"),
            IconName::Grip => include_bytes!("../icons/grip.svg"),
            IconName::ExternalLink => include_bytes!("../icons/external-link.svg"),
            IconName::ALargeSmall => include_bytes!("../icons/a-large-small.svg"),
            IconName::ArrowLeft => include_bytes!("../icons/arrow-left.svg"),
            IconName::ArrowRight => include_bytes!("../icons/arrow-right.svg"),
            IconName::Ban => include_bytes!("../icons/ban.svg"),
            IconName::Battery => include_bytes!("../icons/battery.svg"),
            IconName::BatteryCharging => include_bytes!("../icons/battery-charging.svg"),
            IconName::BatteryFull => include_bytes!("../icons/battery-full.svg"),
            IconName::BatteryLow => include_bytes!("../icons/battery-low.svg"),
            IconName::BatteryMedium => include_bytes!("../icons/battery-medium.svg"),
            IconName::BatteryWarning => include_bytes!("../icons/battery-warning.svg"),
            IconName::Bell => include_bytes!("../icons/bell.svg"),
            IconName::BookOpen => include_bytes!("../icons/book-open.svg"),
            IconName::Bot => include_bytes!("../icons/bot.svg"),
            IconName::Building2 => include_bytes!("../icons/building-2.svg"),
            IconName::CaseSensitive => include_bytes!("../icons/case-sensitive.svg"),
            IconName::ChartPie => include_bytes!("../icons/chart-pie.svg"),
            IconName::CircleAlert => include_bytes!("../icons/circle-alert.svg"),
            IconName::CircleCheck => include_bytes!("../icons/circle-check.svg"),
            IconName::CircleUser => include_bytes!("../icons/circle-user.svg"),
            IconName::CircleX => include_bytes!("../icons/circle-x.svg"),
            IconName::Cpu => include_bytes!("../icons/cpu.svg"),
            IconName::Delete => include_bytes!("../icons/delete.svg"),
            IconName::EllipsisVertical => include_bytes!("../icons/ellipsis-vertical.svg"),
            IconName::File => include_bytes!("../icons/file.svg"),
            IconName::FileText => include_bytes!("../icons/file-text.svg"),
            IconName::FolderOpen => include_bytes!("../icons/folder-open.svg"),
            IconName::Frame => include_bytes!("../icons/frame.svg"),
            IconName::GalleryVerticalEnd => include_bytes!("../icons/gallery-vertical-end.svg"),
            IconName::Github => include_bytes!("../icons/github.svg"),
            IconName::Globe => include_bytes!("../icons/globe.svg"),
            IconName::HardDrive => include_bytes!("../icons/hard-drive.svg"),
            IconName::HeartOff => include_bytes!("../icons/heart-off.svg"),
            IconName::LayoutDashboard => include_bytes!("../icons/layout-dashboard.svg"),
            IconName::Map => include_bytes!("../icons/map.svg"),
            IconName::MemoryStick => include_bytes!("../icons/memory-stick.svg"),
            IconName::Moon => include_bytes!("../icons/moon.svg"),
            IconName::Network => include_bytes!("../icons/network.svg"),
            IconName::Palette => include_bytes!("../icons/palette.svg"),
            IconName::PanelBottom => include_bytes!("../icons/panel-bottom.svg"),
            IconName::PanelBottomOpen => include_bytes!("../icons/panel-bottom-open.svg"),
            IconName::PanelLeftClose => include_bytes!("../icons/panel-left-close.svg"),
            IconName::PanelLeftOpen => include_bytes!("../icons/panel-left-open.svg"),
            IconName::PanelRight => include_bytes!("../icons/panel-right.svg"),
            IconName::PanelRightClose => include_bytes!("../icons/panel-right-close.svg"),
            IconName::PanelRightOpen => include_bytes!("../icons/panel-right-open.svg"),
            IconName::Redo => include_bytes!("../icons/redo.svg"),
            IconName::Replace => include_bytes!("../icons/replace.svg"),
            IconName::ResizeCorner => include_bytes!("../icons/resize-corner.svg"),
            IconName::SortAscending => include_bytes!("../icons/sort-ascending.svg"),
            IconName::SortDescending => include_bytes!("../icons/sort-descending.svg"),
            IconName::SquareTerminal => include_bytes!("../icons/square-terminal.svg"),
            IconName::StarOff => include_bytes!("../icons/star-off.svg"),
            IconName::Sun => include_bytes!("../icons/sun.svg"),
            IconName::ThumbsDown => include_bytes!("../icons/thumbs-down.svg"),
            IconName::ThumbsUp => include_bytes!("../icons/thumbs-up.svg"),
            IconName::WholeWord => include_bytes!("../icons/whole-word.svg"),
            IconName::Dash => IconName::Minus.bytes(),
            IconName::FolderClosed => IconName::Folder.bytes(),
            IconName::Inspector => IconName::Crosshair.bytes(),
            IconName::LoaderCircle => IconName::Loader.bytes(),
            IconName::RefreshCw | IconName::RotateCw => IconName::Refresh.bytes(),
            IconName::Redo2 => IconName::Redo.bytes(),
            IconName::Settings2 => IconName::Settings.bytes(),
            IconName::StarFill => IconName::StarFilled.bytes(),
            IconName::TriangleAlert => IconName::Warn.bytes(),
            IconName::Undo2 => IconName::Undo.bytes(),
            IconName::WindowClose => IconName::Close.bytes(),
            IconName::WindowMaximize => IconName::Maximize.bytes(),
            IconName::WindowMinimize => IconName::Minimize.bytes(),
            IconName::WindowRestore => IconName::Restore.bytes(),
            IconName::TrendingUp => include_bytes!("../icons/trending-up.svg"),
            IconName::TrendingDown => include_bytes!("../icons/trending-down.svg"),
            IconName::Save => include_bytes!("../icons/save.svg"),
            IconName::Image => include_bytes!("../icons/image.svg"),
            IconName::AtSign => include_bytes!("../icons/at-sign.svg"),
            IconName::Sparkles => IconName::Spark.bytes(),
            _ => self.lucide_bytes(),
        }
    }
}

impl IconNamed for IconName {
    fn path(self) -> SharedString {
        SharedString::new_static(IconName::path(self))
    }
}

/// A name drawn as it stands, as GPUI Kit's `IconName` is: a 16px glyph in the colour of the text round it, so
/// `.prefix(IconName::Search)` or `.child(IconName::Check)` draws the icon. A part that sizes or colours its icon itself
/// takes the name and draws it so.
impl gpui::IntoElement for IconName {
    type Element = gpui::ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

impl gpui::RenderOnce for IconName {
    fn render(self, window: &mut gpui::Window, _: &mut gpui::App) -> impl gpui::IntoElement {
        use gpui::Styled as _;
        // An SVG takes no colour from its parent, so it is given the colour of the text it is drawn in.
        gpui::svg()
            .flex_none()
            .size(gpui::px(16.))
            .text_color(window.text_style().color)
            .path(self.path())
    }
}
