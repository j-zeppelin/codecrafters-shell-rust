use std::{io::Write, process::Child};

use rustyline::{Config, Editor, error::ReadlineError, history::FileHistory};
use strum::IntoEnumIterator;

use crate::shell::{
    command::{
        Command,
        builtin::BuiltIn,
        job::{Job, JobRunner},
    },
    completion::ShellCompleter,
};

mod command;
mod completion;
mod path;

pub struct Shell {
    pub job_runner: JobRunner,
    editor: Editor<ShellCompleter, FileHistory>,
}

impl Shell {
    pub fn new() -> Self {
        let config = Config::builder()
            .completion_type(rustyline::CompletionType::List)
            .build();

        let mut rl: Editor<ShellCompleter, _> =
            Editor::with_config(config).unwrap_or_else(|e| panic!("could not set up shell: {e}"));

        rl.set_helper(Some(ShellCompleter::new(
            BuiltIn::iter().collect(),
            path::find_all_executables(),
        )));

        Self {
            job_runner: JobRunner::new(),
            editor: rl,
        }
    }

    pub fn run(&mut self) {
        loop {
            self.display_finished_jobs();
            let readline = self.editor.readline("$ ");

            match readline {
                Ok(line) => {
                    self.editor.add_history_entry(&line).ok();

                    if let Ok(command) = Command::try_from(line.as_str())
                        && let Err(err) = if command.built_in.is_some() {
                            self.run_builtin(&command)
                        } else {
                            self.run_external(command)
                        }
                    {
                        eprintln!("{err}");
                    }
                }
                Err(ReadlineError::Interrupted | ReadlineError::Eof) => {
                    break;
                }
                Err(err) => {
                    eprintln!("{err}");
                }
            }
        }
    }

    fn run_external(&mut self, command: Command) -> anyhow::Result<()> {
        use anyhow::Ok;

        if command.path.is_none() {
            return Err(anyhow::anyhow!("{}: command not found", command.name));
        }

        command.prepare_redirects()?;

        let mut cmd = std::process::Command::new(&command.name);
        cmd.args(&command.args);

        if let Some(redirect) = command.stdout_redirect() {
            let file = Command::open_redirect(redirect)?;
            cmd.stdout(file);
        }

        if let Some(redirect) = command.stderr_redirect() {
            let file = Command::open_redirect(redirect)?;
            cmd.stderr(file);
        }

        if command.run_in_background {
            let handle = cmd.spawn()?;
            self.add_background_job(handle, command);
        } else {
            cmd.status()?;
        }

        Ok(())
    }

    fn run_builtin(&mut self, command: &Command) -> anyhow::Result<()> {
        assert!(command.built_in.is_some());
        command.prepare_redirects()?;

        let output = command
            .built_in
            .as_ref()
            .unwrap()
            .run(&command.args, self)?;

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

        Ok(())
    }

    fn add_background_job(&mut self, handle: Child, command: Command) {
        let pid = handle.id();
        let job_id = self.job_runner.add_job(Job::new(
            handle,
            format!("{} {}", command.name, command.args.join(" ")),
        ));

        println!("[{job_id}] {pid}");
    }

    fn display_finished_jobs(&mut self) {
        for job_id in &self.job_runner.get_finished_jobs() {
            println!("{}", self.job_runner.job_to_string(*job_id));
        }
    }

    // completion
    pub fn add_completion(&mut self, command: String, script: String) {
        self.editor
            .helper_mut()
            .unwrap()
            .custom_completions
            .insert(command, script);
    }

    pub fn remove_completion(&mut self, command: &str) {
        self.editor
            .helper_mut()
            .unwrap()
            .custom_completions
            .remove(command);
    }

    pub fn get_completion(&self, command: &str) -> Option<String> {
        self.editor
            .helper()
            .unwrap()
            .custom_completions
            .get(command)
            .cloned()
    }
}
