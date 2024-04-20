use config_file::FromConfigFile;
use serde::Deserialize;
use std::env;

#[derive(Deserialize)]
pub struct Config {
    pub api_key: String,
    pub model: String,
    pub file_system_prompt: String,
    pub name_system_prompt: String,
}

pub fn get_config() -> Config {
    let mut config_path = match env::current_exe() {
        Ok(exe_path) => exe_path,
        Err(e) => {
            eprintln!("Failed to get the executable path: {e}");
            std::process::exit(1);
        }
    };

    config_path.set_file_name("writeme.toml");

    match Config::from_config_file(&config_path) {
        Ok(config) => config,
        Err(_) => {
            match Config::from_config_file("./writeme.toml") {
                Ok(config) => config,
                Err(e) => {
                    eprintln!("Failed to read config file: {e}");
                    eprintln!("Ensure the writeme.toml file is located at {:?} or in the current directory.", config_path);
                    std::process::exit(1);
                }
            }
        }
    }
}
