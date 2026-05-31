#[allow(unused_imports)]
use std::io::{self, Write};

use crate::shell::Shell;

mod command;
mod completion;
mod path;
mod shell;

fn main() {
    let mut shell = Shell::new();
    shell.run();
}
