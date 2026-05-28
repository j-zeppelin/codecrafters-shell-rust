#[allow(unused_imports)]
use std::io::{self, Write};

use rustyline::error::ReadlineError;
use rustyline::{Config, Editor};
use strum::IntoEnumIterator;

use crate::command::Command;
use crate::command::builtin::BuiltIn;
use crate::completion::ShellCompleter;
use crate::state::ShellState;

mod command;
mod completion;
mod path;
mod state;

fn main() -> anyhow::Result<()> {
    let config = Config::builder()
        .completion_type(rustyline::CompletionType::List)
        .build();

    let mut rl: Editor<ShellCompleter, _> = Editor::with_config(config)?;

    rl.set_helper(Some(ShellCompleter::new(
        BuiltIn::iter().collect(),
        path::find_all_executables(),
        ShellState::new(),
    )));

    loop {
        let readline = rl.readline("$ ");

        match readline {
            Ok(line) => {
                rl.add_history_entry(&line).ok();

                let state = &mut rl
                    .helper_mut()
                    .ok_or(anyhow::anyhow!("could not access state"))?
                    .state;

                if let Ok(command) = Command::try_from(line.as_str())
                    && let Err(err) = command.run(state)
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
    Ok(())
}
