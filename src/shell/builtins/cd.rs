use std::io::{self, Write};

use crate::shell::Shell;

pub fn run(
    shell: &mut Shell,
    args: &[String],
    _out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    let target = args
        .first()
        .cloned()
        .unwrap_or_else(|| shell.variable("HOME"));
    if let Err(error) = shell.change_directory(&target) {
        writeln!(err, "msh: cd: {target}: {error}")?;
        return Ok(1);
    }
    Ok(0)
}
