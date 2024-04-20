use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn make_file(file_name: &str, file_contents: &str) {
    let mut file_name = file_name.to_string();
    let mut i = 1;

    if let Some(index) = file_name.rfind('.') {
        let (name, extension) = file_name.split_at(index);
        let extension = &extension[1..];

        let mut new_file_name = file_name.clone();
        while Path::new(&new_file_name).exists() {
            new_file_name = format!("{}_{}.{}", name, i, extension);
            i += 1;
        }
        file_name = new_file_name;
    } else {
        let mut new_file_name = file_name.clone();
        while Path::new(&new_file_name).exists() {
            new_file_name = format!("{}_{}", file_name, i);
            i += 1;
        }
        file_name = new_file_name;
    }

    let mut file = match File::create(&file_name) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Failed to create {file_name}: {e}");
            println!("{file_name}");
            println!("{file_contents}");
            return
        }
    };

    // Attempt to write to the file
    match file.write_all(file_contents.as_bytes()) {
        Ok(_) => println!("Made {file_name}"),
        Err(e) => {
            eprintln!("Failed to write {file_name}: {e}");
            println!("{file_name}");
            println!("{file_contents}");
            return
        }
    }
}