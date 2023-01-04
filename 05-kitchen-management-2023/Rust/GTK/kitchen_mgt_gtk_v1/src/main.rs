use gtk::prelude::*;
use gtk::{Application, ApplicationWindow};

const APP_ID: &str = "com.github.gtk-rs.examples.basic";

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("First GTK+ Program")
        .default_width(350)
        .default_height(70)
        .build();
    
        window.present();
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    
    app.connect_activate(build_ui);

    app.run();
}
