use std::collections::HashMap;
use crate::api::requests;
use crate::{
    api::requests::notion::create_notion_header,
    app::object::food::Food,
};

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

fn parse_notion_response(res: &String) -> Vec<Food> {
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
        food_list.push(food_obj);
    }
    return food_list;
}

pub fn get_fridge_food() -> Vec<Food> {
    let id = get_database_id("food");
    let url = create_request_url(id);
    let headers = create_notion_header();
    let res = requests::post(url.as_str(), "", headers);
    let food_list = parse_notion_response(&res);
    return food_list;
}
