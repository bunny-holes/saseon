// The parts of saseon with a page. What a page shows of its part is read out of the Rust (`rust.ts`), and so are the
// groups the parts are listed in (`partGroups`); what is here is what the Rust cannot say: when to use it, and the GPUI
// Kit part it answers to. The gallery's `Part::name`s must be these and no others (`partNames`).

import * as messages from "#lib/paraglide/messages.js";

/** A message of the page's language. */
export type Message = () => string;

export interface Part {
  /** Its name in the page's address and in the gallery's `?part=`. */
  name: string;
  /**
   * Its types, each by its path in saseon and the file that writes it. `table: false` marks one with no API table of
   * saseon's own: a trait, a type the behaviour layer makes and saseon re-exports, or one a macro writes.
   */
  types: { type: string; module: string; file: string; table?: false }[];
  /** GPUI Kit's part it answers to, by its module in `gpui-component`; none when it is saseon's own. */
  kit?: string;
  /** Files whose drawing the part's tokens are read from, beside its types' files. */
  draws?: string[];
  /** The grounds it stands on where it fills none of its own: the page, a box. Its contrast is read against them. */
  on?: string[];
  /** The least height of its frames, for a part that opens over the window: a tip, a note, a dialog. */
  room?: number;
  /** When to use it. */
  use: Message;
}

