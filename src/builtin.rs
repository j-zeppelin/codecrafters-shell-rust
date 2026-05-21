use std::{env, path::Path, process};

use crate::{command::Command, path::find_in_path};
use anyhow::anyhow;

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
    pub fn run(&self, command: &Command) -> anyhow::Result<()> {
        use anyhow::Ok;

        match self {
            BuiltIn::Echo => {
                let output = command.args.join(" ");
                println!("{output}");
                Ok(())
            }
            BuiltIn::Exit => {
                process::exit(0);
            }
            BuiltIn::Type => {
                let Command { args, .. } = command;

                if args.is_empty() {
                    return Err(anyhow!("type: expected 1 argument; got 0"));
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
                Ok(())
            }
            BuiltIn::Pwd => {
                let output = env::current_dir().map(|p| p.display().to_string())?;
                println!("{}", output);
                Ok(())
            }
            BuiltIn::Cd => {
                let home_path = env::var_os("HOME").ok_or_else(|| anyhow!("HOME not set"))?;

                if command.args.is_empty() || command.args[0] == "~" {
                    env::set_current_dir(&home_path)?;
                    return Ok(());
                }

                let path = Path::new(&command.args[0]);

                if !path.exists() {
                    return Err(anyhow!("cd: {}: No such file or directory", path.display()));
                }

                env::set_current_dir(&path)?;
                Ok(())
            }
        }
    }
}
