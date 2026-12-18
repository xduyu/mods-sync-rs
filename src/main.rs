mod files_worker;
pub mod check_worker;

fn main() {
    dotenvy::dotenv().ok();
    
    let folder = "mods";
    std::fs::create_dir_all("mods")
        .expect("Unable to create folder");

    let (needed_files, needed_links) = files_worker::getter::get_needed_files();
    let found_files = files_worker::read_worker::get_found_files(folder);

    println!("Download Links: {:?}", needed_links);
    println!("{:?}", found_files);
    println!("\n--------Checking--------\n");

    let checking_res = check_worker::checker::check_files(found_files, needed_files, folder, needed_links);
    if checking_res == true {
        println!("\n------------------------\nSuccess!");
    }

}