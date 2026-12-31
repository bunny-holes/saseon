//! Each part's examples, drawn one at a time, as the homepage's page for the part holds them: the web gallery at
//! `?part=checkbox&example=disabled`, or the gallery on a desktop with `SASEON_PART` and `SASEON_EXAMPLE`.
//!
//! An example is a function of [`Demo`], the view, as an app's view draws its own parts: its page shows the function
//! as it is written here, read out of this folder when the site is built, beside the frame that draws it. Each part's
//! module also says which keys its page lists, in `KEYS`, and its tests press each of them.

mod accordion;
mod alert;
mod alert_dialog;
mod attachment;
mod avatar;
mod badge;
mod board;
mod breadcrumb;
mod button;
mod button_group;
mod calendar;
mod card;
mod carousel;
mod chart;
mod checkbox;
mod chip;
mod clipboard;
mod collapsible;
mod color_picker;
mod combobox;
mod command;
mod corner_label;
mod date_picker;
mod description_list;
mod dialog;
mod diff;
mod dock;
mod dropdown_button;
mod editor;
mod empty;
mod form;
mod grid_layout;
mod group_box;
mod hover_card;
mod icon;
mod input;
mod kbd;
mod label;
mod lamp;
mod link;
mod linked_text;
mod list;
mod list_item;
mod live_region;
mod menu;
mod message;
mod message_scroller;
mod meter;
mod native_menu;
mod nav_stack;
mod notification;
mod number_input;
mod otp_input;
mod pagination;
mod plate;
mod popover;
mod progress;
mod progress_circle;
mod questionnaire;
mod radio;
mod rating;
mod readout;
mod resizable;
mod scroll;
mod select;
mod separator;
mod setting;
mod sheet;
mod shimmer;
mod sidebar;
mod skeleton;
mod slider;
mod speech;
mod spinner;
mod status_bar;
mod stepper;
mod surface;
mod switch;
mod table;
mod tabs;
mod tag;
mod text_view;
mod textarea;
mod time_field;
mod title_bar;
mod toggle;
mod toggle_group;
mod toolbar;
mod tooltip;
mod tree;
mod virtual_list;
mod window_border;

use saseon::ActiveTheme as _;
use saseon::input::InputState;
use saseon::message_scroller::MessageScrollerState;
use saseon::slider::SliderState;
use saseon::theme::SANS;
use saseon::{
    AnyElement, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::groups::Group;

/// A part of saseon with a page of its own, by the name its page and the gallery's `part` take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Part {
    Button,
    Toggle,
    ToggleGroup,
    ButtonGroup,
    DropdownButton,
    Toolbar,
    Checkbox,
    Radio,
    Switch,
    Tabs,
    Chip,
    Tag,
    Link,
    Clipboard,
    LinkedText,
    Breadcrumb,
    Pagination,
    Stepper,
    Input,
    Textarea,
    Editor,
    NumberInput,
    OtpInput,
    Form,
    Questionnaire,
    Slider,
    Rating,
    Select,
    Combobox,
    Command,
    Tooltip,
    Popover,
    HoverCard,
    Menu,
    NativeMenu,
    Notification,
    Dialog,
    AlertDialog,
    Sheet,
    Alert,
    Progress,
    ProgressCircle,
    Meter,
    Readout,
    Lamp,
    Chart,
    Speech,
    Spinner,
    Skeleton,
    Shimmer,
    Empty,
    Badge,
    CornerLabel,
    Avatar,
    Card,
    Plate,
    GroupBox,
    Collapsible,
    Accordion,
    Separator,
    Setting,
    Diff,
    List,
    Tree,
    ListItem,
    DescriptionList,
    Table,
    Surface,
    Scroll,
    Carousel,
    Attachment,
    Message,
    MessageScroller,
    VirtualList,
    LiveRegion,
    Label,
    TextView,
    NavStack,
    GridLayout,
    Board,
    Kbd,
    Icon,
    TitleBar,
    StatusBar,
    Sidebar,
    Resizable,
    Calendar,
    DatePicker,
    TimeField,
    ColorPicker,
    Dock,
    WindowBorder,
}

impl Part {
    /// Every part with a page, group by group, in the order of the homepage's list.
    pub(crate) fn all() -> impl Iterator<Item = Self> {
        Group::ALL
            .into_iter()
            .flat_map(|group| group.parts().iter().copied())
    }

