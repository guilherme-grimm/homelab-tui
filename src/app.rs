use std::{io, ops::ControlFlow};
pub struct AppState {
    pub tick_count: u64,
    pub last_message: Option<String>,
}

pub enum Update {
    Tick,
    Message(String),
    Quit,
    NoOp,
}

pub async fn next_update(
    ticker: &mut tokio::time::Interval,
    events: &mut crossterm::event::EventStream,
) -> io::Result<Update> {
    use crossterm::event::{Event, KeyCode};
    use futures::StreamExt;

    tokio::select! {
    _ = ticker.tick() => Ok(Update::Tick),
    maybe_event = events.next() => match maybe_event {
        Some(Ok(Event::Key(key))) if key.code == KeyCode::Char('q') => Ok(Update::Quit),
        Some(Ok(Event::Key(key))) => Ok(Update::Message(format!("{:?}", key.code))),
        Some(Ok(_)) => Ok(Update::NoOp),
        Some(Err(e)) => Err(e),
        None => Ok(Update::Quit),
        }
    }
}

pub fn apply(state: &mut AppState, update: Update) -> std::ops::ControlFlow<()> {
    match update {
        Update::Tick => {
            state.tick_count += 1;
            ControlFlow::Continue(())
        }
        Update::Message(s) => {
            state.last_message = Some(s);
            ControlFlow::Continue(())
        }
        Update::Quit => ControlFlow::Break(()),
        Update::NoOp => ControlFlow::Continue(()),
    }
}
