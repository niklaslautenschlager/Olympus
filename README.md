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
| `s` | Skip current session |
| `g` | Set session goal |
| `e` | Edit timer durations |
| `r` | Reset current session |
| `q` | Quit (with confirmation) |
| `Ctrl+C` | Quit immediately |

### Goal editor (`g`)

Type your goal and press `Enter` to confirm, `Esc` to cancel.

### Timer editor (`e`)

Use `↑` / `↓` to select a field, `←` / `→` (or `-` / `+`) to adjust by 1 minute.
Press `Enter` to apply, `Esc` to cancel. Changes are saved to config.

## Config

Edit `~/.config/olympus/config.toml` (created on first run with defaults):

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

## Session cycle

FOCUS → BREAK → FOCUS → BREAK → FOCUS → BREAK → FOCUS → **LONG BREAK** → repeat
