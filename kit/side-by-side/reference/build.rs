//! Export the live colour schemes for the reference app without registering
//! the two libraries' actions in the same GPUI application.
use saseon::theme::{Scheme, ThemeMode, Token, kit};
use std::{env, fmt::Write as _, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing Cargo output directory")?);
    fs::write(
        out.join("themes.json"),
        kit::theme_set("saseon", &Scheme::ALL),
    )?;
    let mut rows = String::from("&[\n");
    for scheme in Scheme::ALL {
        let accent = |mode| scheme.token(Token::Accent, mode).to_srgb();
        writeln!(
            rows,
            "Scheme {{ name: {:?}, light: {:?}, dark: {:?} }},",
            scheme.name(),
            accent(ThemeMode::Light),
            accent(ThemeMode::Dark)
        )?;
    }
    rows.push_str("]\n");
    fs::write(out.join("schemes.rs"), rows)?;
    Ok(())
}
