use std::{collections::HashMap, path::Path};

use rustyline::{
    Helper, Highlighter, Hinter, Validator,
    completion::{Completer, FilenameCompleter, Pair},
};

use crate::command::builtin::BuiltIn;

#[derive(Helper, Hinter, Highlighter, Validator)]
pub struct ShellCompleter {
    pub custom_completions: HashMap<String, String>,
    builtins: Vec<BuiltIn>,
    executables: Vec<String>,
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

            if let Some(script) = self.custom_completions.get(cmd_name) {
                let words: Vec<&str> = line[..pos].split_whitespace().collect();
                let current_word = words.last().copied().unwrap_or_default();

                let args = vec![
                    cmd_name,
                    current_word,
                    words
                        .get(words.len().saturating_sub(2))
                        .copied()
                        .unwrap_or_default(),
                ];

                let output = std::process::Command::new(script)
                    .env("COMP_LINE", line)
                    .env("COMP_POINT", line.len().to_string())
                    .args(args)
                    .output()
                    .map_err(|err| rustyline::error::ReadlineError::Io(err))?;

                let candidates: Vec<Pair> = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .map(|line| Pair {
                        display: line.to_string(),
                        replacement: line.to_string() + " ",
                    })
                    .collect();

                let word_start = line[..pos]
                    .rfind(|c: char| c.is_whitespace())
                    .map(|i| i + 1)
                    .unwrap_or(0);

                return Ok((word_start, candidates));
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
    pub fn new(builtins: Vec<BuiltIn>, executables: Vec<String>) -> Self {
        Self {
            builtins,
            executables,
            custom_completions: HashMap::new(),
            filename_completer: FilenameCompleter::new(),
        }
    }
}
