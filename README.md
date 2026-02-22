# Rust Boot TUI

A fast, beautiful terminal launcher for your favorite apps. Built with Rust and Ratatui, featuring a **Catppuccin Mocha** color scheme and **Nerd Font** icons.

![Demo](https://img.shields.io/badge/Status-Ready-green)
![License](https://img.shields.io/badge/License-MIT-blue)

## Features

- 🎨 Catppuccin Mocha theme
- ✨ Nerd Font icons
- ⚡ Fast and lightweight
- 🚀 Easy to customize

## Apps Included

| App | Icon | Description |
|-----|------|-------------|
| **Shell** |  | Opens your default shell ($SHELL) |
| **Yazi** | 󰉋 | Terminal file manager |
| **Qwen** | 󱞂 | AI coding agent |

## Installation

### Prerequisites

- [Rust](https://rustup.rs/) installed
- A terminal with **Nerd Font** support (e.g., JetBrains Mono Nerd Font, Fira Code Nerd Font)

### Build & Run

```bash
git clone https://github.com/zaco-tm/rust-boot-tui.git
cd rust-boot-tui
cargo build --release
cargo run --release
```

## Usage

| Key | Action |
|-----|--------|
| `↑` / `k` | Move up |
| `↓` / `j` | Move down |
| `Enter` / `l` | Launch selected app |
| `q` | Quit |

## Auto-Launch on Terminal Start

To automatically launch Rust Boot TUI when opening a new terminal session:

### Ghostty + zsh (macOS)

1. **Add the launch command to your zsh config:**

   ```bash
   nano ~/.zshrc
   ```

2. **Append the following lines:**

   ```bash
   # Auto-launch Rust Boot TUI
   if [ -t 1 ]; then
       /path/to/rust-boot-tui/target/release/rust-boot-tui
       exit
   fi
   ```

   Replace `/path/to/rust-boot-tui` with the actual path (e.g., `~/Dev/QwenCode/Rust\ Boot\ TUI`).

3. **Reload your shell config:**

   ```bash
   source ~/.zshrc
   ```

Now Rust Boot TUI will launch automatically whenever you open a new Ghostty terminal window.

> **Tip:** To temporarily bypass auto-launch, hold a modifier key while opening the terminal, or comment out the lines in `~/.zshrc`.

## Customization

Edit `src/main.rs` to change the apps. Find the `App::new()` function:

```rust
let entries = vec![
    AppEntry {
        name: "Yazi".to_string(),      // Display name
        icon: "󰉋".to_string(),         // Nerd Font icon
        command: "yazi".to_string(),   // Command to run
        args: vec![],                  // Command arguments
    },
    AppEntry {
        name: "Qwen".to_string(),
        icon: "󱞂".to_string(),
        command: "qwen".to_string(),
        args: vec![],
    },
];
```

### Examples

**Change file manager to `lf`:**
```rust
AppEntry {
    name: "lf".to_string(),
    icon: "󰉋".to_string(),
    command: "lf".to_string(),
    args: vec![],
}
```

**Change AI agent to `aider`:**
```rust
AppEntry {
    name: "Aider".to_string(),
    icon: "󱞂".to_string(),
    command: "aider".to_string(),
    args: vec![],
}
```

**Add a new app (e.g., `htop`):**
```rust
AppEntry {
    name: "Htop".to_string(),
    icon: "󰓅".to_string(),
    command: "htop".to_string(),
    args: vec![],
}
```

Find more Nerd Font icons at [nerdfonts.com](https://www.nerdfonts.com/cheat-sheet).

## License

MIT License - feel free to use and modify!
