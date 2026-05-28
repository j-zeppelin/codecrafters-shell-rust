use std::path::Path;

use rustyline::{
    Helper, Highlighter, Hinter, Validator,
    completion::{Completer, FilenameCompleter, Pair},
};

use crate::{command::builtin::BuiltIn, state::ShellState};

#[derive(Helper, Hinter, Highlighter, Validator)]
pub struct ShellCompleter {
    pub builtins: Vec<BuiltIn>,
    pub executables: Vec<String>,
    pub state: ShellState,
    filename_completer: FilenameCompleter,
}

impl Completer for ShellCompleter {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        if line.contains(' ') {
            let cmd_name = line.split_whitespace().next().unwrap_or_default();

            if let Some(script) = self.state.completions.get(cmd_name) {
                let output = std::process::Command::new(script)
                    .output()
                    .map_err(|err| rustyline::error::ReadlineError::Io(err))?;

                let candidates: Vec<Pair> = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .map(|line| Pair {
                        display: line.to_string(),
                        replacement: line.to_string() + " ",
                    })
                    .collect();

                return Ok((pos, candidates));
            }

            let (pos, pairs) = self.filename_completer.complete(line, pos, ctx)?;
            let pairs = pairs
                .into_iter()
                .map(|p| {
                    let is_dir = Path::new(p.replacement.trim()).is_dir();

                    let display = if is_dir {
                        p.display.trim_end_matches('/').to_string() + "/"
                    } else {
                        p.display
                    };

                    let replacement = if is_dir {
                        p.replacement.trim_end_matches('/').to_string() + "/"
                    } else {
                        p.replacement + " "
                    };

                    Pair {
                        display,
                        replacement,
                    }
                })
                .collect();

            return Ok((pos, pairs));
        }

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
        candidates.dedup_by(|a, b| a.display == b.display);
        Ok((0, candidates))
    }
}

impl ShellCompleter {
    pub fn new(builtins: Vec<BuiltIn>, executables: Vec<String>, state: ShellState) -> Self {
        Self {
            builtins,
            executables,
            state,
            filename_completer: FilenameCompleter::new(),
        }
    }
}
