use crate::git::FileStatus;
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::io::Stdout;

/// Terminal-based file selection UI used to pick which changed files should be
/// included in the generated commit.
pub struct FileSelector {
    files: Vec<FileStatus>,
    selected: usize,
    selected_files: Vec<bool>,
}

impl FileSelector {
    /// Create a new `FileSelector` from a list of `FileStatus` values.
    pub fn new(files: Vec<FileStatus>) -> Self {
        let len = files.len();
        FileSelector {
            files,
            selected: 0,
            selected_files: vec![false; len],
        }
    }

    /// Run the interactive UI and return the indices of the selected files.
    ///
    /// The function switches the terminal into alternate screen mode and enables
    /// raw input handling while the UI is active.
    pub fn run(&mut self) -> Result<Vec<usize>> {
        enable_raw_mode()?;
        let mut stdout = std::io::stdout();
        execute!(stdout, EnterAlternateScreen)?;

        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let result = self.ui_loop(&mut terminal)?;

        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        disable_raw_mode()?;

        Ok(result)
    }

    fn ui_loop(&mut self, terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<Vec<usize>> {
        loop {
            terminal.draw(|f| self.draw_ui(f))?;

            // Poll for events with a short timeout so the UI stays responsive.
            if crossterm::event::poll(std::time::Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    // Only process key press events.
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Up => self.previous(),
                            KeyCode::Down => self.next(),
                            KeyCode::Char(' ') => self.toggle_selected(),
                            KeyCode::Char('a') | KeyCode::Char('A') => self.select_all(),
                            KeyCode::Char('d') | KeyCode::Char('D') => self.deselect_all(),
                            KeyCode::Enter => break,
                            KeyCode::Esc => {
                                self.deselect_all();
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        Ok(self
            .selected_files
            .iter()
            .enumerate()
            .filter_map(|(i, &selected)| if selected { Some(i) } else { None })
            .collect())
    }

    fn draw_ui(&self, f: &mut Frame) {
        let size = f.size();

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([Constraint::Min(5), Constraint::Length(3)])
            .split(size);

        let items: Vec<ListItem> = self
            .files
            .iter()
            .enumerate()
            .map(|(i, file)| {
                let checkbox = if self.selected_files[i] { "[x]" } else { "[ ]" };
                let status_str = format!("{:?}", file.status);
                let path_display = file.path.display().to_string();
                let style = if i == self.selected {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };

                ListItem::new(Line::from(vec![
                    Span::styled(checkbox.to_string(), style),
                    Span::raw(" "),
                    Span::styled(path_display, style),
                    Span::raw(" "),
                    Span::styled(format!("({})", status_str), style),
                ]))
            })
            .collect();

        let list = List::new(items)
            .block(Block::default().title("Select Files").borders(Borders::ALL))
            .style(Style::default());

        f.render_widget(list, chunks[0]);

        let help = Paragraph::new(
            "↑/↓ navigate | Space toggle | a select all | d deselect all | Enter confirm | Esc cancel",
        )
        .block(Block::default().borders(Borders::ALL))
        .alignment(Alignment::Center);

        f.render_widget(help, chunks[1]);
    }

    fn next(&mut self) {
        if !self.files.is_empty() {
            self.selected = (self.selected + 1) % self.files.len();
        }
    }

    fn previous(&mut self) {
        if !self.files.is_empty() {
            self.selected = if self.selected == 0 {
                self.files.len() - 1
            } else {
                self.selected - 1
            };
        }
    }

    fn toggle_selected(&mut self) {
        if self.selected < self.selected_files.len() {
            self.selected_files[self.selected] = !self.selected_files[self.selected];
        }
    }

    fn select_all(&mut self) {
        self.selected_files.iter_mut().for_each(|x| *x = true);
    }

    fn deselect_all(&mut self) {
        self.selected_files.iter_mut().for_each(|x| *x = false);
    }
}
