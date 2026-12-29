//! What each part is for, in nine groups. It is the one list of the parts: the gallery's library page opens a group at a
//! time, and the homepage reads [`Group::parts`] out of this file when it is built, for its list of parts and the list
//! beside each part's page. A part in no group or in two stops that build.

use saseon::icon::IconName;

use crate::parts::Part;

/// What a person looks for a part by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Group {
    Actions,
    Choices,
    Fields,
    Navigation,
    Overlays,
    Status,
    Data,
    Content,
    Layout,
}

impl Group {
    /// Every group, from what a person presses to what holds the rest.
    pub(crate) const ALL: [Self; 9] = [
        Self::Actions,
        Self::Choices,
        Self::Fields,
        Self::Navigation,
        Self::Overlays,
        Self::Status,
        Self::Data,
        Self::Content,
        Self::Layout,
    ];

    /// Its parts, the plain ones before those made of them.
    pub(crate) const fn parts(self) -> &'static [Part] {
        match self {
            Self::Actions => &[
                Part::Button,
                Part::ButtonGroup,
                Part::DropdownButton,
                Part::Toolbar,
                Part::Link,
                Part::LinkedText,
                Part::Clipboard,
                Part::Menu,
                Part::NativeMenu,
                Part::Command,
            ],
            Self::Choices => &[
                Part::Checkbox,
                Part::Radio,
                Part::Switch,
                Part::Toggle,
                Part::ToggleGroup,
                Part::Chip,
                Part::Select,
                Part::Combobox,
                Part::Slider,
                Part::Rating,
                Part::Calendar,
                Part::DatePicker,
                Part::TimeField,
                Part::ColorPicker,
            ],
            Self::Fields => &[
                Part::Input,
                Part::Textarea,
                Part::NumberInput,
                Part::OtpInput,
                Part::Editor,
                Part::Speech,
                Part::Form,
                Part::Questionnaire,
                Part::Setting,
            ],
            Self::Navigation => &[
                Part::Tabs,
                Part::Sidebar,
                Part::Breadcrumb,
                Part::Pagination,
                Part::Stepper,
                Part::NavStack,
            ],
            Self::Overlays => &[
                Part::Tooltip,
                Part::HoverCard,
                Part::Popover,
                Part::Dialog,
                Part::AlertDialog,
                Part::Sheet,
                Part::Notification,
            ],
            Self::Status => &[
                Part::Alert,
                Part::Badge,
                Part::Tag,
                Part::Lamp,
                Part::Readout,
                Part::Meter,
                Part::Progress,
                Part::ProgressCircle,
                Part::Spinner,
                Part::Skeleton,
                Part::Shimmer,
                Part::Empty,
                Part::LiveRegion,
            ],
            Self::Data => &[
                Part::ListItem,
                Part::List,
                Part::VirtualList,
                Part::Tree,
                Part::Table,
                Part::DescriptionList,
                Part::Chart,
                Part::Diff,
                Part::Board,
            ],
            Self::Content => &[
                Part::Label,
                Part::TextView,
                Part::Kbd,
                Part::Icon,
                Part::Avatar,
                Part::CornerLabel,
                Part::Surface,
                Part::Carousel,
                Part::Attachment,
                Part::Message,
                Part::MessageScroller,
            ],
            Self::Layout => &[
                Part::Card,
                Part::Plate,
                Part::GroupBox,
                Part::Separator,
                Part::Collapsible,
                Part::Accordion,
                Part::Scroll,
                Part::Resizable,
                Part::GridLayout,
                Part::Dock,
                Part::TitleBar,
                Part::StatusBar,
                Part::WindowBorder,
            ],
        }
    }

    /// Its name in an address and in `SASEON_GROUP`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Actions => "actions",
            Self::Choices => "choices",
            Self::Fields => "fields",
            Self::Navigation => "navigation",
            Self::Overlays => "overlays",
            Self::Status => "status",
            Self::Data => "data",
            Self::Content => "content",
            Self::Layout => "layout",
        }
    }

    /// Its name on the page.
    pub(crate) const fn title(self) -> &'static str {
        match self {
            Self::Actions => "Actions",
            Self::Choices => "Choices",
            Self::Fields => "Fields",
            Self::Navigation => "Navigation",
            Self::Overlays => "Overlays",
            Self::Status => "Status",
            Self::Data => "Data",
            Self::Content => "Content",
            Self::Layout => "Layout",
        }
    }

    /// What its parts have in common, in a line.
    pub(crate) const fn says(self) -> &'static str {
        match self {
            Self::Actions => "What a press sets going.",
            Self::Choices => "One of what is on offer, or a place in a range.",
            Self::Fields => "What a person types or says, and the forms it goes in.",
            Self::Navigation => "The way from one place of an app to another.",
            Self::Overlays => "What opens over the window, and goes again.",
            Self::Status => "How a thing is, how far along, how much.",
            Self::Data => "Many things of a kind, to go through and compare.",
            Self::Content => "Words, pictures and messages.",
            Self::Layout => "What holds the rest, up to the window itself.",
        }
    }

    /// What stands for it where there is no room for its name.
    pub(crate) const fn icon(self) -> IconName {
        match self {
            Self::Actions => IconName::Cursor,
            Self::Choices => IconName::CircleCheck,
            Self::Fields => IconName::Keycap,
            Self::Navigation => IconName::Map,
            Self::Overlays => IconName::Copy,
            Self::Status => IconName::Pulse,
            Self::Data => IconName::List,
            Self::Content => IconName::Image,
            Self::Layout => IconName::Layout,
        }
    }

    /// The group `name` names, if any does.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|group| group.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn each_group_has_its_own_name_and_each_part_one_group() {
        for group in Group::ALL {
            assert_eq!(Group::named(group.name()), Some(group));
        }
        assert_eq!(Group::named("no such group"), None);
        let mut seen = HashSet::new();
        for part in Part::all() {
            assert!(seen.insert(part.name()), "{} is in two groups", part.name());
        }
    }
}
