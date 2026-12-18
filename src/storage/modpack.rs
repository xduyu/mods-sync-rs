use std::{env, fs};
// use std::path::Path;
use serde::Deserialize;
use crate::storage::json::loader;

#[derive(Deserialize, Debug)]
struct Config {
    files_links: Vec<String>,
    files: Vec<String>,
}

pub fn get_needed_files() -> (Vec<String>, Vec<String>) {
    let mut files_links: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();

    let path = env::var("JSON_MODS_SAVE_PATH").unwrap_or(String::new());

    if let Ok(url) = env::var("URL_DOWNLOAD_JSON") {
        if !url.trim().is_empty() {
            loader::download_json(&path, &url)
                .expect("We couldn't download JSON by URL");
        }
    }

    let contents = fs::read_to_string(&path).expect("Something went wrong reading the file");
    let config: Config = serde_json::from_str(&contents).unwrap();
    for file in config.files {
        files.push(file);
    }
    for link in config.files_links {
        files_links.push(link);
    }
    (files, files_links)
}