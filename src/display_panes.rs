//! Pane-number overlay helpers for display-panes mode.
//!
//! The overlay and the key handler share a single ordering: the on-screen
//! panes in `view.pane_infos` are numbered `1..9` then `a..z`, and the same
//! token focuses the pane at that position. Keeping both sides driven by
//! `view.pane_infos` guarantees the number a user sees focuses the pane they
//! see (WYSIWYG), including while a pane is zoomed.

use std::time::Duration;

pub(crate) const DISPLAY_PANES_DURATION: Duration = Duration::from_millis(2_000);

/// Selection token shown on the pane at `index` (0-based), or `None` when the
/// position is beyond the addressable range (`1..9` then `a..z`, 35 panes).
pub(crate) fn display_key_for_index(index: usize) -> Option<char> {
    match index {
        0..=8 => Some((b'1' + index as u8) as char),
        9..=34 => Some((b'a' + (index - 9) as u8) as char),
        _ => None,
    }
}

/// Map a selection key to a display pane number (1-based). Inverse of
/// [`display_key_for_index`].
pub(crate) fn pane_number_from_key(key: char) -> Option<usize> {
    match key {
        '1'..='9' => Some((key as u8 - b'0') as usize),
        'a'..='z' => Some(10 + (key as u8 - b'a') as usize),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_keys_map_to_pane_numbers_one_through_nine() {
        assert_eq!(pane_number_from_key('1'), Some(1));
        assert_eq!(pane_number_from_key('9'), Some(9));
        assert_eq!(pane_number_from_key('0'), None);
    }

    #[test]
    fn letter_keys_map_to_pane_numbers_ten_through_thirty_five() {
        assert_eq!(pane_number_from_key('a'), Some(10));
        assert_eq!(pane_number_from_key('z'), Some(35));
    }

    #[test]
    fn uppercase_and_out_of_range_keys_do_not_map() {
        assert_eq!(pane_number_from_key('A'), None);
        assert_eq!(pane_number_from_key('.'), None);
    }

    #[test]
    fn display_key_is_inverse_of_pane_number() {
        for index in 0..35 {
            let key = display_key_for_index(index).expect("token within range");
            assert_eq!(pane_number_from_key(key), Some(index + 1));
        }
        assert_eq!(display_key_for_index(35), None);
    }
}
