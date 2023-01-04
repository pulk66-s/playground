use gtk::Label;
use crate::objects::notebook::notebook_pages::notebook;

pub fn setup_fridge_menu(nb: &mut notebook) {
    let tab = Label::new(Some("Fridge Content"));

    nb.add_page("Fridge Content", tab);
}
