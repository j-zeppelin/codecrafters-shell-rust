#[allow(unused_imports)]
use std::io::{self, Write};
use std::{
    io::{Error, stdin},
    path::{Path, PathBuf},
    process::exit,
};

use crate::path::find_in_path;

mod path;

#[derive(Default)]
struct Repl {
    input: String,
    output: String,
}

impl Repl {
    fn read(&mut self) -> Result<(), Error> {
        self.input.clear();
        stdin().read_line(&mut self.input)?;

        self.input = self.input.trim().to_string();
        Ok(())
    }

    fn eval(&mut self) {
        if self.input.is_empty() {
            return;
        }

        if self.input == "exit" {
            exit(0);
        }

        if self.input.starts_with("echo") {
            self.output = self.input[5..].to_string();
            return;
        }

        if self.input.starts_with("type") {
            let args: Vec<&str> = self.input.split_whitespace().skip(1).collect();

            self.output = if let Some(cmd) = args.get(0) {
                match *cmd {
                    "exit" | "echo" | "type" => format!("{cmd} is a shell builtin"),
                    _ => {
                        if let Some(path) = find_in_path(*cmd) {
                            format!("{cmd} is {}", path.display())
                        } else {
                            format!("{cmd}: not found")
                        }
                    }
                }
            } else {
                "".to_string()
            };

            return;
        }

        self.output = format!("{}: command not found", self.input);
    }

    fn print(&self) {
        if self.output.is_empty() {
            return;
        }

        println!("{}", self.output);
    }

    fn run(&mut self) -> Result<(), Error> {
        loop {
            print!("$ ");
            io::stdout().flush().unwrap();

            self.read()?;
            self.eval();
            self.print();
        }
    }
}

fn main() {
    let mut repl = Repl::default();
    let _ = repl.run();
}
