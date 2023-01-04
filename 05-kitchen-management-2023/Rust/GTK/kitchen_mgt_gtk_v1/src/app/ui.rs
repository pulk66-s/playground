use gtk::prelude::*;
use gtk::{Application, Notebook};
use crate::{
    objects::{
        window::create::create_window,
        buttons::create::create_button
    }
};

fn build_ui(app: &Application) {
    let window = create_window(app, "Hello World", 300, 300);
    let notebook = Notebook::new();

    let label1 = gtk::Label::new(Some("Contenu de la première page"));
    let tab_label1 = gtk::Label::new(Some("Onglet 1"));
    notebook.append_page(&label1, Some(&tab_label1));

    let label2 = gtk::Label::new(Some("Contenu de la deuxième page"));
    let tab_label2 = gtk::Label::new(Some("Onglet 2"));
    notebook.append_page(&label2, Some(&tab_label2));

    let button = create_button("Aller à la deuxième page");
    // avoid the notebook to be borrowed when we call the connect_clicked method
    let tmp_notebook = notebook.clone();
    button.connect_clicked(move |_| {
        notebook.set_current_page(Some(1));
    });

    // setup_menu_buttons(&window);

    window.set_child(Some(&tmp_notebook));
    window.show();
}

pub fn setup_ui(application: &Application) {
    application.connect_activate(build_ui);
}
