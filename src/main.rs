use std::{
    io::{self, Stdout},
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    layout::{Alignment, Constraint, Direction, Layout},
    prelude::CrosstermBackend,
    style::{Color, Modifier, Style, Stylize},
    widgets::{Block, Borders, Paragraph},
};

struct App {
    counter: u64,
    last_tick: Instant,
    tick_rate: Duration,
}

fn main() -> io::Result<()> {
    let mut terminal = setup()?;
    let mut app = App {
        counter: 0,
        last_tick: Instant::now(),
        tick_rate: Duration::from_millis(250),
    };
    let result = run_app(&mut terminal, &mut app);
    teardown(&mut terminal)?;
    result
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|frame| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(0), Constraint::Length(1)])
                .split(frame.area());

            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::LightCyan));
            let inner = block.inner(chunks[0]);
            let vertical_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Fill(1),
                    Constraint::Length(1),
                    Constraint::Fill(1),
                ])
                .split(inner);

            let main = Paragraph::new(format!("homelab tick: {}", app.counter))
                .alignment(Alignment::Center);

            let bottom_text = Paragraph::new("press q to quit")
                .style(Style::default().add_modifier(Modifier::DIM))
                .alignment(Alignment::Left)
                .italic();

            frame.render_widget(block, chunks[0]);
            frame.render_widget(main, vertical_chunks[1]);
            frame.render_widget(bottom_text, chunks[1]);
        })?;

        let timeout = app.tick_rate.saturating_sub(app.last_tick.elapsed());

        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.code == KeyCode::Char('q')
        {
            return Ok(());
        }

        if app.last_tick.elapsed() >= app.tick_rate {
            app.counter += 1;
            app.last_tick = Instant::now();
        }
    }
}

fn setup() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    Terminal::new(CrosstermBackend::new(stdout))
}

fn teardown(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
