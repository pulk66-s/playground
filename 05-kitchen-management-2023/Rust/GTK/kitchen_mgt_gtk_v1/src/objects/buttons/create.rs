use gtk::Button;

pub fn create_default_button() -> Button {
    Button::builder()
        .label("Click me!")
        .build()
}