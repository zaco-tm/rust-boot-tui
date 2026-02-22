use std::io;
use std::process::Command;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{prelude::*, widgets::*};

#[derive(Clone)]
struct AppEntry {
    name: String,
    icon: String,
    command: String,
    args: Vec<String>,
}

struct App {
    entries: Vec<AppEntry>,
    selected: usize,
    should_quit: bool,
    launch_index: Option<usize>,
}

impl App {
    fn new() -> Self {
        let entries = vec![
            AppEntry {
                name: "Shell".to_string(),
                icon: "".to_string(),
                command: std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string()),
                args: vec![],
            },
            AppEntry {
                name: "Yazi".to_string(),
                icon: "󰉋".to_string(),
                command: "yazi".to_string(),
                args: vec![],
            },
            AppEntry {
                name: "Qwen".to_string(),
                icon: "󱞂".to_string(),
                command: "qwen".to_string(),
                args: vec![],
            },
        ];
        Self {
            entries,
            selected: 0,
            should_quit: false,
            launch_index: None,
        }
    }

    fn select_next(&mut self) {
        if self.selected < self.entries.len() - 1 {
            self.selected += 1;
        }
    }

    fn select_previous(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    fn launch_selected(&mut self) {
        self.launch_index = Some(self.selected);
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;

    let mut app = App::new();

    loop {
        if app.should_quit {
            break;
        }

        // If we need to launch an app, do it
        if let Some(idx) = app.launch_index.take() {
            // Restore terminal before launching
            disable_raw_mode()?;
            io::stdout().execute(LeaveAlternateScreen)?;

            let entry = &app.entries[idx];
            let _ = Command::new(&entry.command).args(&entry.args).status();

            // Re-initialize terminal after app exits
            enable_raw_mode()?;
            io::stdout().execute(EnterAlternateScreen)?;
            terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        }

        terminal.draw(|frame| ui(frame, &app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') => app.should_quit = true,
                KeyCode::Down | KeyCode::Char('j') => app.select_next(),
                KeyCode::Up | KeyCode::Char('k') => app.select_previous(),
                KeyCode::Enter | KeyCode::Char('l') => app.launch_selected(),
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}

fn ui(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Catppuccin Mocha colors
    let base = Color::Rgb(30, 30, 46);
    let text = Color::Rgb(205, 214, 244);
    let overlay0 = Color::Rgb(108, 112, 134);
    let surface1 = Color::Rgb(69, 71, 90);
    let blue = Color::Rgb(137, 180, 250);
    let lavender = Color::Rgb(180, 190, 254);
    let peach = Color::Rgb(250, 179, 135);
    let pink = Color::Rgb(245, 194, 231);
    let green = Color::Rgb(166, 227, 161);

    let main_block = Block::default()
        .title(format!("  {} Rust Boot TUI {} ", "", ""))
        .title_style(Style::default().fg(lavender).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(blue))
        .border_type(BorderType::Rounded)
        .style(Style::default().bg(base));

    let inner_area = main_block.inner(area);
    frame.render_widget(main_block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(inner_area);

    // Title with emoji
    let title = Paragraph::new(format!("{} Select an application to launch {}", "✨", "✨"))
        .style(Style::default().fg(pink))
        .alignment(Alignment::Center);
    frame.render_widget(title, chunks[0]);

    // App list with icons
    let items: Vec<ListItem> = app
        .entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let (icon_style, prefix) = if i == app.selected {
                (Style::default().fg(peach).add_modifier(Modifier::BOLD), "❯ ")
            } else {
                (Style::default().fg(text), "  ")
            };
            
            let icon = Span::styled(format!("{} ", entry.icon), Style::default().fg(green));
            let name = Span::styled(format!("{}", entry.name), icon_style);
            ListItem::new(Line::from(vec![
                Span::raw(prefix),
                icon,
                name,
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(surface1))
                .border_type(BorderType::Rounded),
        )
        .highlight_style(Style::default().bg(surface1).add_modifier(Modifier::BOLD));
    frame.render_widget(list, chunks[1]);

    // Help with icons
    let help = Paragraph::new(Line::from(vec![
        Span::styled("▲", Style::default().fg(lavender)),
        Span::raw(" Up  "),
        Span::styled("▼", Style::default().fg(lavender)),
        Span::raw(" Down  "),
        Span::styled("󰌑", Style::default().fg(pink)),
        Span::raw(" Launch  "),
        Span::styled("q", Style::default().fg(pink).add_modifier(Modifier::BOLD)),
        Span::raw(" Quit"),
    ]))
    .style(Style::default().fg(overlay0))
    .alignment(Alignment::Center);
    frame.render_widget(help, chunks[2]);
}
