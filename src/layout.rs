use rat_widget::layout::{GenericLayout, layout_as_grid};
use ratatui::{
    layout::{Layout, Rect},
    macros::{horizontal, vertical},
};

pub enum GridPosition {
    CentreLeft,
    CentreTop,
    Centre,
    CentreRight,
    CentreBottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug)]
pub struct RootLayout {
    left_border_width: u16,
    right_border_width: u16,
    top_border_height: u16,
    bottom_border_height: u16,

    layout: GenericLayout<(usize, usize)>,
    area: Rect,

    layout_rows: usize,
    layout_columns: usize,

    need_update: bool,
}
impl Default for RootLayout {
    fn default() -> Self {
        Self {
            left_border_width: 5,
            right_border_width: 5,
            top_border_height: 5,
            bottom_border_height: 5,
            layout_rows: 4,
            layout_columns: 4,
            layout: GenericLayout::new(),
            area: Rect::default(),
            need_update: true,
        }
    }
}

impl RootLayout {
    pub fn new(
        area: Rect,
        left_border_width: Option<u16>,
        right_border_width: Option<u16>,
        top_border_height: Option<u16>,
        bottom_border_height: Option<u16>,
    ) -> Self {
        let default = Self::default();

        let left_border_width = left_border_width.unwrap_or(default.left_border_width);
        let right_border_width = right_border_width.unwrap_or(default.right_border_width);
        let top_border_height = top_border_height.unwrap_or(default.top_border_height);
        let bottom_border_height = bottom_border_height.unwrap_or(default.bottom_border_height);

        let layout = layout_as_grid(
            area,
            // X = px, fill, fill, px
            // Y = px, fill, fill, px
            horizontal!(== left_border_width, *= 1, *= 1, == right_border_width ),
            vertical!(== top_border_height, *= 1, *= 1, == bottom_border_height ),
        );

        Self {
            left_border_width,
            right_border_width,
            top_border_height,
            bottom_border_height,
            layout_rows: 4,
            layout_columns: 4,
            layout: layout,
            area,
            need_update: true,
        }
    }

    pub fn queue_update(&mut self) {
        self.need_update = true;
    }

    pub fn left_side(&self) -> Rect {
        let mut rect: Rect = Rect::default();
        for y in 0..self.layout_rows {
            let w = self
                .layout
                .widget(self.layout.try_index_of((0, y)).unwrap_or_default());

            if (rect.is_empty()) {
                rect = w;
            } else {
                rect = rect.union(w);
            }
        }
        rect
    }
    pub fn right_side(&self) -> Rect {
        let mut rect: Rect = Rect::default();
        for y in 0..self.layout_rows {
            let w = self.layout.widget(
                self.layout
                    .try_index_of((self.layout_columns - 1, y))
                    .unwrap_or_default(),
            );

            if (rect.is_empty()) {
                rect = w;
            } else {
                rect = rect.union(w);
            }
        }
        rect
    }
    pub fn top_side(&self) -> Rect {
        let mut rect: Rect = Rect::default();
        for x in 0..self.layout_columns {
            let w = self
                .layout
                .widget(self.layout.try_index_of((x, 0)).unwrap_or_default());
            if (rect.is_empty()) {
                rect = w;
            } else {
                rect = rect.union(w);
            }
        }
        rect
    }
    pub fn bottom_side(&self) -> Rect {
        let mut rect: Rect = Rect::default();
        for x in 0..self.layout_columns {
            let w = self.layout.widget(
                self.layout
                    .try_index_of((x, self.layout_rows - 1))
                    .unwrap_or_default(),
            );
            if (rect.is_empty()) {
                rect = w;
            } else {
                rect = rect.union(w);
            }
        }
        rect
    }

    pub fn centre(&self) -> Rect {
        let mut rect: Rect = Rect::default();
        for x in 1..(self.layout_columns - 1) {
            for y in 1..(self.layout_rows - 1) {
                let w = self
                    .layout
                    .widget(self.layout.try_index_of((x, y)).unwrap_or_default());
                if (rect.is_empty()) {
                    rect = w;
                } else {
                    rect = rect.union(w);
                }
            }
        }
        rect
    }

    pub fn set_left_border_width(&mut self, width: u16) {
        self.left_border_width = width;
        self.need_update = true;
    }
    pub fn set_right_border_width(&mut self, width: u16) {
        self.right_border_width = width;
        self.need_update = true;
    }
    pub fn set_top_border_height(&mut self, height: u16) {
        self.top_border_height = height;
        self.need_update = true;
    }
    pub fn set_bottom_border_height(&mut self, height: u16) {
        self.bottom_border_height = height;
        self.need_update = true;
    }

    pub fn update(&mut self, area: Option<Rect>) -> Result<(), anyhow::Error> {
        // only recalculate if the area has changed or if we need to recalculate for other reasons
        // if ((area == Some(self.area)) && !self.need_update) {
        //     return Ok(());
        // }

        let area = area.unwrap_or(self.area);
        let mut left_border_width = if self.left_border_width == 0 { 1 } else { 0 };
        let mut right_border_width = if self.right_border_width == 0 { 1 } else { 0 };
        let mut top_border_height = if self.top_border_height == 0 { 1 } else { 0 };
        let mut bottom_border_height = if self.bottom_border_height == 0 { 1 } else { 0 };

        match area.width {
            w if w >= 60 => {
                left_border_width = self.left_border_width;
                right_border_width = self.right_border_width;
            }
            w if w >= 40 => {
                left_border_width = self.left_border_width.saturating_div(2);
                right_border_width = self.right_border_width.saturating_div(2);
            }
            _ => {
                left_border_width = 1;
                right_border_width = 1;
            }
        }
        match area.height {
            h if h >= 20 => {
                top_border_height = self.top_border_height;
                bottom_border_height = self.bottom_border_height;
            }
            h if h >= 15 => {
                top_border_height = self.top_border_height.saturating_div(2);
                bottom_border_height = self.bottom_border_height.saturating_div(2);
            }
            _ => {
                top_border_height = 1;
                bottom_border_height = 1;
            }
        }

        self.layout = layout_as_grid(
            area,
            // X = px, fill, fill, px
            // Y = px, fill, fill, px
            horizontal!(== left_border_width, *= 1, *= 1, == right_border_width ),
            vertical!(== top_border_height, *= 1, *= 1, == bottom_border_height ),
        );
        self.area = area;
        self.need_update = false;
        Ok(())
    }

    pub fn layout(&self) -> &GenericLayout<(usize, usize)> {
        &self.layout
    }
}
