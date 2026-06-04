use std::{collections::HashMap, env, path::PathBuf, process::Child};

use rustyline::{Config, Editor, error::ReadlineError, history::FileHistory};
use strum::IntoEnumIterator;

use crate::shell::{
    command::{
        Command,
        builtin::{BuiltIn, history},
    },
    completion::ShellCompleter,
    job::{Job, JobRunner},
    pipeline::Pipeline,
};

mod command;
mod completion;
mod job;
mod path;
mod pipeline;

pub struct Shell {
    pub job_runner: JobRunner,
    pub history_location: Option<PathBuf>,
    pub variables: HashMap<String, String>,
    editor: Editor<ShellCompleter, FileHistory>,
}

impl Shell {
    pub fn new() -> Self {
        let config = Config::builder()
            .history_ignore_dups(false)
            .unwrap()
            .completion_type(rustyline::CompletionType::List)
            .build();

        let mut rl: Editor<ShellCompleter, _> =
            Editor::with_config(config).unwrap_or_else(|e| panic!("could not set up shell: {e}"));

        let history_location = if let Some(hist_path) = env::var_os("HISTFILE").map(PathBuf::from) {
            rl.load_history(&hist_path).ok();
            Some(hist_path)
        } else {
            None
        };

        rl.set_helper(Some(ShellCompleter::new(
            BuiltIn::iter().collect(),
            path::find_all_executables(),
        )));

        Self {
            job_runner: JobRunner::new(),
            variables: HashMap::new(),
            editor: rl,
            history_location,
        }
    }

    pub fn run(&mut self) {
        loop {
            self.display_finished_jobs();
            let readline = self.editor.readline("$ ");

            match readline {
                Ok(line) => {
                    if line.is_empty() {
                        continue;
                    }
                    self.editor.add_history_entry(&line).ok();

                    let pipeline = Pipeline::parse(line.as_str(), &self);
                    if let Err(err) = pipeline.run(self) {
                        eprintln!("{err}");
                    }
                }
                Err(ReadlineError::Interrupted | ReadlineError::Eof) => {
                    history::save_history(self, None).ok();
                    break;
                }
                Err(err) => {
                    eprintln!("{err}");
                }
            }
        }
    }

    // background jobs

    pub fn add_background_job(&mut self, handle: Child, command: &Command) {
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
            .helper()?
            .custom_completions
            .get(command)
            .cloned()
    }

    // variables
    pub fn get_variable(&self, var: &str) -> Option<String> {
        self.variables.get(var).cloned()
    }

    pub fn set_variable(&mut self, var: &str, val: &str) {
        self.variables.insert(var.to_string(), val.to_string());
    }
}
