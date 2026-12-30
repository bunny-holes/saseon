//! The numbers here against `web/`'s, and how a theme is paired and set.

use std::collections::{BTreeSet, HashMap};

use gpui::{Hsla, WindowAppearance};

use crate::theme::{
    ActiveTheme as _, Chamfer, DISPLAY, Dot, Fade, Hatch, Lift, Oklch, Pace, Role, SANS, STENCIL,
    Scheme, Shade, Step, Stroke, Theme, ThemeMode, Token, oklch,
};

const LOOKS: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];

/// Each scheme's web side, as `web/themes/` writes it.
const WEB: [(&Scheme, &str); 6] = [
    (&Scheme::SASEON, include_str!("../../web/themes/saseon.css")),
    (
        &Scheme::JIKSEON,
        include_str!("../../web/themes/jikseon.css"),
    ),
    (
        &Scheme::GOKSEON,
        include_str!("../../web/themes/gokseon.css"),
    ),
    (
        &Scheme::NEUNGSEON,
        include_str!("../../web/themes/neungseon.css"),
    ),
    (
        &Scheme::SILSEON,
        include_str!("../../web/themes/silseon.css"),
    ),
    (
        &Scheme::GWANGSEON,
        include_str!("../../web/themes/gwangseon.css"),
    ),
];

/// The tokens every part reads on the web, paired the way `Theme::new` pairs them.
const LINE_CSS: &str = include_str!("../../web/line.css");

/// A stylesheet's `--color-…` declarations by name, the name without `--color-`.
fn declarations(css: &str) -> HashMap<&str, &str> {
    css.lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("--color-")?
                .strip_suffix(';')?
                .split_once(": ")
        })
        .collect()
}

/// A declared colour, followed through `var(--color-…)` to the `oklch(…)` it comes to.
fn resolve(declared: &HashMap<&str, &str>, name: &str) -> Oklch {
    let value = declared
        .get(name)
        .unwrap_or_else(|| panic!("--color-{name} is declared"));
    if let Some(other) = value
        .strip_prefix("var(--color-")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return resolve(declared, other);
    }
    let numbers: Vec<f32> = value
        .strip_prefix("oklch(")
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or_else(|| panic!("--color-{name} is a var or an oklch, not {value}"))
        .split(' ')
        .map(|number| number.parse().expect("oklch takes numbers"))
        .collect();
    let [l, c, h] = *numbers.as_slice() else {
        panic!("--color-{name} has three numbers");
    };
    oklch(l, c, h)
}

#[test]
fn the_web_writes_each_scheme_in_the_same_numbers() {
    assert_eq!(
        WEB.map(|(scheme, _)| scheme.name()),
        Scheme::ALL.map(Scheme::name)
    );
    for (scheme, css) in WEB {
        let name = scheme.name();
        assert!(
            css.contains(&format!("[data-theme=\"{name}\"]")),
            "{name}.css is taken with data-theme=\"{name}\""
        );
        let declared = declarations(css);
        assert_eq!(
            declared.len(),
            Role::ALL.len() * (2 * Shade::ALL.len() + 2),
            "{name}.css declares the seven roles' shades and contrasts, and nothing else"
        );
        for role in Role::ALL {
            let role_name = role.name();
            let palette = scheme.palette(role);
            for shade in Shade::ALL {
                let number = shade.number();
                assert_eq!(
                    resolve(&declared, &format!("{role_name}-{number}")),
                    palette.shade(shade),
                    "{name}: --color-{role_name}-{number}"
                );
                assert_eq!(
                    resolve(&declared, &format!("{role_name}-contrast-{number}")),
                    palette.contrast(shade),
                    "{name}: --color-{role_name}-contrast-{number}"
                );
            }
        }
    }
}

/// A token of `line.css`: the role it is taken from, whether it is that role's contrast colour, and the shade it takes
/// in light and in dark.
struct CssToken<'a> {
    name: &'a str,
    role: Role,
    contrast: bool,
    light: Shade,
    dark: Shade,
}

