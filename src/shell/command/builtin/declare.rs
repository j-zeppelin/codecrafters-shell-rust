use crate::shell::{
    Shell,
    command::builtin::{BuiltIn, BuiltinOutput},
};

pub fn execute_declare(args: &[String], shell: &mut Shell, output: &mut BuiltinOutput) {
    if let Some(args) = BuiltIn::get_flag_values(args, "-p") {
        for arg in args {
            let var = shell.get_variable(&arg);

            if var.is_none() {
                output.append_stderr(&format!("declare: {arg}: not found"));
            }
        }
    }
}
