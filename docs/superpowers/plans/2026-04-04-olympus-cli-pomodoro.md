# OLYMPUS CLI Pomodoro Timer — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a terminal-based Pomodoro productivity tool in Rust with a strict minimalist monochrome TUI aesthetic.

**Architecture:** Single binary with a tokio async runtime; a channel-based tick system drives the countdown while crossterm delivers key events; ratatui renders all UI. App state lives in `app.rs` as a pure FSM that `ui.rs` reads but never mutates.

**Tech Stack:** Rust 2021, ratatui 0.26, crossterm 0.27, tokio 1 (full), serde 1 + toml 0.8, anyhow.

---

## File Map

| File | Responsibility |
|------|---------------|
| `Cargo.toml` | Manifest + deps |
| `src/main.rs` | tokio entry point, event loop, select on tick + key events |
| `src/app.rs` | `App` state struct, mode FSM, session counter, goal, pause logic |
| `src/config.rs` | `Config` struct, load/save from `~/.config/olympus/config.toml` |
| `src/timer.rs` | Async countdown ticker — sends `Tick` over mpsc channel |
| `src/input.rs` | `InputMode` enum, key-event dispatch, goal/timer editor state |
| `src/ui.rs` | All ratatui rendering, reads `App` only, never mutates |
| `src/splash.rs` | Splash screen renderer (OLYMPUS FIGlet art, 2.5 s hold) |
| `src/digits.rs` | Large block-character digit renderer for `MM:SS` |
| `src/quotes.rs` | Static quote pool, random selection |

---

## Task 1: Cargo.toml + Project Skeleton

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs` (stub)
- Create: `src/app.rs` (stub)
- Create: `src/config.rs` (stub)
- Create: `src/timer.rs` (stub)
- Create: `src/input.rs` (stub)
- Create: `src/ui.rs` (stub)
- Create: `src/splash.rs` (stub)
- Create: `src/digits.rs` (stub)
- Create: `src/quotes.rs` (stub)

- [ ] **Step 1: Create Cargo.toml**

```toml
[package]
name = "olympus"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "olympus"
path = "src/main.rs"

[dependencies]
ratatui = "0.26"
crossterm = "0.27"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
toml = "0.8"
anyhow = "1"
```

- [ ] **Step 2: Create stub source files**

Create each file with just a module declaration or empty pub use so the project compiles:

`src/main.rs`:
```rust
mod app;
mod config;
mod digits;
mod input;
mod quotes;
mod splash;
mod timer;
mod ui;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    Ok(())
}
```

`src/app.rs`:
```rust
pub struct App;
```

`src/config.rs`:
```rust
pub struct Config;
```

`src/timer.rs` / `src/input.rs` / `src/ui.rs` / `src/splash.rs` / `src/digits.rs` / `src/quotes.rs`:
Each file: just an empty `// stub` comment is fine.

- [ ] **Step 3: Verify compilation**

```bash
cd /home/niklas/projects/vibecoded/olympus
cargo build 2>&1
```

Expected: compiles with zero errors (warnings ok at this stage).

- [ ] **Step 4: Commit**

```bash
git init
git add Cargo.toml src/
git commit -m "chore: project skeleton with all stubs"
```

---

## Task 2: Config (`src/config.rs`)

**Files:**
- Modify: `src/config.rs`

- [ ] **Step 1: Implement Config struct and load/save**

