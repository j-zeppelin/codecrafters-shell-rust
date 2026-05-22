use std::{env, path::Path, process, result};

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
    pub fn run(&self, command: &Command) -> anyhow::Result<Option<String>> {
        use anyhow::Ok;

        match self {
            BuiltIn::Echo => {
                let output = command.args.join(" ");
                Ok(Some(format!("{output}\n")))
            }
            BuiltIn::Exit => {
                process::exit(0);
            }
            BuiltIn::Type => {
                let Command { args, .. } = command;

                if args.is_empty() {
                    return Err(anyhow!("type: expected 1 argument; got 0"));
                }

                let mut result = Vec::new();
                for arg in args {
                    let output = if BuiltIn::try_from(arg.as_str()).is_ok() {
                        format!("{arg} is a shell builtin")
                    } else if let Some(path) = find_in_path(arg) {
                        format!("{} is {}", arg, path.display())
                    } else {
                        format!("{arg}: not found")
                    };
                    result.push(output);
                }
                Ok(Some(format!("{}\n", result.join("\n"))))
            }
            BuiltIn::Pwd => {
                let output = env::current_dir().map(|p| p.display().to_string())?;
                Ok(Some(format!("{output}\n")))
            }
            BuiltIn::Cd => {
                let home_path = env::home_dir().ok_or_else(|| anyhow!("HOME not set"))?;

                if command.args.is_empty() || command.args[0] == "~" {
                    env::set_current_dir(&home_path)?;
                    return Ok(None);
                }

                let path = Path::new(&command.args[0]);

                if !path.exists() {
                    return Err(anyhow!("cd: {}: No such file or directory", path.display()));
                }

                env::set_current_dir(path)?;
                Ok(None)
            }
        }
    }
}
