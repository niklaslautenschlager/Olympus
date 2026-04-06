use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Clear, Paragraph},
    Frame,
};

use crate::app::{App, AppState};
use crate::digits;
use crate::input::{InputMode, InputState, TimerField};

const SEP: &str = "────────────────────────────────────────────────────";

/// Color theme derived from light/dark mode setting.
struct Theme {
    bold: Style,
    dim: Style,
    italic_dim: Style,
    para_base: Style,
}

impl Theme {
    fn new(light: bool) -> Self {
        if light {
            Theme {
                bold: Style::default().fg(Color::Black).add_modifier(Modifier::BOLD),
                dim: Style::default().fg(Color::DarkGray),
                italic_dim: Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC),
                para_base: Style::default().bg(Color::White).fg(Color::Black),
            }
        } else {
            Theme {
                bold: Style::default().add_modifier(Modifier::BOLD),
                dim: Style::default().add_modifier(Modifier::DIM),
                italic_dim: Style::default().add_modifier(Modifier::DIM | Modifier::ITALIC),
                para_base: Style::default(),
            }
        }
    }
}

pub fn render(frame: &mut Frame, app: &App, input: &InputState) {
    let area = frame.size();

    // Splash state is handled by splash::render() in main — not our responsibility
    if matches!(app.state, AppState::Splash) {
        return;
    }

    // Fill background for light mode
    if app.config.display.light_mode {
        frame.render_widget(Clear, area);
        let bg = Paragraph::new("").style(Style::default().bg(Color::White));
        frame.render_widget(bg, area);
    }

    // Terminal too small guard
    if area.width < 60 || area.height < 20 {
        render_too_small(frame, area, app.config.display.light_mode);
        return;
    }

    // Notification overlay takes priority
    if let AppState::Notification { message, .. } = &app.state {
        render_notification(frame, area, message, app.config.display.light_mode);
        return;
    }

    render_main(frame, area, app, input);
}

fn render_too_small(frame: &mut Frame, area: Rect, light: bool) {
    let th = Theme::new(light);
    let msg = Paragraph::new("terminal too small — resize and restart")
        .alignment(Alignment::Center)
        .style(th.dim);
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

fn render_notification(frame: &mut Frame, area: Rect, message: &[&'static str; 2], light: bool) {
    let th = Theme::new(light);
    let lines = vec![
        Line::from(Span::styled(message[0], th.bold)),
        Line::from(Span::styled(message[1], th.dim)),
    ];
    let para = Paragraph::new(Text::from(lines))
        .alignment(Alignment::Center)
        .style(th.para_base);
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
    let th = Theme::new(app.config.display.light_mode);

    // Quit prompt takes full priority
    if app.state == AppState::QuitPrompt {
        render_quit_prompt(frame, area, &th);
        return;
    }

    // --- Top section: pinned to the top of the terminal ---
    let mode_str = app.mode.label().to_string();
    let session_str = format!("session  {}", app.session_label());
    let pad_width = (area.width as usize).saturating_sub(mode_str.len() + session_str.len());
    let mut top_lines: Vec<Line> = vec![
        Line::from(vec![
            Span::styled(mode_str, th.bold),
            Span::raw(" ".repeat(pad_width)),
            Span::styled(session_str, th.dim),
        ]),
        Line::from(""),
    ];
    match &app.goal {
        Some(g) => top_lines.push(Line::from(vec![
            Span::styled("goal › ", th.dim),
            Span::styled(g.clone(), th.bold),
        ])),
        None => top_lines.push(Line::from(Span::styled(
            "no goal set — press g to add one",
            th.dim,
        ))),
    }
    let top_height = top_lines.len() as u16;

    // --- Body section: vertically centered in the remaining space ---
    let mut lines: Vec<Line> = Vec::new();

    // --- Time display (6 rows of ANSI Shadow digits) ---
    let (mins, secs) = app.time_parts();
    let digit_rows = digits::render_time(mins, secs);
    for row in &digit_rows {
        lines.push(Line::from(Span::styled(row.clone(), th.bold)));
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
            Span::styled(bar, th.bold),
            Span::styled(pct, th.dim),
        ]));
    } else {
        lines.push(Line::from(Span::styled(bar, th.bold)));
    }

    // --- Separator ---
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        truncate(SEP, area.width as usize),
        th.dim,
    )));

    // --- Keybind hints or active editor ---
    match &input.mode {
        InputMode::Normal => {
            let action_hint = match app.state {
                AppState::Running => "[p] pause",
                AppState::Paused if app.is_unstarted() => "[p] start",
                _ => "[p] resume",
            };
            lines.push(Line::from(Span::styled(
                format!("{}  [s] skip  [g] set goal  [e] edit timer  [r] reset  [l] light  [q] quit", action_hint),
                th.dim,
            )));
        }
        InputMode::GoalEdit => {
            lines.push(Line::from(vec![
                Span::styled("goal › ", th.dim),
                Span::styled(input.goal_buf.clone(), th.bold),
                Span::styled("_", th.bold),
            ]));
        }
        InputMode::TimerEdit { focus, brk, long_brk, field } => {
            let focus_style = if *field == TimerField::Focus { th.bold } else { th.dim };
            let break_style = if *field == TimerField::Break { th.bold } else { th.dim };
            let long_style = if *field == TimerField::LongBreak { th.bold } else { th.dim };
            lines.push(Line::from(vec![
                Span::styled(format!("focus [{:2}] min  ", focus), focus_style),
                Span::styled(format!("break [{:2}] min  ", brk), break_style),
                Span::styled(format!("long break [{:2}] min  ", long_brk), long_style),
                Span::styled("[↑↓] field  [←→] adjust  [Enter] apply  [Esc] cancel", th.dim),
            ]));
        }
    }

    // --- Separator ---
    lines.push(Line::from(Span::styled(
        truncate(SEP, area.width as usize),
        th.dim,
    )));

    // --- Quote footer ---
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(app.current_quote(), th.italic_dim)));

    // Split terminal: top section pinned, body centered in remaining space
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(top_height),
            Constraint::Min(0),
        ])
        .split(area);

    let top_para = Paragraph::new(Text::from(top_lines))
        .alignment(Alignment::Left)
        .style(th.para_base);
    frame.render_widget(top_para, outer[0]);

    let body_height = lines.len() as u16;
    let body_pad = outer[1].height.saturating_sub(body_height) / 2;
    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(body_pad),
            Constraint::Length(body_height),
            Constraint::Min(0),
        ])
        .split(outer[1]);

    let body_para = Paragraph::new(Text::from(lines))
        .alignment(Alignment::Center)
        .style(th.para_base);
    frame.render_widget(body_para, inner[1]);
}

fn render_quit_prompt(frame: &mut Frame, area: Rect, th: &Theme) {
    let lines = vec![
        Line::from(Span::styled("quit olympus?", th.bold)),
        Line::from(""),
        Line::from(Span::styled("[y] yes  [any] cancel", th.dim)),
    ];
    let para = Paragraph::new(Text::from(lines))
        .alignment(Alignment::Center)
        .style(th.para_base);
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
