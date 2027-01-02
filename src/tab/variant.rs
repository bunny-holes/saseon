//! An ordinary bar and a dock use the same selection marks. A line stays in the
//! panel's ink, while a filled mark turns its contents over with the plate.

use gpui::{App, Axis, IntoElement as _, ParentElement as _, Styled as _, div, px};

use super::TabVariant;
use crate::button::toggle_group::CellMark;
use crate::draw::{Border, Chamfer, Cut, Outline, Stroke};
use crate::theme::ActiveTheme as _;

impl TabVariant {
    pub(crate) fn mark(
        self,
        axis: Axis,
        height: f32,
        joined: Option<Cut>,
        cx: &App,
    ) -> Option<CellMark> {
        let theme = cx.theme();
        let square = Outline::Cut(Cut::default());
        let inset = px(Stroke::Mark.px());
        let layer = div().absolute();
        let (layer, outline, inverted) = match self {
            Self::Tab => return None,
            Self::Outline => (
                layer
                    .inset(px(Stroke::Hair.px()))
                    .border_1()
                    .border_color(theme.edge()),
                square,
                false,
            ),
            Self::Pill | Self::Segmented => {
                let outline = if self == Self::Pill {
                    Outline::Rounded(height / 2.)
                } else if let Some(cut) = joined {
                    Outline::Cut(cut.grown(-Stroke::Mark.px()))
                } else {
                    // It lies in the case, whose corners it follows.
                    match Outline::current(cx, Chamfer::Key, true) {
                        Outline::Rounded(radius) => {
                            Outline::Rounded((radius - Stroke::Mark.px()).max(0.))
                        }
                        cut @ Outline::Cut(_) => cut,
                    }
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
                // Open the edge adjoining the page, keeping the cut at the far corner.
                let outline = Outline::current(cx, Chamfer::Key, true);
                let face = div().absolute().inset_0();
                let face = match axis {
                    Axis::Horizontal => face.bottom(px(-Stroke::Hair.px())),
                    Axis::Vertical => face.right(px(-Stroke::Hair.px())),
                };
                let frame = outline.plate(Some(theme.panel()), Some(Border::Solid(theme.edge())));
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
