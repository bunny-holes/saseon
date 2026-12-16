// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/description_list.rs, its
// `group_item_rows`.
// Changed by saseon: kept how a description list puts its items into rows, over the items' spans rather than the items,
// so saseon's list draws them; a separator is an item with no span, which takes a whole row. Wrote the docs again.

//! How GPUI Kit's description list puts its items into rows of so many columns.

/// The rows `spans` fill, `columns` wide: each row the items in it, as their index in `spans` and the span they take.
/// An item takes its span, never more than a row, and goes to the next row when it does not fit in what is left of this
/// one; an item with no span (a separator) takes a whole row. No row is empty.
pub fn rows(spans: &[Option<usize>], columns: usize) -> Vec<Vec<(usize, usize)>> {
    let columns = columns.max(1);
    let mut rows: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut taken = 0;
    for (index, span) in spans.iter().enumerate() {
        // An item cannot span more than the whole row: a wider span would open an empty row in front of it and then
        // overflow its own.
        let span = span.unwrap_or(columns).clamp(1, columns);
        if rows.is_empty() || taken + span > columns {
            rows.push(Vec::new());
            taken = 0;
        }
        if let Some(row) = rows.last_mut() {
            row.push((index, span));
        }
        taken += span;
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_fill_rows_and_a_separator_takes_its_own() {
        let spans = [Some(1), Some(1), Some(2), None, Some(5)];
        assert_eq!(
            rows(&spans, 3),
            vec![
                vec![(0, 1), (1, 1)],
                vec![(2, 2)],
                vec![(3, 3)],
                vec![(4, 3)]
            ]
        );
    }
}
