const NOTION_SECRET_KEY: &str = "<NOTION_SECRET_KEY>";

pub mod database;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

pub fn create_notion_header() -> HeaderMap {
    let mut headers = HeaderMap::new();

    let auth_header = HeaderName::from_static("authorization");
    let auth_value = HeaderValue::from_str(NOTION_SECRET_KEY).unwrap();
    headers.insert(auth_header, auth_value);

    let notion_version_header = HeaderName::from_static("notion-version");
    let notion_version_value = HeaderValue::from_str("2022-06-28").unwrap();
    headers.insert(notion_version_header, notion_version_value);

    return headers;
}
