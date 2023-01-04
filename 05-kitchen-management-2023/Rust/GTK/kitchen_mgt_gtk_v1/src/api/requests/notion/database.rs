use std::collections::HashMap;
use crate::api::requests;
use crate::api::requests::notion::NOTION_SECRET_KEY;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde_json::json;
use crate::app::object::food::Food;

fn get_database_id(database_name: &str) -> &str {
    let database_ids = HashMap::from([
        ("food", "2ff9421bfc4145faac0902c41be38a8e"),
    ]);
    return database_ids[database_name];
}

fn create_request_url(database_id: &str) -> String {
    let url = format!("https://api.notion.com/v1/databases/{}/query", database_id);
    return url;
}

fn create_notion_db_header(db_id: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();

    let auth_header = HeaderName::from_static("authorization");
    let auth_value = HeaderValue::from_str(NOTION_SECRET_KEY).unwrap();
    headers.insert(auth_header, auth_value);

    let notion_version_header = HeaderName::from_static("notion-version");
    let notion_version_value = HeaderValue::from_str("2022-06-28").unwrap();
    headers.insert(notion_version_header, notion_version_value);

    return headers;
}

fn parse_notion_response(res: &String) -> Vec<String> {
    let json_res = match serde_json::from_str::<serde_json::Value>(res.as_str()) {
        Ok(json) => json["results"].clone(),
        Err(e) => {
            println!("Error: {}", e);
            return vec![];
        }
    };
    let mut food_list = vec![];
    let json_res_array = match json_res.as_array() {
        Some(array) => array,
        None => {
            println!("Error: json_res.as_array() is None");
            return vec![];
        }
    };
    for food in json_res_array {
        let food_obj = Food::from_notion_object(food);
        println!("food_obj: {:?}", food_obj);
    }
    return food_list;
}

pub fn get_fridge_food() -> Vec<String> {
    let id = get_database_id("food");
    let url = create_request_url(id);
    let headers = create_notion_db_header(id);
    let res = requests::post(url.as_str(), "", headers);
    let food_list = parse_notion_response(&res);
    println!("food_list: {:?}", food_list);
    return vec![];
}
