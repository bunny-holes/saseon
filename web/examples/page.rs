//! Writes a page with every part of `page.css` on it: `cargo run -p saseon-web --example page > page.html`.
#![forbid(unsafe_code)]

use std::io::{self, Write as _};

use saseon_web::{Scheme, stylesheet};

fn main() -> io::Result<()> {
    let page = include_str!("page.html");
    let fonts = concat!("file://", env!("CARGO_MANIFEST_DIR"), "/../assets/fonts/");
    let page = page.replace("{{stylesheet}}", &stylesheet(Scheme::Saseon, fonts));
    io::stdout().write_all(page.as_bytes())
}
