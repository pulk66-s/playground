use gtk::{Label, Notebook};
use std::collections::HashMap;

pub struct MyNotebook {
    pub notebook: Notebook,
    pub pages: Vec<Label>,
    pub pages_names: HashMap<String, usize>
}

impl MyNotebook {
    pub fn new() -> MyNotebook {
        MyNotebook {
            notebook: Notebook::builder().build(),
            pages: Vec::new(),
            pages_names: HashMap::new()
        }
    }

    pub fn add_page(&mut self, page_name: &str, page: Label) {
        self.notebook.append_page(&page, Some(&Label::builder().label(page_name).build()));
        self.pages.push(page);
        self.pages_names.insert(page_name.to_string(), self.pages.len() - 1);
    }
}
