use std::fs;
use crate::storage;

pub fn check_files(found_files: Vec<String>, needed_files: Vec<String>, folder: &str, needed_links: Vec<String>) -> bool {
    let mut found = false;
    let mut i = 0;
    for (needed, link) in needed_files.iter().zip(needed_links.iter()) {
        if !found_files.contains(needed) {
            println!("There is no: {needed}");
            let file_path = format!("{folder}/{needed}");
            storage::downloader::download_file(link, &file_path)
                .expect("Something went wrong");
            println!("Created: {file_path}");
        } else {
            println!("Found need file | {needed} | ");
        }
    }
    for file in &found_files {
        if !needed_files.contains(file) {
            let file_path = format!("{folder}/{file}");
            fs::remove_file(&file_path).unwrap();
            println!("{file} was deleted");
        } else {
            found = true;
        }
    }

    found
}