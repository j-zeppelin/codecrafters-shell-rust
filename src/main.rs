use std::io::stdin;
#[allow(unused_imports)]
use std::io::{self, Write};

use crate::command::Command;

mod command;
mod path;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        stdin()
            .read_line(&mut input)
            .expect("could not read from stdin");

        input = input.trim().to_string();

        let command = Command::from(input.as_str());

        if let Err(err) = command.run() {
            println!("Err: {err}")
        }
    }
}
