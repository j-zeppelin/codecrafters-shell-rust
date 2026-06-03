use std::{
    env,
    path::Path,
    process::{self},
    str::FromStr,
};

use anyhow::anyhow;
use strum_macros::{Display, EnumIter, EnumString};

use crate::shell::{Shell, path};

mod complete;
mod declare;
pub mod history;

#[derive(Default)]
pub struct BuiltinOutput {
    pub stdout: String,
    pub stderr: String,
}

impl BuiltinOutput {
    pub fn append_stdout(&mut self, to_append: &str) {
        self.stdout.push_str(format!("{to_append}\n").as_str());
    }

    pub fn append_stderr(&mut self, to_append: &str) {
        self.stderr.push_str(format!("{to_append}\n").as_str());
    }
}

#[derive(EnumIter, EnumString, Display)]
#[strum(serialize_all = "lowercase")]
pub enum BuiltIn {
    Echo,
    Exit,
    Type,
    Pwd,
    Cd,
    Complete,
    Jobs,
    History,
    Declare,
}

impl BuiltIn {
    pub fn run(&self, args: &[String], shell: &mut Shell) -> anyhow::Result<BuiltinOutput> {
        let mut output = BuiltinOutput::default();
        match self {
            BuiltIn::Echo => {
                output.append_stdout(&args.join(" "));
            }
            BuiltIn::Exit => {
                history::save_history(shell, None).ok();
                process::exit(0);
            }
            BuiltIn::Type => {
                if args.is_empty() {
                    output.append_stderr("type: expected 1 argument; got 0");
                }

                for arg in args {
                    if BuiltIn::from_str(arg.as_str()).is_ok() {
                        output.append_stdout(&format!("{arg} is a shell builtin"));
                    } else if let Some(path) = path::find_in_path(arg) {
                        output.append_stdout(&format!("{} is {}", arg, path.display()));
                    } else {
                        output.append_stderr(&format!("{arg}: not found"));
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
            BuiltIn::Jobs => {
                let Shell { job_runner, .. } = shell;

                for job_id in job_runner.get_all_jobs() {
                    output.append_stdout(&job_runner.job_to_string(job_id));
                }
            }
            BuiltIn::Complete => {
                complete::execute_complete(args, shell, &mut output);
            }
            BuiltIn::History => {
                history::execute_history(args, shell, &mut output)?;
            }
            BuiltIn::Declare => {
                declare::execute_declare(args, shell, &mut output);
            }
        }
        anyhow::Ok(output)
    }

    pub fn get_flag_values(args: &[String], flag: &str) -> Option<Vec<String>> {
        let start_idx = args.iter().position(|a| a == flag).map(|p| p + 1)?;
        let end_idx = args
            .iter()
            .skip(start_idx)
            .position(|a| a.starts_with('-'))
            .map_or(args.len(), |i| i + 1);

        Some(args[start_idx..end_idx].to_vec())
    }
}
