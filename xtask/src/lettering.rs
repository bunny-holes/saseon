//! saseon's own lettering, Saseon Stencil: makes the font from its [`drawing`] and puts it where `saseon-assets`
//! compiles it in and where the web's package has it. A test fails when either is not what the drawing makes.
//!
//! It is a font and not drawn paths, so that what is set in it stays text: measured, selected, read aloud, typed into.
//! Small letters show the capitals, so a title is written as a word is. Figures and the signs beside them take one
//! width, so a value that changes moves nothing.

mod drawing;

use std::error::Error;
use std::fs;
use std::path::Path;

use jeopseon_tasks::{Outcome, Tasks};
use write_fonts::FontBuilder;
use write_fonts::read::tables::glyf::CurvePoint;
use write_fonts::tables::cmap::Cmap;
use write_fonts::tables::glyf::{Contour, GlyfLocaBuilder, SimpleGlyph};
use write_fonts::tables::head::{Flags, Head, MacStyle};
use write_fonts::tables::hhea::Hhea;
use write_fonts::tables::hmtx::Hmtx;
use write_fonts::tables::loca::LocaFormat;
use write_fonts::tables::maxp::Maxp;
use write_fonts::tables::name::{Name, NameRecord};
use write_fonts::tables::os2::{Os2, SelectionFlags};
use write_fonts::tables::post::Post;
use write_fonts::tables::vmtx::LongMetric;
use write_fonts::types::{Fixed, GlyphId, LongDateTime, NameId, Tag, Version16Dot16};

use crate::usage;
use drawing::{ACCENTED, ACCENTS, CAPITALS, FIGURES, MARKS};

/// Where the font is kept, from the repository's root: in the crate of fonts, and in the web's package.
const KEPT: [&str; 2] = [
    "assets/fonts/saseon-stencil-700.ttf",
    "web/fonts/saseon-stencil-700.ttf",
];

/// The names the file carries.
const FAMILY: &str = "Saseon Stencil";
const VERSION: f64 = 1.0;

/// How many of the font's units make a tenth of the drawing's: a capital is 700 of the em's 1,000.
const TENTH: i16 = 7;
const CAPITAL: i16 = 100;
/// The line round a capital: above it and below it by the same, so letters stand in the middle of any line height.
const ASCENT: i16 = 950;
const DESCENT: i16 = -250;

/// The room before and after a letter, in tenths. A letter has less before it, so a title starts where the lines under
/// it do; a figure and a mark stand in the middle of theirs.
const ROUND_CAPITAL: (i16, i16) = (4, 10);
const ROUND_FIGURE: (i16, i16) = (9, 9);
const ROUND_MARK: (i16, i16) = (7, 7);
const FIGURE: i16 = 60;
/// The room between two words, and that of a figure, which keeps the place of one that is not there.
const SPACE: i16 = 46;
const FIGURE_SPACE: i16 = ROUND_FIGURE.0 + FIGURE + ROUND_FIGURE.1;

/// 2026-12-27, in seconds from 1904 as a font counts them: the font is the same whenever it is made.
const DRAWN: i64 = 3_881_174_400;

pub(crate) fn command(_: &Tasks, words: &[&str]) -> Outcome {
    if !words.is_empty() {
        return usage("lettering");
    }
    let font = font()?;
    for file in KEPT {
        let file = Path::new(file);
        if let Some(folder) = file.parent() {
            crate::folder(folder)?;
        }
        fs::write(file, &font).map_err(|error| format!("{}: {error}", file.display()))?;
        println!("{}: {} bytes", file.display(), font.len());
    }
    Ok(())
}

/// A corner, in tenths of a unit: across from the letter's left, down from the top of a capital.
type Corner = (i16, i16);

/// The corners of a solid, or of a hole in one.
type Outline = Vec<Corner>;

/// A letter as the font has it: the characters it is shown for, the room it takes and its outlines, in tenths.
struct Letter {
    shown_for: Vec<char>,
    room: i16,
    outlines: Vec<Outline>,
}

/// The outlines of `drawing`, moved `across`: solids and holes alike.
fn outlines(drawing: &str, across: i16) -> Result<Vec<Outline>, String> {
    drawing
        .split(['/', '!'])
        .map(|outline| {
            outline
                .split_whitespace()
                .map(|corner| {
                    let (x, y) = corner
                        .split_once(',')
                        .ok_or_else(|| format!("{corner} is no corner"))?;
                    Ok((tenths(x)? + across, tenths(y)?))
                })
                .collect()
        })
        .collect()
}