/// A hover colour of `line.css`: `color-mix(in oklab, var(--{base}) {percent}%, var(--{other}))`.
struct CssMix<'a> {
    name: &'a str,
    base: &'a str,
    percent: u8,
    other: &'a str,
}

fn role_named(name: &str) -> Role {
    Role::ALL
        .into_iter()
        .find(|role| role.name() == name)
        .unwrap_or_else(|| panic!("line.css takes a role Skeleton has, not {name}"))
}

fn shade_numbered(number: &str) -> Shade {
    Shade::ALL
        .into_iter()
        .find(|shade| shade.number().to_string() == number)
        .unwrap_or_else(|| panic!("line.css takes a shade Skeleton has, not {number}"))
}

/// `{role}-{shade}` or `{role}-contrast-{shade}`, out of `var(--color-…)`.
fn one_shade(value: &str) -> (Role, bool, Shade) {
    let name = value
        .trim()
        .strip_prefix("var(--color-")
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or_else(|| panic!("a side of light-dark is a var(--color-…), not {value}"));
    match name.split('-').collect::<Vec<_>>().as_slice() {
        [role, "contrast", shade] => (role_named(role), true, shade_numbered(shade)),
        [role, shade] => (role_named(role), false, shade_numbered(shade)),
        _ => panic!("--color-{name} is a role's shade or its contrast"),
    }
}

/// The tokens `line.css` declares on `:root` and `[data-theme]`, and its hover mixes.
fn line_css() -> (Vec<CssToken<'static>>, Vec<CssMix<'static>>) {
    let block = LINE_CSS
        .split_once(":root,\n[data-theme] {")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(block, _)| block)
        .expect("line.css declares its tokens on :root and [data-theme]");
    let (mut tokens, mut mixes) = (Vec::new(), Vec::new());
    for line in block.lines() {
        let Some((name, value)) = line
            .trim()
            .strip_prefix("--")
            .and_then(|rest| rest.strip_suffix(';'))
            .and_then(|rest| rest.split_once(": "))
        else {
            continue;
        };
        if value.contains("rgb(0 0 0 / ") {
            // The black of a shadow, which a test of its own reads.
            continue;
        }
        if value.ends_with("%, transparent)") {
            // A colour let through, the field of dots, which a test of its own reads.
            continue;
        }
        if let Some(sides) = value
            .strip_prefix("light-dark(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let (light, dark) = sides
                .split_once(", ")
                .expect("light-dark takes two colours");
            let ((role, contrast, light), (dark_role, dark_contrast, dark)) =
                (one_shade(light), one_shade(dark));
            assert!(
                role == dark_role && contrast == dark_contrast,
                "--{name} takes one role in light and dark"
            );
            tokens.push(CssToken {
                name,
                role,
                contrast,
                light,
                dark,
            });
        } else if let Some(pairing) = value
            .strip_prefix("var(--color-")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            // Skeleton's pairing, `{role}-{light}-{dark}`, or one shade in both looks, `{role}-{shade}`: Skeleton
            // pairs 500 with no other.
            let (role, light, dark) = match pairing.split('-').collect::<Vec<_>>()[..] {
                [role, light, dark] => (role, light, dark),
                [role, shade] => (role, shade, shade),
                _ => panic!(
                    "--{name} is Skeleton's pairing of a role or one of its shades, not {pairing}"
                ),
            };
            tokens.push(CssToken {
                name,
                role: role_named(role),
                contrast: false,
                light: shade_numbered(light),
                dark: shade_numbered(dark),
            });
        } else if let Some(mix) = value
            .strip_prefix("color-mix(in oklab, var(--")
            .and_then(|rest| rest.strip_suffix("))"))
        {
            let (base, rest) = mix.split_once(") ").expect("the mix names its base");
            let (percent, other) = rest
                .split_once("%, var(--")
                .expect("the mix gives the base's share and the other colour");
            mixes.push(CssMix {
                name,
                base,
                percent: percent.parse().expect("a share is a whole percent"),
                other,
            });
        } else {
            panic!("--{name} is light-dark, a pairing or a mix, not {value}");
        }
    }
    (tokens, mixes)
}

