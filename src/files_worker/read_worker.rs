use std::fs;
use std::fs::DirEntry;
use std::path::PathBuf;

pub fn get_found_files(folder: &str) -> Vec<String> {
    let mut found_files: Vec<String> = Vec::new();

    let entries = fs::read_dir(folder).unwrap();

    // 3. Перебираем каждый найденный элемент в цикле
    for entry in entries {
        let item: DirEntry = entry.unwrap();
        let path: PathBuf = item.path(); // Получаем полный путь, например: "mods/sodium.jar"
        // 4. Проверяем, что это файл, и выводим его имя
        found_files.push(item.file_name().to_str().unwrap().to_string());
        if path.is_file() {
            println!("Нашёл файл: {:?}", path.file_name().unwrap());
        }
    }
    
    found_files
}