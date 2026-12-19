//! GPUI Kit's `gpui_kit::component`: every part and what Kit's `gpui_component` puts at its root, at the same names. An
//! app written for GPUI Kit 1.0 depends on `saseon` in place of `gpui-kit` and keeps its paths: `gpui_kit::X` is
//! `saseon::X`, GPUI's own, and `gpui_kit::component::X` is `saseon::component::X`, the part. The two differ where they
//! must: `saseon::Size` is GPUI's `Size<T>`, as `gpui_kit::Size` is, and a part's size is `component::Size`.

pub use crate::icon::IconNamed;
pub use crate::live_region;
pub use crate::resizable::{
    ResizablePanel, ResizablePanelEvent, ResizablePanelGroup, ResizableState, h_resizable,
    resizable_panel, resize_handle, resize_handle_appearance, v_resizable,
};
pub use crate::title_bar::TITLE_BAR_HEIGHT;
pub use crate::{locale, set_locale};
pub use crate::{
    ActiveTheme, AxisExt, ChildElement, Collapsible, Disableable, ElementExt, FocusTrapElement,
    GlobalState, Icon, IconName, IconNameExt, IndexPath, InteractiveElementExt, LengthExt, Measure,
    OngoingScrollExt, Placement, Selectable, Side, Sizable, StyleSized, StyledExt, Theme,
    ThemeMode, ThemeStyled, TitleBar, VirtualList, VirtualListScrollHandle, WindowBorder,
    WindowExt, h_flex, h_virtual_list, init, measure, measure_if, v_flex, v_virtual_list,
};
pub use crate::{
    a11y, accordion, alert, assets, attachment, avatar, badge, breadcrumb, bubble, button,
    calendar, card, carousel, chart, checkbox, chip, clipboard, collapsible, color_picker,
    combobox, command, corner_label, date_picker, description_list, dialog, diff, dock, draw,
    empty, form, grid_layout, group_box, highlighter, history, hover_card, icon, image, input, kbd,
    keys, label, link, linked_text, list, marker, menu, message, message_scroller, motion,
    native_menu, nav_stack, notification, pagination, plot, popover, progress, progress_circle,
    questionnaire, radio, rating, resizable, scroll, searchable_list, select, separator, setting,
    sheet, shimmer, sidebar, skeleton, slider, space, speech, spinner, status_bar, stepper, styled,
    surface, switch, tab, table, tag, text, theme, time_field, title_bar, toolbar, tooltip, tree,
    virtual_list, window, window_border,
};
pub use gpui_base::{Edges, Root};
pub use saseon_kit::Size;