    /// Its name in a page's address and in `?part=`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Toggle => "toggle",
            Self::ToggleGroup => "toggle-group",
            Self::ButtonGroup => "button-group",
            Self::DropdownButton => "dropdown-button",
            Self::Toolbar => "toolbar",
            Self::Checkbox => "checkbox",
            Self::Radio => "radio",
            Self::Switch => "switch",
            Self::Tabs => "tabs",
            Self::Chip => "chip",
            Self::Tag => "tag",
            Self::Link => "link",
            Self::Clipboard => "clipboard",
            Self::LinkedText => "linked-text",
            Self::Breadcrumb => "breadcrumb",
            Self::Pagination => "pagination",
            Self::Stepper => "stepper",
            Self::Input => "input",
            Self::Textarea => "textarea",
            Self::Editor => "editor",
            Self::NumberInput => "number-input",
            Self::OtpInput => "otp-input",
            Self::Form => "form",
            Self::Questionnaire => "questionnaire",
            Self::Slider => "slider",
            Self::Rating => "rating",
            Self::Select => "select",
            Self::Combobox => "combobox",
            Self::Command => "command",
            Self::Tooltip => "tooltip",
            Self::Popover => "popover",
            Self::HoverCard => "hover-card",
            Self::Menu => "menu",
            Self::NativeMenu => "native-menu",
            Self::Notification => "notification",
            Self::Dialog => "dialog",
            Self::AlertDialog => "alert-dialog",
            Self::Sheet => "sheet",
            Self::Alert => "alert",
            Self::Progress => "progress",
            Self::ProgressCircle => "progress-circle",
            Self::Meter => "meter",
            Self::Readout => "readout",
            Self::Lamp => "lamp",
            Self::Chart => "chart",
            Self::Speech => "speech",
            Self::Spinner => "spinner",
            Self::Skeleton => "skeleton",
            Self::Shimmer => "shimmer",
            Self::Empty => "empty",
            Self::Badge => "badge",
            Self::CornerLabel => "corner-label",
            Self::Avatar => "avatar",
            Self::Card => "card",
            Self::Plate => "plate",
            Self::GroupBox => "group-box",
            Self::Collapsible => "collapsible",
            Self::Accordion => "accordion",
            Self::Separator => "separator",
            Self::Setting => "setting",
            Self::Diff => "diff",
            Self::List => "list",
            Self::Tree => "tree",
            Self::ListItem => "list-item",
            Self::DescriptionList => "description-list",
            Self::Table => "table",
            Self::Surface => "surface",
            Self::Scroll => "scroll",
            Self::Carousel => "carousel",
            Self::Attachment => "attachment",
            Self::Message => "message",
            Self::MessageScroller => "message-scroller",
            Self::VirtualList => "virtual-list",
            Self::LiveRegion => "live-region",
            Self::Label => "label",
            Self::TextView => "text-view",
            Self::NavStack => "nav-stack",
            Self::GridLayout => "grid-layout",
            Self::Board => "board",
            Self::Kbd => "kbd",
            Self::Icon => "icon",
            Self::TitleBar => "title-bar",
            Self::StatusBar => "status-bar",
            Self::Sidebar => "sidebar",
            Self::Resizable => "resizable",
            Self::Calendar => "calendar",
            Self::DatePicker => "date-picker",
            Self::TimeField => "time-field",
            Self::ColorPicker => "color-picker",
            Self::Dock => "dock",
            Self::WindowBorder => "window-border",
        }
    }

    /// Its name as the code writes it: `toggle-group` is `ToggleGroup`.
    pub(crate) fn title(self) -> String {
        self.name()
            .split('-')
            .flat_map(|word| {
                let (first, rest) = word.split_at(1);
                [first.to_uppercase(), rest.to_owned()]
            })
            .collect()
    }

    /// The part `name` names, if any does.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::all().find(|part| part.name() == name)
    }

    /// Its examples by name, in the order of its page; the first is the one its page opens with.
    pub(crate) const fn examples(self) -> &'static [&'static str] {
        match self {
            Self::Button => &button::EXAMPLES,
            Self::Toggle => &toggle::EXAMPLES,
            Self::ToggleGroup => &toggle_group::EXAMPLES,
            Self::ButtonGroup => &button_group::EXAMPLES,
            Self::DropdownButton => &dropdown_button::EXAMPLES,
            Self::Toolbar => &toolbar::EXAMPLES,
            Self::Checkbox => &checkbox::EXAMPLES,
            Self::Radio => &radio::EXAMPLES,
            Self::Switch => &switch::EXAMPLES,
            Self::Tabs => &tabs::EXAMPLES,
            Self::Chip => &chip::EXAMPLES,
            Self::Tag => &tag::EXAMPLES,
            Self::Link => &link::EXAMPLES,
            Self::Clipboard => &clipboard::EXAMPLES,
            Self::LinkedText => &linked_text::EXAMPLES,
            Self::Breadcrumb => &breadcrumb::EXAMPLES,
            Self::Pagination => &pagination::EXAMPLES,
            Self::Stepper => &stepper::EXAMPLES,
            Self::Input => &input::EXAMPLES,
            Self::Textarea => &textarea::EXAMPLES,
            Self::Editor => &editor::EXAMPLES,
            Self::NumberInput => &number_input::EXAMPLES,
            Self::OtpInput => &otp_input::EXAMPLES,
            Self::Form => &form::EXAMPLES,
            Self::Questionnaire => &questionnaire::EXAMPLES,
            Self::Slider => &slider::EXAMPLES,
            Self::Rating => &rating::EXAMPLES,
            Self::Select => &select::EXAMPLES,
            Self::Combobox => &combobox::EXAMPLES,
            Self::Command => &command::EXAMPLES,
            Self::Tooltip => &tooltip::EXAMPLES,
            Self::Popover => &popover::EXAMPLES,
            Self::HoverCard => &hover_card::EXAMPLES,
            Self::Menu => &menu::EXAMPLES,
            Self::NativeMenu => &native_menu::EXAMPLES,
            Self::Notification => &notification::EXAMPLES,
            Self::Dialog => &dialog::EXAMPLES,
            Self::AlertDialog => &alert_dialog::EXAMPLES,
            Self::Sheet => &sheet::EXAMPLES,
            Self::Alert => &alert::EXAMPLES,
            Self::Progress => &progress::EXAMPLES,
            Self::ProgressCircle => &progress_circle::EXAMPLES,
            Self::Meter => &meter::EXAMPLES,
            Self::Readout => &readout::EXAMPLES,
            Self::Lamp => &lamp::EXAMPLES,
            Self::Chart => &chart::EXAMPLES,
            Self::Speech => &speech::EXAMPLES,
            Self::Spinner => &spinner::EXAMPLES,
            Self::Skeleton => &skeleton::EXAMPLES,
            Self::Shimmer => &shimmer::EXAMPLES,
            Self::Empty => &empty::EXAMPLES,
            Self::Badge => &badge::EXAMPLES,
            Self::CornerLabel => &corner_label::EXAMPLES,
            Self::Avatar => &avatar::EXAMPLES,
            Self::Card => &card::EXAMPLES,
            Self::Plate => &plate::EXAMPLES,
            Self::GroupBox => &group_box::EXAMPLES,
            Self::Collapsible => &collapsible::EXAMPLES,
            Self::Accordion => &accordion::EXAMPLES,
            Self::Separator => &separator::EXAMPLES,
            Self::Setting => &setting::EXAMPLES,
            Self::Diff => &diff::EXAMPLES,
            Self::List => &list::EXAMPLES,
            Self::Tree => &tree::EXAMPLES,
            Self::ListItem => &list_item::EXAMPLES,
            Self::DescriptionList => &description_list::EXAMPLES,
            Self::Table => &table::EXAMPLES,
            Self::Surface => &surface::EXAMPLES,
            Self::Scroll => &scroll::EXAMPLES,
            Self::Carousel => &carousel::EXAMPLES,
            Self::Attachment => &attachment::EXAMPLES,
            Self::Message => &message::EXAMPLES,
            Self::MessageScroller => &message_scroller::EXAMPLES,
            Self::VirtualList => &virtual_list::EXAMPLES,
            Self::LiveRegion => &live_region::EXAMPLES,
            Self::Label => &label::EXAMPLES,
            Self::TextView => &text_view::EXAMPLES,
            Self::NavStack => &nav_stack::EXAMPLES,
            Self::GridLayout => &grid_layout::EXAMPLES,
            Self::Board => &board::EXAMPLES,
            Self::Kbd => &kbd::EXAMPLES,
            Self::Icon => &icon::EXAMPLES,
            Self::TitleBar => &title_bar::EXAMPLES,
            Self::StatusBar => &status_bar::EXAMPLES,
            Self::Sidebar => &sidebar::EXAMPLES,
            Self::Resizable => &resizable::EXAMPLES,
            Self::Calendar => &calendar::EXAMPLES,
            Self::DatePicker => &date_picker::EXAMPLES,
            Self::TimeField => &time_field::EXAMPLES,
            Self::ColorPicker => &color_picker::EXAMPLES,
            Self::Dock => &dock::EXAMPLES,
            Self::WindowBorder => &window_border::EXAMPLES,
        }
    }

    /// The example `name` names, or the part's first.
    pub(crate) fn example(self, name: Option<&str>) -> &'static str {
        let examples = self.examples();
        name.and_then(|name| examples.iter().find(|example| **example == name))
            .unwrap_or(&examples[0])
    }
}

