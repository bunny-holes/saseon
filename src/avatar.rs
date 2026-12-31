//! A person's picture, or their initials when there is none.

use gpui::{
    AnyElement, App, ElementId, ImageSource, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, StyledImage as _, Window, div, prelude::FluentBuilder as _, svg,
};
use gpui_base as base;

use crate::icon::IconName;
use crate::styled::StyledExt as _;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::sized;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Sizable, component::Size};

/// How wide a side of an avatar is at `size`.
fn side(size: Size) -> f32 {
    match size {
        Size::XSmall => 20.,
        Size::Small => 24.,
        Size::Large => 40.,
        Size::Medium => 32.,
        // A side given in pixels is that side, as GPUI Kit's avatar takes it.
        Size::Size(given) => f32::from(given),
    }
}

/// The initials of `name`: the first letter of its first two words, in capitals.
fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// GPUI Kit's `Avatar` in saseon's lines, on the behaviour layer's avatar: a square that shows a person's picture
/// ([`Self::src`]), or else their initials ([`Self::name`]) in the mono face on `panel2`, or else a glyph
/// ([`Self::placeholder`], a person unless told), edged with the hair. It is read to assistive technology as an image
/// named by [`Self::name`]. Sizable: 20, 24, 32 (the default) and 40px.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::avatar::Avatar;
///
/// # fn view() -> impl IntoElement {
/// Avatar::new().name("Ada Lovelace")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Avatar {
    src: Option<ImageSource>,
    name: Option<SharedString>,
    placeholder: SharedString,
    size: Size,
    style: gpui::StyleRefinement,
    selector: Option<String>,
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

impl Avatar {
    /// An avatar with nothing to show yet but its glyph.
    pub fn new() -> Self {
        Self {
            src: None,
            name: None,
            placeholder: IconName::User.path().into(),
            size: Size::Medium,
            style: gpui::StyleRefinement::default(),
            selector: None,
        }
    }

    /// The name a test finds it by, as GPUI's `debug_selector`, in place of `avatar`.
    #[must_use]
    pub fn debug_selector(mut self, selector: impl FnOnce() -> String) -> Self {
        self.selector = Some(selector());
        self
    }

    /// The person's picture, filling the square.
    #[must_use]
    pub fn src(mut self, source: impl Into<ImageSource>) -> Self {
        self.src = Some(source.into());
        self
    }

    /// The person's name: their initials stand in for a picture, and assistive technology reads it.
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The glyph shown with neither a picture nor a name.
    #[must_use]
    pub fn placeholder(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.placeholder = crate::icon::glyph(icon);
        self
    }
}

impl Sizable for Avatar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Avatar {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let side = side(self.size);
        let fallback = base::AvatarFallback::new()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .fill(Fill::Panel2, &theme)
            .child(
                match self
                    .name
                    .as_deref()
                    .map(initials)
                    .filter(|it| !it.is_empty())
                {
                    Some(letters) => div()
                        .step(if side < 32. { Step::Small } else { Step::Mono })
                        .font_family(crate::theme::MONO)
                        .tone(Tone::Ink, &theme)
                        .child(letters)
                        .into_any_element(),
                    None => svg()
                        .path(self.placeholder)
                        .size(sized(self.size, side * 0.6))
                        .text_color(theme.muted())
                        .into_any_element(),
                },
            );
        let avatar = base::Avatar::new()
            .size(sized(self.size, side))
            .flex_none()
            .overflow_hidden()
            .border_1()
            .border_color(theme.hair())
            .refine_style(&self.style)
            .fallback(fallback)
            .when_some(self.src, |avatar, src| {
                avatar.image(
                    base::AvatarImage::new(src)
                        .size_full()
                        .object_fit(gpui::ObjectFit::Cover),
                )
            });
        let name = self.name.unwrap_or_default();
        div()
            .id(ElementId::Name(format!("avatar: {name}").into()))
            .debug_selector(move || self.selector.unwrap_or_else(|| "avatar".to_owned()))
            .role(Role::Image)
            .when(!name.is_empty(), |host| host.aria_label(name))
            .flex_none()
            .child(avatar)
    }
}

/// GPUI Kit's `AvatarGroup` in saseon's lines: avatars in a row, each over the one before by a quarter of its side and
/// parted from it by a line of the panel. With [`Self::limit`] it shows that many and then a square that counts the
/// rest (`+3`), or, with [`Self::ellipsis`], an ellipsis.
#[derive(IntoElement)]
pub struct AvatarGroup {
    avatars: Vec<Avatar>,
    limit: Option<usize>,
    ellipsis: bool,
    size: Size,
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl AvatarGroup {
    /// A group with no one in it yet.
    pub fn new() -> Self {
        Self {
            avatars: Vec::new(),
            limit: None,
            ellipsis: false,
            size: Size::Medium,
        }
    }

    /// Adds an avatar at the end.
    #[must_use]
    pub fn child(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    /// Adds avatars at the end, in order.
    #[must_use]
    pub fn children(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }

    /// Shows at most `limit` avatars.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Ends a group cut short by its limit with an ellipsis rather than how many more there are.
    #[must_use]
    pub fn ellipsis(mut self) -> Self {
        self.ellipsis = true;
        self
    }
}

impl Sizable for AvatarGroup {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let side = side(self.size);
        let total = self.avatars.len();
        let shown = self.limit.unwrap_or(total).min(total);
        let each = self.size;
        let mut items: Vec<AnyElement> = self
            .avatars
            .into_iter()
            .take(shown)
            .enumerate()
            .map(|(ix, avatar)| {
                div()
                    .id(("avatar-group", ix))
                    .when(ix > 0, |item| item.ml(sized(self.size, -side / 4.)))
                    .border_2()
                    .border_color(theme.panel())
                    .child(avatar.with_size(each))
                    .into_any_element()
            })
            .collect();
        if shown < total {
            let more = total - shown;
            let words: SharedString = if self.ellipsis {
                "…".into()
            } else {
                format!("+{more}").into()
            };
            items.push(
                div()
                    .id(("avatar-group", shown))
                    .ml(sized(self.size, -side / 4.))
                    .border_2()
                    .border_color(theme.panel())
                    .child(crate::a11y::static_text(
                        "avatar-group-more",
                        format!("{more} more"),
                        div()
                            .size(sized(self.size, side))
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_1()
                            .border_color(theme.hair())
                            .fill(Fill::Panel2, &theme)
                            .step(Step::Small)
                            .tone(Tone::Muted, &theme)
                            .child(words),
                    ))
                    .into_any_element(),
            );
        }
        div()
            .debug_selector(|| "avatar-group".to_owned())
            .flex()
            .items_center()
            .children(items)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;
    use gpui::px;

    #[test]
    fn initials_are_the_first_letters_of_two_words() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("grace brewster hopper"), "GB");
        assert_eq!(initials("  "), "");
    }

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(8.))
                .size_full()
                .bg(cx.theme().panel())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(Avatar::new().name("Ada Lovelace").with_size(Size::XSmall))
                        .child(Avatar::new().name("Grace Hopper").with_size(Size::Small))
                        .child(Avatar::new().name("Alan Turing"))
                        .child(Avatar::new().with_size(Size::Large)),
                )
                .child(
                    AvatarGroup::new()
                        .children(
                            ["Ann Bell", "Cy Dunn", "Eve Fox", "Gus Hale", "Ivy Jones"]
                                .map(|name| Avatar::new().name(name)),
                        )
                        .limit(3),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (240., 110.), ["avatar", "avatar-group"]);
}
