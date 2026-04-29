mod app;
mod config;
mod ui;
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
use ratatui::{Terminal, prelude::CrosstermBackend};
use tokio::time::interval;

use crate::{app::AppState, config::Config, ui::render};

const TICK_RATE: u64 = 150;

#[tokio::main]
async fn main() -> io::Result<()> {
    let cfg = Config {
        tick_rate: Duration::from_millis(TICK_RATE),
    };
    let mut state = AppState { tick_count: 0 };
    let mut terminal = setup()?;
    let result = run_app(&mut terminal, &mut state, &cfg).await;
    teardown(&mut terminal)?;
    result
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    state: &mut AppState,
    cfg: &Config,
) -> io::Result<()> {
    let mut ticker = interval(cfg.tick_rate);
    let mut events = EventStream::new();
    loop {
        terminal.draw(|frame| render(frame, state))?;

        tokio::select! {
            _ = ticker.tick() => {
                state.tick_count += 1;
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
