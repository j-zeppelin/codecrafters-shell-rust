use crate::shell::{
    Shell,
    command::builtin::{BuiltIn, BuiltinOutput},
};

pub fn execute_declare(args: &[String], shell: &mut Shell, output: &mut BuiltinOutput) {
    if let Some(args) = BuiltIn::get_flag_values(args, "-p") {
        for arg in args {
            let var = shell.get_variable(&arg);

            match var {
                Some(v) => output.append_stdout(&format!("declare -- {arg}=\"{v}\"")),
                None => output.append_stderr(&format!("declare: {arg}: not found")),
            }
        }
        return;
    }

    args.iter()
        .filter_map(|arg| {
            arg.split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
        })
        .for_each(|(var, val)| shell.set_variable(&var, &val));
}