export const parts: Part[] = [
  {
    name: "button",
    types: [{ type: "Button", module: "button", file: "src/button.rs" }],
    kit: "button::Button",
    use: messages.part_button,
  },
  {
    name: "toggle",
    types: [{ type: "Toggle", module: "button", file: "src/button/toggle.rs" }],
    kit: "button::Toggle",
    // A toggle is a chip that holds its state.
    draws: ["src/chip.rs"],
    use: messages.part_toggle,
  },
  {
    name: "toggle-group",
    types: [{ type: "ToggleGroup", module: "button", file: "src/button/toggle_group.rs" }],
    kit: "button::ToggleGroup",
    // Its cells are toggles, and a toggle is a chip.
    draws: ["src/button/toggle.rs", "src/chip.rs"],
    use: messages.part_toggle_group,
  },
  {
    name: "button-group",
    types: [{ type: "ButtonGroup", module: "button", file: "src/button/button_group.rs" }],
    kit: "button::ButtonGroup",
    draws: ["src/button.rs"],
    on: ["ground", "panel"],
    use: messages.part_button_group,
  },
  {
    name: "dropdown-button",
    types: [{ type: "DropdownButton", module: "button", file: "src/button/dropdown_button.rs" }],
    kit: "button::DropdownButton",
    on: ["ground", "panel"],
    use: messages.part_dropdown_button,
  },
  {
    name: "toolbar",
    types: [
      { type: "Toolbar", module: "toolbar", file: "src/toolbar.rs" },
      { type: "ToolbarGroup", module: "toolbar", file: "src/toolbar.rs" },
    ],
    kit: "toolbar::{Toolbar, ToolbarGroup}",
    on: ["ground"],
    use: messages.part_toolbar,
  },
  {
    name: "checkbox",
    types: [{ type: "Checkbox", module: "checkbox", file: "src/checkbox.rs" }],
    kit: "checkbox::Checkbox",
    use: messages.part_checkbox,
  },
  {
    name: "radio",
    types: [
      { type: "RadioGroup", module: "radio", file: "src/radio.rs" },
      { type: "Radio", module: "radio", file: "src/radio.rs" },
    ],
    kit: "radio::{Radio, RadioGroup}",
    // A radio's ring is the checkbox's indicator, drawn with a dot.
    draws: ["src/checkbox.rs"],
    use: messages.part_radio,
  },
  {
    name: "switch",
    types: [{ type: "Switch", module: "switch", file: "src/switch.rs" }],
    kit: "switch::Switch",
    use: messages.part_switch,
  },
  {
    name: "tabs",
    types: [
      { type: "TabBar", module: "tab", file: "src/tab.rs" },
      { type: "Tab", module: "tab", file: "src/tab.rs" },
    ],
    kit: "tab::{TabBar, Tab}",
    // A bar along a row is drawn as a toggle group is; one down the side, in its own file.
    draws: ["src/button/toggle_group.rs"],
    use: messages.part_tabs,
  },
  {
    name: "chip",
    types: [{ type: "Chip", module: "chip", file: "src/chip.rs" }],
    use: messages.part_chip,
  },
  {
    name: "tag",
    types: [
      { type: "Tag", module: "tag", file: "src/tag.rs" },
      { type: "TagVariant", module: "tag", file: "src/tag.rs" },
    ],
    kit: "tag::{Tag, TagVariant}",
    on: ["panel"],
    use: messages.part_tag,
  },
  {
    name: "link",
    types: [{ type: "Link", module: "link", file: "src/link.rs" }],
    kit: "link::Link",
    on: ["ground", "panel", "panel2"],
    use: messages.part_link,
  },
  {
    name: "clipboard",
    types: [{ type: "Clipboard", module: "clipboard", file: "src/clipboard.rs" }],
    kit: "clipboard::Clipboard",
    draws: ["src/button.rs"],
    on: ["ground", "panel"],
    use: messages.part_clipboard,
  },
  {
    name: "linked-text",
    types: [{ type: "LinkedText", module: "linked_text", file: "src/linked_text.rs" }],
    on: ["ground", "panel", "panel2"],
    use: messages.part_linked_text,
  },
  {
    name: "breadcrumb",
    types: [
      { type: "Breadcrumb", module: "breadcrumb", file: "src/breadcrumb.rs" },
      { type: "BreadcrumbItem", module: "breadcrumb", file: "src/breadcrumb.rs" },
    ],
    kit: "breadcrumb::{Breadcrumb, BreadcrumbItem}",
    draws: ["src/link.rs"],
    on: ["panel"],
    use: messages.part_breadcrumb,
  },
  {
    name: "pagination",
    types: [{ type: "Pagination", module: "pagination", file: "src/pagination.rs" }],
    kit: "pagination::Pagination",
    draws: ["src/button.rs"],
    on: ["ground", "panel"],
    use: messages.part_pagination,
  },
  {
    name: "stepper",
    types: [
      { type: "Stepper", module: "stepper", file: "src/stepper.rs" },
      { type: "StepperItem", module: "stepper", file: "src/stepper.rs" },
    ],
    kit: "stepper::Stepper",
    on: ["ground", "panel"],
    use: messages.part_stepper,
  },
  {
    name: "input",
    types: [{ type: "Input", module: "input", file: "src/input.rs" }],
    kit: "input::Input",
    use: messages.part_input,
  },
  {
    name: "textarea",
    types: [{ type: "Textarea", module: "input", file: "src/input/textarea.rs" }],
    kit: "input::{Textarea, TextareaState}",
    on: ["ground", "panel"],
    use: messages.part_textarea,
  },
  {
    name: "editor",
    types: [
      { type: "Editor", module: "input", file: "src/input/editor.rs" },
      { type: "EditorState", module: "input", file: "src/input/editor.rs", table: false },
    ],
    kit: "input::{Editor, EditorState}",
    on: ["ground"],
    use: messages.part_editor,
  },
  {
    name: "number-input",
    types: [{ type: "NumberInput", module: "input", file: "src/input/number_input.rs" }],
    kit: "input::NumberInput",
    on: ["ground", "panel"],
    use: messages.part_number_input,
  },
  {
    name: "otp-input",
    types: [{ type: "OtpInput", module: "input", file: "src/input/otp_input.rs" }],
    kit: "input::{OtpInput, OtpState}",
    on: ["ground", "panel"],
    use: messages.part_otp_input,
  },
  {
    name: "form",
    types: [
      { type: "Form", module: "form", file: "src/form.rs" },
      { type: "Field", module: "form", file: "src/form.rs" },
    ],
    kit: "form::Form",
    on: ["ground", "panel"],
    use: messages.part_form,
  },
  {
    name: "questionnaire",
    types: [
      {
        type: "Questionnaire",
        module: "questionnaire",
        file: "src/questionnaire.rs",
        table: false,
      },
      {
        type: "QuestionnaireItem",
        module: "questionnaire",
        file: "src/questionnaire.rs",
        table: false,
      },
      {
        type: "QuestionnaireChoice",
        module: "questionnaire",
        file: "src/questionnaire.rs",
        table: false,
      },
      {
        type: "QuestionnaireActions",
        module: "questionnaire",
        file: "src/questionnaire.rs",
        table: false,
      },
      {
        type: "QuestionnaireState",
        module: "questionnaire",
        file: "src/questionnaire.rs",
        table: false,
      },
    ],
    kit: "questionnaire::{Questionnaire, QuestionnaireItem, QuestionnaireChoice, QuestionnaireState}",
    on: ["ground"],
    use: messages.part_questionnaire,
  },
  {
    name: "slider",
    types: [
      { type: "Slider", module: "slider", file: "src/slider.rs" },
      { type: "SliderState", module: "slider", file: "src/slider.rs", table: false },
    ],
    kit: "slider::{Slider, SliderState}",
    use: messages.part_slider,
  },
  {
    name: "rating",
    types: [{ type: "Rating", module: "rating", file: "src/rating.rs" }],
    kit: "rating::Rating",
    on: ["ground", "panel"],
    use: messages.part_rating,
  },
  {
    name: "select",
    types: [
      { type: "Select", module: "select", file: "src/select.rs" },
      { type: "SelectState", module: "select", file: "src/select.rs" },
      { type: "SearchableVec", module: "searchable_list", file: "kit/src/searchable_list.rs" },
    ],
    kit: "select::{Select, SelectState, SelectEvent}",
    on: ["ground", "panel"],
    use: messages.part_select,
  },
  {
    name: "combobox",
    types: [
      { type: "Combobox", module: "combobox", file: "src/combobox.rs" },
      { type: "ComboboxState", module: "combobox", file: "src/combobox.rs" },
    ],
    kit: "combobox::{Combobox, ComboboxState, ComboboxEvent}",
    on: ["ground", "panel"],
    use: messages.part_combobox,
  },
  {
    name: "command",
    types: [
      { type: "Command", module: "command", file: "src/command.rs" },
      { type: "CommandState", module: "command", file: "src/command.rs", table: false },
      { type: "CommandGroup", module: "command", file: "src/command.rs" },
      { type: "CommandItem", module: "command", file: "src/command.rs" },
    ],
    kit: "command::{Command, CommandState, CommandGroup, CommandItem}",
    on: ["panel"],
    use: messages.part_command,
  },
  {
    name: "tooltip",
    types: [
      { type: "Tooltip", module: "tooltip", file: "src/tooltip.rs" },
      { type: "TooltipLabel", module: "tooltip", file: "src/tooltip.rs" },
    ],
    kit: "tooltip::Tooltip",
    room: 140,
    use: messages.part_tooltip,
  },
  {
    name: "popover",
    types: [{ type: "Popover", module: "popover", file: "src/popover.rs" }],
    kit: "popover::Popover",
    on: ["ground", "panel"],
    use: messages.part_popover,
  },
  {
    name: "hover-card",
    types: [{ type: "HoverCard", module: "hover_card", file: "src/hover_card.rs" }],
    kit: "hover_card::HoverCard",
    on: ["ground", "panel"],
    use: messages.part_hover_card,
  },
  {
    name: "menu",
    types: [
      { type: "PopupMenu", module: "menu", file: "src/menu/popup_menu.rs" },
      { type: "PopupMenuItem", module: "menu", file: "src/menu/popup_menu.rs" },
      { type: "DropdownMenu", module: "menu", file: "src/menu/dropdown_menu.rs", table: false },
      { type: "ContextMenuExt", module: "menu", file: "src/menu/context_menu.rs", table: false },
    ],
    kit: "menu::{PopupMenu, PopupMenuItem, DropdownMenu, ContextMenuExt}",
    on: ["ground", "panel"],
    use: messages.part_menu,
  },
  {
    name: "native-menu",
    types: [{ type: "NativeMenu", module: "native_menu", file: "src/native_menu.rs" }],
    kit: "native_menu::NativeMenu",
    on: ["ground", "panel"],
    use: messages.part_native_menu,
  },
  {
    name: "notification",
    types: [{ type: "Notification", module: "notification", file: "src/notification.rs" }],
    kit: "notification::Notification",
    room: 160,
    use: messages.part_notification,
  },
  {
    name: "dialog",
    types: [{ type: "Dialog", module: "dialog", file: "src/dialog.rs" }],
    kit: "dialog::Dialog",
    room: 400,
    use: messages.part_dialog,
  },
  {
    name: "alert-dialog",
    types: [{ type: "AlertDialog", module: "dialog", file: "src/dialog/alert_dialog.rs" }],
    kit: "dialog::AlertDialog",
    room: 300,
    use: messages.part_alert_dialog,
  },
  {
    name: "sheet",
    types: [{ type: "Sheet", module: "sheet", file: "src/sheet.rs" }],
    kit: "sheet::Sheet",
    on: ["ground"],
    use: messages.part_sheet,
  },
  {
    name: "alert",
    types: [{ type: "Alert", module: "alert", file: "src/alert.rs" }],
    kit: "alert::Alert",
    use: messages.part_alert,
  },
  {
    name: "progress",
    types: [{ type: "Progress", module: "progress", file: "src/progress.rs" }],
    kit: "progress::Progress",
    on: ["ground", "panel"],
    use: messages.part_progress,
  },
  {
    name: "progress-circle",
    types: [{ type: "ProgressCircle", module: "progress_circle", file: "src/progress_circle.rs" }],
    kit: "progress::ProgressCircle",
    on: ["ground", "panel"],
    use: messages.part_progress_circle,
  },
  {
    name: "meter",
    types: [{ type: "Meter", module: "meter", file: "src/meter.rs" }],
    on: ["ground", "panel"],
    use: messages.part_meter,
  },
  {
    name: "readout",
    types: [{ type: "Readout", module: "readout", file: "src/readout.rs" }],
    on: ["ground", "panel"],
    use: messages.part_readout,
  },
  {
    name: "lamp",
    types: [
      { type: "Lamp", module: "lamp", file: "src/lamp.rs" },
      { type: "LampState", module: "lamp", file: "src/lamp.rs" },
    ],
    on: ["ground", "panel"],
    use: messages.part_lamp,
  },
  {
    name: "chart",
    types: [
      { type: "LineChart", module: "chart", file: "kit/src/chart/line_chart.rs" },
      { type: "AreaChart", module: "chart", file: "kit/src/chart/area_chart.rs" },
      { type: "BarChart", module: "chart", file: "kit/src/chart/bar_chart.rs" },
      { type: "PieChart", module: "chart", file: "kit/src/chart/pie_chart.rs" },
      { type: "RadarChart", module: "chart", file: "kit/src/chart/radar_chart.rs" },
      { type: "CandlestickChart", module: "chart", file: "kit/src/chart/candlestick_chart.rs" },
      { type: "SankeyChart", module: "chart", file: "kit/src/chart/sankey_chart.rs" },
    ],
    kit: "chart::{LineChart, AreaChart, BarChart, PieChart, RadarChart, CandlestickChart, SankeyChart}",
    on: ["panel"],
    use: messages.part_chart,
  },
  {
    name: "speech",
    types: [
      { type: "SpeechButton", module: "speech", file: "src/speech.rs" },
      { type: "SpeechWaveform", module: "speech", file: "src/speech.rs" },
      { type: "SpeechIndicator", module: "speech", file: "src/speech.rs" },
    ],
    kit: "speech::{SpeechButton, SpeechWaveform, SpeechState}",
    on: ["ground", "panel"],
    use: messages.part_speech,
  },
  {
    name: "spinner",
    types: [{ type: "Spinner", module: "spinner", file: "src/spinner.rs" }],
    kit: "spinner::Spinner",
    on: ["ground", "panel"],
    use: messages.part_spinner,
  },
  {
    name: "skeleton",
    types: [{ type: "Skeleton", module: "skeleton", file: "src/skeleton.rs" }],
    kit: "skeleton::Skeleton",
    on: ["ground", "panel"],
    use: messages.part_skeleton,
  },
  {
    name: "shimmer",
    types: [
      { type: "ShimmerText", module: "shimmer", file: "kit/src/shimmer.rs" },
      { type: "ShimmerStyle", module: "shimmer", file: "kit/src/shimmer.rs" },
    ],
    kit: "shimmer::ShimmerText",
    on: ["panel"],
    use: messages.part_shimmer,
  },
  {
    name: "empty",
    types: [
      { type: "Empty", module: "empty", file: "src/empty.rs" },
      { type: "EmptyHeader", module: "empty", file: "src/empty.rs" },
      { type: "EmptyMedia", module: "empty", file: "src/empty.rs" },
      { type: "EmptyTitle", module: "empty", file: "src/empty.rs", table: false },
      { type: "EmptyDescription", module: "empty", file: "src/empty.rs", table: false },
      { type: "EmptyContent", module: "empty", file: "src/empty.rs" },
    ],
    kit: "empty::Empty",
    on: ["ground", "panel"],
    use: messages.part_empty,
  },
  {
    name: "badge",
    types: [{ type: "Badge", module: "badge", file: "src/badge.rs" }],
    kit: "badge::Badge",
    on: ["ground", "panel"],
    use: messages.part_badge,
  },
  {
    name: "corner-label",
    types: [{ type: "CornerLabel", module: "corner_label", file: "src/corner_label.rs" }],
    use: messages.part_corner_label,
  },
  {
    name: "avatar",
    types: [
      { type: "Avatar", module: "avatar", file: "src/avatar.rs" },
      { type: "AvatarGroup", module: "avatar", file: "src/avatar.rs" },
    ],
    kit: "avatar::{Avatar, AvatarGroup}",
    on: ["ground", "panel"],
    use: messages.part_avatar,
  },
  {
    name: "card",
    types: [{ type: "Card", module: "card", file: "src/card.rs" }],
    on: ["ground"],
    use: messages.part_card,
  },
  {
    name: "plate",
    types: [{ type: "Plate", module: "plate", file: "src/plate.rs" }],
    on: ["ground", "panel"],
    use: messages.part_plate,
  },
  {
    name: "group-box",
    types: [{ type: "GroupBox", module: "group_box", file: "src/group_box.rs" }],
    kit: "group_box::GroupBox",
    on: ["ground", "panel"],
    use: messages.part_group_box,
  },
  {
    name: "collapsible",
    types: [{ type: "Collapsible", module: "collapsible", file: "src/collapsible.rs" }],
    kit: "collapsible::Collapsible",
    on: ["ground", "panel"],
    use: messages.part_collapsible,
  },
  {
    name: "accordion",
    types: [
      { type: "Accordion", module: "accordion", file: "src/accordion.rs" },
      { type: "AccordionItem", module: "accordion", file: "src/accordion.rs" },
    ],
    kit: "accordion::{Accordion, AccordionItem}",
    on: ["ground", "panel"],
    use: messages.part_accordion,
  },
  {
    name: "separator",
    types: [{ type: "Separator", module: "separator", file: "src/separator.rs" }],
    kit: "separator::Separator",
    on: ["ground", "panel"],
    use: messages.part_separator,
  },
  {
    name: "setting",
    types: [
      { type: "Settings", module: "setting", file: "src/setting/settings.rs" },
      { type: "SettingsState", module: "setting", file: "src/setting/settings.rs" },
      { type: "SettingPage", module: "setting", file: "src/setting/page.rs" },
      { type: "SettingGroup", module: "setting", file: "src/setting/group.rs" },
      { type: "SettingItem", module: "setting", file: "src/setting/item.rs" },
      { type: "SettingField", module: "setting", file: "src/setting/field.rs" },
    ],
    kit: "setting::{Settings, SettingPage, SettingGroup, SettingItem, SettingField}",
    draws: ["src/setting.rs"],
    on: ["ground", "panel"],
    use: messages.part_setting,
  },
  {
    name: "diff",
    types: [
      { type: "Diff", module: "diff", file: "kit/src/diff/mod.rs" },
      { type: "DiffState", module: "diff", file: "kit/src/diff/state.rs" },
    ],
    kit: "diff::{Diff, DiffState}",
    draws: ["src/diff.rs"],
    on: ["ground", "panel"],
    use: messages.part_diff,
  },
  {
    name: "list",
    types: [
      { type: "List", module: "list", file: "src/list/state.rs" },
      { type: "ListState", module: "list", file: "src/list/state.rs" },
      { type: "ListDelegate", module: "list", file: "src/list/delegate.rs", table: false },
    ],
    kit: "list::List",
    draws: ["src/list.rs"],
    on: ["ground", "panel"],
    use: messages.part_list,
  },
  {
    name: "tree",
    types: [{ type: "Tree", module: "tree", file: "src/tree.rs" }],
    kit: "tree::Tree",
    on: ["ground"],
    use: messages.part_tree,
  },
  {
    name: "list-item",
    types: [{ type: "ListItem", module: "list", file: "src/list.rs" }],
    kit: "list::ListItem",
    // A row is drawn as a card is.
    draws: ["src/card.rs"],
    on: ["ground"],
    use: messages.part_list_item,
  },
  {
    name: "description-list",
    types: [
      { type: "DescriptionList", module: "description_list", file: "src/description_list.rs" },
      { type: "DescriptionItem", module: "description_list", file: "src/description_list.rs" },
      { type: "DescriptionText", module: "description_list", file: "src/description_list.rs" },
    ],
    kit: "description_list::DescriptionList",
    on: ["ground", "panel"],
    use: messages.part_description_list,
  },
  {
    name: "table",
    types: [
      { type: "Table", module: "table", file: "src/table.rs" },
      { type: "TableRow", module: "table", file: "src/table.rs" },
      { type: "TableCell", module: "table", file: "src/table.rs", table: false },
    ],
    kit: "table::Table",
    on: ["ground"],
    use: messages.part_table,
  },
  {
    name: "surface",
    types: [{ type: "Surface", module: "surface", file: "core/src/surface.rs" }],
    use: messages.part_surface,
  },
  {
    name: "scroll",
    types: [
      { type: "ScrollableElement", module: "scroll", file: "kit/src/scroll.rs" },
      { type: "Scrollable", module: "scroll", file: "kit/src/scroll.rs" },
      { type: "ScrollableMask", module: "scroll", file: "src/scroll.rs", table: false },
      { type: "ScrollBounce", module: "scroll", file: "src/scroll.rs", table: false },
      { type: "AutoScroll", module: "scroll", file: "src/scroll.rs", table: false },
    ],
    kit: "scroll::ScrollableElement",
    on: ["ground", "panel"],
    use: messages.part_scroll,
  },
  {
    name: "carousel",
    types: [
      { type: "Carousel", module: "carousel", file: "src/carousel.rs" },
      { type: "CarouselPrevious", module: "carousel", file: "src/carousel.rs" },
      { type: "CarouselNext", module: "carousel", file: "src/carousel.rs" },
      { type: "CarouselPagination", module: "carousel", file: "src/carousel.rs" },
      { type: "CarouselPaginationItem", module: "carousel", file: "src/carousel.rs" },
    ],
    kit: "carousel::Carousel",
    on: ["ground", "panel"],
    use: messages.part_carousel,
  },
  {
    name: "attachment",
    types: [
      { type: "Attachment", module: "attachment", file: "src/attachment.rs" },
      { type: "AttachmentMedia", module: "attachment", file: "src/attachment.rs" },
      { type: "AttachmentContent", module: "attachment", file: "src/attachment.rs" },
      { type: "AttachmentTitle", module: "attachment", file: "src/attachment.rs" },
      { type: "AttachmentDescription", module: "attachment", file: "src/attachment.rs" },
      { type: "AttachmentActions", module: "attachment", file: "src/attachment.rs" },
      { type: "AttachmentGroup", module: "attachment", file: "src/attachment.rs" },
    ],
    kit: "attachment::Attachment",
    on: ["ground", "panel"],
    use: messages.part_attachment,
  },
  {
    name: "message",
    types: [
      { type: "Message", module: "message", file: "src/message.rs" },
      { type: "MessageGroup", module: "message", file: "src/message.rs" },
      { type: "MessageAvatar", module: "message", file: "src/message.rs" },
      { type: "MessageHeader", module: "message", file: "src/message.rs", table: false },
      { type: "MessageContent", module: "message", file: "src/message.rs" },
      { type: "MessageFooter", module: "message", file: "src/message.rs", table: false },
      { type: "Bubble", module: "bubble", file: "src/bubble.rs" },
      { type: "BubbleContent", module: "bubble", file: "src/bubble.rs" },
      { type: "BubbleGroup", module: "bubble", file: "src/bubble.rs" },
      { type: "BubbleReactions", module: "bubble", file: "src/bubble.rs" },
      { type: "Marker", module: "marker", file: "src/marker.rs" },
      { type: "MarkerIcon", module: "marker", file: "src/marker.rs" },
      { type: "MarkerContent", module: "marker", file: "src/marker.rs" },
    ],
    kit: "message::Message, bubble::Bubble, marker::Marker",
    on: ["ground", "panel"],
    use: messages.part_message,
  },
  {
    name: "message-scroller",
    types: [
      { type: "MessageScroller", module: "message_scroller", file: "src/message_scroller.rs" },
      {
        type: "MessageScrollerState",
        module: "message_scroller",
        file: "core/src/message_scroller.rs",
      },
    ],
    kit: "message_scroller::{MessageScroller, MessageScrollerState}",
    on: ["ground", "panel"],
    use: messages.part_message_scroller,
  },
  {
    name: "virtual-list",
    types: [
      { type: "VirtualList", module: "virtual_list", file: "src/virtual_list.rs", table: false },
      {
        type: "VirtualListScrollHandle",
        module: "virtual_list",
        file: "src/virtual_list.rs",
        table: false,
      },
    ],
    kit: "VirtualList",
    on: ["ground", "panel"],
    use: messages.part_virtual_list,
  },
  {
    name: "live-region",
    types: [{ type: "LiveRegion", module: "live_region", file: "kit/src/live_region.rs" }],
    kit: "live_region::LiveRegion",
    use: messages.part_live_region,
  },
  {
    name: "label",
    types: [{ type: "Label", module: "label", file: "src/label.rs" }],
    kit: "label::Label",
    on: ["ground", "panel"],
    use: messages.part_label,
  },
  {
    name: "text-view",
    types: [
      { type: "TextView", module: "text", file: "src/text.rs", table: false },
      { type: "SelectableText", module: "text", file: "src/text.rs", table: false },
    ],
    kit: "text::TextView",
    on: ["ground", "panel"],
    use: messages.part_text_view,
  },
  {
    name: "nav-stack",
    types: [
      { type: "NavStack", module: "nav_stack", file: "src/nav_stack.rs" },
      { type: "NavStackState", module: "nav_stack", file: "src/nav_stack.rs", table: false },
    ],
    kit: "NavStack",
    on: ["ground"],
    use: messages.part_nav_stack,
  },
  {
    name: "grid-layout",
    types: [
      { type: "GridLayout", module: "grid_layout", file: "src/grid_layout.rs", table: false },
      {
        type: "GridLayoutState",
        module: "grid_layout",
        file: "src/grid_layout.rs",
        table: false,
      },
    ],
    kit: "grid_layout::grid_layout",
    on: ["ground"],
    use: messages.part_grid_layout,
  },
  {
    name: "board",
    types: [
      { type: "Board", module: "board", file: "src/board.rs" },
      { type: "Piece", module: "board", file: "src/board/piece.rs" },
      { type: "Join", module: "board", file: "src/board/join.rs" },
      { type: "Slot", module: "board", file: "src/board/slot.rs" },
      { type: "Shelf", module: "board", file: "src/board/shelf.rs" },
    ],
    on: ["panel"],
    room: 260,
    use: messages.part_board,
  },
  {
    name: "kbd",
    types: [{ type: "Kbd", module: "kbd", file: "src/kbd.rs" }],
    kit: "kbd::Kbd",
    on: ["ground", "panel"],
    use: messages.part_kbd,
  },
  {
    name: "icon",
    types: [
      { type: "Icon", module: "icon", file: "src/icon.rs" },
      { type: "IconName", module: "icon", file: "assets/src/icon.rs" },
    ],
    kit: "icon::{Icon, IconName}",
    on: ["ground", "panel"],
    use: messages.part_icon,
  },
  {
    name: "title-bar",
    types: [{ type: "TitleBar", module: "title_bar", file: "src/title_bar.rs" }],
    kit: "title_bar::TitleBar",
    use: messages.part_title_bar,
  },
  {
    name: "status-bar",
    types: [{ type: "StatusBar", module: "status_bar", file: "src/status_bar.rs" }],
    kit: "status_bar::StatusBar",
    on: ["ground"],
    use: messages.part_status_bar,
  },
  {
    name: "sidebar",
    types: [
      { type: "Sidebar", module: "sidebar", file: "src/sidebar.rs" },
      { type: "SidebarGroup", module: "sidebar", file: "src/sidebar.rs" },
      { type: "SidebarMenu", module: "sidebar", file: "src/sidebar.rs" },
      { type: "SidebarMenuItem", module: "sidebar", file: "src/sidebar.rs" },
      { type: "SidebarToggleButton", module: "sidebar", file: "src/sidebar.rs" },
    ],
    kit: "sidebar::Sidebar",
    on: ["ground"],
    use: messages.part_sidebar,
  },
  {
    name: "resizable",
    types: [
      { type: "ResizablePanelGroup", module: "resizable", file: "src/resizable.rs", table: false },
      { type: "ResizablePanel", module: "resizable", file: "src/resizable.rs", table: false },
      { type: "ResizableState", module: "resizable", file: "src/resizable.rs", table: false },
    ],
    kit: "resizable::{h_resizable, v_resizable, resizable_panel}",
    on: ["ground"],
    use: messages.part_resizable,
  },
  {
    name: "calendar",
    types: [
      { type: "Calendar", module: "calendar", file: "src/calendar.rs" },
      { type: "CalendarState", module: "calendar", file: "src/calendar.rs", table: false },
    ],
    kit: "calendar::Calendar",
    on: ["ground"],
    use: messages.part_calendar,
  },
  {
    name: "date-picker",
    types: [
      { type: "DatePicker", module: "date_picker", file: "src/date_picker.rs" },
      { type: "DatePickerState", module: "date_picker", file: "src/date_picker.rs" },
    ],
    kit: "date_picker::DatePicker",
    on: ["ground"],
    use: messages.part_date_picker,
  },
  {
    name: "time-field",
    types: [{ type: "TimeField", module: "time_field", file: "src/time_field.rs" }],
    kit: "time_field::TimeField",
    on: ["ground"],
    use: messages.part_time_field,
  },
  {
    name: "color-picker",
    types: [{ type: "ColorPicker", module: "color_picker", file: "src/color_picker.rs" }],
    kit: "color_picker::ColorPicker",
    on: ["ground"],
    use: messages.part_color_picker,
  },
  {
    name: "dock",
    types: [
      { type: "DockSkin", module: "dock", file: "src/dock.rs" },
      { type: "Panel", module: "dock", file: "src/dock.rs", table: false },
    ],
    kit: "dock::DockArea",
    on: ["ground"],
    use: messages.part_dock,
  },
  {
    name: "window-border",
    types: [{ type: "WindowBorder", module: "window_border", file: "src/window_border.rs" }],
    kit: "window_border::WindowBorder",
    use: messages.part_window_border,
  },
];

