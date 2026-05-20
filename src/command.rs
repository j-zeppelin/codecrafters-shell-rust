use std::{
    fmt::Display,
    path::{Path, PathBuf},
    process,
};

use crate::path::find_in_path;

enum BuiltIn {
    Echo,
    Exit,
    Type,
}

impl Display for BuiltIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let output = match self {
            BuiltIn::Echo => "echo",
            BuiltIn::Exit => "exit",
            BuiltIn::Type => "type",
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
            _ => Err(format!("not a builtin: {}", value)),
        }
    }
}

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub path: Option<PathBuf>,
    builtin: Option<BuiltIn>,
}

impl From<&str> for Command {
    fn from(value: &str) -> Self {
        let parts: Vec<_> = value.split(" ").collect();

        if parts.is_empty() {
            return Command::default();
        }

        let name = parts[0];
        let builtin = BuiltIn::try_from(name).ok();
        let path = find_in_path(name);
        let args = parts[1..].iter().copied().map(String::from).collect();

        Self {
            name: parts[0].to_string(),
            args,
            path,
            builtin,
        }
    }
}

impl Command {
    pub fn run(&self) -> anyhow::Result<()> {
        use anyhow::Ok;

        let Command {
            name,
            args,
            builtin,
            path,
            ..
        } = &self;

        if let Some(builtin) = builtin {
            self.run_builtin(builtin);
            return Ok(());
        }

        if path.is_none() {
            return Err(anyhow::anyhow!("{}: command not found", name));
        }

        std::process::Command::new(name).args(args).status()?;
        Ok(())
    }

    fn run_builtin(&self, builtin: &BuiltIn) {
        match builtin {
            BuiltIn::Echo => {
                let output = self.args.join(" ");
                println!("{}", output);
            }
            BuiltIn::Exit => {
                process::exit(0);
            }
            BuiltIn::Type => {
                let Command { args, .. } = &self;

                if args.is_empty() {
                    return;
                }

                for arg in args {
                    if BuiltIn::try_from(arg.as_str()).is_ok() {
                        println!("{} is a shell builtin", arg);
                    } else if let Some(path) = find_in_path(arg) {
                        println!("{} is {}", arg, path.display())
                    } else {
                        println!("{}: not found", arg)
                    }
                }
            }
        }
    }
}
