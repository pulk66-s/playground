use gtk::prelude::*;
use gtk::{Application, Button};

use crate::objects::{
    buttons::create::create_default_button,
    window::create::create_window,
};

fn button_clicked(button: &Button) {
    println!("Button clicked!");
    button.set_label("Clicked!");
}

fn build_ui(app: &Application) {
    let button = create_default_button();

    button.connect_clicked(button_clicked);

    let window = create_window(app, "Hello World", 300, 300);
    window.set_child(Some(&button));
    window.present();
}

pub fn setup_ui(application: &Application) {
    application.connect_activate(build_ui);
}