/// A measure of the drawing, in tenths.
fn tenths(measure: &str) -> Result<i16, String> {
    let units: f32 = measure
        .parse()
        .map_err(|error| format!("{measure}: {error}"))?;
    Ok((units * 10.).round() as i16)
}

/// The capital and the small letters that show it: its own, if that is one letter, and those of other languages.
fn both_cases(capital: char) -> Vec<char> {
    let mut small = capital.to_lowercase();
    let mut shown_for = vec![capital];
    if let (Some(small), None) = (small.next(), small.next()) {
        shown_for.push(small);
    }
    shown_for.extend(
        match capital {
            // Turkish has an i with no dot.
            'I' => "ı",
            // The barred D of Croatian and Vietnamese looks like Iceland's.
            'Ð' => "Đđ",
            _ => "",
        }
        .chars(),
    );
    shown_for
}

/// Every letter, the one shown for what the font lacks first, as a font has it.
fn letters() -> Result<Vec<Letter>, String> {
    let set = |shown_for, width: i16, round: (i16, i16), drawing| {
        Ok::<_, String>(Letter {
            shown_for,
            room: round.0 + width + round.1,
            outlines: outlines(drawing, round.0)?,
        })
    };
    let blank = |shown_for, room| Letter {
        shown_for,
        room,
        outlines: Vec::new(),
    };
    let mut letters = vec![
        set(
            Vec::new(),
            FIGURE,
            ROUND_FIGURE,
            "0,0 6,0 6,10 0,10 ! 1,1 1,9 5,9 5,1",
        )?,
        blank(vec![' ', '\u{a0}'], SPACE),
        blank(vec!['\u{2007}'], FIGURE_SPACE),
    ];
    for &(capital, width, drawing) in CAPITALS {
        letters.push(set(
            both_cases(capital),
            (width * 10.).round() as i16,
            ROUND_CAPITAL,
            drawing,
        )?);
    }
    for &(figure, drawing) in FIGURES {
        letters.push(set(vec![figure], FIGURE, ROUND_FIGURE, drawing)?);
    }
    for &(mark, width, drawing) in MARKS {
        letters.push(set(
            vec![mark],
            (width * 10.).round() as i16,
            ROUND_MARK,
            drawing,
        )?);
    }
    for &(shown_for, letter, accent) in ACCENTED {
        let &(_, width, drawing) = CAPITALS
            .iter()
            .find(|capital| capital.0 == letter)
            .ok_or_else(|| format!("{letter} is not drawn"))?;
        let (_, over) = ACCENTS
            .iter()
            .find(|drawn| drawn.0 == accent)
            .ok_or_else(|| format!("{accent} is not drawn"))?;
        let width = (width * 10.).round() as i16;
        let mut accented = set(both_cases(shown_for), width, ROUND_CAPITAL, drawing)?;
        accented
            .outlines
            .extend(outlines(over, ROUND_CAPITAL.0 + width / 2)?);
        letters.push(accented);
    }
    Ok(letters)
}

