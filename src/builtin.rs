use std::{env, path::Path, process};

use crate::{command::Command, path::find_in_path};

pub enum BuiltIn {
    Echo,
    Exit,
    Type,
    Pwd,
    Cd,
}

impl TryFrom<&str> for BuiltIn {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "echo" => Ok(BuiltIn::Echo),
            "exit" => Ok(BuiltIn::Exit),
            "type" => Ok(BuiltIn::Type),
            "pwd" => Ok(BuiltIn::Pwd),
            "cd" => Ok(BuiltIn::Cd),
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
            BuiltIn::Cd => {
                if command.args.is_empty() {
                    todo!()
                }

                let path = Path::new(&command.args[0]);

                if !path.exists() {
                    eprintln!("cd: {}: No such file or directory", path.display());
                    return;
                }

                if let Err(err) = env::set_current_dir(&path) {
                    eprintln!("{err}");
                }
            }
        }
    }
}
