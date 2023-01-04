use gtk::prelude::*;
use gtk::{Application, Notebook, Label};
use crate::{
    objects::{
        window::create::create_window,
        buttons::create::create_button,
        notebook::create::create_notebook,
    },
    app::menus::fridge::setup_fridge_menu,
};

fn build_ui(app: &Application) {
    let window = create_window(app, "Hello World", 300, 300);
    let mut notebook = create_notebook();

    setup_fridge_menu(&mut notebook);
    window.set_child(Some(&notebook.notebook));
    window.show();
}

pub fn setup_ui(application: &Application) {
    application.connect_activate(build_ui);
}
