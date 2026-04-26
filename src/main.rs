use std::{
    io::{self, Stdout},
    time::Duration,
};

use crossterm::{
    event::{Event, EventStream, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use futures::StreamExt;
use ratatui::{
    Terminal,
    layout::{Alignment, Constraint, Direction, Layout},
    prelude::CrosstermBackend,
    style::{Color, Modifier, Style, Stylize},
    widgets::{Block, Borders, Paragraph},
};
use tokio::time::interval;

struct App {
    counter: u64,
    tick_rate: Duration,
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let mut terminal = setup()?;
    let mut app = App {
        counter: 0,
        tick_rate: Duration::from_millis(150),
    };
    let result = run_app(&mut terminal, &mut app).await;
    teardown(&mut terminal)?;
    result
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    let mut ticker = interval(app.tick_rate);
    let mut events = EventStream::new();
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

            let main = Paragraph::new(format!(
                "homelab tick: {} -- homelab tickrate: {}",
                app.counter,
                app.tick_rate.as_millis(),
            ))
            .alignment(Alignment::Center);

            let bottom_text = Paragraph::new("press q to quit")
                .style(Style::default().add_modifier(Modifier::DIM))
                .alignment(Alignment::Left)
                .italic();

            frame.render_widget(block, chunks[0]);
            frame.render_widget(main, vertical_chunks[1]);
            frame.render_widget(bottom_text, chunks[1]);
        })?;

        tokio::select! {
            _ = ticker.tick() => {
                app.counter += 1;
            }
            maybe_event = events.next() => {
                match maybe_event {
                    Some(Ok(Event::Key(key))) if key.code == KeyCode::Char('q') => {
                        return Ok(());
                    }
                    Some(Ok(_)) => {}
                    Some(Err(e)) => return Err(e),
                    None => return Ok(()),
                }
            }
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
