//! The icons of the line language: [`IconName`], each glyph by its name, and [`Icon`], a glyph drawn as a status with
//! its name, which a screen reader says and a tooltip shows. A control draws its own icon from an `IconName` (a button's,
//! a tag's); `Icon` is for a glyph that stands alone. The glyphs are compiled into [`Assets`](crate::assets::Assets).

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px, svg,
};

use crate::theme::ActiveTheme as _;
use crate::tooltip;

/// A glyph of the line language: a 24-unit square of 1.25-unit square-capped strokes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
}

impl IconName {
    /// Every icon, in the order they are declared.
    pub const ALL: [IconName; 52] = [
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
        IconName::EyeOff,
        IconName::Asterisk,
        IconName::Similar,
        IconName::Spark,
        IconName::Heart,
        IconName::Forward,
        IconName::Rewind,
    ];

    /// The path a `svg()` element asks the asset source for.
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
            IconName::EyeOff => "icons/eye-off.svg",
            IconName::Asterisk => "icons/asterisk.svg",
            IconName::Similar => "icons/similar.svg",
            IconName::Spark => "icons/spark.svg",
            IconName::Heart => "icons/heart.svg",
            IconName::Forward => "icons/forward.svg",
            IconName::Rewind => "icons/rewind.svg",
        }
    }

    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            IconName::Mac => include_bytes!("../assets/icons/mac.svg"),
            IconName::Windows => include_bytes!("../assets/icons/windows.svg"),
            IconName::ArrowUp => include_bytes!("../assets/icons/arrow-up.svg"),
            IconName::Layout => include_bytes!("../assets/icons/layout.svg"),
            IconName::Link => include_bytes!("../assets/icons/link.svg"),
            IconName::Cursor => include_bytes!("../assets/icons/cursor.svg"),
            IconName::Pulse => include_bytes!("../assets/icons/pulse.svg"),
            IconName::Port => include_bytes!("../assets/icons/port.svg"),
            IconName::Lock => include_bytes!("../assets/icons/lock.svg"),
            IconName::Off => include_bytes!("../assets/icons/off.svg"),
            IconName::Power => include_bytes!("../assets/icons/power.svg"),
            IconName::Settings => include_bytes!("../assets/icons/settings.svg"),
            IconName::Log => include_bytes!("../assets/icons/log.svg"),
            IconName::Trash => include_bytes!("../assets/icons/trash.svg"),
            IconName::Close => include_bytes!("../assets/icons/close.svg"),
            IconName::Undo => include_bytes!("../assets/icons/undo.svg"),
            IconName::Clipboard => include_bytes!("../assets/icons/clipboard.svg"),
            IconName::Keycap => include_bytes!("../assets/icons/keycap.svg"),
            IconName::Warn => include_bytes!("../assets/icons/warn.svg"),
            IconName::Copy => include_bytes!("../assets/icons/copy.svg"),
            IconName::Info => include_bytes!("../assets/icons/info.svg"),
            IconName::Crosshair => include_bytes!("../assets/icons/crosshair.svg"),
            IconName::Minimize => include_bytes!("../assets/icons/minimize.svg"),
            IconName::Maximize => include_bytes!("../assets/icons/maximize.svg"),
            IconName::Restore => include_bytes!("../assets/icons/restore.svg"),
            IconName::Search => include_bytes!("../assets/icons/search.svg"),
            IconName::Star => include_bytes!("../assets/icons/star.svg"),
            IconName::StarFilled => include_bytes!("../assets/icons/star-filled.svg"),
            IconName::Folder => include_bytes!("../assets/icons/folder.svg"),
            IconName::Play => include_bytes!("../assets/icons/play.svg"),
            IconName::Pause => include_bytes!("../assets/icons/pause.svg"),
            IconName::Pip => include_bytes!("../assets/icons/pip.svg"),
            IconName::Fullscreen => include_bytes!("../assets/icons/fullscreen.svg"),
            IconName::ExitFullscreen => include_bytes!("../assets/icons/exit-fullscreen.svg"),
            IconName::Volume => include_bytes!("../assets/icons/volume.svg"),
            IconName::Mute => include_bytes!("../assets/icons/mute.svg"),
            IconName::Speed => include_bytes!("../assets/icons/speed.svg"),
            IconName::Grid => include_bytes!("../assets/icons/grid.svg"),
            IconName::List => include_bytes!("../assets/icons/list.svg"),
            IconName::Large => include_bytes!("../assets/icons/large.svg"),
            IconName::Sort => include_bytes!("../assets/icons/sort.svg"),
            IconName::Refresh => include_bytes!("../assets/icons/refresh.svg"),
            IconName::Download => include_bytes!("../assets/icons/download.svg"),
            IconName::Check => include_bytes!("../assets/icons/check.svg"),
            IconName::Eye => include_bytes!("../assets/icons/eye.svg"),
            IconName::EyeOff => include_bytes!("../assets/icons/eye-off.svg"),
            IconName::Asterisk => include_bytes!("../assets/icons/asterisk.svg"),
            IconName::Similar => include_bytes!("../assets/icons/similar.svg"),
            IconName::Spark => include_bytes!("../assets/icons/spark.svg"),
            IconName::Heart => include_bytes!("../assets/icons/heart.svg"),
            IconName::Forward => include_bytes!("../assets/icons/forward.svg"),
            IconName::Rewind => include_bytes!("../assets/icons/rewind.svg"),
        }
    }
}

/// A glyph that stands alone as a status, 20px in the muted ink: not interactive, read by the name
/// [`Self::accessibility_label`] gives it, which a tooltip shows under the pointer.
///
/// GPUI Kit's `Icon::new(icon)` takes no id: Kit's is a glyph alone. saseon's is in the accessibility tree and keeps a
/// tooltip, which GPUI gives only an element with an id, so it takes its id in `new`, as Kit's parts with state do. It has
/// one size, 20px: GPUI Kit's icon is [`Sizable`](crate::Sizable) because its parts draw their glyphs with it, where
/// saseon's parts draw theirs at their own size. saseon's takes the trait when a status glyph has a second size.
#[derive(IntoElement)]
pub struct Icon {
    id: ElementId,
    glyph: IconName,
    name: SharedString,
}

impl Icon {
    /// `icon`, with a stable id that keeps its tooltip apart from others'.
    pub fn new(id: impl Into<ElementId>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            glyph: icon,
            name: SharedString::default(),
        }
    }

    /// The name assistive technology says and the tooltip shows: the state the glyph stands for.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "an icon that stands alone is read by its accessibility_label"
        );
        let host = div()
            .id(self.id.clone())
            .role(Role::Image)
            .aria_label(self.name.clone())
            .size(px(20.))
            .flex_none()
            .text_color(cx.theme().muted)
            // GPUI draws an icon only in the colour set on the icon itself.
            .child(
                svg()
                    .size_full()
                    .path(self.glyph.path())
                    .text_color(cx.theme().muted),
            );
        #[cfg(feature = "test-support")]
        let host = crate::test::ControlTrace::watch(host, self.id.to_string(), None, cx);
        tooltip::with_tooltip(
            host,
            self.id,
            self.name,
            tooltip::Placement::Bottom,
            false,
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// An icon given no name: an image assistive technology cannot read, so a debug build stops at it.
    struct Unnamed;

    impl Render for Unnamed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(Icon::new("unnamed", IconName::Pulse))
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "an icon that stands alone is read by its accessibility_label")]
    fn an_icon_without_its_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Unnamed);
        window.run_until_parked();
    }
}