/// The font file.
fn font() -> Result<Vec<u8>, Box<dyn Error>> {
    let letters = letters()?;
    let mut shapes = GlyfLocaBuilder::new();
    let mut rooms = Vec::new();
    let mut points = (0, 0);
    let mut reach = Reach::default();
    for letter in &letters {
        let mut shape = SimpleGlyph {
            contours: letter.outlines.iter().map(|line| contour(line)).collect(),
            ..Default::default()
        };
        shape.recompute_bounding_box();
        let bounds = shape.bbox;
        let room = letter.room * TENTH;
        rooms.push(LongMetric::new(room.unsigned_abs(), bounds.x_min));
        reach.over(&shape, room);
        points = (
            points
                .0
                .max(shape.contours.iter().map(Contour::len).sum::<usize>()),
            points.1.max(shape.contours.len()),
        );
        shapes.add_glyph(&shape)?;
    }
    let (glyf, loca, format) = shapes.build();
    let count = u16::try_from(letters.len())?;
    let shown = letters.iter().enumerate().flat_map(|(at, letter)| {
        let at = GlyphId::new(at as u32);
        letter.shown_for.iter().map(move |&shown| (shown, at))
    });
    let characters: Vec<char> = shown.clone().map(|(shown, _)| shown).collect();
    let average = letters
        .iter()
        .map(|letter| i32::from(letter.room))
        .sum::<i32>()
        * i32::from(TENTH)
        / i32::from(count);

    let head = Head {
        font_revision: Fixed::from_f64(VERSION),
        flags: Flags::BASELINE_AT_Y_0 | Flags::LSB_AT_X_0,
        units_per_em: 1000,
        created: LongDateTime::new(DRAWN),
        modified: LongDateTime::new(DRAWN),
        x_min: reach.left,
        y_min: reach.bottom,
        x_max: reach.right,
        y_max: reach.top,
        mac_style: MacStyle::BOLD,
        lowest_rec_ppem: 20,
        index_to_loc_format: i16::from(format == LocaFormat::Long),
        ..Default::default()
    };
    let hhea = Hhea {
        ascender: ASCENT.into(),
        descender: DESCENT.into(),
        advance_width_max: reach.room.into(),
        min_left_side_bearing: reach.left.into(),
        min_right_side_bearing: reach.after.into(),
        x_max_extent: reach.right.into(),
        caret_slope_rise: 1,
        number_of_h_metrics: count,
        ..Default::default()
    };
    let maxp = Maxp {
        num_glyphs: count,
        max_points: Some(u16::try_from(points.0)?),
        max_contours: Some(u16::try_from(points.1)?),
        max_composite_points: Some(0),
        max_composite_contours: Some(0),
        max_zones: Some(2),
        max_twilight_points: Some(0),
        max_storage: Some(0),
        max_function_defs: Some(0),
        max_instruction_defs: Some(0),
        max_stack_elements: Some(0),
        max_size_of_instructions: Some(0),
        max_component_elements: Some(0),
        max_component_depth: Some(0),
    };
    let capital = CAPITAL * TENTH;
    let os2 = Os2 {
        x_avg_char_width: i16::try_from(average)?,
        us_weight_class: 700,
        y_strikeout_size: 10 * TENTH,
        y_strikeout_position: capital / 2,
        // Latin and Latin-1, by Unicode's blocks and by Windows' code page.
        ul_unicode_range_1: 0b11,
        ul_code_page_range_1: Some(1),
        ul_code_page_range_2: Some(0),
        ach_vend_id: Tag::new(b"SASN"),
        fs_selection: SelectionFlags::BOLD | SelectionFlags::USE_TYPO_METRICS,
        us_first_char_index: characters.iter().map(|&c| c as u16).min().unwrap_or(0),
        us_last_char_index: characters.iter().map(|&c| c as u16).max().unwrap_or(0),
        s_typo_ascender: ASCENT,
        s_typo_descender: DESCENT,
        us_win_ascent: ASCENT.unsigned_abs(),
        us_win_descent: DESCENT.unsigned_abs(),
        // Small letters show the capitals.
        sx_height: Some(capital),
        s_cap_height: Some(capital),
        us_default_char: Some(0),
        us_break_char: Some(u16::from(b' ')),
        us_max_context: Some(1),
        ..Default::default()
    };
    let post = Post {
        version: Version16Dot16::VERSION_3_0,
        underline_position: (-15 * TENTH).into(),
        underline_thickness: (10 * TENTH).into(),
        ..Default::default()
    };

    Ok(FontBuilder::new()
        .add_table(&head)?
        .add_table(&hhea)?
        .add_table(&maxp)?
        .add_table(&os2)?
        .add_table(&post)?
        .add_table(&names())?
        .add_table(&Hmtx::new(rooms, Vec::new()))?
        .add_table(&Cmap::from_mappings(shown)?)?
        .add_table(&glyf)?
        .add_table(&loca)?
        .build())
}

/// An outline in the font's units, whose down is up.
fn contour(outline: &[Corner]) -> Contour {
    outline
        .iter()
        .map(|&(x, y)| CurvePoint::on_curve(x * TENTH, (CAPITAL - y) * TENTH))
        .collect::<Vec<_>>()
        .into()
}

/// How far the letters go, together.
#[derive(Default)]
struct Reach {
    left: i16,
    right: i16,
    top: i16,
    bottom: i16,
    room: u16,
    /// The least room left after a letter: below nothing where one goes over the next's.
    after: i16,
}

impl Reach {
    fn over(&mut self, shape: &SimpleGlyph, room: i16) {
        let bounds = shape.bbox;
        self.left = self.left.min(bounds.x_min);
        self.right = self.right.max(bounds.x_max);
        self.top = self.top.max(bounds.y_max);
        self.bottom = self.bottom.min(bounds.y_min);
        self.room = self.room.max(room.unsigned_abs());
        self.after = self.after.min(room - bounds.x_max);
    }
}