/** The part named `name`. */
export function partNamed(name: string): Part | undefined {
  return parts.find((part) => part.name === name);
}

/** What a part is called: its first type's name. */
export function title(part: Part): string {
  return part.types[0].type;
}

/**
 * The names `gallery/src/parts.rs` gives its parts (`Self::Button => "button"`), checked against {@link parts}: each
 * must be on both sides.
 */
export function partNames(partsRs: string): string[] {
  const names = [...partsRs.matchAll(/Self::\w+ => "([\w-]+)",/g)].map(([, name]) => name);
  const listed = parts.map((part) => part.name);
  for (const name of names) {
    if (!listed.includes(name)) throw new Error(`gallery/src/parts.rs: ${name} has no page`);
  }
  for (const name of listed) {
    if (!names.includes(name)) throw new Error(`gallery/src/parts.rs: no part named ${name}`);
  }
  return names;
}

/** A group of the parts, by what they are for, with the names of its parts in the gallery's order. */
export interface Group {
  name: string;
  parts: string[];
}

/**
 * The groups of `gallery/src/groups.rs` in the order of its `parts` (`Self::Actions => &[Part::Button, …]`), each by the
 * name its `name` gives it, with the names `gallery/src/parts.rs` gives its parts. A part in no group, or in two, stops
 * the build.
 */
