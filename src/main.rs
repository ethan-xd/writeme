mod config;
mod content;
mod openai;
mod file;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let user_prompt = args.split_first().unwrap().1.join(" ");

    let mut file_contents = content::get_file_contents(&user_prompt);

    let file_name = content::get_file_name(&user_prompt);

    if file_contents.starts_with("```") {
        let mut lines = file_contents.lines();
        lines.next();
        lines.next_back();
        file_contents = lines.collect::<Vec<&str>>().join("\n");
    }

    file::make_file(&file_name, &file_contents);
}
