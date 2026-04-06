mod app;
mod config;
mod digits;
mod input;
mod quotes;
mod splash;
mod timer;
mod ui;

use anyhow::Result;
use app::{App, AppState};
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use input::{InputMode, InputState, TimerField};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    let cfg = config::load_or_create();
    let mut app = App::new(cfg);
    let mut input_state = InputState::new();

    // Terminal setup — raw mode must be restored on all exit paths
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    if let Err(e) = execute!(stdout, EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(e.into());
    }
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (tick_tx, mut tick_rx) = mpsc::channel::<()>(32);
    tokio::spawn(timer::run(tick_tx));

    let result = run_loop(&mut terminal, &mut app, &mut input_state, &mut tick_rx).await;

    // Cleanup unconditionally — ignore individual cleanup errors so the
    // original result (if an error) is returned unchanged.
    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let _ = terminal.show_cursor();

    result
}

async fn run_loop(
    terminal: &mut ratatui::Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    input_state: &mut InputState,
    tick_rx: &mut mpsc::Receiver<()>,
) -> Result<()> {
    loop {
        // Draw
        terminal.draw(|frame| {
            if app.state == AppState::Splash {
                splash::render(frame, app.config.display.light_mode);
            } else {
                ui::render(frame, app, input_state);
            }
        })?;

        tokio::select! {
            _ = tick_rx.recv() => {
                app.tick();
            }
            _ = wait_for_key_event() => {
                if let Ok(Event::Key(key)) = event::read() {
                    // Skip key handling during splash
                    if app.state == AppState::Splash {
                        continue;
                    }

                    let should_quit = handle_key(app, input_state, key.code, key.modifiers);
                    if should_quit {
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}

/// Yields when a key event is available, without blocking the tokio runtime.
async fn wait_for_key_event() {
    loop {
        if event::poll(std::time::Duration::from_millis(0)).unwrap_or(false) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

/// Returns true if the app should quit.
fn handle_key(app: &mut App, input: &mut InputState, code: KeyCode, modifiers: KeyModifiers) -> bool {
    // Ctrl+C always quits, regardless of state
    if code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
        return true;
    }

    match input.mode.clone() {
        InputMode::GoalEdit => {
            match code {
                KeyCode::Enter => {
                    app.goal = if input.goal_buf.is_empty() {
                        None
                    } else {
                        Some(input.goal_buf.clone())
                    };
                    input.goal_buf.clear();
                    input.mode = InputMode::Normal;
                }
                KeyCode::Esc => {
                    input.goal_buf.clear();
                    input.mode = InputMode::Normal;
                }
                KeyCode::Backspace => { input.goal_buf.pop(); }
                KeyCode::Char(c) => { input.goal_buf.push(c); }
                _ => {}
            }
        }
        InputMode::TimerEdit { focus, brk, long_brk, field } => {
            let mut focus = focus;
            let mut brk = brk;
            let mut long_brk = long_brk;
            let mut field = field;
            match code {
                KeyCode::Enter => {
                    app.apply_timer_edit(focus, brk, long_brk);
                    input.mode = InputMode::Normal;
                }
                KeyCode::Esc => { input.mode = InputMode::Normal; }
                KeyCode::Up => {
                    field = field.prev();
                    input.mode = InputMode::TimerEdit { focus, brk, long_brk, field };
                }
                KeyCode::Down => {
                    field = field.next();
                    input.mode = InputMode::TimerEdit { focus, brk, long_brk, field };
                }
                KeyCode::Right | KeyCode::Char('+') => {
                    match field {
                        TimerField::Focus => focus = focus.saturating_add(1).min(99),
                        TimerField::Break => brk = brk.saturating_add(1).min(99),
                        TimerField::LongBreak => long_brk = long_brk.saturating_add(1).min(99),
                    }
                    input.mode = InputMode::TimerEdit { focus, brk, long_brk, field };
                }
                KeyCode::Left | KeyCode::Char('-') => {
                    match field {
                        TimerField::Focus => focus = focus.saturating_sub(1).max(1),
                        TimerField::Break => brk = brk.saturating_sub(1).max(1),
                        TimerField::LongBreak => long_brk = long_brk.saturating_sub(1).max(1),
                    }
                    input.mode = InputMode::TimerEdit { focus, brk, long_brk, field };
                }
                _ => {}
            }
        }
        InputMode::Normal => {
            // Handle quit prompt state
            if app.state == AppState::QuitPrompt {
                match code {
                    KeyCode::Char('y') | KeyCode::Char('Y') => return true,
                    _ => {
                        // Restore the state we had before entering the quit prompt
                        app.state = app.pre_quit_state.clone();
                    }
                }
                return false;
            }

            match code {
                KeyCode::Char('q') => {
                    // Save current state so we can restore it if quit is cancelled
                    app.pre_quit_state = app.state.clone();
                    app.state = AppState::QuitPrompt;
                }
                KeyCode::Char('p') | KeyCode::Char(' ') => app.toggle_pause(),
                KeyCode::Char('s') => app.skip(),
                KeyCode::Char('r') => app.reset(),
                KeyCode::Char('g') => {
                    input.mode = InputMode::GoalEdit;
                }
                KeyCode::Char('e') => {
                    input.mode = InputMode::TimerEdit {
                        focus: app.config.timer.focus_minutes,
                        brk: app.config.timer.break_minutes,
                        long_brk: app.config.timer.long_break_minutes,
                        field: TimerField::Focus,
                    };
                }
                KeyCode::Char('l') => app.toggle_light_mode(),
                _ => {}
            }
        }
    }
    false
}
