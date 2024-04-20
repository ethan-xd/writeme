use std::fs::File;
use std::path::Path;

pub fn make_file(
    dir: Option<String>,
    overwrite: bool,
    file_name: &str,
) -> Result<(File, String), String> {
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
                    Err(e) => return Err(format!("Failed to create {folder}: {e}")),
                }
            }
        }
    }

    match File::create(path.clone()) {
        Ok(file) => Ok((file, path)),
        Err(e) => Err(format!("Failed to write {path}: {e}")),
    }
}
