use gtk::Label;
use crate::objects::notebook::notebook_pages::MyNotebook;

pub fn setup_fridge_menu(nb: &mut MyNotebook) {
    let tab = Label::new(Some("Fridge Content"));

    nb.add_page("Fridge Content", tab);
}
