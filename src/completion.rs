use rustyline::{
    Helper, Highlighter, Hinter, Validator,
    completion::{Completer, Pair},
};

use crate::command::builtin::BuiltIn;

#[derive(Helper, Hinter, Highlighter, Validator)]
pub struct ShellCompleter {
    pub builtins: Vec<BuiltIn>,
    pub executables: Vec<String>,
}

impl Completer for ShellCompleter {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        _pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let candidates = self
            .builtins
            .iter()
            .map(|b| b.to_string())
            .chain(self.executables.clone().into_iter())
            .filter(|b| b.starts_with(line))
            .map(|b| Pair {
                display: b.clone(),
                replacement: b.clone() + " ",
            })
            .collect();

        Ok((0, candidates))
    }
}

impl ShellCompleter {
    pub fn new(builtins: Vec<BuiltIn>, executables: Vec<String>) -> Self {
        Self {
            builtins,
            executables,
        }
    }
}
