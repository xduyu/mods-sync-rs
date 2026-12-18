use std::fs;
use std::path::Path;

pub fn download_json(path: &str, url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let bytes = ureq::get(url)
        .call()?
        .body_mut()
        .read_to_vec()?;

    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, bytes)?;

    Ok(path.to_string())
}
