#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    io::stdout().flush().unwrap();

    let stdin = io::stdin();

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        stdin.read_line(&mut command).expect("Failed to read input");
        command = command.trim().to_string();

        if command.starts_with("echo ") {
            println!("{}", &command[5..]);
            continue;
        }

        if command == "exit" {
            break;
        }

        println!("{}: command not found", command);
    }
}
