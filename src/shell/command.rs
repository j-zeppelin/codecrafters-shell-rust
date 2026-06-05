use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::mem;
use std::path::PathBuf;
use std::process::{Child, Stdio};

use crate::shell::command::builtin::BuiltIn;
use crate::shell::command::redirect::{Redirect, RedirectKind};
use crate::shell::pipeline::PipelineInput;
use crate::shell::{Shell, path};

pub mod builtin;
mod redirect;

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub built_in: Option<BuiltIn>,
    path: Option<PathBuf>,
    run_in_background: bool,
    redirects: Vec<Redirect>,
}

impl Command {
    pub fn parse(line: &str, shell: &Shell) -> Self {
        assert!(!line.is_empty());
        let (parts, redirects, run_in_background) = Self::parse_args(line, &shell.variables);

        let name = &parts[0];
        let built_in = BuiltIn::try_from(name.as_str()).ok();
        let path = path::find_in_path(name);
        let args = parts[1..].to_vec();

        Self {
            name: name.clone(),
            redirects,
            args,
            path,
            run_in_background,
            built_in,
        }
    }
    // execution

    pub fn run_external(
        &self,
        shell: &mut Shell,
        prev_stdout: Option<PipelineInput>,
        is_last: bool,
        children: &mut Vec<Child>,
    ) -> anyhow::Result<Option<PipelineInput>> {
        use anyhow::Ok;

        if self.path.is_none() {
            return Err(anyhow::anyhow!("{}: command not found", self.name));
        }

        self.prepare_redirects()?;

        let mut cmd = std::process::Command::new(&self.name);
        cmd.args(&self.args);

        let buffered_input = match prev_stdout {
            Some(PipelineInput::ChildStdout(stdout)) => {
                cmd.stdin(Stdio::from(stdout));
                None
            }
            Some(PipelineInput::Buffer(buf)) => {
                cmd.stdin(Stdio::piped());
                Some(buf)
            }
            None => None,
        };

        if let Some(redirect) = self.stdout_redirect() {
            let file = Command::open_redirect(redirect)?;
            cmd.stdout(file);
        } else if !is_last {
            cmd.stdout(Stdio::piped());
        }

        if let Some(redirect) = self.stderr_redirect() {
            let file = Command::open_redirect(redirect)?;
            cmd.stderr(file);
        }

        if self.run_in_background {
            let handle = cmd.spawn()?;
            shell.add_background_job(handle, self);
            return Ok(None);
        }

        let mut child = cmd.spawn()?;

        if let Some(buf) = buffered_input {
            let mut stdin = child
                .stdin
                .take()
                .ok_or_else(|| anyhow::anyhow!("failed to open child.stdin"))?;

            stdin.write_all(&buf)?;
            drop(stdin);
        }

        let child_stdout = match child.stdout.take() {
            Some(stdout) => Ok(Some(PipelineInput::ChildStdout(stdout))),
            None => Ok(Some(PipelineInput::Buffer(vec![]))),
        }?;

        if is_last {
            child.wait()?;
            return Ok(Some(PipelineInput::Buffer(vec![])));
        }

        children.push(child);
        Ok(child_stdout)
    }

    pub fn run_builtin(
        &self,
        shell: &mut Shell,
        is_last: bool,
    ) -> anyhow::Result<Option<PipelineInput>> {
        assert!(self.built_in.is_some());
        self.prepare_redirects()?;

        let output = self.built_in.as_ref().unwrap().run(&self.args, shell)?;

        if let Some(redirect) = self.stdout_redirect() {
            let mut file = Command::open_redirect(redirect)?;
            file.write_all(output.stdout.as_bytes())?;
        } else {
            if !is_last {
                return Ok(Some(PipelineInput::Buffer(output.stdout.into_bytes())));
            }

            std::io::stdout().write_all(output.stdout.as_bytes())?;
        }

        if let Some(redirect) = self.stderr_redirect() {
            let mut file = Command::open_redirect(redirect)?;
            file.write_all(output.stderr.as_bytes())?;
        } else {
            std::io::stderr().write_all(output.stderr.as_bytes())?;
        }

        Ok(Some(PipelineInput::Buffer(vec![])))
    }

    // redirecting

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

    //parsing

    fn parse_args(
        input: &str,
        variables: &HashMap<String, String>,
    ) -> (Vec<String>, Vec<Redirect>, bool) {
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
                    Self::flush_arg(
                        &mut current_arg,
                        &mut redirect_next,
                        &mut redirects,
                        &mut args,
                        &mut run_in_background,
                        variables,
                    );
                }
                continue;
            }

            current_arg.push(c);
        }

        if !current_arg.is_empty() {
            Self::flush_arg(
                &mut current_arg,
                &mut redirect_next,
                &mut redirects,
                &mut args,
                &mut run_in_background,
                variables,
            );
        }

        (args, redirects, run_in_background)
    }

    fn flush_arg(
        current_arg: &mut String,
        redirect_next: &mut Option<RedirectKind>,
        redirects: &mut Vec<Redirect>,
        args: &mut Vec<String>,
        run_in_background: &mut bool,
        variables: &HashMap<String, String>,
    ) {
        match (redirect_next.take(), current_arg.as_str()) {
            (_, "&") => *run_in_background = true,
            (Some(target), _) => {
                if let Some(arg) = Self::expand_variables(&mem::take(current_arg), variables) {
                    redirects.push(Redirect::new(target, PathBuf::from(arg)));
                }
            }
            (None, _) => {
                if let Ok(target) = RedirectKind::try_from(current_arg.as_str()) {
                    *redirect_next = Some(target);
                    current_arg.clear();
                } else if let Some(arg) = Self::expand_variables(&mem::take(current_arg), variables)
                {
                    args.push(arg);
                }
            }
        }
    }

    fn expand_variables(token: &str, variables: &HashMap<String, String>) -> Option<String> {
        let mut result = String::new();
        let mut chars = token.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '$' {
                let use_braces = chars.peek() == Some(&'{');

                if use_braces {
                    chars.next();
                }

                let mut var_name = String::new();
                while let Some(&next) = chars.peek() {
                    if use_braces && next == '}' {
                        chars.next();
                        break;
                    }

                    if next.is_alphanumeric() || next == '_' {
                        chars.next();
                        var_name.push(next);
                    } else {
                        break;
                    }
                }

                let val = variables
                    .get(&var_name)
                    .cloned()
                    .or_else(|| std::env::var(&var_name).ok())
                    .unwrap_or_default();

                result.push_str(&val);
            } else {
                result.push(c);
            }
        }

        if result.is_empty() {
            None
        } else {
            Some(result)
        }
    }
}
