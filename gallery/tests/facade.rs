//! A downstream crate sees the same dependencies as the gallery. A test inside saseon would
//! also see the library's private GPUI dependency and miss broken paths in macro output.

use saseon::component::button::Button;
use saseon::prelude::*;
use saseon::{Action as _, App, TestAppContext, TestSupportExt as _, Window, actions, div};

actions!(
    example,
    [
        /// Opens this example.
        Open,
    ]
);
actions!([
    /// Closes this example.
    Close,
]);

#[derive(Clone, PartialEq, saseon::Action)]
#[action(namespace = example, no_register)]
struct Refresh;
saseon::register_action!(Refresh);

#[derive(IntoElement)]
struct Greeting;

impl RenderOnce for Greeting {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id("message")
            .child(Button::new("open").label("Open"))
            .test_support()
    }
}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Greeting
    }
}

#[derive(saseon::AppContext, VisualContext)]
struct Editor<'a> {
    #[app]
    app: &'a mut App,
    #[window]
    window: &'a mut Window,
}

#[saseon::test]
fn facade_registers_actions_and_renders_elements(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let open = cx
            .build_action("example::Open", None)
            .expect("namespaced action");
        assert!(open.partial_eq(&Open));
        assert_eq!(Close.name(), "Close");
        assert!(
            cx.build_action("example::Refresh", None)
                .expect("manual registration")
                .partial_eq(&Refresh)
        );
    });
    let (_, mut window) = saseon::test::open(cx, |_, _| Page);
    assert!(saseon::test::a11y_tree(&mut window).contains("Open"));
    window.update(|window, app| {
        let handle = window.window_handle();
        assert_eq!(Editor { app, window }.window_handle(), handle);
    });
}

mod kit_imports {
    use saseon::*;

    #[derive(Render)]
    struct EmptyView(&'static str);

    #[saseon::test(seeds(3, 5))]
    async fn glob_import_supports_async_tests(cx: &mut TestAppContext) {
        // The macro must not rewrite paths in strings supplied by the caller.
        let view = cx
            .spawn(|cx| async move { cx.update(|cx| cx.new(|_| EmptyView("::gpui::App"))) })
            .await;
        assert_eq!(
            view.read_with(cx, |view, _| view.0),
            concat!("::", "gpui", "::App")
        );
    }
}

#[saseon::property_test(config = saseon::proptest::test_runner::Config::with_cases(4))]
fn property_test_uses_the_facade(cx: &mut TestAppContext, value: u16) {
    let entity = cx.new(|_| value);
    assert_eq!(entity.read_with(cx, |n, _| *n), value);
}

#[derive(Default)]
struct Indicator(saseon::StyleRefinement);

#[cfg_attr(debug_assertions, saseon::derive_inspector_reflection)]
trait IndicatorStyle: Sized {
    fn style(&mut self) -> &mut saseon::StyleRefinement;
    saseon::visibility_style_methods!();
}

impl IndicatorStyle for Indicator {
    fn style(&mut self) -> &mut saseon::StyleRefinement {
        &mut self.0
    }
}

#[test]
fn style_macros_use_the_same_types_as_the_root() {
    let indicator = Indicator::default().invisible();
    assert_eq!(indicator.0.visibility, Some(saseon::Visibility::Hidden));
    #[cfg(debug_assertions)]
    {
        let show = indicator_style_reflection::find_method::<Indicator>("visible")
            .expect("the reflection macro sees the generated methods");
        assert_eq!(
            show.invoke(indicator).0.visibility,
            Some(saseon::Visibility::Visible)
        );
    }
}

mod components {
    // No trait imports. The component macros and the nested IntoElement derive
    // must both find the caller's one UI dependency.
    saseon::component::icon_named!(AppIcon, "tests/icon-fixtures", [Copy, Debug, PartialEq, Eq]);

    impl saseon::RenderOnce for AppIcon {
        fn render(self, _: &mut saseon::Window, _: &mut saseon::App) -> impl saseon::IntoElement {
            saseon::component::Icon::new(self)
        }
    }

    #[derive(saseon::component::plot::IntoPlot)]
    struct Marker<T>(T)
    where
        T: Copy + 'static;

    impl<T: Copy + 'static> saseon::plot::Plot for Marker<T> {
        fn paint(
            &mut self,
            bounds: saseon::Bounds<saseon::Pixels>,
            window: &mut saseon::Window,
            _: &mut saseon::App,
        ) {
            window.paint_quad(saseon::fill(bounds, window.text_style().color));
        }
    }

    #[test]
    fn application_icons_and_plots_use_the_same_element_trait() {
        fn element(_: impl saseon::IntoElement) {}
        let clock = AppIcon::Icon24Hour;
        element(clock);
        element(Marker(1_u8));
        assert_eq!(
            saseon::component::IconNamed::path(clock),
            "icons/24-hour.svg"
        );
        assert_eq!(
            saseon::component::IconNamed::path(AppIcon::ArrowRight),
            "icons/arrow-right.svg"
        );
    }
}
