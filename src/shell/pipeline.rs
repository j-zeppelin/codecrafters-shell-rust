use std::process::Child;

use crate::shell::{Shell, command::Command};

pub enum PipelineInput {
    ChildStdout(std::process::ChildStdout),
    Buffer(Vec<u8>),
}

pub struct Pipeline {
    commands: Vec<Command>,
}

impl Pipeline {
    pub fn parse(line: &str, shell: &Shell) -> Self {
        let parts: Vec<&str> = line.split('|').collect();
        let commands: Vec<_> = parts.iter().map(|p| Command::parse(*p, shell)).collect();

        Self { commands }
    }

    pub fn run(self, shell: &mut Shell) -> anyhow::Result<()> {
        use anyhow::Ok;

        let mut prev_stdout: Option<PipelineInput> = None;
        let mut iter = self.commands.into_iter().peekable();
        let mut children: Vec<Child> = Vec::new();
        while let Some(cmd) = iter.next() {
            let is_last = iter.peek().is_none();

            prev_stdout = if cmd.built_in.is_some() {
                cmd.run_builtin(shell, is_last)?
            } else {
                cmd.run_external(shell, prev_stdout, is_last, &mut children)?
            }
        }

        for mut child in children {
            child.wait()?;
        }

        Ok(())
    }
}
