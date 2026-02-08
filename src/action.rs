use rat_salsa::Control;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Copy,
    Paste,
    Cut,
    Quit,
    Save,
    Open,
    Undo,
    Redo,
    NoOp,
}

impl From<Control<Action>> for Action {
    fn from(value: Control<Action>) -> Self {
        match value {
            Control::Continue => Action::NoOp,
            Control::Event(action) => action,

            _ => Action::NoOp,
        }
    }
}
