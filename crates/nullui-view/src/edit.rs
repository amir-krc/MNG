//! Editing one line of text at a byte offset.

/// Returns the nearest character boundary at or before `cursor`.
pub(crate) fn boundary(value: &str, cursor: usize) -> usize {
    let mut cursor = cursor.min(value.len());
    while !value.is_char_boundary(cursor) {
        cursor -= 1;
    }
    cursor
}

pub(crate) fn insert(value: &mut String, cursor: &mut usize, typed: &str) {
    value.insert_str(*cursor, typed);
    *cursor += typed.len();
}

/// Removes the character before the cursor.
pub(crate) fn delete(value: &mut String, cursor: &mut usize) {
    if let Some(last) = value[..*cursor].chars().next_back() {
        *cursor -= last.len_utf8();
        value.remove(*cursor);
    }
}

/// Moves one character towards the left or right of the screen.
pub(crate) fn step(value: &str, cursor: &mut usize, left: bool) {
    if left != is_rtl(value) {
        if let Some(before) = value[..*cursor].chars().next_back() {
            *cursor -= before.len_utf8();
        }
    } else if let Some(after) = value[*cursor..].chars().next() {
        *cursor += after.len_utf8();
    }
}

/// Returns whether the first strong letter of `text` is written right to left.
pub(crate) fn is_rtl(text: &str) -> bool {
    text.chars()
        .find(|c| c.is_alphabetic())
        .is_some_and(|c| matches!(c, '\u{0590}'..='\u{08ff}' | '\u{fb1d}'..='\u{fefc}'))
}
