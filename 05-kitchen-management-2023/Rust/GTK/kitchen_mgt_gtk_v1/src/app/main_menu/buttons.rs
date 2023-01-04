use gtk::prelude::*;
use gtk::{ApplicationWindow, Button};

use crate::objects::buttons::create::create_button;

fn kitchen_button_on_click(_button: &Button) {
    println!("Kitchen button clicked!");
}

fn setup_kitchen_button(window: &ApplicationWindow) {
    let kitchen_button = create_button("Kitchen");
    kitchen_button.connect_clicked(kitchen_button_on_click);
    window.set_child(Some(&kitchen_button));
}

pub fn setup_menu_buttons(window: &ApplicationWindow) {
    setup_kitchen_button(window);
}
