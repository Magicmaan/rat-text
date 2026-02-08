use std::fmt::Debug;

use rat_focus::impl_has_focus;
use rat_widget::menu::MenuLineState;
use rat_widget::msgdialog::MsgDialogState;

use crate::components::Component;

#[derive(Debug, Default)]
pub struct EditorState {
    pub root_path: Option<String>,
    pub files: Vec<String>,
    pub selected_file: usize,
}

#[derive(Debug, Default)]
pub struct AppState {
    pub menu: MenuLineState,
    pub error_dlg: MsgDialogState,

    pub editor: EditorState,
}

impl_has_focus!(menu for AppState);
