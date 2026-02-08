use std::{cell::RefCell, collections::HashMap, rc::Rc};

use rat_widget::layout::GenericLayout;
use ratatui::layout::Rect;

use crate::components::{Component, ComponentName};

pub type ComponentCache = HashMap<ComponentName, Rc<RefCell<dyn Component>>>;

#[derive(Debug, Default, Eq, PartialEq, Hash, Clone, Copy)]
pub enum GridCorner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
impl ToString for GridCorner {
    fn to_string(&self) -> String {
        match self {
            GridCorner::TopLeft => "top_left".to_string(),
            GridCorner::TopRight => "top_right".to_string(),
            GridCorner::BottomLeft => "bottom_left".to_string(),
            GridCorner::BottomRight => "bottom_right".to_string(),
        }
    }
}
impl From<&str> for GridCorner {
    fn from(value: &str) -> Self {
        match value {
            "top_left" => GridCorner::TopLeft,
            "top_right" => GridCorner::TopRight,
            "bottom_left" => GridCorner::BottomLeft,
            "bottom_right" => GridCorner::BottomRight,
            _ => GridCorner::TopLeft,
        }
    }
}
impl From<usize> for GridCorner {
    fn from(value: usize) -> Self {
        match value {
            0 => GridCorner::TopLeft,
            1 => GridCorner::TopRight,
            2 => GridCorner::BottomLeft,
            3 => GridCorner::BottomRight,
            _ => GridCorner::from(value % 8), // Wrap around if out of bounds
        }
    }
}
impl From<GridCorner> for usize {
    fn from(value: GridCorner) -> Self {
        value as usize
    }
}

pub struct GridHelper {
    corners: HashMap<GridCorner, [usize; 2]>,
}
impl GridHelper {
    pub fn calculate_positions_for_layout(
        columns: usize,
        rows: usize,
    ) -> HashMap<GridCorner, [usize; 2]> {
        let mut positions = HashMap::new();

        positions.insert(GridCorner::TopLeft, [0, 0]);
        positions.insert(GridCorner::TopRight, [columns - 1, 0]);
        positions.insert(GridCorner::BottomLeft, [0, rows - 1]);
        positions.insert(GridCorner::BottomRight, [columns - 1, rows - 1]);

        positions
    }
}

#[derive(Debug, Default, Eq, PartialEq, Hash, Clone, Copy)]
enum RowSpan {
    #[default]
    ONE = 1,
    TWO = 2,
    THREE = 3,
    FOUR = 4,
}
#[derive(Debug, Default, Eq, PartialEq, Hash, Clone, Copy)]
enum ColumnSpan {
    #[default]
    ONE = 1,
    TWO = 2,
    THREE = 3,
    FOUR = 4,
}
struct GridComponentLayout {
    area: ratatui::layout::Rect,
    layout: GenericLayout<usize>,

    positions: HashMap<[[usize; 2]; 2], ComponentName>,
}

impl GridComponentLayout {
    pub fn new(area: Rect, layout: GenericLayout<usize>, columns: usize, rows: usize) -> Self {
        let positions = GridHelper::calculate_positions_for_layout(columns, rows);

        Self {
            area,
            layout,
            positions: HashMap::new(),
        }
    }
    pub fn add_component(
        &mut self,
        component_name: ComponentName,
        position: GridHelper,
        row_span: RowSpan,
        column_span: ColumnSpan,
    ) {
    }
}
