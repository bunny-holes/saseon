//! An ordinary bar and a dock use the same selection marks. A line stays in the
//! panel's ink, while a filled mark turns its contents over with the plate.

use gpui::{App, Axis, IntoElement as _, ParentElement as _, Styled as _, div, px};

use super::TabVariant;
use crate::button::toggle_group::CellMark;
use crate::draw::{Border, Outline, Radius, Stroke};
use crate::theme::ActiveTheme as _;

impl TabVariant {
    pub(crate) fn mark(self, axis: Axis, height: f32, cx: &App) -> Option<CellMark> {
        let theme = cx.theme();
        let square = Outline::SQUARE;
        let inset = px(Stroke::Mark.px());
        let layer = div().absolute();
        let (layer, outline, inverted) = match self {
            Self::Tab => return None,
            Self::Outline => (
                layer
                    .inset(px(Stroke::Hair.px()))
                    .rounded(crate::draw::Radius::Key)
                    .border_1()
                    .border_color(theme.hair()),
                Outline::of(crate::draw::Radius::Key),
                false,
            ),
            Self::Pill | Self::Segmented => {
                // It lies in the case, whose corners it follows.
                let outline = if self == Self::Pill {
                    Outline(height / 2.)
                } else {
                    Outline::of(Radius::Key).inside(Stroke::Mark.px())
                };
                (
                    layer
                        .inset(inset)
                        .child(outline.plate(Some(theme.plate()), None)),
                    outline,
                    true,
                )
            }
            Self::Underline => {
                let rule = match axis {
                    Axis::Horizontal => layer.left_0().right_0().bottom_0().h(inset),
                    Axis::Vertical => layer.top_0().bottom_0().left_0().w(inset),
                };
                (rule.bg(theme.ink()), square, false)
            }
            Self::Folder => {
                // Open the edge adjoining the page, keeping the far corners round.
                let outline = Outline::of(Radius::Key);
                let face = div().absolute().inset_0();
                let face = match axis {
                    Axis::Horizontal => face.bottom(px(-Stroke::Hair.px())),
                    Axis::Vertical => face.right(px(-Stroke::Hair.px())),
                };
                let frame = outline.plate(Some(theme.panel()), Some(Border::Solid(theme.hair())));
                (
                    layer.inset_0().overflow_hidden().child(face.child(frame)),
                    outline,
                    false,
                )
            }
        };
        Some(CellMark {
            layer: layer.into_any_element(),
            outline,
            inverted,
        })
    }
}