/// What the file says of itself.
fn names() -> Name {
    let version = format!("Version {VERSION:.3}");
    let record = |id: NameId, text: &str| {
        // Windows, Unicode, English of the United States: what every system reads.
        NameRecord::new(3, 1, 0x409, id, text.to_owned().into())
    };
    Name::new(vec![
        record(
            NameId::COPYRIGHT_NOTICE,
            "Copyright 2026 Saseon Devs (https://github.com/bunny-holes/saseon)",
        ),
        record(NameId::FAMILY_NAME, FAMILY),
        record(NameId::SUBFAMILY_NAME, "Bold"),
        record(
            NameId::UNIQUE_ID,
            &format!("{VERSION:.3};SASN;SaseonStencil-Bold"),
        ),
        record(NameId::FULL_NAME, &format!("{FAMILY} Bold")),
        record(NameId::VERSION_STRING, &version),
        record(NameId::POSTSCRIPT_NAME, "SaseonStencil-Bold"),
        record(
            NameId::LICENSE_DESCRIPTION,
            "This Font Software is licensed under the SIL Open Font License, Version 1.1. This license is available with a \
             FAQ at: https://openfontlicense.org",
        ),
        record(NameId::LICENSE_URL, "https://openfontlicense.org"),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_font_kept_is_the_one_the_drawing_makes() {
        let made = font().expect("the drawing is whole");
        for file in KEPT {
            let kept = fs::read(Path::new("..").join(file)).unwrap_or_default();
            assert!(
                kept == made,
                "{file} is not what the drawing makes: run `cargo xtask lettering`"
            );
        }
    }

    /// Every outline drawn, with the letter it is in and whether it is a hole.
    fn drawn() -> Vec<(char, bool, Outline)> {
        let drawings = (CAPITALS.iter().chain(MARKS))
            .map(|&(letter, _, drawing)| (letter, drawing))
            .chain(FIGURES.iter().chain(ACCENTS).copied());
        drawings
            .flat_map(|(letter, drawing)| {
                drawing.split('/').flat_map(move |piece| {
                    piece.split('!').enumerate().map(move |(at, outline)| {
                        let mut outline = outlines(outline, 0).expect("corners");
                        (letter, at > 0, outline.remove(0))
                    })
                })
            })
            .collect()
    }

    /// The lines round `outline`, back to its first corner.
    fn lines(outline: &[Corner]) -> impl Iterator<Item = (Corner, Corner)> + '_ {
        let next = outline.iter().cycle().skip(1);
        outline.iter().copied().zip(next.copied())
    }

    #[test]
    fn a_line_goes_across_down_or_at_45_degrees() {
        for (letter, _, outline) in drawn() {
            for ((x, y), (to_x, to_y)) in lines(&outline) {
                let (across, down) = (to_x - x, to_y - y);
                assert!(
                    (across == 0) != (down == 0) || (across != 0 && across.abs() == down.abs()),
                    "{letter}: from {x},{y} to {to_x},{to_y}"
                );
            }
        }
    }

    #[test]
    fn solids_go_clockwise_and_holes_the_other_way() {
        for (letter, hole, outline) in drawn() {
            let twice: i32 = lines(&outline)
                .map(|((x, y), (to_x, to_y))| {
                    i32::from(x) * i32::from(to_y) - i32::from(to_x) * i32::from(y)
                })
                .sum();
            assert_eq!(twice < 0, hole, "{letter}: {outline:?}");
        }
    }

    #[test]
    fn a_figure_takes_the_same_room_whatever_it_is() {
        let letters = letters().expect("the drawing is whole");
        let room = |shown: char| {
            letters
                .iter()
                .find(|letter| letter.shown_for.contains(&shown))
                .unwrap_or_else(|| panic!("{shown} is drawn"))
                .room
        };
        for shown in "0123456789•+\u{2212}=×\u{2014}\u{2007}".chars() {
            assert_eq!(room(shown), room('0'), "{shown}");
        }
    }

    #[test]
    fn a_small_letter_shows_its_capital() {
        let letters = letters().expect("the drawing is whole");
        for (capital, small) in [('A', 'a'), ('Z', 'z'), ('É', 'é'), ('Ÿ', 'ÿ'), ('ẞ', 'ß')]
        {
            assert!(
                letters
                    .iter()
                    .any(|letter| letter.shown_for == [capital, small]),
                "{capital}{small}"
            );
        }
    }
}
