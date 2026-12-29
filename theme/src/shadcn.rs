//! Import the colour variables of a shadcn theme. Only literal, opaque OKLCH values
//! of known variables in top-level `:root` and `.dark` blocks are read. Other rules,
//! including imports and Tailwind directives, are never applied or fetched.

use crate::{Oklch, Scheme, ThemeMode, Token, oklch};
use cssparser::{Delimiter, ParseError, ParseErrorKind, Parser};

type Parsed<T> = Result<T, ParseError<String>>;
type Values = [Option<Oklch>; Token::ALL.len()];

/// Give `base` the primary colour and ink of a stylesheet, plus any other supported
/// colours it names. Both `:root` and `.dark` must give `--primary` and
/// `--primary-foreground`. Background and foreground travel together as well.
/// Use the resulting scheme as a static, for example in a `LazyLock`.
///
/// The primary pair supplies `Accent`, `Signal` and `OnAccent`. Background and foreground
/// supply `Panel`, `Ink` and their reverse, `Plate` and `OnPlate`. The shadcn
/// hover surface (`--accent`) supplies `Panel2`, muted supplies `Ground`,
/// muted-foreground supplies `Muted`, and ring supplies `Ring`. All other
/// tokens keep their values in the base scheme. Check the resulting contrast
/// against the surfaces used in the app.
///
/// # Errors
///
/// Reports a missing pair or a malformed value of a supported variable.
pub fn import(base: &Scheme, css: &str) -> Result<Scheme, String> {
    let mut source = Parser::new(css);
    let mut light = [None; Token::ALL.len()];
    let mut dark = light;
    rules(&mut source, &mut light, &mut dark).map_err(|e| match e.kind {
        ParseErrorKind::Custom(message) => message,
        ParseErrorKind::Basic(problem) => {
            let at = source.current_source_location();
            format!(
                "CSS at line {} column {} — {problem}",
                at.line + 1,
                at.column
            )
        }
    })?;
    for (scope, values) in [(":root", light), (".dark", dark)] {
        if values[Token::Accent as usize].is_none() || values[Token::OnAccent as usize].is_none() {
            return Err(format!("{scope} needs --primary and --primary-foreground"));
        }
        if values[Token::Ink as usize].is_some() != values[Token::Panel as usize].is_some() {
            return Err(format!("{scope} needs both --foreground and --background"));
        }
    }
    let mut scheme = *base;
    for token in Token::ALL {
        let at = token as usize;
        if light[at].is_some() || dark[at].is_some() {
            scheme = scheme.with_token(
                token,
                light[at].unwrap_or_else(|| base.token(token, ThemeMode::Light)),
                dark[at].unwrap_or_else(|| base.token(token, ThemeMode::Dark)),
            );
        }
    }
    Ok(scheme)
}

