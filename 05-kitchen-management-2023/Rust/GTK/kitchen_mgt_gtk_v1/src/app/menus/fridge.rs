use gtk::prelude::*;
use gtk::{Label, Box};
use crate::objects::{
    notebook::notebook_pages::MyNotebook,
    tables::table_data::TableData,
};

fn create_page_content_list() -> Box {
    let content = Box::new(gtk::Orientation::Vertical, 0);
    let mut datas = TableData::new();

    datas.add_str("Product", 0, 0);
    datas.add_str("Quantity", 0, 1);
    datas.add_str("Expiration date", 0, 2);
    datas.add_str("Product", 1, 0);
    datas.add_nb(1, 1, 1);
    datas.add_str("2021-01-01", 1, 2);

    content.append(&datas.table);
    return content;
}

pub fn setup_fridge_menu(nb: &mut MyNotebook) {
    let page = Box::new(gtk::Orientation::Vertical, 0);

    let page_title = Label::new(Some("This is the fridge content"));
    let page_content_list = create_page_content_list();

    page.append(&page_title);
    page.append(&page_content_list);

    nb.add_page("Fridge", page);
}
