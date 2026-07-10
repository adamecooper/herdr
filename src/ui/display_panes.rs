use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    Frame,
};

use crate::app::state::AppState;
use crate::ui::menus::render_bottom_bar;
use crate::ui::text::display_width_u16;

pub(super) fn render_display_panes_on_panes(app: &AppState, frame: &mut Frame) {
    let Some(ws_idx) = app.active else {
        return;
    };
    let Some(ws) = app.workspaces.get(ws_idx) else {
        return;
    };

    for info in &app.view.pane_infos {
        let Some(number) = ws.public_pane_number(info.id) else {
            continue;
        };
        let label = number.to_string();
        let label_width = display_width_u16(&label);
        let area = info.inner_rect;
        if area.width < label_width || area.height == 0 {
            continue;
        }

        let style = if info.is_focused {
            Style::default()
                .fg(app.palette.accent)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::default()
                .fg(app.palette.overlay0)
                .add_modifier(Modifier::REVERSED)
        };

        let x = area.x + area.width.saturating_sub(label_width) / 2;
        let y = area.y + area.height / 2;
        let buf = frame.buffer_mut();
        if y >= buf.area.y && y < buf.area.y.saturating_add(buf.area.height) {
            for offset in 0..label_width {
                let cell_x = x.saturating_add(offset);
                if cell_x < buf.area.x.saturating_add(buf.area.width) {
                    buf[(cell_x, y)].set_style(style).set_symbol(" ");
                }
            }
            buf.set_string(x, y, &label, style);
        }
    }
}

pub(super) fn render_display_panes_overlay(app: &AppState, frame: &mut Frame, area: Rect) {
    let key = Style::default()
        .fg(app.palette.accent)
        .add_modifier(Modifier::BOLD);
    let dim = Style::default().fg(app.palette.overlay0);
    let mode_style = Style::default()
        .fg(crate::ui::widgets::panel_contrast_fg(&app.palette))
        .bg(app.palette.mauve)
        .add_modifier(Modifier::BOLD);

    let line = Line::from(vec![
        Span::styled(" PANES ", mode_style),
        Span::raw("  "),
        Span::styled("1-9,a-z", key),
        Span::styled(" focus  ", dim),
        Span::styled("esc", key),
        Span::styled(" dismiss", dim),
    ]);

    let overlay_y = area.y + area.height.saturating_sub(1);
    let overlay_area = Rect::new(area.x, overlay_y, area.width, 1);
    render_bottom_bar(frame, overlay_area, line, app.palette.panel_bg);
}
