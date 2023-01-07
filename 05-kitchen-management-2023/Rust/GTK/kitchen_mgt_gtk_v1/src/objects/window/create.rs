use gtk::{Application, ApplicationWindow};

pub fn create_window(app: &Application, name: &str, width: i32, height: i32) -> ApplicationWindow {
    ApplicationWindow::builder()
        .application(app)
        .title(name)
        .default_width(width)
        .default_height(height)
        .build()
}
