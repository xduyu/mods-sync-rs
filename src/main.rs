mod storage;
pub mod verifier;
pub mod generate;

use std::env;

fn main() {
    dotenvy::dotenv().ok();
    
    let folder = "mods";
    std::fs::create_dir_all("mods")
        .expect("Unable to create folder");

    let args: Vec<String> = env::args().collect();

    if args.iter().any(|arg| arg == "--generate") {
        let output_path = env::var("JSON_MODS_SAVE_PATH")
            .unwrap_or_else(|_| "config_mods.json".to_string());

        generate::generator::generate("mods", &output_path);
        return;
    }

    let (needed_files, needed_links) = storage::modpack::get_needed_files();
    let found_files = storage::scanner::get_found_files(folder);

    println!("Download Links: {:?}", needed_links);
    println!("{:?}", found_files);
    println!("\n--------Checking--------\n");

    let checking_res = verifier::verifier::check_files(found_files, needed_files, folder, needed_links);
    if checking_res == true {
        println!("\n------------------------\nSuccess!");
    }

}