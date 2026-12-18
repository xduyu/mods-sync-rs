use std::{env, fs};
// use std::path::Path;
use serde::Deserialize;
use crate::files_worker::json_worker::get_json;

#[derive(Deserialize, Debug)]
struct Config {
    files_links: Vec<String>,
    files: Vec<String>,
}
pub fn get_needed_files() -> (Vec<String>, Vec<String>) {
    let mut files_links: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();

    let path = env::var("JSON_MODS_SAVE_PATH").unwrap_or(String::new());
    let url = env::var("URL_DOWNLOAD_JSON").unwrap_or(String::new());
    let downloaded_path = get_json::download_json(&path, &url).unwrap();

    let contents = fs::read_to_string(downloaded_path).expect("Something went wrong reading the file");
    let config: Config = serde_json::from_str(&contents).unwrap();
    for file in config.files {
        files.push(file);
    }
    for link in config.files_links {
        files_links.push(link);
    }
    (files, files_links)
}