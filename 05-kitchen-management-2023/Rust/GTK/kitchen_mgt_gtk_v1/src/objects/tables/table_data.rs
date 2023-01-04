use gtk::prelude::*;
use gtk::Grid;

pub struct TableData {
    pub table: gtk::Grid,
}

impl TableData {
    pub fn new() -> TableData {
        TableData {
            table: Grid::builder()
                .column_homogeneous(true)
                .row_homogeneous(true)
                .build(),
        }
    }

    pub fn add_str(&mut self, data: &str, row: i32, col: i32) {
        let label = gtk::Label::new(Some(data));
        self.table.attach(&label, col, row, 1, 1);
    }

    pub fn add_nb(&mut self, data: i32, row: i32, col: i32) {
        let label = gtk::Label::new(Some(&data.to_string()));
        self.table.attach(&label, col, row, 1, 1);
    }
}