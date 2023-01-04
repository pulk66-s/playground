#[derive(Debug)]
pub struct Food {
    pub name: String,
    pub quantity: usize,
    pub unite: String,
    pub buy_date: String,
    pub note: String,
}

fn get_name_from_notion_object(obj: &serde_json::Value) -> String {
    match obj["properties"]["Nom"]["title"][0]["plain_text"].as_str() {
        Some(name) => name.to_string(),
        None => "".to_string(),
    }
}

fn get_qte_from_notion_object(obj: &serde_json::Value) -> usize {
    match obj["properties"]["Quantité"]["number"].as_f64() {
        Some(qte) => qte as usize,
        None => 0,
    }
}

fn get_unite_from_notion_object(obj: &serde_json::Value) -> String {
    match obj["properties"]["unite"]["select"]["name"].as_str() {
        Some(unite) => unite.to_string(),
        None => "".to_string(),
    }
}

fn get_buy_date_from_notion_object(obj: &serde_json::Value) -> String {
    match obj["properties"]["Date d'achat"]["date"]["start"].as_str() {
        Some(date) => date.to_string(),
        None => "".to_string(),
    }
}

fn get_note_from_notion_object(obj: &serde_json::Value) -> String {
    match obj["properties"]["Note"]["rich_text"][0]["plain_text"].as_str() {
        Some(note) => note.to_string(),
        None => "".to_string(),
    }
}

impl Food {
    pub fn new(name: String, quantity: usize, unite: String, buy_date: String, note: String) -> Food {
        Food {
            name,
            quantity,
            unite,
            buy_date,
            note,
        }
    }

    pub fn from_notion_object(obj: &serde_json::Value) -> Food {
        Food::new(
            get_name_from_notion_object(obj),
            get_qte_from_notion_object(obj),
            get_unite_from_notion_object(obj),
            get_buy_date_from_notion_object(obj),
            get_note_from_notion_object(obj),
        )
    }

    pub fn as_array(&self) -> Vec<String> {
        vec![
            self.name.clone(),
            self.quantity.to_string(),
            self.unite.clone(),
            self.buy_date.clone(),
            self.note.clone(),
        ]
    }
}