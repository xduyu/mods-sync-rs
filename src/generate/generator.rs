use std::fs;
use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::storage;

#[derive(Serialize, Deserialize, Debug)]
pub struct Modpack {
    pub files: Vec<String>,
    pub files_links: Vec<String>,
}

pub fn generate(mods_folder: &str, output_path: &str) {
    if !Path::new(mods_folder).exists() {
        eprintln!("Error: folder '{}' doesn't exist. Run .exe nearby mods!", mods_folder);
        return;
    }

    let files = storage::scanner::get_found_files(mods_folder);
    let files_links = vec![String::new(); files.len()];

    let modpack = Modpack { files, files_links };

    let json_text = serde_json::to_string_pretty(&modpack)
        .expect("Failed to serialize modpack");

    if let Some(parent) = Path::new(output_path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .expect("Failed to create output directory");
        }
    }

    fs::write(output_path, json_text)
        .expect("Failed to write generated JSON");

    println!("Generated {} with {} mods", output_path, modpack.files.len());
}
