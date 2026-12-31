//! The whole of a window, by what each part of it is for: [`Frame`]. An app says what goes on where one can go, on what
//! there is to choose and on what was chosen; how wide each is, the lines between them, what gives way in a narrow window
//! and what keeps clear of the window's cut corners is the frame's.

use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, container_query, div,
    prelude::FluentBuilder as _, px, size,
};

use crate::button::ButtonGroup;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, unit};
use crate::title_bar::TitleBar;

/// How wide the sidebar is, a column of icons, and the one beside it, a list.
const SIDEBAR: f32 = 44.;
const SUB_SIDEBAR: f32 = 216.;
/// From so wide on a window has room for the second beside its content.
const ROOMY: f32 = 640.;
/// What stands in the sidebar keeps this far from its edges.
const INSET: f32 = 8.;

/// A window's parts, each named by what it is for. What is not given takes no room. The content is always there and has
/// what the others leave.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::frame::{Frame, Heading};
///
/// # fn view(places: impl IntoElement, threads: impl IntoElement, thread: impl IntoElement) -> impl IntoElement {
/// Frame::new()
///     .sidebar(places)
///     .sub_sidebar(threads)
///     .heading(Heading::new("What is open"))
///     .content(thread)
/// # }
/// ```
#[derive(Default, IntoElement)]
pub struct Frame {
    labels: Option<[SharedString; 4]>,
    sidebar_heading: Option<AnyElement>,
    sidebar: Option<AnyElement>,
    sub_sidebar: Option<AnyElement>,
    heading: Option<AnyElement>,
    content: Option<AnyElement>,
}

impl Frame {
    /// The narrowest window it is drawn in, at the usual size of text; with larger text it is as much wider.
    pub const LEAST_WIDTH: f32 = 360.;

    /// A window with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// The names of the window's own keys, as [`TitleBar::labels`].
    #[must_use]
    pub fn labels(mut self, labels: [SharedString; 4]) -> Self {
        self.labels = Some(labels);
        self
    }

    /// Where one can go: a column of icons at the window's left, there however narrow the window is.
    #[must_use]
    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_any_element());
        self
    }

    /// What there is to choose there: a list beside the sidebar. It is the first to go in a narrow window.
    #[must_use]
    pub fn sub_sidebar(mut self, sub_sidebar: impl IntoElement) -> Self {
        self.sub_sidebar = Some(sub_sidebar.into_any_element());
        self
    }

    /// What concerns the window and not its content, in the bar over the sidebars. A narrow window leaves it out.
    #[must_use]
    pub fn sidebar_heading(mut self, heading: impl IntoElement) -> Self {
        self.sidebar_heading = Some(heading.into_any_element());
        self
    }

    /// What the content is, in the bar over it: a [`Heading`].
    #[must_use]
    pub fn heading(mut self, heading: impl IntoElement) -> Self {
        self.heading = Some(heading.into_any_element());
        self
    }

    /// What was chosen.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for Frame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        container_query(move |room, window, cx| {
            let roomy = room.width >= unit(ROOMY).to_pixels(window.rem_size());
            let (ink, hair) = (cx.theme().ink(), cx.theme().hair());
            // The sidebar goes down to the window's bottom left, which may be cut.
            let corner = crate::window_border::foot_corner(window, cx);
            let foot = px((corner - INSET).max(INSET));
            let listed = self.sub_sidebar.filter(|_| roomy);
            let about = self.sidebar_heading.filter(|_| roomy);
            let heading = self.heading.unwrap_or_else(|| div().into_any_element());
            let heading = div().flex_1().min_w_0().h_full().child(heading);
            let bar = match self.labels {
                Some([close, minimize, zoom, restore]) => {
                    TitleBar::new().labels(close, minimize, zoom, restore)
                }
                None => TitleBar::new(),
            };
            let bar = match (about, listed.is_some()) {
                (Some(about), true) => bar.side(unit(SIDEBAR + SUB_SIDEBAR), about),
                (Some(about), false) => bar.child(div().flex_none().child(about)),
                (None, _) => bar,
            };
            let column = |id: &'static str, role, wide| {
                div()
                    .id(id)
                    .role(role)
                    .flex_none()
                    .w(unit(wide))
                    .h_full()
                    .border_r_1()
                    .border_color(hair)
            };
            // The window paints what is behind it all. A ground of its own would cover the window's cut corners.
            div()
                .size_full()
                .flex()
                .flex_col()
                .text_color(ink)
                .child(bar.child(heading))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .when_some(self.sidebar, |row, sidebar| {
                            let column = column("sidebar", Role::Navigation, SIDEBAR);
                            row.child(column.pt(unit(INSET)).pb(foot).child(sidebar))
                        })
                        .when_some(listed, |row, list| {
                            let column = column("sub-sidebar", Role::Complementary, SUB_SIDEBAR);
                            row.child(column.child(list))
                        })
                        .child(
                            div()
                                .id("content")
                                .role(Role::Main)
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .children(self.content),
                        ),
                )
        })
    }
}

/// What the content of a [`Frame`] is, and what can be done with it.
#[derive(IntoElement)]
pub struct Heading {
    title: SharedString,
    tools: Option<ButtonGroup>,
    compact: Option<ButtonGroup>,
}

impl Heading {
    /// A heading that says `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            tools: None,
            compact: None,
        }
    }

    /// What can be done, at the end of the bar.
    #[must_use]
    pub fn tools(mut self, tools: ButtonGroup) -> Self {
        self.tools = Some(tools);
        self
    }

    /// What stands in place of the [`Self::tools`] where they would leave the title too little room.
    #[must_use]
    pub fn compact(mut self, tools: ButtonGroup) -> Self {
        self.compact = Some(tools);
        self
    }
}

impl RenderOnce for Heading {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        container_query(move |room, window, cx| {
            let tools = self.tools.map(|tools| {
                let mut tools = tools.into_any_element();
                let space = gpui::AvailableSpace::MaxContent;
                let wants = tools.layout_as_root(size(space, space), window, cx).width;
                match self.compact {
                    Some(compact) if wants > room.width * 0.6 => compact.into_any_element(),
                    _ => tools,
                }
            });
            div()
                .size_full()
                .flex()
                .items_center()
                .gap(unit(8.))
                .child(
                    div()
                        .id("title")
                        .role(Role::Heading)
                        .aria_label(self.title.clone())
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .step(Step::Strong)
                        .child(self.title),
                )
                .children(tools.map(|tools| div().flex_none().child(tools)))
        })
    }
}
