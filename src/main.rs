mod config;
mod content;
mod file;
mod openai;

use clap::Parser;
use fs4::FileExt;
use std::io::Write;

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

    if !args.nowrite {
        let file_name = match args.filename {
            Some(name) => name,
            None => content::get_file_name(user_prompt.as_str()),
        };

        match file::make_file(args.dir, args.overwrite, &file_name) {
            Ok((mut file, path)) => {
                match file.lock_exclusive() {
                    Ok(_) => (),
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                }

                let file_contents = match content::get_file_contents(user_prompt.as_str()) {
                    Ok(contents) => contents,
                    Err(e) => {
                        eprintln!("{e}");
                        match file.unlock() {
                            Ok(_) => (),
                            Err(e) => {
                                eprintln!("{e}");
                            }
                        }
                        std::process::exit(1);
                    }
                };

                match file.write_all(file_contents.as_bytes()) {
                    Ok(_) => {
                        if args.print {
                            println!("{file_contents}");
                        }
                        if !args.nofilename {
                            println!("{path}");
                        }
                        match file.unlock() {
                            Ok(_) => (),
                            Err(e) => {
                                eprintln!("{e}");
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        match file.unlock() {
                            Ok(_) => (),
                            Err(e) => {
                                eprintln!("{e}");
                            }
                        }
                        std::process::exit(1);
                    }
                }
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    } else {
        let file_contents = match content::get_file_contents(user_prompt.as_str()) {
            Ok(contents) => contents,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        };
        println!("{file_contents}");
    }
}
