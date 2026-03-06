use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    Frame,
};

use crate::color_consts;

use super::state::{AppState, ContentShowMode, Focus, LastFocused, Mode};

pub fn render_status_bar(frame: &mut Frame, area: Rect, state: &AppState) {
    let mode_span = match &state.mode {
        Mode::Normal => Span::styled(" NORMAL ", Style::default().fg(Color::Black).bg(Color::Green).bold()),
        Mode::Search => Span::styled(" SEARCH ", Style::default().fg(Color::Black).bg(Color::Yellow).bold()),
        Mode::Command => Span::styled(" COMMAND ", Style::default().fg(Color::Black).bg(Color::Cyan).bold()),
        Mode::Help => Span::styled(" HELP ", Style::default().fg(Color::Black).bg(Color::LightGreen).bold()),
        Mode::MultiChart => Span::styled(" MULTI-CHART ", Style::default().fg(Color::Black).bg(Color::Magenta).bold()),
    };

    let focus_span = match &state.focus {
        Focus::Tree(LastFocused::Attributes) => Span::styled(" Tree ", Style::default().fg(color_consts::TITLE)),
        Focus::Tree(LastFocused::Content) => Span::styled(" Tree ", Style::default().fg(color_consts::TITLE)),
        Focus::Attributes => Span::styled(" Attributes ", Style::default().fg(color_consts::VARIABLE_BLUE)),
        Focus::Content => Span::styled(" Content ", Style::default().fg(color_consts::DATASET_COLOR)),
    };

    let content_mode_span = match &state.content_mode {
        ContentShowMode::Preview => Span::styled(" Preview ", Style::default().fg(color_consts::BUILT_IN_VALUE_COLOR)),
        ContentShowMode::Matrix => Span::styled(" Matrix ", Style::default().fg(color_consts::BUILT_IN_VALUE_COLOR)),
    };

    let separator = Span::styled(" | ", Style::default().fg(color_consts::LINES_COLOR));

    let cursor_info = if !state.treeview.is_empty() {
        let current = state.tree_view_cursor + 1;
        let total = state.treeview.len();
        Span::styled(
            format!(" {}/{} ", current, total),
            Style::default().fg(color_consts::BUILT_IN_VALUE_COLOR),
        )
    } else {
        Span::raw("")
    };

    let node_name = if !state.treeview.is_empty() {
        let node = state.treeview[state.tree_view_cursor].node.borrow();
        Span::styled(
            format!(" {} ", node.name()),
            Style::default().fg(color_consts::VARIABLE_BLUE).italic(),
        )
    } else {
        Span::raw("")
    };

    let line = Line::from(vec![
        mode_span,
        Span::raw(" "),
        focus_span,
        separator.clone(),
        content_mode_span,
        separator.clone(),
        cursor_info,
        separator,
        node_name,
    ]);

    frame.render_widget(
        line.style(Style::default().bg(color_consts::FOCUS_BG_COLOR)),
        area,
    );
}
