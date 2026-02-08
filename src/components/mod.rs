use std::fmt::Debug;

use anyhow::Error;
use rat_event::{
    HandleEvent, Regular,
    crossterm::event::{KeyEvent, MouseEvent},
};
use rat_focus::HasFocus;
use rat_salsa::Control;
use rat_widget::layout::GenericLayout;
use ratatui_core::{buffer, layout::Rect};

use crate::{
    action::Action, app::Global, common::state::AppState, event::AppEvent, layout::RootLayout,
};

pub mod editor;
pub mod mainbar;
pub mod sidebar;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum ComponentName {
    Editor,
    Sidebar,
    Mainbar,
    None,
}
impl ToString for ComponentName {
    fn to_string(&self) -> String {
        match self {
            ComponentName::Editor => "editor".to_string(),
            ComponentName::Sidebar => "sidebar".to_string(),
            ComponentName::Mainbar => "mainbar".to_string(),
            ComponentName::None => "none".to_string(),
        }
    }
}
impl From<&str> for ComponentName {
    fn from(value: &str) -> Self {
        match value {
            "sidebar" => ComponentName::Sidebar,
            "mainbar" => ComponentName::Mainbar,
            _ => ComponentName::None,
        }
    }
}

pub trait Component: Debug + HandleEvent<AppEvent, Regular, Control<Action>> + HasFocus {
    fn layout<'a>(&self, layout: &mut RootLayout) -> Rect {
        Rect::default()
    }

    fn init(&mut self, state: &mut AppState, global: &mut Global)
    -> Result<Control<Action>, Error>;

    fn update(&mut self, action: &Action, state: &mut AppState) -> Result<Option<Action>, Error> {
        Ok(None)
    }

    fn handle_key_event(
        &mut self,
        key_event: &KeyEvent,
        state: &mut AppState,
    ) -> Result<Option<Action>, Error> {
        Ok(None)
    }

    fn handle_mouse_event(
        &mut self,
        mouse_event: &MouseEvent,
        state: &mut AppState,
    ) -> Result<Option<Action>, Error> {
        Ok(None)
    }

    fn render(&self, buffer: &mut buffer::Buffer, area: Rect, state: &AppState, global: &Global) {}
}
