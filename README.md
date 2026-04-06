# Olympus

A terminal-based Pomodoro timer built in Rust. It runs entirely in your terminal, keeps you focused on one task at a time and gets out of your way.

## What it does

Olympus runs focus sessions followed by breaks. After each session it waits for you to press start, so you stay in control of the pace. The timer display uses large block-character figures, philosopher quotes rotate every five minutes to keep things fresh and the whole thing works without a mouse, a browser or an internet connection.

## Key features

- Large ANSI Shadow clock display for at-a-glance time remaining
- Progressive session cycles: 4 sessions per cycle, then 8, then 12
- Manual start for every session and break, nothing runs without you
- Goal line at the top so you always see what you are working on
- Rotating philosopher quotes on learning, focus and discipline
- Light mode toggle that persists between sessions
- Configurable focus, break and long break durations
- Progress bar with optional percentage

## Prerequisites

You need Rust installed. The quickest way is via rustup:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Minimum Rust version: 1.70. Any recent stable release works fine.

Your terminal needs to support Unicode block characters and box-drawing characters. Most modern terminals do. If the logo looks broken on launch, check that your terminal font includes Unicode coverage. Any modern monospace font works.

## Installation

Clone the repository and install with Cargo:

```
git clone https://github.com/yourname/olympus.git
cd olympus
cargo install --path .
```

Cargo places the binary at `~/.cargo/bin/olympus`. If that directory is on your PATH, typing `olympus` in any terminal will launch it.

To update to a newer version, pull the latest changes and run `cargo install --path .` again from the project directory.

## Usage

Launch the app:

```
olympus
```

The splash screen appears for a couple of seconds, then the timer loads in a paused state. Press `p` or `space` to start your first session.

### Keybindings

| Key | Action |
|-----|--------|
| `p` or `space` | Start, pause or resume |
| `s` | Skip to the next session or break |
| `g` | Set or update your current goal |
| `e` | Edit timer durations |
| `r` | Reset the current timer |
| `l` | Toggle light mode |
| `q` | Quit |
| `Ctrl+C` | Quit immediately |

### Setting a goal

Press `g`, type your goal for the session and hit `Enter`. It appears at the top of the screen for the rest of your session. Press `Esc` to cancel without saving.

### Editing timer durations

Press `e` to open the timer editor. Use the arrow keys to move between focus, break and long break fields. `Left` and `Right` adjust the value in minutes. Press `Enter` to apply, `Esc` to cancel. Changes are saved to your config file.

### Session progression

Olympus uses a progressive cycle system. Your first set of sessions runs in groups of four before a long break. After that first long break the cycle grows to eight. After the second long break it caps at twelve. The session counter in the top right always reflects the current cycle size.

### Light mode

Press `l` to toggle light mode. It switches to black text on a white background. The setting is saved to your config file and persists the next time you open the app.

## Configuration

The config file lives at `~/.config/olympus/config.toml` and is created automatically on first run. You can edit it by hand.

```toml
[timer]
focus_minutes = 25
break_minutes = 5
long_break_minutes = 15
sessions_until_long_break = 4

[display]
show_percentage = true
bar_width = 32
light_mode = false
```

All values are optional. Olympus falls back to defaults for anything missing or removed.

## Building without installing

If you want to build without installing system-wide:

```
cargo build --release
```

The binary lands at `target/release/olympus`. You can copy it anywhere on your PATH from there.

## Terminal compatibility

Olympus requires a terminal at least 60 columns wide and 20 rows tall. If your terminal is smaller it will prompt you to resize. The app renders correctly in iTerm2, Alacritty, Kitty, GNOME Terminal and Windows Terminal. It works in most other terminals that handle Unicode and ANSI escape codes.
