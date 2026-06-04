use regex::Regex;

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

    let declarations = args.iter().filter_map(|arg| {
        arg.split_once('=')
            .map(|(k, v)| (k.to_string(), v.to_string()))
    });

    for (var, val) in declarations {
        if is_valid_identifier(&var) {
            shell.set_variable(&var, &val);
        } else {
            output.append_stderr(&format!("declare: `{var}={val}': not a valid identifier"));
        }
    }
}

fn is_valid_identifier(identifier: &str) -> bool {
    let re = Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]+$").expect("invalid regex");

    re.is_match(identifier)
}
