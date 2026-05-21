use std::path::PathBuf;

use crate::{builtin::BuiltIn, path::find_in_path};

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub path: Option<PathBuf>,
    built_in: Option<BuiltIn>,
}

fn parse_args(input: &str) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let name = input.split_whitespace().next().unwrap_or_default();
    args.push(name.to_string());

    let chars = input.chars().skip(name.len() + 1);

    let mut current_arg = String::new();
    let mut is_inside_quote = false;

    for c in chars {
        if c == '\'' {
            is_inside_quote = !is_inside_quote;
            continue;
        }

        // collapse whitespaces
        if c.is_whitespace() && !is_inside_quote {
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

impl TryFrom<&str> for Command {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, String> {
        let parts: Vec<_> = parse_args(value);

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
}
