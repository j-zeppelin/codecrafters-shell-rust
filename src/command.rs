use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;
use std::{mem, path::Path};

use crate::{builtin::BuiltIn, path::find_in_path};

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub path: Option<PathBuf>,
    built_in: Option<BuiltIn>,
    redirects: Vec<PathBuf>,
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
    pub fn run(&self) -> anyhow::Result<()> {
        use anyhow::Ok;

        let Command {
            name,
            args,
            built_in,
            path,
            ..
        } = &self;

        let output: Vec<u8> = if let Some(built_in) = built_in {
            built_in.run(self)?.unwrap_or_default().into_bytes()
        } else {
            if path.is_none() {
                return Err(anyhow::anyhow!("{}: command not found", name));
            }

            let output = std::process::Command::new(name).args(args).output()?;
            io::stderr().write_all(&output.stderr)?;
            output.stdout
        };

        if self.redirects.is_empty() {
            io::stdout().write_all(&output)?;
            return Ok(());
        }

        let mut iter = self.redirects.iter().peekable();
        while let Some(redirect) = iter.next() {
            if iter.peek().is_none() {
                fs::write(redirect, &output)?;
                continue;
            }
            File::create(redirect)?;
        }
        Ok(())
    }

    fn parse_args(input: &str) -> (Vec<String>, Vec<PathBuf>) {
        let mut args: Vec<String> = Vec::new();
        let mut current_arg = String::new();
        let mut inside_single_quote = false;
        let mut inside_double_quote = false;
        let mut escape_next = false;
        let mut redirects: Vec<PathBuf> = vec![];
        let mut redirect_next = false;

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
                    if redirect_next {
                        redirects.push(PathBuf::from(mem::take(&mut current_arg)));
                        redirect_next = false;
                    } else if current_arg == ">" || current_arg == "1>" {
                        redirect_next = true;
                        current_arg.clear();
                    } else {
                        args.push(mem::take(&mut current_arg));
                    }
                }
                continue;
            }

            current_arg.push(c);
        }

        if !current_arg.is_empty() {
            if redirect_next {
                redirects.push(PathBuf::from(current_arg));
            } else {
                args.push(current_arg);
            }
        }

        (args, redirects)
    }
}
