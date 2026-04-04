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
    Notification {
        message: [&'static str; 2],
        ticks_remaining: u8,
    },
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
    /// State to restore when quit prompt is dismissed
    pub pre_quit_state: AppState,
    /// Sub-second tick counter: decrement remaining_secs every 10 ticks (1s)
    tick_counter: u8,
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
            pre_quit_state: AppState::Running,
            tick_counter: 0,
            config,
        }
    }

    pub fn tick(&mut self) {
        match self.state {
            AppState::Splash => {
                if self.splash_ticks > 0 {
                    self.splash_ticks -= 1;
                } else {
                    self.state = AppState::Running;
                }
            }
            AppState::Running => {
                self.tick_counter += 1;
                if self.tick_counter >= 10 {
                    self.tick_counter = 0;
                    if self.remaining_secs > 0 {
                        self.remaining_secs -= 1;
                    } else {
                        self.session_complete();
                    }
                }
            }
            AppState::Notification {
                ref mut ticks_remaining,
                ..
            } => {
                if *ticks_remaining > 0 {
                    *ticks_remaining -= 1;
                }
            }
            _ => {}
        }
        // After the match, check if notification expired (ticks_remaining just hit 0)
        if matches!(
            self.state,
            AppState::Notification {
                ticks_remaining: 0,
                ..
            }
        ) {
            self.advance_mode();
        }
    }

    fn session_complete(&mut self) {
        // Ring bell
        print!("\x07");
        let msg = match self.mode {
            Mode::Focus => {
                self.sessions_completed += 1;
                ["FOCUS COMPLETE", "time for a break."]
            }
            Mode::Break | Mode::LongBreak => ["BREAK OVER", "back to work."],
        };
        self.state = AppState::Notification {
            message: msg,
            ticks_remaining: 20, // 20 ticks × 100ms = 2 seconds
        };
    }

    fn next_break_mode(&self) -> Mode {
        let interval = self.config.timer.sessions_until_long_break.max(1);
        if self.sessions_completed % interval == 0 {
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
        self.tick_counter = 0;
        self.state = AppState::Running;
    }

    pub fn skip(&mut self) {
        self.advance_mode();
    }

    pub fn reset(&mut self) {
        self.remaining_secs = self.total_secs;
        self.tick_counter = 0;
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
        let total = self.config.timer.sessions_until_long_break.max(1);
        let current = (self.sessions_completed % total) + 1;
        format!("{} / {}", current, total)
    }

    pub fn current_quote(&self) -> &'static str {
        quotes::pick(self.quote_idx)
    }
}
