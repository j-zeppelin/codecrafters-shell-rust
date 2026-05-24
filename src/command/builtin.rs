use std::{
    env,
    path::Path,
    process::{self, Output},
};

use crate::path::find_in_path;
use anyhow::anyhow;

#[derive(Default)]
pub struct BuiltInOutput {
    pub stdout: String,
    pub stderr: String,
}

impl BuiltInOutput {
    fn append_stdout(&mut self, to_append: &str) {
        self.stdout.push_str(format!("{to_append}\n").as_str());
    }

    fn append_stderr(&mut self, to_append: &str) {
        self.stderr.push_str(format!("{to_append}\n").as_str());
    }
}

impl From<Output> for BuiltInOutput {
    fn from(value: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&value.stdout).to_string(),
            stderr: String::from_utf8_lossy(&value.stderr).to_string(),
        }
    }
}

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
    pub fn run(&self, args: &Vec<String>) -> anyhow::Result<BuiltInOutput> {
        use anyhow::Ok;

        let mut output = BuiltInOutput::default();
        match self {
            BuiltIn::Echo => {
                output.append_stdout(&args.join(" "));
            }
            BuiltIn::Exit => {
                process::exit(0);
            }
            BuiltIn::Type => {
                if args.is_empty() {
                    output.append_stderr("type: expected 1 argument; got 0");
                }

                for arg in args {
                    if BuiltIn::try_from(arg.as_str()).is_ok() {
                        output.append_stdout(format!("{arg} is a shell builtin").as_str());
                    } else if let Some(path) = find_in_path(&arg) {
                        output.append_stdout(format!("{} is {}", arg, path.display()).as_str());
                    } else {
                        output.append_stderr(format!("{arg}: not found").as_str());
                    };
                }
            }
            BuiltIn::Pwd => {
                let pwd = env::current_dir().map(|p| p.display().to_string())?;
                output.append_stdout(&pwd);
            }
            BuiltIn::Cd => {
                let path = if args.is_empty() || args[0] == "~" {
                    env::home_dir().ok_or_else(|| anyhow!("HOME not set"))?
                } else {
                    let path = Path::new(&args[0]);

                    if !path.exists() {
                        return Err(anyhow!("cd: {}: No such file or directory", path.display()));
                    }

                    path.to_path_buf()
                };

                env::set_current_dir(path)?;
            }
        };
        Ok(output)
    }
}
