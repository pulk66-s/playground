use gtk::prelude::*;
use gtk::Application;
use crate::{
    objects::window::create::create_window,
    app::main_menu::buttons::setup_menu_buttons
};

fn build_ui(app: &Application) {
    let window = create_window(app, "Hello World", 300, 300);

    setup_menu_buttons(&window);

    window.present();
}

pub fn setup_ui(application: &Application) {
    application.connect_activate(build_ui);
}