/// One example of one part, alone in the window, and what it changes.
pub(crate) struct Demo {
    part: Part,
    example: &'static str,
    /// Whether it stands in a row of a page that holds others, in place of a frame of its own.
    in_row: bool,
    /// Whether the checkbox or the switch is on.
    on: bool,
    /// The place of the radio chosen.
    chosen: usize,
    /// How many times the button, the chip or the link was pressed.
    presses: usize,
    /// The slider's value, made the first time it is drawn.
    slider: Option<Entity<SliderState>>,
    /// The input's text, made the first time it is drawn.
    field: Option<Entity<InputState>>,
    /// The answer to the alert dialog, once it is given: yes or no.
    answer: Option<bool>,
    /// Where the surface was last pressed, in its own pixels.
    pressed: Option<(f32, f32)>,
    /// The long list's lines, made the first time it is drawn.
    lines: Option<Entity<MessageScrollerState>>,
    /// The state the part's view reads, made the first time it is drawn, of the part's own type.
    held: Option<saseon::AnyEntity>,
    /// Where the scroll page's strip of tags has been scrolled to.
    strip: saseon::ScrollHandle,
    /// Where the scroll page's releases have been taken to.
    releases: saseon::scroll::SmoothScrollHandle,
}

impl Demo {
    /// The example `example` of `part`, as it starts.
    pub(crate) fn new(part: Part, example: &'static str) -> Self {
        let mut demo = Self {
            part,
            example,
            in_row: false,
            on: false,
            chosen: 0,
            presses: 0,
            slider: None,
            field: None,
            answer: None,
            pressed: None,
            lines: None,
            held: None,
            strip: saseon::ScrollHandle::new(),
            releases: saseon::scroll::SmoothScrollHandle::new(),
        };
        match part {
            Part::Checkbox => checkbox::start(example, &mut demo),
            Part::Radio => radio::start(example, &mut demo),
            Part::Switch => switch::start(example, &mut demo),
            Part::ToggleGroup => toggle_group::start(example, &mut demo),
            Part::Alert => alert::start(example, &mut demo),
            Part::Accordion => accordion::start(example, &mut demo),
            Part::Pagination => pagination::start(example, &mut demo),
            _ => {}
        }
        demo
    }

