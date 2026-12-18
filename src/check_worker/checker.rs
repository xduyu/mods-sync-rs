use std::fs;
use crate::files_worker;

pub fn check_files(found_files: Vec<String>, needed_files: Vec<String>, folder: &str, needed_links: Vec<String>) -> bool {
    let mut found = false;
    let mut i = 0;
    for needed in &needed_files {
        if !found_files.contains(needed) {
            println!("There is no: {needed}");

            // Собираем полный путь: "mods/gun1.jar"
            let file_path = format!("{folder}//{needed}");
            let _ = files_worker::downloader::download_file(&needed_links[i], file_path.as_str())
                .expect("Something went wrong");
            // fs::write(&file_path, "dummy content").unwrap();
            println!("Created: {file_path}");
            i+=1;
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