use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style, Stylize},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::AppState;

pub fn render(frame: &mut Frame, state: &AppState) {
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

    let main =
        Paragraph::new(format!("homelab tick: {}", state.tick_count)).alignment(Alignment::Center);

    let message_text = state.last_message.as_deref().unwrap_or("(no key yet)");
    let message = Paragraph::new(format!("last key: {message_text}"))
        .style(Style::default().fg(Color::Yellow))
        .alignment(Alignment::Center);

    let bottom_text = Paragraph::new("press q to quit")
        .style(Style::default().add_modifier(Modifier::DIM))
        .alignment(Alignment::Left)
        .italic();

    frame.render_widget(block, chunks[0]);
    frame.render_widget(main, vertical_chunks[1]);
    frame.render_widget(message, vertical_chunks[2]);
    frame.render_widget(bottom_text, chunks[1]);
}
