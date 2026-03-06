use ratatui::{
    layout::{Alignment, Margin},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::color_consts;

pub struct HelpEntry {
    pub key: &'static str,
    pub description: &'static str,
}

pub struct HelpSection {
    pub title: &'static str,
    pub entries: &'static [HelpEntry],
}

const GENERAL_KEYS: &[HelpEntry] = &[
    HelpEntry { key: "q", description: "Quit" },
    HelpEntry { key: "Ctrl+c", description: "Quit" },
    HelpEntry { key: "?", description: "Toggle help" },
    HelpEntry { key: "Esc", description: "Close help / search / command" },
    HelpEntry { key: "/", description: "Open fuzzy search" },
    HelpEntry { key: ":", description: "Open command mode" },
    HelpEntry { key: ".", description: "Repeat last command" },
    HelpEntry { key: "Tab", description: "Switch Preview / Matrix mode" },
    HelpEntry { key: "M", description: "Toggle multi-chart mode" },
    HelpEntry { key: "Ctrl+b", description: "Toggle tree sidebar" },
];

const NAVIGATION_KEYS: &[HelpEntry] = &[
    HelpEntry { key: "j / Down", description: "Move cursor down" },
    HelpEntry { key: "k / Up", description: "Move cursor up" },
    HelpEntry { key: "g", description: "Go to top" },
    HelpEntry { key: "G", description: "Go to bottom" },
    HelpEntry { key: "u", description: "Scroll up 10" },
    HelpEntry { key: "Ctrl+d", description: "Scroll down 10" },
    HelpEntry { key: "Home", description: "Go to first item" },
    HelpEntry { key: "End", description: "Go to last item" },
    HelpEntry { key: "PageUp", description: "Scroll up 20" },
    HelpEntry { key: "PageDown", description: "Scroll down 20" },
];

const TREE_KEYS: &[HelpEntry] = &[
    HelpEntry { key: "Enter / Space", description: "Expand / collapse node" },
    HelpEntry { key: "l / Right", description: "Expand node" },
    HelpEntry { key: "h / Left", description: "Collapse node" },
    HelpEntry { key: "m", description: "Add dataset to multi-chart" },
];

const FOCUS_KEYS: &[HelpEntry] = &[
    HelpEntry { key: "Shift+Right", description: "Focus right panel" },
    HelpEntry { key: "Shift+Left", description: "Focus tree panel" },
    HelpEntry { key: "Shift+Down", description: "Focus content panel" },
    HelpEntry { key: "Shift+Up", description: "Focus attributes panel" },
];

const DIM_KEYS: &[HelpEntry] = &[
    HelpEntry { key: "x / X", description: "Change X-axis dimension" },
    HelpEntry { key: "r / R", description: "Change row dimension" },
    HelpEntry { key: "c / C", description: "Change column dimension" },
    HelpEntry { key: "Alt+Left/Right", description: "Change selected dimension" },
    HelpEntry { key: "Alt+Up/Down", description: "Change selected index (+/-1)" },
    HelpEntry { key: "Alt+PageUp/Down", description: "Change selected index (+/-10)" },
];

const CONTENT_KEYS: &[HelpEntry] = &[
    HelpEntry { key: "Ctrl+Up/Down", description: "Scroll content up/down" },
    HelpEntry { key: "Ctrl+Left/Right", description: "Scroll content left/right" },
    HelpEntry { key: "y", description: "Copy selected attribute to clipboard" },
];

const MCHART_KEYS: &[HelpEntry] = &[
    HelpEntry { key: "Shift+Up/Down", description: "Zoom in / out" },
    HelpEntry { key: "Shift+Left/Right", description: "Pan left / right" },
    HelpEntry { key: "c", description: "Clear zoom" },
    HelpEntry { key: "d / Delete / Backspace", description: "Remove selected series" },
    HelpEntry { key: "Up / Down", description: "Select series" },
];

const COMMAND_KEYS: &[HelpEntry] = &[
    HelpEntry { key: ":N", description: "Seek to position N" },
    HelpEntry { key: ":+N", description: "Increment position by N" },
    HelpEntry { key: ":-N", description: "Decrement position by N" },
];

const HELP_SECTIONS: &[HelpSection] = &[
    HelpSection { title: "General", entries: GENERAL_KEYS },
    HelpSection { title: "Navigation (Tree)", entries: NAVIGATION_KEYS },
    HelpSection { title: "Tree Actions", entries: TREE_KEYS },
    HelpSection { title: "Focus", entries: FOCUS_KEYS },
    HelpSection { title: "Dimensions", entries: DIM_KEYS },
    HelpSection { title: "Content / Attributes", entries: CONTENT_KEYS },
    HelpSection { title: "Multi-Chart Mode", entries: MCHART_KEYS },
    HelpSection { title: "Command Mode", entries: COMMAND_KEYS },
];

pub fn render_help(frame: &mut Frame<'_>) {
    let area = frame.area();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::LightGreen))
        .border_type(ratatui::widgets::BorderType::Rounded)
        .title(" Help - h5v ")
        .title_style(Style::default().fg(Color::Yellow).bold())
        .title_alignment(Alignment::Center)
        .title_bottom(Line::from(" Press Esc or ? to close ").fg(Color::DarkGray).centered());
    frame.render_widget(block, area);

    let inner = area.inner(Margin { horizontal: 2, vertical: 1 });

    let mut lines: Vec<Line> = vec![];

    for section in HELP_SECTIONS {
        lines.push(Line::default());
        lines.push(
            Line::from(Span::styled(
                format!(" {} ", section.title),
                Style::default().fg(color_consts::TITLE).bold(),
            )),
        );
        lines.push(Line::from(
            Span::styled(
                "─".repeat(inner.width.saturating_sub(2) as usize),
                Style::default().fg(color_consts::LINES_COLOR),
            ),
        ));

        for entry in section.entries {
            let key_span = Span::styled(
                format!("  {:24}", entry.key),
                Style::default().fg(color_consts::VARIABLE_BLUE).bold(),
            );
            let desc_span = Span::styled(
                entry.description,
                Style::default().fg(color_consts::BUILT_IN_VALUE_COLOR),
            );
            lines.push(Line::from(vec![key_span, desc_span]));
        }
    }

    lines.push(Line::default());

    let paragraph = Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, inner);
}
