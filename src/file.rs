use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn make_file(
    dir: Option<String>,
    overwrite: bool,
    file_name: &str,
    file_contents: &str,
) -> Result<String, (String, String)> {
    let file_name = file_name.to_string();
    let mut i = 1;

    let mut path = match dir {
        Some(dir) => format!("{}/{}", dir, file_name),
        None => file_name.clone(),
    };

    if !overwrite {
        if let Some(index) = path.rfind('.') {
            let (name, extension) = path.split_at(index);
            let extension = &extension[1..];
    
            let mut new_path = path.clone();
            while Path::new(&new_path).exists() {
                new_path = format!("{}_{}.{}", name, i, extension);
                i += 1;
            }
            path = new_path;
        } else {
            let mut new_path = path.clone();
            while Path::new(&new_path).exists() {
                new_path = format!("{}_{}", path, i);
                i += 1;
            }
            path = new_path;
        }
    
        if let Some(index) = path.rfind('/') {
            let folder = &path[..index];
            if !Path::new(folder).exists() {
                match std::fs::create_dir_all(folder) {
                    Ok(_) => (),
                    Err(e) => {
                        eprintln!("Failed to create {folder}: {e}");
                        return Err((path, file_contents.to_string()));
                    }
                }
            }
        }
    }

    let mut file = match File::create(path.clone()) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to create {path}: {e}");
            return Err((path, file_contents.to_string()));
        }
    };

    // Attempt to write to the file
    match file.write_all(file_contents.as_bytes()) {
        Ok(_) => {
            return Ok(path);
        }
        Err(e) => {
            eprintln!("Failed to write {path}: {e}");
            return Err((path, file_contents.to_string()));
        }
    }
}
