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
