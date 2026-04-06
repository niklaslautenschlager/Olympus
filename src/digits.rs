// ANSI Shadow figlet digits — 6 rows each, padded to 9 chars wide to match the logo font
const DIGITS: [&[&str]; 10] = [
    // 0
    &[
        " ██████╗ ",
        "██╔═████╗",
        "██║██╔██║",
        "████╔╝██║",
        "╚██████╔╝",
        " ╚═════╝ ",
    ],
    // 1 (natural width 4, centered in 9)
    &[
        "   ██╗   ",
        "  ███║   ",
        "  ╚██║   ",
        "   ██║   ",
        "   ██║   ",
        "   ╚═╝   ",
    ],
    // 2 (natural width 8, padded left by 1)
    &[
        " ██████╗ ",
        " ╚════██╗",
        "  █████╔╝",
        " ██╔═══╝ ",
        " ███████╗",
        " ╚══════╝",
    ],
    // 3 (natural width 8, padded left by 1)
    &[
        " ██████╗ ",
        " ╚════██╗",
        "  █████╔╝",
        "  ╚═══██╗",
        " ██████╔╝",
        " ╚═════╝ ",
    ],
    // 4 (natural width 8, padded left by 1)
    &[
        " ██╗  ██╗",
        " ██║  ██║",
        " ███████║",
        " ╚════██║",
        "      ██║",
        "      ╚═╝",
    ],
    // 5 (natural width 8, padded left by 1)
    &[
        " ███████╗",
        " ██╔════╝",
        " ███████╗",
        " ╚════██║",
        " ███████║",
        " ╚══════╝",
    ],
    // 6
    &[
        " ██████╗ ",
        "██╔════╝ ",
        "███████╗ ",
        "██╔═══██╗",
        "╚██████╔╝",
        " ╚═════╝ ",
    ],
    // 7 (natural width 8, padded left by 1)
    &[
        " ███████╗",
        " ╚════██║",
        "     ██╔╝",
        "    ██╔╝ ",
        "    ██║  ",
        "    ╚═╝  ",
    ],
    // 8 (natural width 8, padded left by 1)
    &[
        "  █████╗ ",
        " ██╔══██╗",
        " ╚█████╔╝",
        " ██╔══██╗",
        " ╚█████╔╝",
        "  ╚════╝ ",
    ],
    // 9 (natural width 8, padded left by 1)
    &[
        "  █████╗ ",
        " ██╔══██╗",
        " ╚██████║",
        "  ╚═══██║",
        "  █████╔╝",
        "  ╚════╝ ",
    ],
];

const COLON: &[&str] = &["   ", "██╗", "╚═╝", "██╗", "╚═╝", "   "];

/// Render MM:SS into 6 rows of text using ANSI Shadow figlet style.
/// Precondition: minutes <= 99, seconds <= 59
pub fn render_time(minutes: u64, seconds: u64) -> Vec<String> {
    let m0 = ((minutes / 10) as usize).min(9);
    let m1 = ((minutes % 10) as usize).min(9);
    let s0 = ((seconds / 10) as usize).min(9);
    let s1 = ((seconds % 10) as usize).min(9);

    (0..6)
        .map(|row| {
            format!(
                "{}{}{}{}{}",
                DIGITS[m0][row], DIGITS[m1][row],
                COLON[row],
                DIGITS[s0][row], DIGITS[s1][row]
            )
        })
        .collect()
}
