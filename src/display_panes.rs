//! Pane-number overlay helpers for display-panes mode.

use std::time::Duration;

use crate::layout::PaneId;
use crate::workspace::Workspace;

pub(crate) const DISPLAY_PANES_DURATION: Duration = Duration::from_millis(2_000);

/// Map a selection key to a display pane number (1-based).
pub(crate) fn pane_number_from_key(key: char) -> Option<usize> {
    match key {
        '1'..='9' => Some((key as u8 - b'0') as usize),
        'a'..='z' => Some(10 + (key as u8 - b'a') as usize),
        'A'..='Z' => Some(10 + (key as u8 - b'A') as usize),
        _ => None,
    }
}

/// Pane ids in the active tab, in layout traversal order.
pub(crate) fn active_tab_pane_ids(ws: &Workspace) -> Vec<PaneId> {
    ws.active_tab()
        .map(|tab| tab.layout.pane_ids())
        .unwrap_or_default()
}

/// Resolve a display pane number to a pane in the active tab.
pub(crate) fn pane_id_for_display_number(ws: &Workspace, number: usize) -> Option<PaneId> {
    active_tab_pane_ids(ws).get(number.saturating_sub(1)).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Workspace;
    use ratatui::layout::Direction;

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
        assert_eq!(pane_number_from_key('A'), Some(10));
    }

    #[test]
    fn pane_id_for_display_number_uses_active_tab_layout_order() {
        let mut ws = Workspace::test_new("test");
        let root = ws.tabs[0].root_pane;
        let second = ws.test_split(Direction::Horizontal);
        assert_eq!(pane_id_for_display_number(&ws, 1), Some(root));
        assert_eq!(pane_id_for_display_number(&ws, 2), Some(second));
        assert_eq!(pane_id_for_display_number(&ws, 3), None);
    }

    #[test]
    fn display_numbers_renumber_after_close() {
        let mut ws = Workspace::test_new("test");
        let _ = ws.tabs[0].root_pane;
        let _ = ws.test_split(Direction::Horizontal);
        let _ = ws.test_split(Direction::Horizontal);
        let _ = ws.test_split(Direction::Horizontal);
        let _ = ws.test_split(Direction::Horizontal);

        let pane_ids = active_tab_pane_ids(&ws);
        assert_eq!(pane_ids.len(), 5);

        for pane_id in pane_ids.iter().take(3) {
            assert!(!ws.close_pane(*pane_id));
        }

        let remaining = active_tab_pane_ids(&ws);
        assert_eq!(remaining.len(), 2);
        assert_eq!(pane_id_for_display_number(&ws, 1), Some(remaining[0]));
        assert_eq!(pane_id_for_display_number(&ws, 2), Some(remaining[1]));
        assert_eq!(pane_id_for_display_number(&ws, 3), None);
    }
}
