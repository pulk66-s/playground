use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Button};

const APP_ID: &str = "com.github.gtk-rs.examples.basic";

fn create_default_button() -> Button {
    Button::builder()
        .label("Click me!")
        .build()
}

fn connect_button_to_fn(button: &Button, func: fn(button: &Button)) {
    button.connect_clicked(move |button| {
        func(button);
    });
}

fn button_clicked(button: &Button) {
    println!("Button clicked!");
    button.set_label("Clicked!");
}

fn build_ui(app: &Application) {
    let button = create_default_button();

    connect_button_to_fn(&button, button_clicked);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("First GTK+ Program")
        .default_width(350)
        .default_height(70)
        .child(&button)
        .build();

        window.present();
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    
    app.connect_activate(build_ui);

    app.run();
}
