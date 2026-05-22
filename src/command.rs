use std::path::PathBuf;

use crate::{builtin::BuiltIn, path::find_in_path};

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub path: Option<PathBuf>,
    built_in: Option<BuiltIn>,
}

impl TryFrom<&str> for Command {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, String> {
        let parts: Vec<_> = Self::parse_args(value);

        let Some(name) = parts.first() else {
            return Err("command is empty".to_string());
        };

        let built_in = BuiltIn::try_from(name.as_str()).ok();
        let path = find_in_path(name);
        let args = parts[1..].to_vec();

        Ok(Self {
            name: name.clone(),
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

        if let Some(built_in) = built_in {
            built_in.run(self)?;
            return Ok(());
        }

        if path.is_none() {
            return Err(anyhow::anyhow!("{}: command not found", name));
        }

        std::process::Command::new(name).args(args).status()?;
        Ok(())
    }

    fn parse_args(input: &str) -> Vec<String> {
        let mut args: Vec<String> = Vec::new();
        let mut current_arg = String::new();
        let mut inside_single_quote = false;
        let mut inside_double_quote = false;
        let mut escape_next = false;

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
                    args.push(current_arg.clone());
                    current_arg.clear();
                }
                continue;
            }

            current_arg.push(c);
        }

        if !current_arg.is_empty() {
            args.push(current_arg);
        }

        args
    }
}
