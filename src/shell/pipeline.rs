use std::{io::Write, process::Stdio};

use crate::shell::{Shell, command::Command};

enum PipelineInput {
    ChildStdout(std::process::ChildStdout),
    Buffer(Vec<u8>),
}

pub struct Pipeline {
    commands: Vec<Command>,
}

impl From<&str> for Pipeline {
    fn from(line: &str) -> Self {
        let parts: Vec<&str> = line.split('|').collect();
        let commands: Vec<_> = parts.iter().map(|p| Command::from(*p)).collect();

        Self { commands }
    }
}

impl Pipeline {
    pub fn run(self, shell: &mut Shell) -> anyhow::Result<()> {
        use anyhow::Ok;

        let mut prev_stdout: Option<PipelineInput> = None;
        let mut iter = self.commands.into_iter().peekable();
        while let Some(cmd) = iter.next() {
            let is_last = iter.peek().is_none();

            prev_stdout = if cmd.built_in.is_some() {
                Self::run_builtin(shell, &cmd, is_last)?
            } else {
                Self::run_external(shell, &cmd, prev_stdout, is_last)?
            }
        }

        Ok(())
    }

    fn run_external(
        shell: &mut Shell,
        command: &Command,
        prev_stdout: Option<PipelineInput>,
        is_last: bool,
    ) -> anyhow::Result<Option<PipelineInput>> {
        use anyhow::Ok;

        if command.path.is_none() {
            return Err(anyhow::anyhow!("{}: command not found", command.name));
        }
        command.prepare_redirects()?;

        let mut cmd = std::process::Command::new(&command.name);
        cmd.args(&command.args);

        let mut buffered_input = None;
        match prev_stdout {
            Some(PipelineInput::ChildStdout(stdout)) => {
                cmd.stdin(Stdio::from(stdout));
            }
            Some(PipelineInput::Buffer(buf)) => {
                cmd.stdin(Stdio::piped());
                buffered_input = Some(buf);
            }
            None => {}
        }

        if let Some(redirect) = command.stdout_redirect() {
            let file = Command::open_redirect(redirect)?;
            cmd.stdout(file);
        } else if !is_last {
            cmd.stdout(Stdio::piped());
        }

        if let Some(redirect) = command.stderr_redirect() {
            let file = Command::open_redirect(redirect)?;
            cmd.stderr(file);
        }

        if command.run_in_background {
            let handle = cmd.spawn()?;
            shell.add_background_job(handle, command);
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

        if is_last {
            child.wait()?;
            return Ok(None);
        }

        let child_stdout = child.stdout.take().map(PipelineInput::ChildStdout);
        Ok(child_stdout)
    }

    fn run_builtin(
        shell: &mut Shell,
        command: &Command,
        is_last: bool,
    ) -> anyhow::Result<Option<PipelineInput>> {
        assert!(command.built_in.is_some());
        command.prepare_redirects()?;

        let output = command
            .built_in
            .as_ref()
            .unwrap()
            .run(&command.args, shell)?;

        if is_last {
            if let Some(redirect) = command.stdout_redirect() {
                let mut file = Command::open_redirect(redirect)?;
                file.write_all(output.stdout.as_bytes())?;
            } else {
                std::io::stdout().write_all(output.stdout.as_bytes())?;
            }

            if let Some(redirect) = command.stderr_redirect() {
                let mut file = Command::open_redirect(redirect)?;
                file.write_all(output.stderr.as_bytes())?;
            } else {
                std::io::stderr().write_all(output.stderr.as_bytes())?;
            }
            return Ok(None);
        }

        Ok(Some(PipelineInput::Buffer(output.stdout.into_bytes())))
    }
}
