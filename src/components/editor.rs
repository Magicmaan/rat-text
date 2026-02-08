use rat_event::HandleEvent;
use rat_focus::{FocusBuilder, FocusFlag, HasFocus};
use rat_salsa::Control;
use rat_widget::layout::GenericLayout;
use ratatui::{
    layout::{Rect, Size},
    text::Text,
    widgets::{Block, Padding, Paragraph, Widget},
};

use crate::{
    action::Action, app::Global, common::state::AppState, event::AppEvent, layout::RootLayout,
};

use super::Component;

#[derive(Debug)]
pub struct Editor {
    area: Rect,
    focus_flag: FocusFlag,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            area: Rect::default(),
            focus_flag: FocusFlag::default(),
        }
    }
}

impl Component for Editor {
    fn layout(&self, layout: &mut RootLayout) -> Rect {
        layout.set_left_border_width(20);

        let mut area = layout.centre();
        area.y = layout.top_side().y;
        area.height += layout.top_side().height;

        area.width += layout.right_side().width;

        area
    }

    fn render(
        &self,
        buffer: &mut ratatui_core::buffer::Buffer,
        area: ratatui_core::layout::Rect,
        _state: &AppState,
        _global: &Global,
    ) {
        println!("{}", self.focus_flag.to_string());
        let block = Block::default().padding(Padding::uniform(1));

        let inner = block.inner(area);
        block.render(area, buffer);

        let text = Text::raw("Hello World");
        let paragraph = Paragraph::new(text);
        paragraph.render(inner, buffer);
    }

    fn init(
        &mut self,
        state: &mut crate::common::state::AppState,
        global: &mut crate::app::Global,
    ) -> Result<rat_salsa::Control<crate::action::Action>, anyhow::Error> {
        todo!()
    }
}

impl HandleEvent<crate::event::AppEvent, rat_event::Regular, Control<Action>> for Editor {
    fn handle(
        &mut self,
        event: &crate::event::AppEvent,
        qualifier: rat_event::Regular,
    ) -> Control<Action> {
        Control::Continue
    }
}

impl HasFocus for Editor {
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
