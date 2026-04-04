use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
    Frame,
};

/// OLYMPUS in FIGlet "Big" font — hardcoded.
const OLYMPUS_ART: &str = r#"
  ____  _  __   ____  __  __ ____  _   _  ____
 / __ \| | \ \ / /  \/  ||  _ \| | | |/ ___|
| |  | | |  \ V /| |\/| || |_) | | | |\___ \
| |__| | |___| |  | |  | ||  __/| |_| | ___) |
 \____/|_____|_|  |_|  |_||_|    \___/ |____/
"#;

pub fn render(frame: &mut Frame) {
    let area = frame.size();

    let art_lines: Vec<Line> = OLYMPUS_ART
        .lines()
        .map(|l| Line::from(Span::styled(l, Style::default().add_modifier(Modifier::BOLD))))
        .collect();
    let subtitle = Line::from(Span::styled(
        "FOCUS ENGINE  ·  v0.1.0",
        Style::default().add_modifier(Modifier::DIM),
    ));

    let mut all_lines = art_lines;
    all_lines.push(Line::from(""));
    all_lines.push(subtitle);

    let content_height = all_lines.len() as u16;
    let top_pad = area.height.saturating_sub(content_height) / 2;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(top_pad),
            Constraint::Length(content_height),
            Constraint::Min(0),
        ])
        .split(area);

    let para = Paragraph::new(Text::from(all_lines)).alignment(Alignment::Center);
    frame.render_widget(para, chunks[1]);
}
