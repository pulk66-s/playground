use gtk::prelude::*;
use gtk::Grid;

pub struct TableData {
    pub table: gtk::Grid,
    pub columns: Vec<String>,
    last_row: i32,
}

impl TableData {
    pub fn new() -> TableData {
        TableData {
            table: Grid::builder()
                .column_homogeneous(true)
                .row_homogeneous(true)
                .build(),
            columns: Vec::new(),
            last_row: 1,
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

    pub fn set_columns(&mut self, columns: Vec<String>) {
        self.columns = columns;
        let tmp = self.columns.clone();
        let mut i = 0;
        for c in &tmp {
            self.add_str(c, 0, i);
            i += 1;
        }
    }

    pub fn add_line(&mut self, data: Vec<String>) {
        let mut i = 0;
        for d in data {
            self.add_str(&d, self.last_row, i);
            i += 1;
        }
        self.last_row += 1;
    }
}