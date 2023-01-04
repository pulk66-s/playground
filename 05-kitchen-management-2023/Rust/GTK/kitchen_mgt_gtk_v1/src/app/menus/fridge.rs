use gtk::prelude::*;
use gtk::{Label, Box};
use crate::objects::notebook::notebook_pages::MyNotebook;

pub fn setup_fridge_menu(nb: &mut MyNotebook) {
    // create a page that contains a label and a button
    let page = Box::new(gtk::Orientation::Vertical, 0);
    let label = Label::new(Some("Fridge"));
    let button = gtk::Button::with_label("Click me!");
    page.append(&label);
    page.append(&button);
    nb.add_page("Fridge", page);
}
