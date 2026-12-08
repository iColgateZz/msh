use std::io::{self, Write};

use crate::shell::Shell;

pub fn run(
    shell: &mut Shell,
    args: &[String],
    _out: &mut dyn Write,
    _err: &mut dyn Write,
) -> io::Result<i32> {
    shell.exit_requested = true;
    Ok(args
        .first()
        .map_or(shell.last_status, |status| i32::from(status != "0")))
}