fn token(theme: &Theme, name: &str) -> Hsla {
    theme
        .tokens()
        .into_iter()
        .find(|(token_name, _)| *token_name == name)
        .unwrap_or_else(|| panic!("the theme has a token named {name}"))
        .1
}

#[test]
fn the_web_sets_each_step_of_text_in_the_same_font_size_line_and_weight() {
    for step in Step::ALL {
        let font = match step.family() {
            STENCIL => "stencil",
            DISPLAY => "display",
            SANS => "sans",
            _ => "mono",
        };
        let written = format!(
            "@utility step-{} {{\n  font: {} {}px/{}px var(--font-{font});\n}}",
            step.name(),
            step.weight(),
            step.size(),
            step.line_height()
        );
        assert!(LINE_CSS.contains(&written), "line.css has {written}");
    }
}

#[test]
fn line_css_pairs_the_tokens_theme_new_pairs_in_light_and_in_dark() {
    let (tokens, mixes) = line_css();
    // The same tokens in both: line.css gives each a shade for light and for dark, and Theme has one token for both.
    let declared: BTreeSet<&str> = tokens.iter().map(|token| token.name).collect();
    let paired: BTreeSet<&str> = Token::ALL.into_iter().map(Token::name).collect();
    assert_eq!(declared, paired, "line.css and Theme have the same tokens");
    let utilities: BTreeSet<&str> = LINE_CSS
        .lines()
        .filter_map(|line| {
            let (name, value) = line.trim().strip_prefix("--color-")?.split_once(": ")?;
            (value == format!("var(--{name});")).then_some(name)
        })
        .collect();
    assert_eq!(utilities, declared, "Tailwind has a colour for every token");
    for css in &tokens {
        let pairing = Token::ALL
            .into_iter()
            .find(|token| token.name() == css.name)
            .expect("the token is declared on both sides")
            .pairing();
        assert_eq!(
            (pairing.role, pairing.contrast, pairing.light, pairing.dark),
            (css.role, css.contrast, css.light, css.dark),
            "--{} pairs as Token::pairing says",
            css.name
        );
    }

    for scheme in Scheme::ALL {
        for (look, look_name) in LOOKS {
            let theme = Theme::new(scheme, look);
            for css in &tokens {
                let shade = match look {
                    ThemeMode::Light => css.light,
                    ThemeMode::Dark => css.dark,
                };
                let expected = if css.contrast {
                    scheme.contrast(css.role, shade)
                } else {
                    scheme.color(css.role, shade)
                };
                assert_eq!(
                    token(&theme, css.name),
                    expected,
                    "{} {look_name}: --{} as line.css pairs it",
                    scheme.name(),
                    css.name
                );
            }
            assert_eq!(mixes.len(), 2, "line.css mixes the two hover colours");
            for mix in &mixes {
                let (base, other) = (token(&theme, mix.base), token(&theme, mix.other));
                let share = f32::from(100 - mix.percent) / 100.;
                assert_eq!(
                    theme.hover(base),
                    base.blend(other.opacity(share)),
                    "{} {look_name}: --{} takes {}% of --{}",
                    scheme.name(),
                    mix.name,
                    100 - mix.percent,
                    mix.other
                );
            }
        }
    }
}

/// What `line.css` gives the custom property `name`, without its semicolon.
fn declared(name: &str) -> &'static str {
    LINE_CSS
        .lines()
        .find_map(|line| line.trim().strip_prefix(name)?.strip_prefix(": "))
        .unwrap_or_else(|| panic!("line.css declares {name}"))
        .trim_end_matches(';')
}

/// The custom properties `line.css` declares whose name starts with `prefix`, each once.
fn named(prefix: &str) -> BTreeSet<&'static str> {
    LINE_CSS
        .lines()
        .filter_map(|line| line.trim().split_once(": "))
        .filter_map(|(name, _)| name.strip_prefix(prefix))
        .collect()
}

