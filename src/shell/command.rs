use std::fs::{File, OpenOptions};
use std::mem;
use std::path::PathBuf;

use crate::shell::command::builtin::BuiltIn;
use crate::shell::command::redirect::{Redirect, RedirectKind};
use crate::shell::path;

pub mod builtin;
pub mod job;
mod redirect;

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub path: Option<PathBuf>,
    pub built_in: Option<BuiltIn>,
    pub run_in_background: bool,
    pub raw_cmd: String,
    redirects: Vec<Redirect>,
}

impl TryFrom<&str> for Command {
    type Error = String;

    fn try_from(line: &str) -> Result<Self, String> {
        let (parts, redirects, run_in_background) = Self::parse_args(line);

        let Some(name) = parts.first() else {
            return Err("command is empty".to_string());
        };

        let built_in = BuiltIn::try_from(name.as_str()).ok();
        let path = path::find_in_path(name);
        let args = parts[1..].to_vec();
        let raw_cmd = line.to_string();

        Ok(Self {
            name: name.clone(),
            redirects,
            args,
            path,
            run_in_background,
            built_in,
            raw_cmd,
        })
    }
}

impl Command {
    pub fn prepare_redirects(&self) -> anyhow::Result<()> {
        let active_stdout = self.stdout_redirect();
        let active_stderr = self.stderr_redirect();

        for redirect in &self.redirects {
            let is_active = active_stdout.is_some_and(|r| std::ptr::eq(r, redirect))
                || active_stderr.is_some_and(|r| std::ptr::eq(r, redirect));

            if is_active {
                continue;
            }

            match redirect.kind {
                RedirectKind::StdoutTruncate | RedirectKind::StderrTruncate => {
                    File::create(&redirect.path)?;
                }
                RedirectKind::StdoutAppend | RedirectKind::StderrAppend => {
                    OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&redirect.path)?;
                }
            }
        }
        Ok(())
    }

    pub fn stdout_redirect(&self) -> Option<&Redirect> {
        self.redirects.iter().rev().find(|r| {
            matches!(
                r.kind,
                RedirectKind::StdoutTruncate | RedirectKind::StdoutAppend
            )
        })
    }

    pub fn stderr_redirect(&self) -> Option<&Redirect> {
        self.redirects.iter().rev().find(|r| {
            matches!(
                r.kind,
                RedirectKind::StderrTruncate | RedirectKind::StderrAppend
            )
        })
    }

    pub fn open_redirect(redirect: &Redirect) -> anyhow::Result<File> {
        match redirect.kind {
            RedirectKind::StdoutTruncate | RedirectKind::StderrTruncate => {
                Ok(File::create(&redirect.path)?)
            }
            RedirectKind::StdoutAppend | RedirectKind::StderrAppend => Ok(OpenOptions::new()
                .create(true)
                .append(true)
                .open(&redirect.path)?),
        }
    }

    fn parse_args(input: &str) -> (Vec<String>, Vec<Redirect>, bool) {
        let mut args: Vec<String> = Vec::new();
        let mut current_arg = String::new();
        let mut inside_single_quote = false;
        let mut inside_double_quote = false;
        let mut escape_next = false;
        let mut redirects: Vec<Redirect> = vec![];
        let mut redirect_next: Option<RedirectKind> = None;
        let mut run_in_background = false;

        for c in input.chars() {
            if escape_next {
                current_arg.push(c);
                escape_next = false;
                continue;
            }

            if c == '\\' && !inside_single_quote {
                escape_next = true;
                continue;
            }

            if c == '\"' && !inside_single_quote {
                inside_double_quote = !inside_double_quote;
                continue;
            }

            if c == '\'' && !inside_double_quote {
                inside_single_quote = !inside_single_quote;
                continue;
            }

            if c.is_whitespace() && !inside_single_quote && !inside_double_quote {
                if !current_arg.is_empty() {
                    if let Ok(target) = RedirectKind::try_from(current_arg.as_str()) {
                        redirect_next = Some(target);
                        current_arg.clear();
                    } else if let Some(target) = redirect_next.take() {
                        redirects.push(Redirect::new(
                            target,
                            PathBuf::from(mem::take(&mut current_arg)),
                        ));
                    } else {
                        args.push(mem::take(&mut current_arg));
                    }
                }
                continue;
            }

            current_arg.push(c);
        }

        if !current_arg.is_empty() {
            if let Some(target) = redirect_next.take() {
                redirects.push(Redirect::new(
                    target,
                    PathBuf::from(mem::take(&mut current_arg)),
                ));
            } else if current_arg == "&" {
                run_in_background = true;
            } else {
                args.push(current_arg);
            }
        }

        (args, redirects, run_in_background)
    }
}
