use gtk::Application;

pub fn create_default_app() -> Application {
    Application::builder()
        .application_id("com.github.gtk-rs.examples.basic")
        .build()
}