#[test]
fn line_css_writes_the_steps_of_form() {
    let px = |name: String| declared(&name).trim_end_matches("px").parse::<f32>();
    for chamfer in Chamfer::ALL {
        assert_eq!(px(format!("--cut-{}", chamfer.name())), Ok(chamfer.px()));
    }
    assert_eq!(named("--cut-"), Chamfer::ALL.map(Chamfer::name).into());
    for lift in Lift::ALL {
        assert_eq!(px(format!("--lift-{}", lift.name())), Ok(lift.px()));
    }
    assert_eq!(named("--lift-"), Lift::ALL.map(Lift::name).into());
    for stroke in Stroke::ALL {
        assert_eq!(px(format!("--stroke-{}", stroke.name())), Ok(stroke.px()));
    }
    assert_eq!(named("--stroke-"), Stroke::ALL.map(Stroke::name).into());
    assert_eq!(px("--hatch-period".to_owned()), Ok(Hatch::PERIOD));
    assert_eq!(px("--hatch-line".to_owned()), Ok(Hatch::LINE));
    for dot in Dot::ALL {
        assert_eq!(
            declared(&format!("--dot-{}", dot.name())).parse(),
            Ok(dot.share())
        );
    }
    assert_eq!(named("--dot-"), Dot::ALL.map(Dot::name).into());
    for pace in Pace::ALL {
        assert_eq!(
            declared(&format!("--pace-{}", pace.name())),
            format!("{}ms", pace.ms())
        );
    }
    assert_eq!(named("--pace-"), Pace::ALL.map(Pace::name).into());
    for fade in Fade::ALL {
        assert_eq!(
            declared(&format!("--fade-{}", fade.name())).parse(),
            Ok(fade.share())
        );
    }
    assert_eq!(named("--fade-"), Fade::ALL.map(Fade::name).into());
}

#[test]
fn line_css_casts_the_black_the_theme_casts() {
    let written = |shadow: fn(&Theme) -> Hsla| {
        let [light, dark] = [ThemeMode::Light, ThemeMode::Dark].map(|mode| {
            let cast = shadow(&Theme::new(&Scheme::SASEON, mode));
            assert_eq!((cast.h, cast.s, cast.l), (0., 0., 0.), "a shadow is black");
            format!("rgb(0 0 0 / {})", cast.a)
        });
        format!("light-dark({light}, {dark})")
    };
    assert_eq!(declared("--shadow"), written(Theme::shadow));
    assert_eq!(declared("--deep-shadow"), written(Theme::deep_shadow));
}

#[test]
fn saseon_pairs_to_the_colours_the_line_language_was_drawn_in() {
    let hex = |color: Hsla| {
        let gpui::Rgba { r, g, b, .. } = color.to_rgb();
        let [r, g, b] = [r, g, b].map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8);
        format!("#{r:02x}{g:02x}{b:02x}")
    };
    let tokens = |theme: Theme| {
        [
            theme.ground(),
            theme.panel(),
            theme.panel2(),
            theme.ink(),
            theme.muted(),
            theme.hair(),
            theme.faint(),
            theme.accent(),
            theme.plate(),
            theme.onplate(),
            theme.onaccent(),
        ]
        .map(hex)
    };
    assert_eq!(
        tokens(Theme::new(&Scheme::SASEON, ThemeMode::Light)),
        [
            "#ece8e2", "#ffffff", "#f4f0ea", "#131110", "#6b655e", "#8f8880", "#dcd6cd", "#f5a34d",
            "#131110", "#ffffff", "#180f09",
        ]
    );
    assert_eq!(
        tokens(Theme::new(&Scheme::SASEON, ThemeMode::Dark)),
        [
            "#131110", "#1f1c1a", "#2f2a27", "#ffffff", "#aca59d", "#8f8880", "#2f2a27", "#f8b162",
            "#ffffff", "#131110", "#180f09",
        ]
    );
}

#[test]
fn every_palette_runs_from_light_to_dark() {
    for scheme in Scheme::ALL {
        for role in Role::ALL {
            let palette = scheme.palette(role);
            let lightness = Shade::ALL.map(|shade| palette.shade(shade).lightness());
            assert!(
                lightness.windows(2).all(|pair| pair[0] > pair[1]),
                "{}: {} darkens shade by shade",
                scheme.name(),
                role.name()
            );
        }
    }
}

