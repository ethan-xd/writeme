# writeme
CLI tool to create new files on your system using OpenAI's GPT API.

## Build
You need Cargo for Rust installed.
```
cargo build --release
```
Find the executable in `target/release`.

## Usage
Copy and rename the `writeme.example.toml` file to `writeme.toml` and set your API key.
```
api_key = "sk-abcdefghijklmnopqrstuvwxyz"
```
This file needs to live in either the working directory, or the location where you placed the writeme executable.
You can also set the model you want to run, and change the system prompts.

I would recommend adding writeme to your path so you can run it anywhere, and can just keep one config file where it lives.

You can then run in your command line:
```
writeme <Your Prompt>
```
Some examples you could try:
```
writeme a javascript program that prints hello world
```
```
writeme 10 jokes
```
For additional options, like specifying output directory, or whether to create a new file at all, you can use `writeme --help` or just see below:

* `-d`, `--dir <DIR>` The output directory
* `-f`, `--filename <FILENAME>` The output filename
* `-o`, `--overwrite` Overwrite an existing filename instead of appending a number
* `-p`, `--print` Print the file to the console (if there is an error writing to disk, it will always print)
* `-n`, `--nofilename` Don't print filename when writing to disk
* `-x`, `--nowrite` Don't write the file to disk (will print to console)
* `-h`, `--help` Print help
* `-V`, `--version` Print version