export function partGroups(groupsRs: string, partsRs: string): Group[] {
  const names = (source: string) =>
    new Map([...source.matchAll(/Self::(\w+) => "([a-z-]+)",/g)].map(([, from, to]) => [from, to]));
  const [groupName, partName] = [names(groupsRs), names(partsRs)];
  const groups = [...groupsRs.matchAll(/Self::(\w+) => &\[([^\]]+)\]/g)].map(([, group, held]) => ({
    name: groupName.get(group) ?? "",
    parts: [...held.matchAll(/Part::(\w+)/g)].map(([, part]) => partName.get(part) ?? part),
  }));
  const grouped = groups.flatMap((group) => group.parts);
  for (const name of new Set([...partName.values(), ...grouped])) {
    const times = grouped.filter((part) => part === name).length;
    if (times !== 1) throw new Error(`gallery/src/groups.rs: ${name} is in ${times} groups`);
  }
  return groups;
}

/** A group's heading and its line. */
export function groupWords(name: string): { title: Message; says: Message } {
  return { title: message(`group_${name}`), says: message(`group_${name}_says`) };
}

/** The message named `key`; a name with no words stops the build, in English and Korean alike. */
export function message(key: string): Message {
  const found = (messages as unknown as Record<string, Message | undefined>)[key];
  if (typeof found !== "function") throw new Error(`messages/*.json: no ${key}`);
  return found;
}

/** An example's heading and its line, by the part's and the example's names. */
export function exampleWords(part: string, example: string): { title: Message; says: Message } {
  const key = `example_${part}_${example}`.replaceAll("-", "_");
  return { title: message(key), says: message(`${key}_says`) };
}
