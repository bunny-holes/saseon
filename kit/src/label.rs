// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/label.rs.
// Changed by saseon: only `HighlightsMatch` and the search behind `Label::highlights`, which returns the ranges a match
// covers for saseon's `Label` to colour; the label itself, its colours and its masking are saseon's. Documented for
// `missing_docs`.

//! What a label highlights, and where in its text.

use std::ops::Range;

use gpui::SharedString;

/// Represents the type of match for highlighting text in a label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HighlightsMatch {
    /// The text, if the label starts with it.
    Prefix(SharedString),
    /// Every place the text is in the label.
    Full(SharedString),
}

impl HighlightsMatch {
    /// The text matched.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Prefix(s) => s.as_str(),
            Self::Full(s) => s.as_str(),
        }
    }

    /// Whether only the start of the label is matched.
    #[inline]
    pub fn is_prefix(&self) -> bool {
        matches!(self, Self::Prefix(_))
    }

    /// The byte ranges of `full_text` the match covers, without regard to case and at whole characters.
    pub fn ranges(&self, full_text: &str) -> Vec<Range<usize>> {
        let mut ranges = Vec::new();
        let matched_str = self.as_str();
        if matched_str.is_empty() {
            return ranges;
        }
        let search_lower = matched_str.to_lowercase();
        let (full_text_lower, offsets) = lowercase_with_offsets(full_text);

        if self.is_prefix() {
            // For prefix matching, only check if the text starts with the search term
            if full_text_lower.starts_with(&search_lower) {
                ranges.push(0..offsets[search_lower.len() - 1].end);
            }
        } else {
            // For full matching, find all occurrences
            let mut search_start = 0;
            while let Some(pos) = full_text_lower[search_start..].find(&search_lower) {
                let match_start = search_start + pos;
                let match_end = match_start + search_lower.len();

                ranges.push(offsets[match_start].start..offsets[match_end - 1].end);

                search_start = match_start + 1;
                while search_start < full_text_lower.len()
                    && !full_text_lower.is_char_boundary(search_start)
                {
                    search_start += 1;
                }

                if search_start >= full_text_lower.len() {
                    break;
                }
            }
        }
        ranges
    }
}

impl From<&str> for HighlightsMatch {
    fn from(value: &str) -> Self {
        Self::Full(value.to_string().into())
    }
}

impl From<String> for HighlightsMatch {
    fn from(value: String) -> Self {
        Self::Full(value.into())
    }
}

impl From<SharedString> for HighlightsMatch {
    fn from(value: SharedString) -> Self {
        Self::Full(value)
    }
}

/// `text` lowercased, with the byte range in `text` of the character behind
/// every byte of the lowercase form.
///
/// Lowercasing is not byte-for-byte: `İ` becomes two characters and `ẞ` a
/// shorter one. Mapping the lowercased offsets back keeps a match range on
/// character boundaries.
fn lowercase_with_offsets(text: &str) -> (String, Vec<Range<usize>>) {
    let lower = text.to_lowercase();
    let mut offsets = Vec::with_capacity(lower.len());
    for (start, ch) in text.char_indices() {
        let range = start..start + ch.len_utf8();
        for lower_ch in ch.to_lowercase() {
            for _ in 0..lower_ch.len_utf8() {
                offsets.push(range.clone());
            }
        }
    }
    debug_assert_eq!(offsets.len(), lower.len());
    (lower, offsets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_match_finds_every_place_without_regard_to_case() {
        let matched = HighlightsMatch::from("an");
        assert_eq!(matched.ranges("Banana"), vec![1..3, 3..5]);
        assert_eq!(matched.ranges("Rust"), Vec::<Range<usize>>::new());
    }

    #[test]
    fn a_prefix_matches_only_the_start() {
        let matched = HighlightsMatch::Prefix("ba".into());
        assert_eq!(matched.ranges("Banana"), vec![0..2]);
        assert!(matched.ranges("Abba").is_empty());
    }

    #[test]
    fn a_match_keeps_to_whole_characters() {
        // `İ` lowercases to two characters; the match covers the one it came from.
        let matched = HighlightsMatch::from("i");
        assert_eq!(matched.ranges("İx"), vec![0..2]);
    }
}
