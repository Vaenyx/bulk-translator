use anyhow::Result;
use std::collections::HashMap;

use std::fs;
use std::path::Path;

pub fn remove_path(path_str: &str) -> Result<()> {
    let path = Path::new(path_str);

    if !path.exists() {
        return Ok(());
    }

    let metadata = fs::symlink_metadata(path)?;

    if metadata.is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }

    return Ok(());
}

pub fn save_singlefile(content: &str, out: &str) -> Result<()> {
    std::fs::write(out, content)?;
    return Ok(());
}

pub fn save_dir(map: &HashMap<String, String>, out: &str) -> Result<()> {
    std::fs::create_dir_all(out)?;

    for (filename, content) in map {
        let name = Path::new(filename)
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?
            .to_string_lossy();

        std::fs::write(format!("{}/{}", out, name), content)?;
    }

    return Ok(());
}
