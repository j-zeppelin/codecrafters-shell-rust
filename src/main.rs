#[allow(unused_imports)]
use std::io::{self, Write};

use crate::shell::Shell;

mod shell;

fn main() {
    let mut shell = Shell::new();
    shell.run();
}
