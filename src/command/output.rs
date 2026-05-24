use std::process::Output;

#[derive(Default)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    pub fn append_stdout(&mut self, to_append: &str) {
        self.stdout.push_str(format!("{to_append}\n").as_str());
    }

    pub fn append_stderr(&mut self, to_append: &str) {
        self.stderr.push_str(format!("{to_append}\n").as_str());
    }
}

impl From<Output> for CommandOutput {
    fn from(value: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&value.stdout).to_string(),
            stderr: String::from_utf8_lossy(&value.stderr).to_string(),
        }
    }
}
