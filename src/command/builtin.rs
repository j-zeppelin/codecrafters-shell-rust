use std::{
    env,
    path::Path,
    process::{self},
    str::FromStr,
};

use crate::{command::output::CommandOutput, path::find_in_path};
use anyhow::anyhow;
use rustyline::{
    Helper, Highlighter, Hinter, Validator,
    completion::{Completer, Pair},
};
use strum::IntoEnumIterator;
use strum_macros::{Display, EnumIter, EnumString};

#[derive(EnumIter, EnumString, Display)]
#[strum(serialize_all = "lowercase")]
pub enum BuiltIn {
    Echo,
    Exit,
    Type,
    Pwd,
    Cd,
}

impl BuiltIn {
    pub fn run(&self, args: &Vec<String>) -> anyhow::Result<CommandOutput> {
        use anyhow::Ok;

        let mut output = CommandOutput::default();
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
                    if BuiltIn::from_str(arg.as_str()).is_ok() {
                        output.append_stdout(format!("{arg} is a shell builtin").as_str());
                    } else if let Some(path) = find_in_path(arg) {
                        output.append_stdout(format!("{} is {}", arg, path.display()).as_str());
                    } else {
                        output.append_stderr(format!("{arg}: not found").as_str());
                    }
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
        }
        Ok(output)
    }
}

#[derive(Helper, Hinter, Highlighter, Validator)]
pub struct BuiltInCompleter;

impl Completer for BuiltInCompleter {
    type Candidate = Pair;

    fn complete(
        &self, // FIXME should be `&mut self`
        line: &str,
        _pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let candidates = BuiltIn::iter()
            .map(|b| b.to_string())
            .filter(|b| b.starts_with(line))
            .map(|b| Pair {
                display: b.clone(),
                replacement: b.clone() + " ",
            })
            .collect();

        Ok((0, candidates))
    }
}
