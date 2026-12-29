//! Re-exported from `saseon-core`: see [`saseon_core::live_picture`].

pub use saseon_core::live_picture::*;

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
        Render, Styled as _, Window, div, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::SceneTest;

    /// A picture of four tiles of 64 pixels each, in a box as large as it, one half as wide and one too wide for it.
    struct Probe([Entity<LivePictureState>; 3]);

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let widths = [128., 64., 200.];
            div()
                .flex()
                .gap(px(8.))
                .children(self.0.iter().zip(widths).map(|(state, width)| {
                    div().debug_selector(move || format!("box-{width}")).child(
                        LivePicture::new(("picture", width as usize), state)
                            .w(px(width))
                            .h(px(128.)),
                    )
                }))
        }
    }

    fn picture() -> Picture {
        let tiles = [(0, 0), (64, 0), (0, 64), (64, 64)].map(|(left, top)| {
            let pixels = [0x20, 0x80, 0xff, 0xff].repeat(64 * 64);
            Tile::new(left, top, 64, 64, &pixels).expect("as many pixels as it says")
        });
        Picture::new(128, 128, tiles.to_vec())
    }

    #[test]
    fn its_tiles_stand_side_by_side_in_any_box() {
        let mut scene = SceneTest::new(Assets);
        insta::assert_snapshot!(
            "scene",
            scene.draw(size(px(420.), px(140.)), |window, cx| {
                let states = [(); 3].map(|()| {
                    cx.new(|cx| {
                        let mut state = LivePictureState::new(window, cx);
                        state.show(picture(), cx);
                        state
                    })
                });
                cx.new(|_| Probe(states))
            })
        );
    }
}
