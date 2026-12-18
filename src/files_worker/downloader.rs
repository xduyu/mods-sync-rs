use std::fs;
use std::path::Path;
pub fn download_file(url: &str, path: &str) -> Result<(), Box<dyn std::error::Error>> {

    let bytes = ureq::get(url)
        .call()?
        .body_mut()
        .read_to_vec()?;

    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(format!("{path}"), bytes)?;

    Ok(())
}
