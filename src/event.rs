use rat_salsa::{Control, event::RenderedEvent};
use ratatui_crossterm::crossterm::event::Event;

/// Application wide messages.
#[derive(Debug)]
pub enum AppEvent {
    Event(Event),
    Rendered,
    Message(String),
    Action(crate::action::Action),
}

impl From<RenderedEvent> for AppEvent {
    fn from(_: RenderedEvent) -> Self {
        Self::Rendered
    }
}

impl From<Event> for AppEvent {
    fn from(value: Event) -> Self {
        Self::Event(value)
    }
}