fn rules(source: &mut Parser<'_>, light: &mut Values, dark: &mut Values) -> Parsed<()> {
    while !source.is_exhausted() {
        let stop = Delimiter::CurlyBracketBlock | Delimiter::Semicolon;
        let selector = source.parse_until_before(stop, |input| {
            let mode = if input.try_parse(Parser::expect_colon).is_ok()
                && input.try_parse(|p| p.expect_ident_matching("root")).is_ok()
            {
                Some(ThemeMode::Light)
            } else if input.try_parse(|p| p.expect_delim('.')).is_ok()
                && input.try_parse(|p| p.expect_ident_matching("dark")).is_ok()
            {
                Some(ThemeMode::Dark)
            } else {
                None
            };
            if input.is_exhausted() {
                Ok(mode)
            } else {
                skip(input)?;
                Ok(None)
            }
        })?;
        if source.try_parse(Parser::expect_semicolon).is_ok() {
            continue;
        }
        source.expect_curly_bracket_block()?;
        let values = match selector {
            Some(ThemeMode::Light) => &mut *light,
            Some(ThemeMode::Dark) => &mut *dark,
            _ => continue,
        };
        source.parse_nested_block(|block| {
            while !block.is_exhausted() {
                if block.try_parse(Parser::expect_semicolon).is_ok() {
                    continue;
                }
                let name = block.expect_ident_cloned()?;
                block.expect_colon()?;
                // The parser skips to the end of a block on error. Remember the
                // declaration now so the editor can point to the actual colour.
                let line = block.current_source_location().line + 1;
                block.parse_until_after(Delimiter::Semicolon, |value| {
                    let tokens: &[Token] = match &*name {
                        "--primary" => &[Token::Accent, Token::Signal],
                        "--primary-foreground" => &[Token::OnAccent],
                        "--background" => &[Token::Panel, Token::OnPlate],
                        "--foreground" => &[Token::Ink, Token::Plate],
                        "--muted" => &[Token::Ground],
                        "--muted-foreground" => &[Token::Muted],
                        "--accent" => &[Token::Panel2],
                        "--ring" => &[Token::Ring],
                        _ => return skip(value),
                    };
                    let colour = value.parse_entirely(colour).map_err(|_| {
                        ParseError::<String>::custom(format!(
                            "Line {line} — {name} needs an opaque oklch(L C H) value."
                        ))
                    })?;
                    for token in tokens {
                        values[*token as usize] = Some(colour);
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn skip(input: &mut Parser<'_>) -> Parsed<()> {
    while !input.is_exhausted() {
        input.next()?;
    }
    Ok(())
}

fn colour(input: &mut Parser<'_>) -> Parsed<Oklch> {
    input.expect_function_matching("oklch")?;
    input.parse_nested_block(|channels| {
        let l = channels
            .try_parse(Parser::expect_percentage)
            .or_else(|_| channels.expect_number())?;
        let c = channels.expect_number()?;
        let h = match channels.next()? {
            cssparser::Token::Number { value, .. } => *value,
            cssparser::Token::Dimension { value, unit, .. } if unit.eq_ignore_ascii_case("deg") => {
                *value
            }
            _ => return Err(ParseError::custom("expected a hue in degrees")),
        };
        if !(0.0..=1.0).contains(&l) || !c.is_finite() || c < 0. || !h.is_finite() {
            return Err(ParseError::custom("invalid OKLCH channel"));
        }
        Ok(oklch(l, c, h))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSS: &str = "
        @import 'unused.css';
        :root {
            --primary: oklch(0.5 0.11 174);
            --primary-foreground: oklch(1 0 0);
            --accent: oklch(90% 0.1 180deg);
            --radius: 0.6rem;
        }
        @theme inline { --color-primary: var(--primary); }
        .dark { --primary: oklch(.75 .1 155); --primary-foreground: oklch(.14 0 0) }
        .dark .card { --primary: oklch(.2 0 0); }
    ";

    #[test]
    fn a_pair_changes_with_the_mode_and_unspecified_colours_follow_the_scheme() {
        let base = Scheme::SILSEON;
        let scheme = import(&base, CSS).expect("two literal pairs");
        assert_eq!(
            scheme.token(Token::Accent, ThemeMode::Light),
            oklch(0.5, 0.11, 174.)
        );
        assert_eq!(
            scheme.token(Token::OnAccent, ThemeMode::Dark),
            oklch(0.14, 0., 0.)
        );
        assert_eq!(
            scheme.token(Token::Panel2, ThemeMode::Light),
            oklch(0.9, 0.1, 180.)
        );
        for token in Token::ALL {
            if !matches!(token, Token::Accent | Token::Signal | Token::OnAccent) {
                assert_eq!(
                    scheme.token(token, ThemeMode::Dark),
                    base.token(token, ThemeMode::Dark)
                );
            }
        }
    }

    #[test]
    fn bad_values_in_a_known_colour_and_half_pairs_fail_as_a_whole() {
        for bad in [
            "url(other)",
            "var(--primary)",
            "oklch(.1 .2 3 / .4)",
            "oklch(-1 0 0)",
            "oklch(.4 .1 3) red",
        ] {
            assert!(
                import(&Scheme::SASEON, &CSS.replace("oklch(.75 .1 155)", bad)).is_err(),
                "{bad}"
            );
        }
        for bad in ["--unused", "--foreground"] {
            assert!(import(&Scheme::SASEON, &CSS.replace("--primary-foreground", bad)).is_err());
        }
    }

    #[test]
    fn a_bad_value_names_the_declaration_and_its_line_without_echoing_its_contents() {
        let css = CSS.replace("oklch(90% 0.1 180deg)", "var(--private)");
        let error = import(&Scheme::SASEON, &css).expect_err("references are not literal colours");
        assert_eq!(
            error,
            "Line 6 — --accent needs an opaque oklch(L C H) value."
        );
    }

    #[cfg(feature = "gpui")]
    #[test]
    fn the_foreground_of_a_plate_comes_from_the_same_mode_as_its_background() {
        static SKIN: std::sync::LazyLock<Scheme> = std::sync::LazyLock::new(|| {
            let css = format!(
                "{CSS}
                :root {{ --background: oklch(.98 .01 50); --foreground: oklch(.16 0 0) }}
                .dark {{ --background: oklch(.22 0 0); --foreground: oklch(.92 0 0) }}"
            );
            import(&Scheme::SILSEON, &css).expect("asymmetric light and dark")
        });
        for mode in ThemeMode::ALL {
            let theme = crate::Theme::new(&SKIN, mode);
            let plate = theme.inverted();
            assert_eq!(plate.panel(), theme.ink());
            assert_eq!(plate.ink(), theme.panel());
            assert_eq!(plate.inverted().ink(), theme.ink());
            assert_eq!(plate.floating(), theme);
            assert_eq!(theme.signal(), theme.accent());
        }
    }

    #[test]
    fn a_later_rule_overrides_a_single_token() {
        let css = format!("{CSS} /* more */ .dark {{ --primary: oklch(0.8 0.03 42) }}");
        let scheme = import(&Scheme::SASEON, &css).expect("valid rule");
        assert_eq!(
            scheme.token(Token::Accent, ThemeMode::Dark),
            oklch(0.8, 0.03, 42.)
        );
    }
}