#[test]
fn a_pair_takes_its_first_shade_in_light_and_its_second_in_dark() {
    let scheme = &Scheme::SILSEON;
    let pair = |look| Theme::new(scheme, look).pair(Role::Error, Shade::S600, Shade::S400);
    assert_eq!(
        pair(ThemeMode::Light),
        scheme.color(Role::Error, Shade::S600)
    );
    assert_eq!(
        pair(ThemeMode::Dark),
        scheme.color(Role::Error, Shade::S400)
    );
}

#[test]
fn a_vibrant_appearance_is_the_look_it_is_vibrant_in() {
    assert_eq!(ThemeMode::from(WindowAppearance::Light), ThemeMode::Light);
    assert_eq!(
        ThemeMode::from(WindowAppearance::VibrantLight),
        ThemeMode::Light
    );
    assert_eq!(ThemeMode::from(WindowAppearance::Dark), ThemeMode::Dark);
    assert_eq!(
        ThemeMode::from(WindowAppearance::VibrantDark),
        ThemeMode::Dark
    );
}

#[gpui::test]
fn the_theme_takes_the_windows_look_unless_one_is_held(cx: &mut gpui::TestAppContext) {
    let window = cx.add_empty_window();
    let theme = |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.theme());
    // The test window's look is light.
    window.update(|window, cx| Theme::sync_system_appearance(&Scheme::SILSEON, None, window, cx));
    assert_eq!(
        theme(window),
        Theme::new(&Scheme::SILSEON, ThemeMode::Light)
    );
    window.update(|window, cx| {
        Theme::sync_system_appearance(&Scheme::SILSEON, Some(ThemeMode::Dark), window, cx);
    });
    assert_eq!(theme(window), Theme::new(&Scheme::SILSEON, ThemeMode::Dark));
}

#[gpui::test]
fn a_held_look_is_kept_until_it_is_let_go(cx: &mut gpui::TestAppContext) {
    let window = cx.add_empty_window();
    let theme = |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.theme());
    // The test window's look is light.
    window.update(|window, cx| {
        Theme::sync_system_appearance(&Scheme::GWANGSEON, None, window, cx);
    });
    window.update(|window, cx| Theme::change(ThemeMode::Dark, Some(window), cx));
    assert_eq!(
        theme(window),
        Theme::new(&Scheme::GWANGSEON, ThemeMode::Dark)
    );
    window.update(|window, cx| Theme::change(None, Some(window), cx));
    assert_eq!(
        theme(window),
        Theme::new(&Scheme::GWANGSEON, ThemeMode::Light)
    );
}

/// GPUI Kit's call: a look held with no window at hand, as from a menu or a setting.
#[gpui::test]
fn a_look_is_held_without_a_window(cx: &mut gpui::TestAppContext) {
    let window = cx.add_empty_window();
    window.update(|window, cx| {
        Theme::sync_system_appearance(&Scheme::SASEON, None, window, cx);
    });
    cx.update(|cx| Theme::change(ThemeMode::Dark, None, cx));
    assert_eq!(
        cx.update(|cx| *cx.theme()),
        Theme::new(&Scheme::SASEON, ThemeMode::Dark)
    );
}

#[gpui::test]
fn the_window_is_followed_again_only_while_no_look_is_held(cx: &mut gpui::TestAppContext) {
    use crate::theme::appearance::set_theme;

    let window = cx.add_empty_window();
    let theme = |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.theme());
    window.update(|window, cx| {
        Theme::sync_system_appearance(&Scheme::SASEON, Some(ThemeMode::Dark), window, cx);
    });
    // What the observer does when the system's look changes: GPUI 0.3.0 keeps the change it can simulate to itself.
    window.update(|window, cx| set_theme(&Scheme::SASEON, window, cx));
    assert_eq!(theme(window), Theme::new(&Scheme::SASEON, ThemeMode::Dark));
    window.update(|window, cx| Theme::change(None, Some(window), cx));
    window.update(|window, cx| set_theme(&Scheme::SASEON, window, cx));
    assert_eq!(theme(window), Theme::new(&Scheme::SASEON, ThemeMode::Light));
}

