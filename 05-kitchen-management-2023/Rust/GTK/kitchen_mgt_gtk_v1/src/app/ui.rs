use gtk::prelude::*;
use gtk::{Application, Notebook, Label};
use crate::{
    objects::{
        window::create::create_window,
        buttons::create::create_button,
        notebook::create::create_notebook,
    }
};

fn build_ui(app: &Application) {
    let window = create_window(app, "Hello World", 300, 300);
    let mut notebook = create_notebook();

    let tab_1 = Label::new(Some("Tab 1"));
    let tab_2 = Label::new(Some("Tab 2"));

    notebook.add_page("page1", tab_1);
    notebook.add_page("page2", tab_2);
    window.set_child(Some(&notebook.notebook));
    window.show();
}

pub fn setup_ui(application: &Application) {
    application.connect_activate(build_ui);
}
