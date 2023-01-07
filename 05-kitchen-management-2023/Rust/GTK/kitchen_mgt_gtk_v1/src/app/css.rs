use gtk::prelude::*;
use gtk::{CssProvider, Application, StyleContext, ApplicationWindow};

fn check_file(path: &std::path::PathBuf, queue: &mut Vec<std::fs::ReadDir>, files: &mut Vec<String>) {
    if !path.is_dir() {
        files.push(path.to_str().unwrap().to_string());
    } else {
        match std::fs::read_dir(path) {
            Ok(entries) => queue.push(entries),
            Err(e) => {
                println!("Error: {}", e);
            },
        };
    }
}

fn parse_files(entries: std::fs::ReadDir) -> Vec<String> {
    let mut files = Vec::new();
    let mut queue = Vec::new();

    queue.push(entries);
    while queue.len() > 0 {
        let folder = match queue.pop() {
            Some(folder) => folder,
            None => break,
        };
        for entry in folder {
            let data = match entry {
                Ok(data) => data,
                Err(e) => {
                    println!("Error: {}", e);
                    continue;
                },
            };
            let path = data.path();
            check_file(&path, &mut queue, &mut files);
        }
    }
    return files;
}

fn get_css_files(folder: &str) -> Vec<String> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) => {
            println!("Error: {}", e);
            return Vec::new();
        },
    };
    return parse_files(entries);
}

fn build_css(window: &ApplicationWindow) {
    let provider = CssProvider::new();
    let css_folder = "src/app/css/";
    let css_files = get_css_files(css_folder);

    for file in css_files {
        println!("css file: {}", file);
        provider.load_from_path(file);
    }
    // gtk::StyleContext::add_provider_for_screen()
}

pub fn setup_css(app: &Application, window: &ApplicationWindow) {
    app.connect_activate(move |_| {
        build_css(&window);
    });
}
