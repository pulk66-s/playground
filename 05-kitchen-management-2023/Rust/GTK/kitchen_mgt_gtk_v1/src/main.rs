mod objects;
mod app;
mod api;

use gtk::prelude::*;
use app::ui;
use objects::application;

fn main() {
    let gtk_app = application::init::create_default_app();

    ui::setup_ui(&gtk_app);
    gtk_app.run();
}
