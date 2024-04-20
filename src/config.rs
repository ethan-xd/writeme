use config_file::FromConfigFile;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub api_key: String,
    pub model: String,
    pub file_system_prompt: String,
    pub name_system_prompt: String,
}

pub fn get_config() -> Config {
    Config::from_config_file("./writeme.toml").unwrap()
}