    /// The same in a row of a page that holds others: with [`ROW_PADDING`] over and under it, and none at its sides.
    pub(crate) const fn in_row(mut self) -> Self {
        self.in_row = true;
        self
    }
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.part {
            Part::Input => input::prepare(self.example, self, window, cx),
            Part::MessageScroller => message_scroller::prepare(self, cx),
            Part::Speech => speech::prepare(self.example, self, cx),
            Part::Slider => slider::prepare(self.example, self, cx),
            Part::Select => select::prepare(self.example, self, window, cx),
            Part::Combobox => combobox::prepare(self.example, self, window, cx),
            Part::Textarea => textarea::prepare(self.example, self, window, cx),
            Part::NumberInput => number_input::prepare(self.example, self, window, cx),
            Part::OtpInput => otp_input::prepare(self.example, self, window, cx),
            Part::List => list::prepare(self.example, self, window, cx),
            Part::Table => table::prepare(self.example, self, window, cx),
            Part::Carousel => carousel::prepare(self.example, self, cx),
            Part::Setting => setting::prepare(self.example, self, cx),
            Part::Diff => diff::prepare(self.example, self, cx),
            Part::Tree => tree::prepare(self.example, self, window, cx),
            Part::NavStack => nav_stack::prepare(self.example, self, window, cx),
            Part::Command => command::prepare(self.example, self, window, cx),
            Part::GridLayout => grid_layout::prepare(self.example, self, window, cx),
            Part::Board => board::prepare(self.example, self, window, cx),
            Part::Form => form::prepare(self.example, self, window, cx),
            Part::Questionnaire => questionnaire::prepare(self.example, self, window, cx),
            Part::Editor => editor::prepare(self.example, self, window, cx),
            Part::Stepper => stepper::prepare(self.example, self, window, cx),
            Part::Calendar => calendar::prepare(self.example, self, window, cx),
            Part::DatePicker => date_picker::prepare(self.example, self, window, cx),
            Part::TimeField => time_field::prepare(self.example, self, window, cx),
            Part::ColorPicker => color_picker::prepare(self.example, self, window, cx),
            Part::Dock => dock::prepare(self.example, self, window, cx),
            Part::Sidebar => sidebar::prepare(self.example, self, window, cx),
            _ => {}
        }
        let theme = *cx.theme();
        let example: AnyElement = match self.part {
            Part::Button => button::draw(self.example, self, cx),
            Part::Toggle => toggle::draw(self.example, self, cx),
            Part::ToggleGroup => toggle_group::draw(self.example, self, cx),
            Part::ButtonGroup => button_group::draw(self.example, self, cx),
            Part::DropdownButton => dropdown_button::draw(self.example, self, cx),
            Part::Toolbar => toolbar::draw(self.example, self, cx),
            Part::Checkbox => checkbox::draw(self.example, self, cx),
            Part::Radio => radio::draw(self.example, self, cx),
            Part::Switch => switch::draw(self.example, self, cx),
            Part::Tabs => tabs::draw(self.example, self, cx),
            Part::Chip => chip::draw(self.example, self, cx),
            Part::Tag => tag::draw(self.example, self, cx),
            Part::Link => link::draw(self.example, self, cx),
            Part::Clipboard => clipboard::draw(self.example, self, cx),
            Part::LinkedText => linked_text::draw(self.example, self, cx),
            Part::Breadcrumb => breadcrumb::draw(self.example, self, cx),
            Part::Pagination => pagination::draw(self.example, self, cx),
            Part::Stepper => stepper::draw(self.example, self, cx),
            Part::Input => input::draw(self.example, self, cx),
            Part::Textarea => textarea::draw(self.example, self, cx),
            Part::Editor => editor::draw(self.example, self, cx),
            Part::NumberInput => number_input::draw(self.example, self, cx),
            Part::OtpInput => otp_input::draw(self.example, self, cx),
            Part::Form => form::draw(self.example, self, cx),
            Part::Questionnaire => questionnaire::draw(self.example, self, cx),
            Part::Slider => slider::draw(self.example, self, cx),
            Part::Rating => rating::draw(self.example, self, cx),
            Part::Select => select::draw(self.example, self, cx),
            Part::Combobox => combobox::draw(self.example, self, cx),
            Part::Command => command::draw(self.example, self, cx),
            Part::Tooltip => tooltip::draw(self.example, self, cx),
            Part::Popover => popover::draw(self.example, self, cx),
            Part::HoverCard => hover_card::draw(self.example, self, cx),
            Part::Menu => menu::draw(self.example, self, cx),
            Part::NativeMenu => native_menu::draw(self.example, self, cx),
            Part::Notification => notification::draw(self.example, self, cx),
            Part::Dialog => dialog::draw(self.example, self, cx),
            Part::AlertDialog => alert_dialog::draw(self.example, self, cx),
            Part::Sheet => sheet::draw(self.example, self, cx),
            Part::Alert => alert::draw(self.example, self, cx),
            Part::Progress => progress::draw(self.example, self, cx),
            Part::ProgressCircle => progress_circle::draw(self.example, self, cx),
            Part::Meter => meter::draw(self.example, self, cx),
            Part::Readout => readout::draw(self.example, self, cx),
            Part::Lamp => lamp::draw(self.example, self, cx),
            Part::Chart => chart::draw(self.example, self, cx),
            Part::Speech => speech::draw(self.example, self, cx),
            Part::Spinner => spinner::draw(self.example, self, cx),
            Part::Skeleton => skeleton::draw(self.example, self, cx),
            Part::Shimmer => shimmer::draw(self.example, self, cx),
            Part::Empty => empty::draw(self.example, self, cx),
            Part::Badge => badge::draw(self.example, self, cx),
            Part::CornerLabel => corner_label::draw(self.example, self, cx),
            Part::Avatar => avatar::draw(self.example, self, cx),
            Part::Card => card::draw(self.example, self, cx),
            Part::Plate => plate::draw(self.example, self, cx),
            Part::GroupBox => group_box::draw(self.example, self, cx),
            Part::Collapsible => collapsible::draw(self.example, self, cx),
            Part::Accordion => accordion::draw(self.example, self, cx),
            Part::Separator => separator::draw(self.example, self, cx),
            Part::Setting => setting::draw(self.example, self, cx),
            Part::Diff => diff::draw(self.example, self, cx),
            Part::List => list::draw(self.example, self, cx),
            Part::Tree => tree::draw(self.example, self, cx),
            Part::ListItem => list_item::draw(self.example, self, cx),
            Part::DescriptionList => description_list::draw(self.example, self, cx),
            Part::Table => table::draw(self.example, self, cx),
            Part::Surface => surface::draw(self.example, self, cx),
            Part::Scroll => scroll::draw(self.example, self, cx),
            Part::Carousel => carousel::draw(self.example, self, cx),
            Part::Attachment => attachment::draw(self.example, self, cx),
            Part::Message => message::draw(self.example, self, cx),
            Part::MessageScroller => message_scroller::draw(self.example, self, cx),
            Part::VirtualList => virtual_list::draw(self.example, self, cx),
            Part::LiveRegion => live_region::draw(self.example, self, cx),
            Part::Label => label::draw(self.example, self, cx),
            Part::TextView => text_view::draw(self.example, self, cx),
            Part::NavStack => nav_stack::draw(self.example, self, cx),
            Part::GridLayout => grid_layout::draw(self.example, self, cx),
            Part::Board => board::draw(self.example, self, cx),
            Part::Kbd => kbd::draw(self.example, self, cx),
            Part::Icon => icon::draw(self.example, self, cx),
            Part::TitleBar => title_bar::draw(self.example, self, cx),
            Part::StatusBar => status_bar::draw(self.example, self, cx),
            Part::Sidebar => sidebar::draw(self.example, self, cx),
            Part::Resizable => resizable::draw(self.example, self, cx),
            Part::Calendar => calendar::draw(self.example, self, cx),
            Part::DatePicker => date_picker::draw(self.example, self, cx),
            Part::TimeField => time_field::draw(self.example, self, cx),
            Part::ColorPicker => color_picker::draw(self.example, self, cx),
            Part::Dock => dock::draw(self.example, self, cx),
            Part::WindowBorder => window_border::draw(self.example, self, cx),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .map(|frame| {
                if self.in_row {
                    // On the page's own ground, so what an example lets fall past its row, a shadow, is not cut there.
                    frame.py(px(ROW_PADDING))
                } else {
                    frame.p(px(PADDING)).bg(theme.ground())
                }
            })
            .text_color(theme.ink())
            .font_family(SANS)
            .child(example)
    }
}

