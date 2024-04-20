mod config;
mod content;
mod file;
mod openai;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The prompt used to generate the file, try "a joke" or "a javascript hello world"
    #[arg(name = "PROMPT", required = true)]
    prompt: Vec<String>,

    /// The output directory
    #[arg(short, long)]
    dir: Option<String>,

    /// The output filename
    #[arg(short, long)]
    filename: Option<String>,

    /// Overwrite an existing filename instead of appending a number
    #[arg(short, long)]
    overwrite: bool,

    /// Print the file to the console (if there is an error writing to disk, it will always print)
    #[arg(short, long)]
    print: bool,

    /// Don't print filename when writing to disk
    #[arg(short, long)]
    nofilename: bool,

    /// Don't write the file to disk (will print to console)
    #[arg(short = 'x', long)]
    nowrite: bool,
}

fn main() {
    let args = Cli::parse();

    let user_prompt = args.prompt.join(" ");

    let mut file_contents = content::get_file_contents(user_prompt.as_str());

    if file_contents.starts_with("```") {
        let mut lines = file_contents.lines();
        lines.next();
        lines.next_back();
        file_contents = lines.collect::<Vec<&str>>().join("\n");
    }

    if !args.nowrite {
        let file_name = match args.filename {
            Some(name) => name,
            None => content::get_file_name(user_prompt.as_str()),
        };

        match file::make_file(args.dir, args.overwrite, &file_name, &file_contents) {
            Ok(file_name) => {
                if args.print {
                    println!("{}", file_contents);
                }
                if !args.nofilename {
                    println!("{}", file_name);
                }
            }
            Err((file_name, file_contents)) => {
                println!("{}", file_contents);
                if !args.nofilename {
                    println!("{}", file_name);
                }
            }
        }
    } else {
        println!("{}", file_contents);
    }
}
