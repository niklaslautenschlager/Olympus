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
/// Precondition: minutes <= 99, seconds <= 59
pub fn render_time(minutes: u64, seconds: u64) -> Vec<String> {
    let m0 = ((minutes / 10) as usize).min(9);
    let m1 = ((minutes % 10) as usize).min(9);
    let s0 = ((seconds / 10) as usize).min(9);
    let s1 = ((seconds % 10) as usize).min(9);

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
