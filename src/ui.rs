use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
    Frame,
};

use crate::app::{App, AppState};
use crate::digits;
use crate::input::{InputMode, InputState, TimerField};

const SEP: &str = "────────────────────────────────────────────────────";

pub fn render(frame: &mut Frame, app: &App, input: &InputState) {
    let area = frame.size();

    // Splash state is handled by splash::render() in main — not our responsibility
    if matches!(app.state, AppState::Splash) {
        return;
    }

    // Terminal too small guard
    if area.width < 60 || area.height < 20 {
        render_too_small(frame, area);
        return;
    }

    // Notification overlay takes priority
    if let AppState::Notification { message, .. } = &app.state {
        render_notification(frame, area, message);
        return;
    }

    render_main(frame, area, app, input);
}

fn render_too_small(frame: &mut Frame, area: Rect) {
    let msg = Paragraph::new("terminal too small — resize and restart")
        .alignment(Alignment::Center)
        .style(Style::default().add_modifier(Modifier::DIM));
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(area);
    frame.render_widget(msg, vert[1]);
}

fn render_notification(frame: &mut Frame, area: Rect, message: &[&'static str; 2]) {
    let lines = vec![
        Line::from(Span::styled(
            message[0],
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            message[1],
            Style::default().add_modifier(Modifier::DIM),
        )),
    ];
    let para = Paragraph::new(Text::from(lines)).alignment(Alignment::Center);
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(45),
            Constraint::Length(2),
            Constraint::Min(0),
        ])
        .split(area);
    frame.render_widget(para, vert[1]);
}

fn render_main(frame: &mut Frame, area: Rect, app: &App, input: &InputState) {
    // Quit prompt takes full priority
    if app.state == AppState::QuitPrompt {
        render_quit_prompt(frame, area);
        return;
    }

    // Build all content lines
    let mut lines: Vec<Line> = Vec::new();

    // --- Row 1: mode label  +  session counter ---
    let mode_str = app.mode.label().to_string();
    let session_str = format!("session  {}", app.session_label());
    let pad_width = (area.width as usize).saturating_sub(mode_str.len() + session_str.len());
    lines.push(Line::from(vec![
        Span::styled(mode_str, Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(" ".repeat(pad_width)),
        Span::styled(session_str, Style::default().add_modifier(Modifier::DIM)),
    ]));

    // --- Row 2: goal line ---
    lines.push(Line::from(""));
    match &app.goal {
        Some(g) => lines.push(Line::from(vec![
            Span::styled("goal › ", Style::default().add_modifier(Modifier::DIM)),
            Span::raw(g.clone()),
        ])),
        None => lines.push(Line::from(Span::styled(
            "no goal set — press g to add one",
            Style::default().add_modifier(Modifier::DIM),
        ))),
    }

    // --- Spacer ---
    lines.push(Line::from(""));

    // --- Time display (5 rows of block digits) ---
    let (mins, secs) = app.time_parts();
    let digit_rows = digits::render_time(mins, secs);
    for row in &digit_rows {
        lines.push(Line::from(Span::styled(
            row.clone(),
            Style::default().add_modifier(Modifier::BOLD),
        )));
    }

    // --- Spacer ---
    lines.push(Line::from(""));

    // --- Progress bar + percentage ---
    let bar_width = app.config.display.bar_width;
    let progress = app.progress();
    let filled = (progress * bar_width as f64).round() as usize;
    let empty = bar_width.saturating_sub(filled);
    let bar = format!("{}{}", "█".repeat(filled), "░".repeat(empty));
    if app.config.display.show_percentage {
        let pct = format!("  {}%", (progress * 100.0).round() as u32);
        lines.push(Line::from(vec![
            Span::raw(bar),
            Span::styled(pct, Style::default().add_modifier(Modifier::DIM)),
        ]));
    } else {
        lines.push(Line::from(bar));
    }

    // --- Separator ---
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        truncate(SEP, area.width as usize),
        Style::default().add_modifier(Modifier::DIM),
    )));

    // --- Keybind hints or active editor ---
    match &input.mode {
        InputMode::Normal => {
            let paused_hint = if app.state == AppState::Paused { "[p] resume" } else { "[p] pause" };
            lines.push(Line::from(Span::styled(
                format!("{}  [s] skip  [g] set goal  [e] edit timer  [r] reset  [q] quit", paused_hint),
                Style::default().add_modifier(Modifier::DIM),
            )));
        }
        InputMode::GoalEdit => {
            lines.push(Line::from(vec![
                Span::styled("goal › ", Style::default().add_modifier(Modifier::DIM)),
                Span::raw(input.goal_buf.clone()),
                Span::styled("_", Style::default().add_modifier(Modifier::BOLD)),
            ]));
        }
        InputMode::TimerEdit { focus, brk, long_brk, field } => {
            let focus_style = if *field == TimerField::Focus {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default().add_modifier(Modifier::DIM)
            };
            let break_style = if *field == TimerField::Break {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default().add_modifier(Modifier::DIM)
            };
            let long_style = if *field == TimerField::LongBreak {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default().add_modifier(Modifier::DIM)
            };
            lines.push(Line::from(vec![
                Span::styled(format!("focus [{:2}] min  ", focus), focus_style),
                Span::styled(format!("break [{:2}] min  ", brk), break_style),
                Span::styled(format!("long break [{:2}] min  ", long_brk), long_style),
                Span::styled("[↑↓] field  [←→] adjust  [Enter] apply  [Esc] cancel", Style::default().add_modifier(Modifier::DIM)),
            ]));
        }
    }

    // --- Separator ---
    lines.push(Line::from(Span::styled(
        truncate(SEP, area.width as usize),
        Style::default().add_modifier(Modifier::DIM),
    )));

    // --- Quote footer ---
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        app.current_quote(),
        Style::default().add_modifier(Modifier::DIM | Modifier::ITALIC),
    )));

    let content_height = lines.len() as u16;
    let top_pad = area.height.saturating_sub(content_height) / 2;

    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(top_pad),
            Constraint::Length(content_height),
            Constraint::Min(0),
        ])
        .split(area);

    let para = Paragraph::new(Text::from(lines)).alignment(Alignment::Center);
    frame.render_widget(para, vert[1]);
}

fn render_quit_prompt(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(Span::styled("quit olympus?", Style::default().add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(Span::styled("[y] yes  [any] cancel", Style::default().add_modifier(Modifier::DIM))),
    ];
    let para = Paragraph::new(Text::from(lines)).alignment(Alignment::Center);
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(45),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);
    frame.render_widget(para, vert[1]);
}

fn truncate(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}
