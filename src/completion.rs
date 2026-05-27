use rustyline::{
    Helper, Highlighter, Hinter, Validator,
    completion::{Completer, FilenameCompleter, Pair},
};

use crate::command::builtin::BuiltIn;

#[derive(Helper, Hinter, Highlighter, Validator)]
pub struct ShellCompleter {
    #[rustyline(Completer)]
    pub completer: FilenameCompleter,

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
        let mut candidates: Vec<Pair> = self
            .builtins
            .iter()
            .map(ToString::to_string)
            .chain(self.executables.iter().map(|s| s.as_str().to_string()))
            .filter(|b| b.starts_with(line))
            .map(|b| Pair {
                display: b.clone(),
                replacement: b.clone() + " ",
            })
            .collect();

        candidates.sort_by(|a, b| a.display.cmp(&b.display));
        Ok((0, candidates))
    }
}
