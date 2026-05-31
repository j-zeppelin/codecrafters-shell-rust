use std::{
    env,
    path::Path,
    process::{self},
    str::FromStr,
};

use crate::{command::output::CommandOutput, path::find_in_path, shell::Shell};
use anyhow::anyhow;
use strum_macros::{Display, EnumIter, EnumString};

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
}

impl BuiltIn {
    pub fn run(&self, args: &[String], shell: &mut Shell) -> anyhow::Result<CommandOutput> {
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
                        output.append_stdout(&format!("{arg} is a shell builtin"));
                    } else if let Some(path) = find_in_path(arg) {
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
            BuiltIn::Complete => {
                if let Some(cmds) = Self::get_flag_values(args, "-C") {
                    let script = &cmds[0];

                    cmds.iter().skip(1).for_each(|c| {
                        shell.add_completion(c.clone(), script.clone());
                    });
                }

                if let Some(cmds) = Self::get_flag_values(args, "-r") {
                    for cmd in cmds {
                        shell.remove_completion(&cmd);
                    }
                }

                if let Some(cmds) = Self::get_flag_values(args, "-p") {
                    for cmd in cmds {
                        if shell.get_completion(&cmd).is_none() {
                            output.append_stderr(&format!(
                                "complete: {cmd}: no completion specification"
                            ));
                        } else {
                            output.append_stdout(&format!(
                                "complete -C '{}' {}",
                                shell.get_completion(&cmd).unwrap(),
                                &cmd
                            ));
                        }
                    }
                }
            }
            BuiltIn::Jobs => {
                let len = shell.background_jobs.len();
                for (idx, (job_num, cmd)) in shell.background_jobs.iter().enumerate() {
                    let marker = match len - 1 - idx {
                        0 => '+',
                        1 => '-',
                        _ => ' ',
                    };
                    output.append_stdout(&format!("[{job_num}]{marker}  Running {cmd:>24}"));
                }
            }
        }
        Ok(output)
    }

    fn get_flag_values(args: &[String], flag: &str) -> Option<Vec<String>> {
        let start_idx = args.iter().position(|a| a == flag).map(|p| p + 1)?;
        let end_idx = args
            .iter()
            .skip(start_idx)
            .position(|a| a.starts_with('-'))
            .map_or(args.len(), |i| i + 1);

        Some(args[start_idx..end_idx].to_vec())
    }
}
