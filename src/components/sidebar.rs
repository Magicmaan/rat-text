use rat_event::HandleEvent;
use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
use rat_salsa::Control;
use rat_widget::layout::GenericLayout;
use ratatui::{
    layout::{Rect, Size},
    widgets::{Block, Widget},
};

use crate::{
    action::Action,
    app::{Global, LAYOUT_ROWS},
    common::state::AppState,
    event::AppEvent,
    layout::RootLayout,
};

use super::Component;

#[derive(Debug)]
pub struct SideBar {
    area: Rect,
    focus_flag: FocusFlag,
}

impl SideBar {
    pub fn new() -> Self {
        Self {
            area: Rect::default(),
            focus_flag: FocusFlag::default(),
        }
    }
}

impl Component for SideBar {
    fn layout(&self, layout: &mut RootLayout) -> Rect {
        layout.set_left_border_width(20);
        let mut area = layout.left_side();

        let bottom_side = layout.bottom_side();

        area.resize(Size::new(area.width, area.height - bottom_side.height))
    }

    fn render(
        &self,
        buffer: &mut ratatui_core::buffer::Buffer,
        area: ratatui_core::layout::Rect,
        _state: &AppState,
        _global: &Global,
    ) {
        let block = Block::default()
            .title("Sidebar")
            .borders(ratatui::widgets::Borders::ALL);
        block.render(area, buffer);
    }

    fn init(
        &mut self,
        state: &mut crate::common::state::AppState,
        global: &mut crate::app::Global,
    ) -> Result<rat_salsa::Control<crate::action::Action>, anyhow::Error> {
        todo!()
    }
}

impl HandleEvent<crate::event::AppEvent, rat_event::Regular, Control<Action>> for SideBar {
    fn handle(
        &mut self,
        event: &crate::event::AppEvent,
        qualifier: rat_event::Regular,
    ) -> Control<Action> {
        Control::Continue
    }
}
impl HasFocus for SideBar {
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
