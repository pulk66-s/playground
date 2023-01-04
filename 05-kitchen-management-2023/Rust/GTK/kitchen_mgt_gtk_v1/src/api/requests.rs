pub mod notion;

use reqwest::header::HeaderMap;
use std::collections::HashMap;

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

pub fn post(url: &str, body: &str, headers: HeaderMap) -> String {
    let client = reqwest::blocking::Client::new();
    let res = client.post(url)
        .headers(headers)
        .body(body.to_string())
        .send();
    return match res {
        Ok(resp) => {
            match resp.text() {
                Ok(text) => text,
                Err(e) => {
                    println!("Error: {}", e);
                    "".to_string()
                }
            }
        },
        Err(e) => {
            println!("Error: {}", e);
            "".to_string()
        }
    };
}