// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/input/content_type.rs and input.rs.
// Changed by saseon: the content type's mapping, the role, and the default and spelling context menus are public, for
// saseon's `Input` to call; the menus' words are English where Kit looked them up, and Cut, Copy, Paste and Select All
// may be the caller's (`EditWords`); the two menus take any `ContextMenuItems`, so saseon's `NativeMenu` too; Kit's
// tests, which need its `init`, are left out.

//! What an input holds and the menu a right press opens on it, as GPUI Kit has them: [`InputContentType`],
//! [`default_context_menu`] and [`spelling_context_menu`].

use gpui::SharedString;
use gpui::{Role, Window};
use gpui_base::RoleOverride;
use gpui_base::input::{InputContextMenuCapabilities, NativeMenu};

/// What an input holds, so the system offers what fits: saved names, addresses, one-time codes, passwords.
///
/// These variants mirror Swift's text content types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputContentType {
    /// A person's full name.
    Name,
    /// A name prefix, such as Mr. or Dr.
    NamePrefix,
    /// A person's given name.
    GivenName,
    /// A person's middle name.
    MiddleName,
    /// A person's family name.
    FamilyName,
    /// A name suffix, such as Jr. or PhD.
    NameSuffix,
    /// A nickname.
    Nickname,
    /// A job title.
    JobTitle,
    /// An organization or company name.
    OrganizationName,
    /// A location name.
    Location,
    /// A full street address.
    FullStreetAddress,
    /// The first line of a street address.
    StreetAddressLine1,
    /// The second line of a street address.
    StreetAddressLine2,
    /// A city or locality.
    AddressCity,
    /// A state, province, or region.
    AddressState,
    /// A combined city and state.
    AddressCityAndState,
    /// A sublocality, district, or neighborhood.
    Sublocality,
    /// A country name.
    CountryName,
    /// A postal or ZIP code.
    PostalCode,
    /// A telephone number.
    TelephoneNumber,
    /// An email address.
    EmailAddress,
    /// A URL.
    Url,
    /// A credit card number.
    CreditCardNumber,
    /// The full name on a credit card.
    CreditCardName,
    /// The given name on a credit card.
    CreditCardGivenName,
    /// The middle name on a credit card.
    CreditCardMiddleName,
    /// The family name on a credit card.
    CreditCardFamilyName,
    /// The security code on a credit card.
    CreditCardSecurityCode,
    /// A credit card expiration date.
    CreditCardExpiration,
    /// A credit card expiration month.
    CreditCardExpirationMonth,
    /// A credit card expiration year.
    CreditCardExpirationYear,
    /// A credit card type.
    CreditCardType,
    /// A username or account identifier.
    Username,
    /// The password for the account identified by the username field.
    Password,
    /// A new password, such as during sign up or password reset.
    NewPassword,
    /// A one-time verification code.
    OneTimeCode,
    /// A parcel shipment tracking number.
    ShipmentTrackingNumber,
    /// An airline flight number.
    FlightNumber,
    /// A date, time, or duration.
    DateTime,
    /// A birthdate.
    Birthdate,
    /// A birthdate day.
    BirthdateDay,
    /// A birthdate month.
    BirthdateMonth,
    /// A birthdate year.
    BirthdateYear,
    /// An eSIM EID.
    CellularEid,
    /// A cellular IMEI.
    CellularImei,
}

impl InputContentType {
    /// The name macOS gives the type (`NSTextContentType`), if it has one.
    #[cfg(target_os = "macos")]
    pub const fn ns_text_content_type(self) -> Option<&'static str> {
        match self {
            Self::Name => Some("name"),
            Self::NamePrefix => Some("honorific-prefix"),
            Self::GivenName => Some("given-name"),
            Self::MiddleName => Some("additional-name"),
            Self::FamilyName => Some("family-name"),
            Self::NameSuffix => Some("honorific-suffix"),
            Self::Nickname => Some("nickname"),
            Self::JobTitle => Some("organization-title"),
            Self::OrganizationName => Some("organization"),
            Self::Location => Some("location"),
            Self::FullStreetAddress => Some("street-address"),
            Self::StreetAddressLine1 => Some("address-line1"),
            Self::StreetAddressLine2 => Some("address-line2"),
            Self::AddressCity => Some("address-level2"),
            Self::AddressState => Some("address-level1"),
            Self::AddressCityAndState => Some("address-level1+2"),
            Self::Sublocality => Some("address-level3"),
            Self::CountryName => Some("country-name"),
            Self::PostalCode => Some("postal-code"),
            Self::TelephoneNumber => Some("tel"),
            Self::EmailAddress => Some("email"),
            Self::Url => Some("url"),
            Self::CreditCardNumber => Some("cc-number"),
            Self::CreditCardName => Some("cc-name"),
            Self::CreditCardGivenName => Some("cc-given-name"),
            Self::CreditCardMiddleName => Some("cc-additional-name"),
            Self::CreditCardFamilyName => Some("cc-family-name"),
            Self::CreditCardSecurityCode => Some("cc-csc"),
            Self::CreditCardExpiration => Some("cc-exp"),
            Self::CreditCardExpirationMonth => Some("cc-exp-month"),
            Self::CreditCardExpirationYear => Some("cc-exp-year"),
            Self::CreditCardType => Some("cc-type"),
            Self::Username => Some("username"),
            Self::Password => Some("password"),
            Self::NewPassword => Some("new-password"),
            Self::OneTimeCode => Some("one-time-code"),
            Self::ShipmentTrackingNumber => Some("shipment-tracking-number"),
            Self::FlightNumber => Some("flight-number"),
            Self::DateTime => Some("date-time"),
            Self::Birthdate => Some("bday"),
            Self::BirthdateDay => Some("bday-day"),
            Self::BirthdateMonth => Some("bday-month"),
            Self::BirthdateYear => Some("bday-year"),
            Self::CellularEid | Self::CellularImei => None,
        }
    }
}

