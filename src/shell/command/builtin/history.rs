use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};

use rustyline::history::History;

use crate::shell::{
    self, Shell,
    command::builtin::{BuiltIn, BuiltinOutput},
};

pub fn execute_history(
    args: &[String],
    shell: &mut Shell,
    output: &mut BuiltinOutput,
) -> anyhow::Result<()> {
    if let Some(path) = BuiltIn::get_flag_values(args, "-r").and_then(|v| v.into_iter().next()) {
        shell.editor.load_history(&path)?;
        return anyhow::Ok(());
    }

    if let Some(path) = BuiltIn::get_flag_values(args, "-w").and_then(|v| v.into_iter().next()) {
        save_history(shell, Some(path.into()))?;
        return Ok(());
    }

    if let Some(path) = BuiltIn::get_flag_values(args, "-a").and_then(|v| v.into_iter().next()) {
        append_history(shell, &PathBuf::from(path))?;
        return Ok(());
    }

    let history = shell.editor.history();

    let amount = args
        .first()
        .and_then(|a| a.parse::<usize>().ok())
        .unwrap_or(history.len());

    let start = history.len().saturating_sub(amount);
    history
        .iter()
        .enumerate()
        .skip(start)
        .for_each(|(idx, entry)| {
            output.append_stdout(&format!("{:5}  {entry}", idx + 1));
        });

    Ok(())
}

pub fn save_history(shell: &mut Shell, path: Option<PathBuf>) -> anyhow::Result<()> {
    let mut contents = shell
        .editor
        .history()
        .iter()
        .cloned()
        .collect::<Vec<String>>()
        .join("\n");

    contents.push('\n');

    dbg!(&shell.history_location);
    let write_path = match path {
        Some(p) => p,
        None => shell
            .history_location
            .take()
            .ok_or_else(|| anyhow::anyhow!("could not determine path"))?,
    };
    fs::write(write_path, contents)?;
    Ok(())
}

pub fn append_history(shell: &mut Shell, path: &PathBuf) -> anyhow::Result<()> {
    let len = shell.editor.history().len();
    let start_idx = shell
        .editor
        .history()
        .iter()
        .rev()
        .skip(1)
        .position(|entry| entry.starts_with("history -a") || entry.starts_with("history -w"))
        .map_or(0, |rev_pos| len - rev_pos - 1);

    let mut contents = shell
        .editor
        .history()
        .iter()
        .skip(start_idx)
        .cloned()
        .collect::<Vec<String>>()
        .join("\n");

    contents.push('\n');

    if let Ok(mut file) = OpenOptions::new().append(true).create(true).open(path) {
        file.write_all(contents.as_bytes())?;
    }

    Ok(())
}