/// What is told by it alone would need 3:1; a field is there to say nothing stands in it, and is quieter.
#[test]
fn a_field_of_dots_is_the_hair_at_a_third_in_the_crate_and_on_the_web() {
    let theme = Theme::new(&Scheme::SASEON, ThemeMode::Dark);
    assert_eq!(theme.field(), theme.hair().opacity(0.34));
    assert_eq!(
        declared("--field"),
        "color-mix(in oklab, var(--hair) 34%, transparent)"
    );
}

#[test]
fn what_stands_on_the_plate_is_drawn_in_the_other_look_on_this_looks_plate() {
    for scheme in Scheme::ALL {
        for (look, other) in [
            (ThemeMode::Light, ThemeMode::Dark),
            (ThemeMode::Dark, ThemeMode::Light),
        ] {
            let theme = Theme::new(scheme, look);
            let on = theme.inverted();
            assert_eq!((on.scheme(), on.mode()), (theme.scheme(), other));
            assert_eq!(on.panel(), theme.plate());
            assert_eq!(on.ink(), theme.onplate());
            assert_eq!(on.muted(), Theme::new(scheme, other).muted());
            // What floats over the window does not stand on the plate, however many plates are under it.
            assert_eq!(on.floating(), theme);
            assert_eq!(on.inverted().floating(), theme);
            assert_eq!(on.inverted().panel(), on.plate());
            assert_eq!(theme.floating(), theme);
        }
    }
}

/// An app that draws its windows again when its theme changes would do so in every frame that draws a chosen row, were
/// the row's look a change of the theme.
#[gpui::test]
fn a_look_a_part_is_drawn_in_is_no_change_of_the_theme(cx: &mut gpui::TestAppContext) {
    let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
    let heard = std::rc::Rc::new(std::cell::Cell::new(0));
    cx.update(|cx| {
        cx.set_global(theme);
        let heard = heard.clone();
        cx.observe_global::<Theme>(move |_| heard.set(heard.get() + 1))
            .detach();
    });
    let before = heard.get();
    cx.update(|cx| {
        theme.inverted().scope(cx, |cx| {
            assert_eq!(*cx.theme(), theme.inverted());
            // The last begun is the one drawn in, and the one before it comes back.
            theme.scope(cx, |cx| assert_eq!(*cx.theme(), theme));
            assert_eq!(*cx.theme(), theme.inverted());
        });
        assert_eq!(*cx.theme(), theme);
    });
    assert_eq!(
        heard.get(),
        before,
        "nothing that observes the theme hears of it"
    );
}

#[test]
fn the_plate_lightens_toward_the_panel_and_other_fills_darken_toward_the_ink() {
    let light = Theme::new(&Scheme::SASEON, ThemeMode::Light);
    assert_eq!(
        light.hover(light.plate()),
        light.plate().blend(light.panel().opacity(0.22))
    );
    assert_eq!(
        light.hover(light.accent()),
        light.accent().blend(light.ink().opacity(0.18))
    );
    assert_ne!(light.hover(light.plate()), light.plate());
}

#[test]
fn a_scheme_of_an_apps_own_pairs_as_saseons_do() {
    static MINE: Scheme = Scheme::new(
        "mine",
        crate::theme::palettes::BLUE,
        crate::theme::palettes::PAPER,
    )
    .error(crate::theme::palettes::ROSE);
    let theme = Theme::new(&MINE, ThemeMode::Dark);
    assert_eq!(theme.scheme().name(), "mine");
    assert_eq!(theme.accent(), MINE.color(Role::Primary, Shade::S400));
    assert_eq!(
        theme.error(),
        crate::theme::palettes::ROSE.shade(Shade::S400).to_hsla()
    );
    assert_eq!(
        theme.panel(),
        Theme::new(&Scheme::SASEON, ThemeMode::Dark).panel()
    );
}
