use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::mem;
use std::path::PathBuf;

use crate::command::builtin::BuiltIn;
use crate::command::output::CommandOutput;
use crate::command::redirect::{Redirect, RedirectKind};
use crate::completion::ShellCompleter;
use crate::path::find_in_path;

pub mod builtin;
mod output;
mod redirect;

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub path: Option<PathBuf>,
    built_in: Option<BuiltIn>,
    redirects: Vec<Redirect>,
}

impl TryFrom<&str> for Command {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, String> {
        let (parts, redirect) = Self::parse_args(value);

        let Some(name) = parts.first() else {
            return Err("command is empty".to_string());
        };

        let built_in = BuiltIn::try_from(name.as_str()).ok();
        let path = find_in_path(name);
        let args = parts[1..].to_vec();

        Ok(Self {
            name: name.clone(),
            redirects: redirect,
            args,
            path,
            built_in,
        })
    }
}

impl Command {
    pub fn run(&self, completer: &mut ShellCompleter) -> anyhow::Result<()> {
        use anyhow::Ok;

        let Command {
            name,
            args,
            built_in,
            path,
            ..
        } = &self;

        if path.is_none() && built_in.is_none() {
            return Err(anyhow::anyhow!("{name}: command not found"));
        }

        if self.redirects.is_empty() {
            if let Some(built_in) = built_in {
                let output = built_in.run(&self.args, completer)?;
                io::stdout().write_all(output.stdout.as_bytes())?;
                io::stderr().write_all(output.stderr.as_bytes())?;
            } else {
                std::process::Command::new(name).args(args).status()?;
            }
            return Ok(());
        }

        let output = if let Some(built_in) = built_in {
            built_in.run(args, completer)?
        } else {
            std::process::Command::new(name).args(args).output()?.into()
        };

        self.handle_redirects(&output)?;
        Ok(())
    }

    fn handle_redirects(&self, output: &CommandOutput) -> anyhow::Result<()> {
        let mut iter = self.redirects.iter().peekable();
        while let Some(redirect) = iter.next() {
            let is_last = iter.peek().is_none();

            match (&redirect.kind, is_last) {
                (RedirectKind::StdoutTruncate, true) => {
                    fs::write(&redirect.path, &output.stdout)?;
                    io::stderr().write_all(output.stderr.as_bytes())?;
                }
                (RedirectKind::StderrTruncate, true) => {
                    fs::write(&redirect.path, &output.stderr)?;
                    io::stdout().write_all(output.stdout.as_bytes())?;
                }

                (RedirectKind::StdoutAppend, true) => {
                    OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&redirect.path)?
                        .write_all(output.stdout.as_bytes())?;

                    io::stderr().write_all(output.stderr.as_bytes())?;
                }
                (RedirectKind::StderrAppend, true) => {
                    OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&redirect.path)?
                        .write_all(output.stderr.as_bytes())?;

                    io::stdout().write_all(output.stdout.as_bytes())?;
                }
                (_, false) => {
                    File::create(&redirect.path)?;
                }
            }
        }
        Ok(())
    }

    fn parse_args(input: &str) -> (Vec<String>, Vec<Redirect>) {
        let mut args: Vec<String> = Vec::new();
        let mut current_arg = String::new();
        let mut inside_single_quote = false;
        let mut inside_double_quote = false;
        let mut escape_next = false;
        let mut redirects: Vec<Redirect> = vec![];
        let mut redirect_next: Option<RedirectKind> = None;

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
            } else {
                args.push(current_arg);
            }
        }

        (args, redirects)
    }
}
