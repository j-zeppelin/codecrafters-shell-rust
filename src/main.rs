#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    io::stdout().flush().unwrap();

    let stdin = io::stdin();

    loop {
        print!("$ ");
        let _ = io::stdout().flush();

        let mut command = String::new();
        stdin.read_line(&mut command).expect("Failed to read input");

        println!("{}: command not found", command.trim());
    }
}
