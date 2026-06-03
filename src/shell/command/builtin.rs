use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    process::{self},
    str::FromStr,
};

use anyhow::anyhow;
use rustyline::history::History;
use strum_macros::{Display, EnumIter, EnumString};

use crate::shell::{self, Shell, path};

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
}

impl BuiltIn {
    pub fn run(&self, args: &[String], shell: &mut Shell) -> anyhow::Result<BuiltinOutput> {
        let mut output = BuiltinOutput::default();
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
                let Shell { job_runner, .. } = shell;

                for job_id in job_runner.get_all_jobs() {
                    output.append_stdout(&job_runner.job_to_string(job_id));
                }
            }
            BuiltIn::History => {
                if let Some(path) =
                    Self::get_flag_values(args, "-r").and_then(|v| v.into_iter().next())
                {
                    shell.editor.load_history(&path).ok();
                    return Ok(output);
                };

                if let Some(path) =
                    Self::get_flag_values(args, "-w").and_then(|v| v.into_iter().next())
                {
                    let mut contents = shell
                        .editor
                        .history()
                        .iter()
                        .cloned()
                        .collect::<Vec<String>>()
                        .join("\n");

                    contents.push_str("\n");

                    fs::write(path, contents).ok();

                    return Ok(output);
                };

                if let Some(path) =
                    Self::get_flag_values(args, "-a").and_then(|v| v.into_iter().next())
                {
                    let start_idx = shell
                        .editor
                        .history()
                        .iter()
                        .rev()
                        .skip(1)
                        .position(|entry| {
                            entry.starts_with("history -a") || entry.starts_with("history -w")
                        })
                        .map(|i| i + 1)
                        .unwrap_or(0);

                    dbg!(
                        shell
                            .editor
                            .history()
                            .iter()
                            .map(|e| e.to_string())
                            .collect::<Vec<_>>()
                    );
                    dbg!(start_idx);

                    let mut contents = shell
                        .editor
                        .history()
                        .iter()
                        .skip(start_idx)
                        .cloned()
                        .collect::<Vec<String>>()
                        .join("\n");

                    contents.push_str("\n");

                    if let Ok(mut file) = OpenOptions::new().append(true).create(true).open(&path) {
                        file.write_all(contents.as_bytes()).ok();
                    }

                    return Ok(output);
                };

                let history = shell.editor.history();

                let amount = args
                    .first()
                    .and_then(|a| a.parse::<usize>().ok())
                    .unwrap_or(history.len());

                let start = history.len().saturating_sub(amount);
                history
                    .iter()
                    .enumerate()
                    .skip(start)
                    .for_each(|(idx, entry)| {
                        output.append_stdout(&format!("{:5}  {entry}", idx + 1));
                    });
            }
        }
        anyhow::Ok(output)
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
