use crate::shell::{
    Shell,
    command::builtin::{BuiltIn, BuiltinOutput},
};

pub fn execute_complete(args: &[String], shell: &mut Shell, output: &mut BuiltinOutput) {
    if let Some(cmds) = BuiltIn::get_flag_values(args, "-C") {
        let script = &cmds[0];

        cmds.iter().skip(1).for_each(|c| {
            shell.add_completion(c.clone(), script.clone());
        });
    }

    if let Some(cmds) = BuiltIn::get_flag_values(args, "-r") {
        for cmd in cmds {
            shell.remove_completion(&cmd);
        }
    }

    if let Some(cmds) = BuiltIn::get_flag_values(args, "-p") {
        for cmd in cmds {
            if shell.get_completion(&cmd).is_none() {
                output.append_stderr(&format!("complete: {cmd}: no completion specification"));
            } else {
                output.append_stdout(&format!(
                    "complete -C '{}' {}",
                    shell.get_completion(&cmd).unwrap(),
                    &cmd
                ));
            }
        }
    }
}
