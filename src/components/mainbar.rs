use rat_event::HandleEvent;
use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
use rat_salsa::Control;
use ratatui::{
    layout::Rect,
    widgets::{Block, Widget},
};

use crate::{
    action::Action, app::Global, common::state::AppState, event::AppEvent, layout::RootLayout,
};

use super::Component;

#[derive(Debug)]
pub struct MainBarState {
    area: Rect,
    focus_flag: FocusFlag,
}

impl MainBarState {
    pub fn new() -> Self {
        Self {
            area: Rect::default(),
            focus_flag: FocusFlag::default(),
        }
    }
}

impl Component for MainBarState {
    fn layout(&self, layout: &mut RootLayout) -> Rect {
        layout.set_left_border_width(20);
        let area = layout.bottom_side();
        // let top_left = layout.widget(layout.try_index_of((0, 0)).unwrap_or_default());
        area
    }

    fn render(
        &self,
        buffer: &mut ratatui_core::buffer::Buffer,
        area: ratatui_core::layout::Rect,
        _state: &AppState,
        _global: &Global,
    ) {
        let block = Block::default()
            .title("MainBar")
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(ratatui::widgets::BorderType::HeavyDoubleDashed);
        block.render(area, buffer);
    }

    fn init(
        &mut self,
        state: &mut crate::common::state::AppState,
        global: &mut crate::app::Global,
    ) -> Result<rat_salsa::Control<crate::action::Action>, anyhow::Error> {
        todo!()
    }

    fn update(
        &mut self,
        action: &Action,
        state: &mut AppState,
    ) -> Result<Option<Action>, anyhow::Error> {
        Ok(None)
    }

    fn handle_key_event(
        &mut self,
        key_event: &ratatui::crossterm::event::KeyEvent,
        state: &mut AppState,
    ) -> Result<Option<Action>, anyhow::Error> {
        Ok(None)
    }

    fn handle_mouse_event(
        &mut self,
        mouse_event: &ratatui::crossterm::event::MouseEvent,
        state: &mut AppState,
    ) -> Result<Option<Action>, anyhow::Error> {
        Ok(None)
    }
}

impl HandleEvent<crate::event::AppEvent, rat_event::Regular, Control<Action>> for MainBarState {
    fn handle(
        &mut self,
        event: &crate::event::AppEvent,
        qualifier: rat_event::Regular,
    ) -> Control<Action> {
        Control::Continue
    }
}

impl HasFocus for MainBarState {
    fn build(&self, builder: &mut FocusBuilder) {
        builder.widget(self);
    }

    fn focus(&self) -> FocusFlag {
        self.focus_flag.clone()
    }

    fn area(&self) -> Rect {
        self.area
    }
}
