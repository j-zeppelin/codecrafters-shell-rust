use std::{env, fmt::Display, process};

use crate::{command::Command, path::find_in_path};

pub enum BuiltIn {
    Echo,
    Exit,
    Type,
    Pwd,
}

impl Display for BuiltIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let output = match self {
            BuiltIn::Echo => "echo",
            BuiltIn::Exit => "exit",
            BuiltIn::Type => "type",
            BuiltIn::Pwd => "pwd",
        };

        write!(f, "{output}")
    }
}

impl TryFrom<&str> for BuiltIn {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "echo" => Ok(BuiltIn::Echo),
            "exit" => Ok(BuiltIn::Exit),
            "type" => Ok(BuiltIn::Type),
            "pwd" => Ok(BuiltIn::Pwd),
            _ => Err(format!("not a builtin: {value}")),
        }
    }
}

impl BuiltIn {
    pub fn run(&self, command: &Command) {
        match self {
            BuiltIn::Echo => {
                let output = command.args.join(" ");
                println!("{output}");
            }
            BuiltIn::Exit => {
                process::exit(0);
            }
            BuiltIn::Type => {
                let Command { args, .. } = command;

                if args.is_empty() {
                    return;
                }

                for arg in args {
                    if BuiltIn::try_from(arg.as_str()).is_ok() {
                        println!("{arg} is a shell builtin");
                    } else if let Some(path) = find_in_path(arg) {
                        println!("{} is {}", arg, path.display());
                    } else {
                        println!("{arg}: not found");
                    }
                }
            }
            BuiltIn::Pwd => {
                let output = env::current_dir()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|e| e.to_string());

                println!("{}", output);
            }
        }
    }
}
