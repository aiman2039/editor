//! Display-cell math: tabs, wide chars and char column ↔ display cell.

/// Display cells of one char outside a tab: East Asian wide chars take two
/// columns, everything else takes one. Control chars fall back to one
/// cell. Tabs are position-dependent; see [`advance_cell`].
#[must_use]
pub fn char_display_width(c: char) -> usize {
    unicode_width::UnicodeWidthChar::width(c)
        .unwrap_or(1)
        .max(1)
}

/// Display cell after placing `c` at cell `at`: a tab advances to the
/// next stop of a `tab`-cell grid (the document's tab width), every
/// other char by its own width.
#[must_use]
pub fn advance_cell(at: usize, c: char, tab: usize) -> usize {
    if c == '\t' {
        let tab = tab.max(1);
        at.saturating_add(tab.saturating_sub(at.checked_rem(tab).unwrap_or(0)))
    } else {
        at.saturating_add(char_display_width(c))
    }
}

/// Display-column x (in cells) of char column `col`, tabs `tab` wide.
#[must_use]
pub fn display_x(text: &str, col: usize, tab: usize) -> usize {
    text.chars()
        .take(col)
        .fold(0usize, |at, c| advance_cell(at, c, tab))
}

/// `text` as painted when it starts at display cell `at`: tabs become the
/// spaces that reach their stop, so glyph advances match [`display_x`].
#[must_use]
pub fn expand_tabs(text: &str, at: usize, tab: usize) -> std::borrow::Cow<'_, str> {
    if !text.contains('\t') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len().saturating_add(tab));
    let mut cell = at;
    for c in text.chars() {
        let next = advance_cell(cell, c, tab);
        if c == '\t' {
            out.extend(std::iter::repeat_n(' ', next.saturating_sub(cell)));
        } else {
            out.push(c);
        }
        cell = next;
    }
    std::borrow::Cow::Owned(out)
}

/// Char column at display cell `x` (floor: a click on the second cell of
/// a wide char or inside a tab lands on that char), tabs `tab` wide.
#[must_use]
pub fn col_at_display_x(text: &str, x: usize, tab: usize) -> usize {
    let mut acc = 0usize;
    let mut col = 0usize;
    for c in text.chars() {
        let next = advance_cell(acc, c, tab);
        if next > x {
            break;
        }
        acc = next;
        col = col.saturating_add(1);
    }
    col
}
