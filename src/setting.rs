//! Settings, as GPUI Kit's `setting`: [`Settings`], a sidebar of [`SettingPage`]s (under the headings of
//! [`SettingSection`]s) with a search, beside the page on display; a page holds [`SettingGroup`]s, a group
//! [`SettingItem`]s, and an item a [`SettingField`], a switch, a checkbox, a number, a line of text, a menu of choices
//! or an element the app draws. Each field reads its value from the app and writes it back; one with a default can be
//! reset, and a page shows a button that resets what it shows while a setting differs. [`SettingsState`] opens the
//! settings at a page, reveals a setting by its id, or searches them, from outside.
//!
//! Drawn in the line language: the sidebar on the panel with its search field, each page's header over a hair line
//! with its title in the title step, each group a [`GroupBox`](crate::group_box::GroupBox) in the settings' variant,
//! each setting's title in the label step over what it says in the small muted step, its field at the end of its row
//! (under it on a page narrower than 480px). A revealed setting is tinted in the selection's fill.
//!
//! ```
//! use saseon::{App, SharedString};
//! use saseon::setting::{SettingField, SettingGroup, SettingItem, SettingPage, Settings};
//!
//! Settings::new("settings").page(SettingPage::new("General").group(
//!     SettingGroup::new().title("Appearance").item(
//!         SettingItem::new("Compact rows", SettingField::switch(|_: &App| true, |_: bool, _: &mut App| {}))
//!             .description("Draw lists closer together."),
//!     ),
//! ));
//! ```

mod field;
mod group;
mod item;
mod page;
mod settings;

pub use field::{
    AnySettingField, NumberFieldOptions, SettingField, SettingFieldElement, SettingFieldType,
};
pub use group::SettingGroup;
pub use item::SettingItem;
pub use page::SettingPage;
pub use settings::{RenderOptions, SelectIndex, SettingSection, Settings, SettingsState};

#[cfg(test)]
mod tests;
