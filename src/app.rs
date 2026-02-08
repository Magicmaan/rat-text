use core::panic;
use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use crate::action::{self, Action};
use crate::common::state::AppState;
use crate::components::editor::Editor;
use crate::components::mainbar::MainBarState;
use crate::components::sidebar::SideBar;
use crate::components::{Component, ComponentName};
use crate::event::AppEvent;
use crate::layout::RootLayout;
use crate::util::ComponentCache;
use anyhow::Error;
use log::error;
use rat_event::try_flow;
use rat_focus::Focus;
use rat_focus::ratatui::layout;
use rat_salsa::{Control, SalsaAppContext, SalsaContext};
use rat_theme4::palette::Colors;
use rat_theme4::theme::SalsaTheme;
use rat_theme4::{StyleName, WidgetStyle};
use rat_widget::event::{Dialog, HandleEvent, MenuOutcome, Regular, ct_event};
use rat_widget::focus::{self, FocusBuilder};
use rat_widget::layout::layout_as_grid;
use rat_widget::menu::MenuLine;
use rat_widget::msgdialog::MsgDialog;
use rat_widget::paragraph::{Paragraph, ParagraphState};
use rat_widget::statusline_stacked::StatusLineStacked;
use ratatui::crossterm::event::Event;
use ratatui::macros::{constraint, horizontal, vertical};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Layout, Rect};
use ratatui_core::style::Style;
use ratatui_core::text::{Line, Span};
use ratatui_core::widgets::{StatefulWidget, Widget};
use std::collections::HashMap;

pub const LAYOUT_COLUMNS: usize = 4;
pub const LAYOUT_ROWS: usize = 4;

#[derive(Debug, Default)]
pub struct Global {
    ctx: SalsaAppContext<AppEvent, Error>,
    pub theme: SalsaTheme,
    pub status: String,
    pub components: Option<Vec<Rc<RefCell<dyn Component>>>>,
    pub component_cache: ComponentCache,
    pub layout: Option<RootLayout>,
}

impl SalsaContext<AppEvent, Error> for Global {
    fn set_salsa_ctx(&mut self, ctx: SalsaAppContext<AppEvent, Error>) {
        self.ctx = ctx;
    }

    #[inline(always)]
    fn salsa_ctx(&self) -> &SalsaAppContext<AppEvent, Error> {
        &self.ctx
    }
}

impl Global {
    pub fn new(theme: SalsaTheme) -> Self {
        Self {
            ctx: Default::default(),
            theme,
            status: Default::default(),
            components: None,
            component_cache: Default::default(),
            layout: RootLayout::new(Rect::default(), None, None, None, None).into(),
        }
    }
}

pub fn add_component(
    name: ComponentName,
    component: Rc<RefCell<dyn Component>>,
    state: &mut AppState,
    global: &mut Global,
) -> Result<(), Error> {
    global
        .components
        .get_or_insert_with(Vec::new)
        .push(component.clone());
    global.component_cache.insert(name, component.clone());
    Ok(())
}

pub fn render(
    area: Rect,
    buf: &mut Buffer,
    state: &mut AppState,
    global: &mut Global,
) -> Result<(), Error> {
    {
        let layout = global.layout.as_mut().unwrap();
        layout.update(Some(area))?;
    }

    for component in global.components.as_ref().unwrap().iter() {
        let rect = component.borrow().layout(global.layout.as_mut().unwrap());
        component.borrow().render(buf, rect, state, global);
    }

    Ok(())
}

pub fn init(state: &mut AppState, global: &mut Global) -> Result<(), Error> {
    add_component(
        ComponentName::Sidebar,
        Rc::new(RefCell::new(SideBar::new())),
        state,
        global,
    )?;
    add_component(
        ComponentName::Mainbar,
        Rc::new(RefCell::new(MainBarState::new())),
        state,
        global,
    )?;
    add_component(
        ComponentName::Editor,
        Rc::new(RefCell::new(Editor::new())),
        state,
        global,
    )?;
    println!(
        "Initialized components: {:?}",
        global.components.as_ref().unwrap().len()
    );
    global.set_focus(FocusBuilder::build_for(state));
    global.focus().first();

    Ok(())
}

pub fn update(
    action: &action::Action,
    state: &mut AppState,
    global: &mut Global,
) -> Result<Option<Action>, Error> {
    let components = global.components.as_mut().unwrap();
    for component in components.iter() {
        if let Some(action) = component.borrow_mut().update(action, state)? {
            return Ok(Some(action));
        }
    }
    Ok(None)
}

pub fn focus(global: &mut Global, state: &AppState) -> Focus {
    let mut builder = FocusBuilder::default();
    for component in global.components.as_mut().unwrap().iter() {
        builder.widget(component.borrow().deref());
    }

    let result = builder.build();
    result
}

pub fn event(
    event: &AppEvent,
    state: &mut AppState,
    global: &mut Global,
) -> Result<Control<AppEvent>, Error> {
    for component in global.components.as_mut().unwrap().iter() {
        let outcome = component.borrow_mut().handle(event, Regular);
        global.ctx.queue_event(AppEvent::Action(outcome.into()));
    }

    if let AppEvent::Event(event) = event {
        let mut focus = focus(global, state);
        global.ctx.handle_focus(event);
        focus.handle(event, Regular);
        global.ctx.set_focus(focus);

        try_flow!(match &event {
            ct_event!(resized) => {
                global.layout.as_mut().unwrap().queue_update();

                Control::Changed
            }
            ct_event!(key press CONTROL-'q') => Control::Quit,

            _ => Control::Continue,
        });

        try_flow!({
            if state.error_dlg.active() {
                state.error_dlg.handle(event, Dialog).into()
            } else {
                Control::Continue
            }
        });

        try_flow!(match state.menu.handle(event, Regular) {
            MenuOutcome::Activated(0) => Control::Quit,
            v => v.into(),
        });
    }

    match event {
        AppEvent::Rendered => {
            global.set_focus(FocusBuilder::rebuild_for(state, global.take_focus()));
            Ok(Control::Continue)
        }
        AppEvent::Message(s) => {
            state.error_dlg.append(s.as_str());
            Ok(Control::Changed)
        }
        AppEvent::Action(action) => {
            if let Ok(Some(action)) = update(action, state, global) {
                global.ctx.queue_event(AppEvent::Action(action));
            }
            Ok(Control::Continue)
        }
        _ => Ok(Control::Continue),
    }
}

pub fn handle_error(
    event: Error,
    state: &mut AppState,
    _global: &mut Global,
) -> Result<Control<AppEvent>, Error> {
    error!("{:?}", event);
    state.error_dlg.append(format!("{:?}", &*event).as_str());
    Ok(Control::Changed)
}
