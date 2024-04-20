use crate::config;
use crate::openai;

pub fn get_file_contents(user_prompt: &str) -> Result<String, String> {
    let config = config::get_config();

    let file_system_prompt = config.file_system_prompt.to_string();

    let user_prompt = ["Write me ", user_prompt].join("");

    match openai::get_completion(file_system_prompt, user_prompt) {
        Ok(contents) => {
            if contents.starts_with("```") {
                let mut lines = contents.lines();
                lines.next();
                lines.next_back();
                return Ok(lines.collect::<Vec<&str>>().join("\n"));
            }
            Ok(contents)
        }
        Err(e) => Err(format!("{e}")),
    }
}

pub fn get_file_name(user_prompt: &str) -> String {
    let config = config::get_config();

    let system_prompt = config.name_system_prompt.to_string();

    let user_prompt = ["Filename for ", user_prompt].join("");

    match openai::get_completion(system_prompt, user_prompt) {
        Ok(name) => name,
        Err(e) => {
            eprintln!("Error getting custom filename: {e}");
            eprintln!("Defaulting to file.txt.");
            "file.txt".to_string()
        }
    }
}