```rust
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimerConfig {
    pub focus_minutes: u64,
    pub break_minutes: u64,
    pub long_break_minutes: u64,
    pub sessions_until_long_break: u32,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            break_minutes: 5,
            long_break_minutes: 15,
            sessions_until_long_break: 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    pub show_percentage: bool,
    pub bar_width: usize,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            show_percentage: true,
            bar_width: 32,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub timer: TimerConfig,
    #[serde(default)]
    pub display: DisplayConfig,
}

fn config_path() -> PathBuf {
    let mut p = dirs_home().unwrap_or_else(|| PathBuf::from("."));
    p.push(".config/olympus/config.toml");
    p
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var("HOME").ok().map(PathBuf::from)
}

pub fn load_or_create() -> Config {
    let path = config_path();
    if !path.exists() {
        let cfg = Config::default();
        if let Err(e) = save(&cfg) {
            eprintln!("warning: could not write default config: {e}");
        }
        return cfg;
    }
    match fs::read_to_string(&path)
        .context("read config")
        .and_then(|s| toml::from_str::<Config>(&s).context("parse config"))
    {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("warning: malformed config ({e}), using defaults");
            Config::default()
        }
    }
}

pub fn save(cfg: &Config) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let s = toml::to_string_pretty(cfg)?;
    fs::write(&path, s)?;
    Ok(())
}
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

Expected: zero errors.

- [ ] **Step 3: Commit**

```bash
git add src/config.rs
git commit -m "feat: config load/save with TOML defaults"
```

---

## Task 3: Quotes (`src/quotes.rs`)

**Files:**
- Modify: `src/quotes.rs`

- [ ] **Step 1: Implement static quote pool with random selection**

```rust
pub static QUOTES: &[&str] = &[
    "You have power over your mind, not outside events. Realize this, and you will find strength.",
    "Waste no more time arguing about what a good man should be. Be one.",
    "The impediment to action advances action. What stands in the way becomes the way.",
    "Confine yourself to the present.",
    "Very little is needed to make a happy life; it is all within yourself, in your way of thinking.",
    "Do what nature requires. Get moving right away, if possible; don't look around to see if people will know about it.",
    "Accept the things to which fate binds you.",
    "It is not death that a man should fear, but he should fear never beginning to live.",
    "Dwell on the beauty of life. Watch the stars, and see yourself running with them.",
    "When you wake up in the morning, tell yourself: the people I deal with today will be meddling, ungrateful, arrogant.",
    "If someone is able to show me that what I think or do is not right, I will happily change.",
    "The best revenge is to be unlike him who performed the injury.",
    "Never let the future disturb you. You will meet it, if you have to, with the same weapons of reason which today arm you against the present.",
];

/// Pick a pseudo-random quote based on a seed (use session count or elapsed secs).
pub fn pick(seed: usize) -> &'static str {
    QUOTES[seed % QUOTES.len()]
}
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

- [ ] **Step 3: Commit**

```bash
git add src/quotes.rs
git commit -m "feat: static Marcus Aurelius quote pool"
```

---

## Task 4: Large Block-Character Digits (`src/digits.rs`)

**Files:**
- Modify: `src/digits.rs`

Each digit is rendered as a 5-row × 5-column grid of block characters using `█` (filled) and ` ` (space). The colon separator is also defined.

- [ ] **Step 1: Define digit bitmaps and renderer**

```rust
// Each digit: 5 rows, each row is a &str of width 5 using '█' and ' '
const DIGITS: [&[&str]; 10] = [
    &[" ███ ", "█   █", "█   █", "█   █", " ███ "], // 0
    &["  █  ", " ██  ", "  █  ", "  █  ", " ███ "], // 1
    &[" ███ ", "█   █", "  ██ ", " █   ", "█████"], // 2
    &[" ███ ", "    █", "  ██ ", "    █", " ███ "], // 3
    &["█   █", "█   █", "█████", "    █", "    █"], // 4
    &["█████", "█    ", "████ ", "    █", "████ "], // 5
    &[" ███ ", "█    ", "████ ", "█   █", " ███ "], // 6
    &["█████", "    █", "   █ ", "  █  ", "  █  "], // 7
    &[" ███ ", "█   █", " ███ ", "█   █", " ███ "], // 8
    &[" ███ ", "█   █", " ████", "    █", " ███ "], // 9
];

const COLON: &[&str] = &["     ", "  █  ", "     ", "  █  ", "     "];

/// Render MM:SS into 5 rows of text, each row being one horizontal slice.
pub fn render_time(minutes: u64, seconds: u64) -> Vec<String> {
    let m0 = (minutes / 10) as usize;
    let m1 = (minutes % 10) as usize;
    let s0 = (seconds / 10) as usize;
    let s1 = (seconds % 10) as usize;

    (0..5)
        .map(|row| {
            format!(
                "{}  {}{}  {}{}",
                DIGITS[m0][row], DIGITS[m1][row],
                COLON[row],
                DIGITS[s0][row], DIGITS[s1][row]
            )
        })
        .collect()
}
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

- [ ] **Step 3: Commit**

```bash
git add src/digits.rs
git commit -m "feat: 5-row block-character digit renderer for MM:SS"
```

---

## Task 5: App State FSM (`src/app.rs`)

**Files:**
- Modify: `src/app.rs`

- [ ] **Step 1: Define all types and App struct**

```rust
use crate::config::Config;
use crate::quotes;

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Focus,
    Break,
    LongBreak,
}

