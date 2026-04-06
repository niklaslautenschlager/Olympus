use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Clear, Paragraph},
    Frame,
};

const OLYMPUS_ART: &[&str] = &[
    " ██████╗  ██╗     ██╗   ██╗███╗   ███╗██████╗  ██╗   ██╗███████╗",
    "██╔═══██╗ ██║     ╚██╗ ██╔╝████╗ ████║██╔══██╗ ██║   ██║██╔════╝",
    "██║   ██║ ██║      ╚████╔╝ ██╔████╔██║██████╔╝ ██║   ██║███████╗",
    "██║   ██║ ██║       ╚██╔╝  ██║╚██╔╝██║██╔═══╝  ██║   ██║╚════██║",
    "╚██████╔╝ ███████╗   ██║   ██║ ╚═╝ ██║██║      ╚██████╔╝███████║",
    " ╚═════╝  ╚══════╝   ╚═╝   ╚═╝     ╚═╝╚═╝       ╚═════╝ ╚══════╝",
];

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn render(frame: &mut Frame, light: bool) {
    let area = frame.size();

    if light {
        frame.render_widget(Clear, area);
        let bg = Paragraph::new("").style(Style::default().bg(Color::White));
        frame.render_widget(bg, area);
    }

    let (art_style, sub_style) = if light {
        (
            Style::default().fg(Color::Black).add_modifier(Modifier::BOLD),
            Style::default().fg(Color::DarkGray),
        )
    } else {
        (
            Style::default().add_modifier(Modifier::BOLD),
            Style::default().add_modifier(Modifier::DIM),
        )
    };

    let art_lines: Vec<Line> = OLYMPUS_ART
        .iter()
        .map(|l| Line::from(Span::styled(*l, art_style)))
        .collect();

    let subtitle_text = format!("FOCUS ENGINE  \u{00b7}  v{VERSION}");
    let subtitle = Line::from(Span::styled(subtitle_text, sub_style));

    let tagline_style = if light {
        Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC)
    } else {
        Style::default().add_modifier(Modifier::DIM | Modifier::ITALIC)
    };

    let mut all_lines = art_lines;
    all_lines.push(Line::from(""));
    all_lines.push(subtitle);
    all_lines.push(Line::from(""));
    all_lines.push(Line::from(Span::styled("Great things take time", tagline_style)));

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

    let para_style = if light {
        Style::default().bg(Color::White).fg(Color::Black)
    } else {
        Style::default()
    };
    let para = Paragraph::new(Text::from(all_lines))
        .alignment(Alignment::Center)
        .style(para_style);
    frame.render_widget(para, chunks[1]);
}