/// Tells the OS what the focused input is used for, to let the autofill offer
/// the matched value.
///
/// The `editable` is false when the input is `disabled` or `readonly`, in that
/// case the autofill has nothing to fill in, so the content type is not synced.
pub fn sync_native_content_type(
    window: &mut Window,
    content_type: Option<InputContentType>,
    editable: bool,
) {
    if !editable {
        return;
    }

    #[cfg(all(target_os = "macos", not(test)))]
    gpui_base::input::set_text_content_type(
        window,
        content_type.and_then(InputContentType::ns_text_content_type),
    );

    #[cfg(any(not(target_os = "macos"), test))]
    let _ = (window, content_type);
}

/// The role assistive technology reads an input by: `role` when the app gave one, or what its content type says.
pub fn accessibility_role(
    is_multi_line: bool,
    content_type: Option<InputContentType>,
    role: RoleOverride,
) -> Option<Role> {
    role.resolve(|| {
        if is_multi_line {
            return Role::MultilineTextInput;
        }

        match content_type {
            None => Role::TextInput,
            Some(InputContentType::TelephoneNumber) => Role::PhoneNumberInput,
            Some(InputContentType::EmailAddress) => Role::EmailInput,
            Some(InputContentType::Url) => Role::UrlInput,
            Some(InputContentType::Password | InputContentType::NewPassword) => Role::PasswordInput,
            Some(InputContentType::DateTime) => Role::DateTimeInput,
            Some(InputContentType::Birthdate) => Role::DateInput,
            Some(
                InputContentType::Name
                | InputContentType::NamePrefix
                | InputContentType::GivenName
                | InputContentType::MiddleName
                | InputContentType::FamilyName
                | InputContentType::NameSuffix
                | InputContentType::Nickname
                | InputContentType::JobTitle
                | InputContentType::OrganizationName
                | InputContentType::Location
                | InputContentType::FullStreetAddress
                | InputContentType::StreetAddressLine1
                | InputContentType::StreetAddressLine2
                | InputContentType::AddressCity
                | InputContentType::AddressState
                | InputContentType::AddressCityAndState
                | InputContentType::Sublocality
                | InputContentType::CountryName
                | InputContentType::PostalCode
                | InputContentType::CreditCardNumber
                | InputContentType::CreditCardName
                | InputContentType::CreditCardGivenName
                | InputContentType::CreditCardMiddleName
                | InputContentType::CreditCardFamilyName
                | InputContentType::CreditCardSecurityCode
                | InputContentType::CreditCardExpiration
                | InputContentType::CreditCardExpirationMonth
                | InputContentType::CreditCardExpirationYear
                | InputContentType::CreditCardType
                | InputContentType::Username
                | InputContentType::OneTimeCode
                | InputContentType::ShipmentTrackingNumber
                | InputContentType::FlightNumber
                | InputContentType::BirthdateDay
                | InputContentType::BirthdateMonth
                | InputContentType::BirthdateYear
                | InputContentType::CellularEid
                | InputContentType::CellularImei,
            ) => Role::TextInput,
        }
    })
}

/// Whether assistive technology may read the input's text: not a password's.
pub fn exposes_accessibility_value(content_type: Option<InputContentType>) -> bool {
    !matches!(
        content_type,
        Some(InputContentType::Password | InputContentType::NewPassword)
    )
}