impl Mode {
    pub fn label(&self) -> &'static str {
        match self {
            Mode::Focus => "FOCUS",
            Mode::Break => "BREAK",
            Mode::LongBreak => "LONG BREAK",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Splash,
    Running,
    Paused,
    Notification { message: [&'static str; 2], ticks_remaining: u8 },
    QuitPrompt,
}

pub struct App {
    pub state: AppState,
    pub mode: Mode,
    pub config: Config,
    /// Total seconds for current session
    pub total_secs: u64,
    /// Seconds remaining in current session
    pub remaining_secs: u64,
    /// How many FOCUS sessions completed
    pub sessions_completed: u32,
    /// Current goal text
    pub goal: Option<String>,
    /// Quote shown in current focus session (index into QUOTES)
    pub quote_idx: usize,
    /// Splash screen countdown ticks (25 ticks of 100ms = 2.5s)
    pub splash_ticks: u8,
}

impl App {
    pub fn new(config: Config) -> Self {
        let total_secs = config.timer.focus_minutes * 60;
        Self {
            state: AppState::Splash,
            mode: Mode::Focus,
            total_secs,
            remaining_secs: total_secs,
            sessions_completed: 0,
            goal: None,
            quote_idx: 0,
            splash_ticks: 25,
            config,
        }
    }

    pub fn tick(&mut self) {
        match &self.state {
            AppState::Splash => {
                if self.splash_ticks > 0 {
                    self.splash_ticks -= 1;
                } else {
                    self.state = AppState::Running;
                }
            }
            AppState::Running => {
                if self.remaining_secs > 0 {
                    self.remaining_secs -= 1;
                } else {
                    self.session_complete();
                }
            }
            AppState::Notification { ticks_remaining, .. } => {
                let t = *ticks_remaining;
                if t > 0 {
                    if let AppState::Notification { ticks_remaining, .. } = &mut self.state {
                        *ticks_remaining -= 1;
                    }
                } else {
                    self.advance_mode();
                }
            }
            _ => {}
        }
    }

    fn session_complete(&mut self) {
        // Ring bell
        print!("\x07");
        let (msg, next_mode) = match self.mode {
            Mode::Focus => {
                self.sessions_completed += 1;
                (["FOCUS COMPLETE", "time for a break."], self.next_break_mode())
            }
            Mode::Break | Mode::LongBreak => {
                (["BREAK OVER", "back to work."], Mode::Focus)
            }
        };
        let _ = next_mode; // will be computed again in advance_mode
        self.state = AppState::Notification {
            message: msg,
            ticks_remaining: 20, // 20 ticks × 100ms = 2 seconds
        };
    }

    fn next_break_mode(&self) -> Mode {
        if self.sessions_completed % self.config.timer.sessions_until_long_break == 0 {
            Mode::LongBreak
        } else {
            Mode::Break
        }
    }

    fn advance_mode(&mut self) {
        self.mode = match self.mode {
            Mode::Focus => self.next_break_mode(),
            Mode::Break | Mode::LongBreak => {
                self.quote_idx = self.sessions_completed as usize;
                Mode::Focus
            }
        };
        self.reset_timer_for_mode();
        self.state = AppState::Running;
    }

    pub fn skip(&mut self) {
        self.advance_mode();
    }

    pub fn reset(&mut self) {
        self.remaining_secs = self.total_secs;
    }

    pub fn toggle_pause(&mut self) {
        self.state = match self.state {
            AppState::Running => AppState::Paused,
            AppState::Paused => AppState::Running,
            ref s => s.clone(),
        };
    }

    pub fn apply_timer_edit(&mut self, focus_min: u64, break_min: u64, long_break_min: u64) {
        self.config.timer.focus_minutes = focus_min;
        self.config.timer.break_minutes = break_min;
        self.config.timer.long_break_minutes = long_break_min;
        self.reset_timer_for_mode();
        let _ = crate::config::save(&self.config);
    }

    fn reset_timer_for_mode(&mut self) {
        self.total_secs = match self.mode {
            Mode::Focus => self.config.timer.focus_minutes * 60,
            Mode::Break => self.config.timer.break_minutes * 60,
            Mode::LongBreak => self.config.timer.long_break_minutes * 60,
        };
        self.remaining_secs = self.total_secs;
    }

    /// MM:SS tuple from remaining_secs
    pub fn time_parts(&self) -> (u64, u64) {
        (self.remaining_secs / 60, self.remaining_secs % 60)
    }

    /// Progress 0.0 – 1.0
    pub fn progress(&self) -> f64 {
        if self.total_secs == 0 {
            return 1.0;
        }
        1.0 - (self.remaining_secs as f64 / self.total_secs as f64)
    }

    pub fn session_label(&self) -> String {
        let total = self.config.timer.sessions_until_long_break;
        let current = (self.sessions_completed % total) + 1;
        format!("{} / {}", current, total)
    }

    pub fn current_quote(&self) -> &'static str {
        quotes::pick(self.quote_idx)
    }
}
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

Expected: zero errors.

- [ ] **Step 3: Commit**

```bash
git add src/app.rs
git commit -m "feat: App FSM with mode cycling, session counting, tick logic"
```

---

## Task 6: Timer Ticker (`src/timer.rs`)

**Files:**
- Modify: `src/timer.rs`

- [ ] **Step 1: Implement async tick sender**

```rust
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

pub async fn run(tx: mpsc::Sender<()>) {
    let mut ticker = interval(Duration::from_millis(100));
    loop {
        ticker.tick().await;
        if tx.send(()).await.is_err() {
            break; // receiver dropped — app is shutting down
        }
    }
}
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

- [ ] **Step 3: Commit**

```bash
git add src/timer.rs
git commit -m "feat: async 100ms tick channel"
```

---

## Task 7: Input Handling (`src/input.rs`)

**Files:**
- Modify: `src/input.rs`

- [ ] **Step 1: Define InputMode and editor state**

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    Normal,
    GoalEdit,
    TimerEdit { focus: u64, brk: u64, long_brk: u64, field: TimerField },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TimerField {
    Focus,
    Break,
    LongBreak,
}

impl TimerField {
    pub fn next(&self) -> TimerField {
        match self {
            TimerField::Focus => TimerField::Break,
            TimerField::Break => TimerField::LongBreak,
            TimerField::LongBreak => TimerField::Focus,
        }
    }
    pub fn prev(&self) -> TimerField {
        match self {
            TimerField::Focus => TimerField::LongBreak,
            TimerField::Break => TimerField::Focus,
            TimerField::LongBreak => TimerField::Break,
        }
    }
}

pub struct InputState {
    pub mode: InputMode,
    pub goal_buf: String,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            mode: InputMode::Normal,
            goal_buf: String::new(),
        }
    }
}
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

- [ ] **Step 3: Commit**

```bash
git add src/input.rs
git commit -m "feat: InputMode enum and editor state"
```

---

## Task 8: Splash Screen (`src/splash.rs`)

**Files:**
- Modify: `src/splash.rs`

The OLYMPUS FIGlet "Big" font art is hardcoded as a raw string constant. This is the Big-font ASCII art for "OLYMPUS":

- [ ] **Step 1: Implement splash renderer**

```rust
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
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

- [ ] **Step 3: Commit**

```bash
git add src/splash.rs
git commit -m "feat: splash screen with OLYMPUS FIGlet art"
```

---

## Task 9: Main UI Renderer (`src/ui.rs`)

**Files:**
- Modify: `src/ui.rs`

This is the largest rendering module. It reads `App` and `InputState` and renders the full main timer view.

- [ ] **Step 1: Implement the full UI renderer**

```rust
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
    Frame,
};

use crate::app::{App, AppState, Mode};
use crate::digits;
use crate::input::{InputMode, InputState, TimerField};

const SEP: &str = "────────────────────────────────────────────────────";

pub fn render(frame: &mut Frame, app: &App, input: &InputState) {
    let area = frame.size();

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
    // Build all content lines
    let mut lines: Vec<Line> = Vec::new();

    // --- Row 1: mode label  +  session counter ---
    let mode_label = Span::styled(
        app.mode.label(),
        Style::default().add_modifier(Modifier::BOLD),
    );
    let session_label = Span::styled(
        format!("session  {}", app.session_label()),
        Style::default().add_modifier(Modifier::DIM),
    );
    // We'll render these as two separate paragraphs using a horizontal split later.
    // For simplicity, build a single justified line using padding.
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

fn truncate(s: &str, max: usize) -> &str {
    &s[..s.len().min(max)]
}
```

- [ ] **Step 2: Verify compilation**

```bash
cargo build 2>&1
```

- [ ] **Step 3: Commit**

```bash
git add src/ui.rs
git commit -m "feat: main TUI renderer — timer, progress bar, editors, quote"
```

---

## Task 10: Main Entry Point + Event Loop (`src/main.rs`)

**Files:**
- Modify: `src/main.rs`

This wires everything together: terminal setup, splash, tick channel, crossterm events, and the select loop.

- [ ] **Step 1: Implement full main.rs**

```rust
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

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (tick_tx, mut tick_rx) = mpsc::channel::<()>(32);
    tokio::spawn(timer::run(tick_tx));

    let result = run_loop(&mut terminal, &mut app, &mut input_state, &mut tick_rx).await;

    // Cleanup
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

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
                splash::render(frame);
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
    match &input.mode {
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
            let mut focus = *focus;
            let mut brk = *brk;
            let mut long_brk = *long_brk;
            let mut field = field.clone();
            match code {
                KeyCode::Enter => {
                    app.apply_timer_edit(focus, brk, long_brk);
                    input.mode = InputMode::Normal;
                }
                KeyCode::Esc => { input.mode = InputMode::Normal; }
                KeyCode::Up | KeyCode::Down => {
                    field = if code == KeyCode::Up { field.prev() } else { field.next() };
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
                    _ => { app.state = AppState::Running; }
                }
                return false;
            }

            match code {
                KeyCode::Char('q') => { app.state = AppState::QuitPrompt; }
                KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => return true,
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
                _ => {}
            }
        }
    }
    false
}
```

- [ ] **Step 2: Add quit prompt rendering to ui.rs**

In `src/ui.rs`, inside `render_main`, add a check at the top for `AppState::QuitPrompt`:

```rust
// Add this block at the start of render_main, before building lines:
if app.state == crate::app::AppState::QuitPrompt {
    render_quit_prompt(frame, area);
    return;
}
```

And add the function:

```rust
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
```

- [ ] **Step 3: Verify full build with zero errors**

```bash
cargo build --release 2>&1
```

Expected: compiles successfully. Address any errors before proceeding.

- [ ] **Step 4: Smoke test — run the binary**

```bash
./target/release/olympus
```

Expected: splash screen shows for 2.5 seconds, then timer UI appears. `q` + `y` quits cleanly.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs src/ui.rs
git commit -m "feat: event loop, key dispatch, quit prompt — fully wired"
```

---

## Task 11: README

**Files:**
- Create: `README.md`

- [ ] **Step 1: Write README**

```markdown
# OLYMPUS

A terminal-based Pomodoro productivity timer. Monochrome. No fluff. Raw discipline.

## Install

```bash
cargo build --release
cp target/release/olympus ~/.local/bin/
```

## Usage

```bash
olympus
```

## Controls

| Key | Action |
|-----|--------|
| `p` / `Space` | Pause / resume |
| `s` | Skip session |
| `g` | Set goal |
| `e` | Edit timer durations |
| `r` | Reset session |
| `q` | Quit |

## Config

Edit `~/.config/olympus/config.toml` (created on first run):

```toml
[timer]
focus_minutes = 25
break_minutes = 5
long_break_minutes = 15
sessions_until_long_break = 4

[display]
show_percentage = true
bar_width = 32
```
```

- [ ] **Step 2: Commit**

```bash
git add README.md
git commit -m "docs: README with install and usage"
```

---

## Self-Review: Spec Coverage Check

| Spec Requirement | Covered in Task |
|---|---|
| Splash screen 2.5s + FIGlet art | Task 8 |
| 25/5/15 min modes + long break cycling | Task 5 |
| Session counter (N/4) | Task 5 |
| Config file load/save | Task 2 |
| Block-character large time display | Task 4 |
| Progress bar (█/░) + percentage | Task 9 |
| Keybind bar dim | Task 9 |
| Marcus Aurelius quotes (≥12) | Task 3 |
| `p`/Space pause, `s` skip, `g` goal, `e` timer edit, `r` reset, `q` quit | Task 10 |
| Goal editor inline | Tasks 7 + 9 + 10 |
| Timer editor with arrow keys | Tasks 7 + 9 + 10 |
| Bell on session end | Task 5 |
| 2-second notification overlay | Tasks 5 + 9 |
| Terminal too-small guard | Task 9 |
| No color, no borders, monochrome | All UI tasks |
| No mouse capture | Task 10 (no EnableMouseCapture) |
| Quit confirmation prompt | Tasks 5 + 9 + 10 |
| anyhow error propagation | Tasks 2 + 10 |
| `cargo build --release` zero warnings | Task 10 |

All requirements covered.
