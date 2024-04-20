mod config;
mod content;
mod openai;
mod file;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let user_prompt = args.split_first().unwrap().1.join(" ");

    if user_prompt.is_empty() {
        println!("Create any file using OpenAI's GPT API.\n");

        println!("  Usage: writeme <prompt>\n");

        println!("Example: writeme a js script that says hello world\n");
        
        println!("    Out: helloworld.js");
        println!("Content: console.log('Hello, World!');\n");

        println!("Example: writeme a txt file with a knock knock joke\n");

        println!("    Out: knock_knock_joke.txt");
        println!("Content: Knock, knock.");
        println!("         Who’s there?");
        println!("         Lettuce.");
        println!("         Lettuce who?");
        println!("         Lettuce in, it’s freezing out here!");
        return;
    }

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
