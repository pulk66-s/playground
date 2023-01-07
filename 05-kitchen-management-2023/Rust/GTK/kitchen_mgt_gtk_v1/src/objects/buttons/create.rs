use gtk::Button;

pub fn create_default_button() -> Button {
    Button::builder().label("Click me!").build()
}

pub fn create_button(label: &str) -> Button {
    Button::builder().label(label).build()
}
