use std::collections::HashMap;

#[derive(Default)]
pub struct ShellState {
    pub completions: HashMap<String, String>,
}

impl ShellState {
    pub fn new() -> Self {
        Self {
            completions: HashMap::new(),
        }
    }

    pub fn add_completion(&mut self, cmd: &str, completion: &str) {
        self.completions
            .insert(cmd.to_string(), completion.to_string());
    }
}
