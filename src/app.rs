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
    /// Total FOCUS sessions completed across all cycles
    pub sessions_completed: u32,
    /// Focus sessions completed within the current cycle (resets after long break)
    pub sessions_in_cycle: u32,
    /// How many long breaks completed — drives cycle progression: 0→4, 1→8, 2+→12
    pub long_breaks_completed: u32,
    /// Current goal text
    pub goal: Option<String>,
    /// Index into the quotes list for the displayed quote
    pub quote_idx: usize,
    /// Accumulated running seconds for quote rotation (every 300s = 5 min)
    pub quote_elapsed_secs: u64,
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
            sessions_in_cycle: 0,
            long_breaks_completed: 0,
            goal: None,
            quote_idx: 0,
            quote_elapsed_secs: 0,
            splash_ticks: 25,
            pre_quit_state: AppState::Paused,
            tick_counter: 0,
            config,
        }
    }

    /// Number of focus sessions per cycle based on progression: 4 → 8 → 12
    pub fn effective_cycle(&self) -> u32 {
        match self.long_breaks_completed {
            0 => 4,
            1 => 8,
            _ => 12,
        }
    }

    pub fn tick(&mut self) {
        match self.state {
            AppState::Splash => {
                if self.splash_ticks > 0 {
                    self.splash_ticks -= 1;
                } else {
                    // Wait for user to press start after splash
                    self.state = AppState::Paused;
                }
            }
            AppState::Running => {
                self.tick_counter += 1;
                if self.tick_counter >= 10 {
                    self.tick_counter = 0;
                    self.quote_elapsed_secs += 1;
                    // Rotate quote every 5 minutes of running time
                    if self.quote_elapsed_secs % 300 == 0 {
                        self.quote_idx = self.quote_idx.wrapping_add(1);
                    }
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
                self.sessions_in_cycle += 1;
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
        if self.sessions_in_cycle >= self.effective_cycle() {
            Mode::LongBreak
        } else {
            Mode::Break
        }
    }

    fn advance_mode(&mut self) {
        let was_long_break = self.mode == Mode::LongBreak;
        self.mode = match self.mode {
            Mode::Focus => self.next_break_mode(),
            Mode::Break | Mode::LongBreak => {
                // Rotate to a new quote for the next focus session
                self.quote_idx = self.quote_idx.wrapping_add(1);
                if was_long_break {
                    self.long_breaks_completed += 1;
                    self.sessions_in_cycle = 0;
                }
                Mode::Focus
            }
        };
        self.reset_timer_for_mode();
        self.tick_counter = 0;
        // Require manual start for every new session/break
        self.state = AppState::Paused;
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

    pub fn toggle_light_mode(&mut self) {
        self.config.display.light_mode = !self.config.display.light_mode;
        let _ = crate::config::save(&self.config);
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

    /// "current / total" label reflecting the active cycle size
    pub fn session_label(&self) -> String {
        let cycle = self.effective_cycle();
        // sessions_in_cycle is completed sessions; current is the one in progress
        let current = (self.sessions_in_cycle + 1).min(cycle);
        format!("{} / {}", current, cycle)
    }

    pub fn current_quote(&self) -> &'static str {
        quotes::pick(self.quote_idx)
    }

    /// True when the timer hasn't started yet (full time remaining, paused)
    pub fn is_unstarted(&self) -> bool {
        self.state == AppState::Paused && self.remaining_secs == self.total_secs
    }
}
