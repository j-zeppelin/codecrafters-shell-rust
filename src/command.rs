use std::path::PathBuf;

use crate::{builtin::BuiltIn, path::find_in_path};

#[derive(Default)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub path: Option<PathBuf>,
    built_in: Option<BuiltIn>,
}

fn parse_args(input: &str) -> Vec<&str> {
    let mut args = Vec::new();
    let mut chars = input.chars();

    for (i, c) in chars.enumerate() {
        if c == '\'' {
            chars.take(i).product
        }
    }
    args
}

impl TryFrom<&str> for Command {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, String> {
        let parts: Vec<_> = parse_args(value);

        let Some(name) = parts.get(0) else {
            return Err("command is empty".to_string());
        };

        let built_in = BuiltIn::try_from(*name).ok();
        let path = find_in_path(name);
        let args = parts[1..].iter().copied().map(String::from).collect();

        Ok(Self {
            name: name.to_string(),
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
