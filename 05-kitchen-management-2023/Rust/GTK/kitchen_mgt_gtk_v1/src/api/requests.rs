use reqwest;

pub fn get(url: &str) {
    match reqwest::blocking::get(url) {
        Ok(resp) => {
            match resp.text() {
                Ok(text) => println!("{}", text),
                Err(e) => println!("Error: {}", e),
            }
        }
        Err(e) => println!("Error: {}", e),
    }
}