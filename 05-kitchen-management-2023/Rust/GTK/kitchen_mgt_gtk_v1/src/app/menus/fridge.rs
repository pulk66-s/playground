use gtk::prelude::*;
use gtk::{Label, Box};
use crate::{
    objects::{
        notebook::notebook_pages::MyNotebook,
        tables::table_data::TableData,
    },
    api::requests::notion::database::get_fridge_food,
    app::object::food::Food,
};

fn create_page_content_list() -> Box {
    let content = Box::new(gtk::Orientation::Vertical, 0);
    let mut datas = TableData::new();

    datas.set_columns(vec!["Nom".to_string(), "Qte".to_string(), "unite".to_string(), "Date d'achat".to_string(), "Note".to_string()]);

    let food_list = get_fridge_food();
    for food in food_list {
        datas.add_line(food.as_array());
    };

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
