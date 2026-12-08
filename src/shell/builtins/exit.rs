use std::io::{self, Write};

use crate::shell::Shell;

pub fn run(
    shell: &mut Shell,
    _args: &[String],
    _out: &mut dyn Write,
    _err: &mut dyn Write,
) -> io::Result<i32> {
    shell.exit_requested = true;
    Ok(shell.last_status)
}