/// A menu an input's items are added to: the behaviour layer's model, or the design layer's menu the system draws.
pub trait ContextMenuItems: Sized {
    /// A command that sends `action`.
    #[must_use]
    fn menu(self, label: impl Into<SharedString>, action: Box<dyn gpui::Action>) -> Self;
    /// A command that sends `action`, greyed while `disabled`.
    #[must_use]
    fn menu_with_disabled(
        self,
        label: impl Into<SharedString>,
        disabled: bool,
        action: Box<dyn gpui::Action>,
    ) -> Self;
    /// A line between groups.
    #[must_use]
    fn separator(self) -> Self;
}

impl ContextMenuItems for NativeMenu {
    fn menu(self, label: impl Into<SharedString>, action: Box<dyn gpui::Action>) -> Self {
        NativeMenu::menu(self, label, action)
    }

    fn menu_with_disabled(
        self,
        label: impl Into<SharedString>,
        disabled: bool,
        action: Box<dyn gpui::Action>,
    ) -> Self {
        NativeMenu::menu_with_disabled(self, label, disabled, action)
    }

    fn separator(self) -> Self {
        NativeMenu::separator(self)
    }
}

/// The words of the commands an input's menus show, English until the app gives its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditWords {
    /// Cut.
    pub cut: SharedString,
    /// Copy.
    pub copy: SharedString,
    /// Paste.
    pub paste: SharedString,
    /// Select All.
    pub select_all: SharedString,
}

impl Default for EditWords {
    fn default() -> Self {
        Self {
            cut: SharedString::new_static("Cut"),
            copy: SharedString::new_static("Copy"),
            paste: SharedString::new_static("Paste"),
            select_all: SharedString::new_static("Select All"),
        }
    }
}

/// Append the input's built-in context menu items to `menu` and return it.
///
/// A custom context menu, which starts from an empty menu, uses this to keep
/// the default items after its own; read `capabilities` from the state with
/// `context_menu_capabilities()`.
pub fn default_context_menu<M: ContextMenuItems>(
    menu: M,
    capabilities: InputContextMenuCapabilities,
) -> M {
    context_menu_in(&EditWords::default(), menu, capabilities)
}

/// [`default_context_menu`] with Cut, Copy, Paste and Select All in `words`.
pub fn context_menu_in<M: ContextMenuItems>(
    words: &EditWords,
    mut menu: M,
    capabilities: InputContextMenuCapabilities,
) -> M {
    let enabled = !capabilities.is_disabled();
    // A read-only input can still navigate the code, it only
    // rejects the items that would change the text.
    let editable = enabled && !capabilities.is_readonly();
    if capabilities.is_code_editor() {
        menu = menu
            .menu_with_disabled(
                "Go to Definition",
                !(enabled && capabilities.has_definition()),
                Box::new(gpui_base::input::GoToDefinition),
            )
            .menu_with_disabled(
                "Show Code Actions",
                !(editable && capabilities.has_code_actions()),
                Box::new(gpui_base::input::ToggleCodeActions),
            )
            .separator();
    }
    menu.menu_with_disabled(
        words.cut.clone(),
        !(editable && capabilities.is_copyable()),
        Box::new(gpui_base::input::Cut),
    )
    .menu_with_disabled(
        words.copy.clone(),
        !capabilities.is_copyable(),
        Box::new(gpui_base::input::Copy),
    )
    // Offered whenever the text can change, without peeking
    // at the clipboard: the synchronous read is always empty
    // on the web, and an empty clipboard pastes nothing.
    .menu_with_disabled(
        words.paste.clone(),
        !editable,
        Box::new(gpui_base::input::Paste),
    )
    .separator()
    .menu(
        words.select_all.clone(),
        Box::new(gpui_base::input::SelectAll),
    )
}

/// Append what can be done about `misspelling` to `menu` and return it: each
/// of the spell checker's guesses, which replaces the word, then Learn
/// Spelling. With no misspelling, `menu` is returned as it was.
///
/// The built-in context menu begins with these; a custom one reads the word
/// it was opened on with `context_menu_misspelling()`.
pub fn spelling_context_menu<M: ContextMenuItems>(
    mut menu: M,
    misspelling: Option<&gpui_base::input::Misspelling>,
) -> M {
    let Some(misspelling) = misspelling else {
        return menu;
    };
    if misspelling.guesses.is_empty() {
        menu = menu.menu_with_disabled(
            "No Guesses Found",
            true,
            Box::new(gpui_base::input::LearnSpelling),
        );
    }
    for guess in &misspelling.guesses {
        menu = menu.menu(
            guess.clone(),
            Box::new(gpui_base::input::CorrectSpelling {
                replacement: guess.clone(),
            }),
        );
    }
    menu.separator()
        .menu("Learn Spelling", Box::new(gpui_base::input::LearnSpelling))
        .separator()
}
