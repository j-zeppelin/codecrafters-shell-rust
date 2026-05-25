#[allow(unused_imports)]
use std::io::{self, Write};

use rustyline::Editor;
use rustyline::error::ReadlineError;

use crate::command::Command;
use crate::command::builtin::BuiltInCompleter;

mod command;
mod path;

fn main() -> anyhow::Result<()> {
    let mut rl: Editor<BuiltInCompleter, _> = Editor::new()?;

    rl.set_helper(Some(BuiltInCompleter));

    loop {
        let readline = rl.readline("$ ");

        match readline {
            Ok(line) => {
                if let Ok(command) = Command::try_from(line.as_str())
                    && let Err(err) = command.run()
                {
                    eprintln!("{err}");
                }
            }
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => {
                break;
            }
            Err(err) => {
                eprintln!("{err}")
            }
        };
    }
    Ok(())
}