/// The room round an example in its frame.
const PADDING: f32 = 24.;
/// The room over and under an example in a row.
pub(crate) const ROW_PADDING: f32 = 12.;

/// Parts side by side, as an example shows a part's kinds.
fn row() -> saseon::Div {
    div().flex().flex_wrap().items_center().gap(px(12.))
}

#[cfg(test)]
mod tests {
    use saseon::assets::Assets;
    use saseon::test::{self, SceneTest};
    use saseon::theme::{Scheme, Theme, ThemeMode};
    use saseon::{AppContext as _, Entity, TestAppContext, VisualTestContext, size};

    use super::*;

    /// The size of an example's frame on its page.
    pub(super) const FRAME: (f32, f32) = (720., 240.);

    /// Opens `example` of `part` alone, in saseon's light look.
    pub(super) fn open(
        cx: &mut TestAppContext,
        part: Part,
        example: &'static str,
    ) -> (Entity<Demo>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            // Return and Escape in a dialog, as the gallery has them.
            saseon::app::install(cx, saseon::app::Commands::new("saseon"));
        });
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (demo, window) = test::open(cx, move |_, _| Demo::new(part, example));
        window.simulate_resize(size(px(FRAME.0), px(FRAME.1)));
        window.run_until_parked();
        (demo, window)
    }

    /// The line of the accessibility tree that names `name`, for a part the window does not find by its id.
    pub(super) fn line(window: &mut VisualTestContext, name: &str) -> String {
        let tree = test::a11y_tree(window);
        tree.lines()
            .find(|line| line.contains(&format!("\"{name}\"")))
            .unwrap_or_else(|| panic!("nothing named {name} in\n{tree}"))
            .to_owned()
    }

    /// Whether Tab reaches nothing in the window: a part with no keys takes no focus.
    pub(super) fn reaches_nothing(window: &mut VisualTestContext) -> bool {
        window.simulate_keystrokes("tab");
        !test::a11y_tree(window)
            .lines()
            .any(|line| line.ends_with("focused"))
    }

    /// A part with keys lists Tab first; one with none takes no focus, as its own test shows with [`reaches_nothing`].
    #[test]
    fn each_part_lists_keys_its_tests_press() {
        for keys in [
            &super::button::KEYS[..],
            &super::toggle::KEYS[..],
            &super::toggle_group::KEYS[..],
            &super::button_group::KEYS[..],
            &super::dropdown_button::KEYS[..],
            &super::toolbar::KEYS[..],
            &super::checkbox::KEYS[..],
            &super::radio::KEYS[..],
            &super::switch::KEYS[..],
            &super::tabs::KEYS[..],
            &super::chip::KEYS[..],
            &super::tag::KEYS[..],
            &super::link::KEYS[..],
            &super::clipboard::KEYS[..],
            &super::linked_text::KEYS[..],
            &super::breadcrumb::KEYS[..],
            &super::pagination::KEYS[..],
            &super::stepper::KEYS[..],
            &super::input::KEYS[..],
            &super::textarea::KEYS[..],
            &super::editor::KEYS[..],
            &super::number_input::KEYS[..],
            &super::otp_input::KEYS[..],
            &super::form::KEYS[..],
            &super::questionnaire::KEYS[..],
            &super::slider::KEYS[..],
            &super::rating::KEYS[..],
            &super::select::KEYS[..],
            &super::combobox::KEYS[..],
            &super::command::KEYS[..],
            &super::tooltip::KEYS[..],
            &super::popover::KEYS[..],
            &super::hover_card::KEYS[..],
            &super::menu::KEYS[..],
            &super::native_menu::KEYS[..],
            &super::notification::KEYS[..],
            &super::dialog::KEYS[..],
            &super::alert_dialog::KEYS[..],
            &super::sheet::KEYS[..],
            &super::alert::KEYS[..],
            &super::progress::KEYS[..],
            &super::progress_circle::KEYS[..],
            &super::meter::KEYS[..],
            &super::readout::KEYS[..],
            &super::lamp::KEYS[..],
            &super::chart::KEYS[..],
            &super::speech::KEYS[..],
            &super::spinner::KEYS[..],
            &super::skeleton::KEYS[..],
            &super::shimmer::KEYS[..],
            &super::empty::KEYS[..],
            &super::badge::KEYS[..],
            &super::corner_label::KEYS[..],
            &super::avatar::KEYS[..],
            &super::card::KEYS[..],
            &super::plate::KEYS[..],
            &super::group_box::KEYS[..],
            &super::collapsible::KEYS[..],
            &super::accordion::KEYS[..],
            &super::separator::KEYS[..],
            &super::setting::KEYS[..],
            &super::diff::KEYS[..],
            &super::list::KEYS[..],
            &super::tree::KEYS[..],
            &super::list_item::KEYS[..],
            &super::description_list::KEYS[..],
            &super::table::KEYS[..],
            &super::surface::KEYS[..],
            &super::scroll::KEYS[..],
            &super::carousel::KEYS[..],
            &super::attachment::KEYS[..],
            &super::message::KEYS[..],
            &super::message_scroller::KEYS[..],
            &super::virtual_list::KEYS[..],
            &super::live_region::KEYS[..],
            &super::label::KEYS[..],
            &super::text_view::KEYS[..],
            &super::nav_stack::KEYS[..],
            &super::grid_layout::KEYS[..],
            &super::board::KEYS[..],
            &super::kbd::KEYS[..],
            &super::icon::KEYS[..],
            &super::title_bar::KEYS[..],
            &super::status_bar::KEYS[..],
            &super::sidebar::KEYS[..],
            &super::resizable::KEYS[..],
            &super::calendar::KEYS[..],
            &super::date_picker::KEYS[..],
            &super::time_field::KEYS[..],
            &super::color_picker::KEYS[..],
            &super::dock::KEYS[..],
            &super::window_border::KEYS[..],
        ] {
            if let Some((first, _)) = keys.first() {
                assert_eq!(
                    *first, "Tab",
                    "a part's keys start with the one that reaches it"
                );
            }
        }
    }

    #[test]
    fn each_part_and_example_has_its_own_name() {
        for part in Part::all() {
            assert_eq!(Part::named(part.name()), Some(part));
            for example in part.examples() {
                assert_eq!(part.example(Some(example)), *example);
            }
            assert_eq!(part.example(Some("no such example")), part.examples()[0]);
            assert_eq!(part.example(None), part.examples()[0]);
        }
        assert_eq!(Part::OtpInput.title(), "OtpInput");
        assert_eq!(Part::named("no such part"), None);
    }

    #[saseon::test]
    fn each_example_keeps_what_a_screen_reader_is_told(cx: &mut TestAppContext) {
        for part in Part::all() {
            for example in part.examples() {
                let (_, mut window) = open(cx, part, example);
                insta::assert_snapshot!(
                    format!("structure_{}_{example}", part.name()),
                    test::a11y_tree(&mut window)
                );
                // Every window still open is drawn again when the next one binds its keys.
                window.update(|window, _| window.remove_window());
            }
        }
    }

    /// The rooms an example is held to: how wide, and the size of the window's text. An app's sidebar is as narrow as the
    /// first, a pane beside another as the second; the last two are a window zoomed to 150 and 200 per cent.
    const ROOMS: [(f32, f32); 4] = [(240., 16.), (320., 16.), (480., 24.), (720., 32.)];

    /// A part takes the room it is given. In a narrow one its words give way, it wraps or it scrolls; with larger text
    /// it grows. Each control that reaches past the room is told once, with the first room it leaves.
    #[saseon::test]
    fn each_example_keeps_within_a_narrow_room_and_grows_with_the_text(cx: &mut TestAppContext) {
        use saseon::test::TestQueryExt as _;

        // A long line of code scrolls in its own room, as a data table's columns do. A plain table cuts its last columns
        // off, as GPUI Kit's does.
        let scrolls = [Part::Table, Part::Diff];
        let mut past = Vec::new();
        for part in Part::all().filter(|part| !scrolls.contains(part)) {
            for example in part.examples() {
                let (_, mut window) = open(cx, part, example);
                let mut told = Vec::new();
                for (width, text) in ROOMS {
                    window.update(|window, _| window.set_rem_size(px(text)));
                    window.simulate_resize(size(px(width), px(FRAME.1 * 4.)));
                    window.run_until_parked();
                    for element in window.update(|window, _| window.elements()) {
                        let name = element.label().unwrap_or_default().to_owned();
                        let Some(role) = element.role().filter(|_| element.visible()) else {
                            continue;
                        };
                        let bounds = element.bounds();
                        let named = format!("{role:?} {name:?}");
                        let within = bounds.left() >= px(-0.5) && bounds.right() <= px(width + 0.5);
                        if within || told.contains(&named) {
                            continue;
                        }
                        past.push(format!(
                            "{}/{example}: {named} at {text} in {width}: {} to {}",
                            part.name(),
                            bounds.left(),
                            bounds.right()
                        ));
                        told.push(named);
                    }
                }
                window.update(|window, _| window.remove_window());
            }
        }
        assert!(past.is_empty(), "{}", past.join("\n"));
    }

    /// Controls whose names are longer than their room.
    struct LongNames;

    impl Render for LongNames {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let name = "Keep this computer awake while an agent is still working in the background";
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .child(saseon::switch::Switch::new("switch").label(name))
                .child(saseon::checkbox::Checkbox::new("checkbox").label(name))
        }
    }

    /// A long name ends in an ellipsis, and what is pressed stays in the room.
    #[saseon::test]
    fn a_control_with_a_long_name_keeps_within_its_room(cx: &mut TestAppContext) {
        use saseon::test::TestQueryExt as _;

        let (_, mut window) = test::open(cx, |_, _| LongNames);
        for (width, text) in ROOMS {
            window.update(|window, _| window.set_rem_size(px(text)));
            window.simulate_resize(size(px(width.min(320.)), px(900.)));
            window.run_until_parked();
            let elements = window.update(|window, _| window.elements());
            assert!(elements.len() >= 2);
            for element in elements {
                let right = element.bounds().right();
                assert!(right <= px(width.min(320.) + 0.5), "{element:?} at {text}");
            }
        }
    }

    /// An example under the fold of a page that scrolls.
    struct Page {
        demo: Entity<Demo>,
        scroll: saseon::ScrollHandle,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            use saseon::scroll::ScrollableElement as _;
            use saseon::{InteractiveElement as _, StatefulInteractiveElement as _};

            let room = || div().flex_none().w(px(FRAME.0)).h(px(FRAME.1));
            div()
                .size_full()
                .relative()
                .child(
                    div()
                        .id("page")
                        .size_full()
                        .flex()
                        .flex_col()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .child(room())
                        .child(room().child(self.demo.clone()))
                        .child(room()),
                )
                .vertical_scrollbar(&self.scroll)
        }
    }

    /// What stays out of sight for now: the behaviour layer tells no scroll area where a link in rich text is (#202).
    const OUT_OF_SIGHT: [&str; 1] = ["text-view/markdown: Link \"the changelog\""];

    /// Who presses Tab sees where it went: the page scrolls to each control it reaches.
    #[saseon::test]
    fn a_page_follows_the_keyboard_to_every_control(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            saseon::app::install(cx, saseon::app::Commands::new("saseon"));
            saseon::test::system(cx, saseon::OperatingSystem::Mac);
        });
        let mut out_of_sight = Vec::new();
        for part in Part::all() {
            for example in part.examples() {
                let (page, mut window) = test::open(cx, move |_, cx| Page {
                    demo: cx.new(|_| Demo::new(part, example)),
                    scroll: saseon::ScrollHandle::new(),
                });
                window.simulate_resize(size(px(FRAME.0), px(FRAME.1)));
                let scroll = page.read_with(&window, |page, _| page.scroll.clone());
                let mut reached = Vec::new();
                for _ in 0..20 {
                    scroll.set_offset(saseon::Point::default());
                    window.update(|window, _| window.refresh());
                    window.run_until_parked();
                    window.simulate_keystrokes("tab");
                    let focus = window.update(|window, cx| window.focused(cx));
                    let tree = test::a11y_tree(&mut window);
                    let Some(at) = tree.lines().find(|line| line.ends_with("focused")) else {
                        break;
                    };
                    // Round the window once, or in a field that keeps Tab for itself.
                    if reached.contains(&focus) {
                        break;
                    }
                    reached.push(focus);
                    if scroll.offset().y == px(0.) {
                        out_of_sight.push(format!("{}/{example}: {}", part.name(), at.trim()));
                    }
                }
                window.update(|window, _| window.remove_window());
            }
        }
        for known in OUT_OF_SIGHT {
            let found = out_of_sight.iter().position(|at| at.starts_with(known));
            out_of_sight.remove(found.expect("a link listed as out of sight comes into view now"));
        }
        assert!(out_of_sight.is_empty(), "{}", out_of_sight.join("\n"));
    }

    #[test]
    fn each_example_keeps_its_scene() {
        for part in Part::all() {
            for example in part.examples() {
                let mut scene = SceneTest::new(Assets);
                scene
                    .app()
                    .update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
                scene.app().update(|cx| {
                    saseon::init(cx);
                    // The scene uses Mac labels on every host. Windows and Linux also bind
                    // Ctrl+Insert and Shift+Insert in Input, and have a different Redo key.
                    cx.bind_keys([
                        saseon::KeyBinding::new("cmd-shift-z", saseon::input::Redo, None),
                        saseon::KeyBinding::new("cmd-c", saseon::input::Copy, Some("Input")),
                        saseon::KeyBinding::new("cmd-v", saseon::input::Paste, Some("Input")),
                    ]);
                    cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
                    cx.set_reduce_motion(true);
                });
                insta::assert_snapshot!(
                    format!("scene_{}_{example}", part.name()),
                    scene.draw(size(px(FRAME.0), px(FRAME.1)), |_, cx| {
                        cx.new(|_| Demo::new(part, example))
                    })
                );
            }
        }
    }
}
