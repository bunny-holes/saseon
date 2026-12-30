// The desktop apps and xtask share these names and this order.
catalog! {
    controls "Controls" {
        ("button", "Buttons", MousePointerClick, controls),
        ("checkbox", "Checkboxes", SquareCheck, controls),
        ("radio", "Radios", CircleDot, controls),
        ("switch", "Switches", ToggleRight, controls),
    }
    actions "Actions" {
        ("toggle", "Toggle", ToggleLeft, actions),
        ("toggle-group", "Toggle Group", ListFilter, actions),
        ("button-group", "Button Group", Group, actions),
        ("dropdown-button", "Dropdown Button", ChevronDown, actions),
        ("toolbar", "Toolbar", PanelTop, actions),
        ("tabs", "Tabs", Columns2, actions),
        ("tag", "Tag", Tag, actions),
    }
    navigation "Navigation" {
        ("link", "Link", Link, actions),
        ("clipboard", "Clipboard", Clipboard, actions),
        ("breadcrumb", "Breadcrumb", ChevronRight, actions),
        ("pagination", "Pagination", ListOrdered, actions),
        ("stepper", "Stepper", Footprints, actions),
    }
    fields "Fields" {
        ("input", "Input", TextCursorInput, fields),
        ("textarea", "Textarea", TextAlignStart, fields),
        ("editor", "Editor", FilePenLine, fields),
        ("number-input", "Number Input", Hash, fields),
        ("otp-input", "OTP Input", KeyRound, fields),
        ("form", "Form", ListChecks, fields),
        ("questionnaire", "Questionnaire", ListTodo, fields),
        ("slider", "Slider", SlidersHorizontal, fields),
        ("rating", "Rating", Star, fields),
    }
    pickers "Pickers" {
        ("select", "Select", ChevronsUpDown, pickers),
        ("combobox", "Combobox", ListFilterPlus, pickers),
        ("command", "Command", Command, pickers),
        ("calendar", "Calendar", CalendarDays, pickers),
        ("date-picker", "Date Picker", CalendarCheck, pickers),
        ("time-field", "Time Field", Clock, pickers),
        ("color-picker", "Color Picker", Palette, pickers),
    }
    overlays "Overlays" {
        ("tooltip", "Tooltip", MessageSquareText, overlays),
        ("popover", "Popover", PanelTopOpen, overlays),
        ("hover-card", "Hover Card", PanelsTopLeft, overlays),
        ("menu", "Menu", Menu, overlays),
        ("native-menu", "Native Menu", SquareMenu, overlays),
        ("notification", "Notification", Bell, overlays),
    }
    dialogs "Dialogs" {
        ("dialog", "Dialog", AppWindow, overlays),
        ("alert-dialog", "Alert Dialog", TriangleAlert, overlays),
        ("sheet", "Sheet", PanelRightOpen, overlays),
        ("alert", "Alert", Info, overlays),
    }
    feedback "Feedback" {
        ("progress", "Progress", Gauge, feedback),
        ("progress-circle", "Progress Circle", CircleGauge, feedback),
        ("chart", "Chart", ChartColumn, feedback),
        ("speech", "Speech", AudioLines, feedback),
        ("spinner", "Spinner", Loader, feedback),
    }
    indicators "Indicators" {
        ("skeleton", "Skeleton", CircleDashed, feedback),
        ("shimmer", "Shimmer", Sparkles, feedback),
        ("empty", "Empty", Inbox, feedback),
        ("badge", "Badge", Badge, feedback),
        ("avatar", "Avatar", UserRound, feedback),
    }
    containers "Containers" {
        ("card", "Card", CreditCard, containers),
        ("group-box", "Group Box", SquareDashed, containers),
        ("collapsible", "Collapsible", ChevronsDownUp, containers),
        ("accordion", "Accordion", ListCollapse, containers),
        ("separator", "Separator", Minus, containers),
        ("setting", "Setting", Settings, containers),
        ("carousel", "Carousel", GalleryHorizontal, containers),
        ("grid-layout", "Grid Layout", LayoutGrid, containers),
    }
    data "Data" {
        ("diff", "Diff", FileDiff, data),
        ("list", "List", List, data),
        ("tree", "Tree", FolderTree, data),
        ("list-item", "List Item", ListMinus, data),
        ("description-list", "Description List", ListTree, data),
        ("table", "Table", Table, data),
        ("scroll", "Scroll", Rows3, data),
        ("virtual-list", "Virtual List", ListOrdered, data),
        ("searchable-list", "Searchable List", ListFilter, data),
    }
    messages "Messages" {
        ("attachment", "Attachment", Paperclip, content),
        ("message", "Message", MessageSquare, content),
        ("message-scroller", "Message Scroller", MessagesSquare, content),
        ("live-region", "Live Region", Radio, content),
    }
    content "Content" {
        ("label", "Label", Type, content),
        ("text-view", "Text View", FileText, content),
        ("kbd", "Keyboard", Keyboard, content),
        ("icon", "Icon", Shapes, content),
        ("bubble", "Bubble", MessageCircle, content),
        ("image", "Image", Image, content),
        ("marker", "Marker", Bookmark, content),
    }
    panels "Panels" {
        ("title-bar", "Title Bar", PanelTop, panels),
        ("status-bar", "Status Bar", PanelBottom, panels),
        ("sidebar", "Sidebar", PanelLeft, panels),
        ("resizable", "Resizable", Columns2, panels),
        ("dock", "Dock", Dock, panels),
        ("window-border", "Window Border", AppWindowMac, panels),
    }
    saseon "Saseon" {
        ("chip", "Chip", SquareMousePointer, extensions),
        ("linked-text", "Linked Text", TextCursor, extensions),
        ("corner-label", "Corner Label", BadgeCheck, extensions),
        ("nav-stack", "Nav Stack", Layers, extensions),
        ("surface", "Surface", SquareStack, extensions),
    }
    instruments "Instruments" {
        ("board", "Board", LayoutGrid, extensions),
        ("lamp", "Lamp", CircleDot, extensions),
        ("meter", "Meter", Gauge, extensions),
        ("plate", "Plate", PanelTop, extensions),
        ("readout", "Readout", Hash, extensions),
    }
}
