//! Pane-number overlay helpers for display-panes mode.

use std::time::Duration;

use crate::layout::PaneId;
use crate::workspace::Workspace;

pub(crate) const DISPLAY_PANES_DURATION: Duration = Duration::from_millis(2_000);

/// Map a selection key to a workspace public pane number (1-based).
pub(crate) fn pane_number_from_key(key: char) -> Option<usize> {
    match key {
        '1'..='9' => Some((key as u8 - b'0') as usize),
        'a'..='z' => Some(10 + (key as u8 - b'a') as usize),
        'A'..='Z' => Some(10 + (key as u8 - b'A') as usize),
        _ => None,
    }
}

/// Resolve a public pane number to a pane in the active tab.
pub(crate) fn pane_id_for_public_number(ws: &Workspace, number: usize) -> Option<PaneId> {
    let pane_id = ws
        .public_pane_numbers
        .iter()
        .find_map(|(&pane_id, &pane_number)| (pane_number == number).then_some(pane_id))?;
    ws.pane_state(pane_id)?;
    Some(pane_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Workspace;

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
    fn pane_id_for_public_number_requires_active_tab_membership() {
        let mut ws = Workspace::test_new("test");
        let root = ws.tabs[0].root_pane;
        let second = ws.test_split(ratatui::layout::Direction::Horizontal);
        assert_eq!(pane_id_for_public_number(&ws, 1), Some(root));
        assert_eq!(pane_id_for_public_number(&ws, 2), Some(second));
        assert_eq!(pane_id_for_public_number(&ws, 3), None);
    }
}
