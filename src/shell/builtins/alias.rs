use std::io::{self, Write};

use crate::shell::Shell;

pub fn run(
    shell: &mut Shell,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    if args.is_empty() {
        for (name, value) in &shell.aliases {
            writeln!(out, "alias {name}='{value}'")?;
        }
        return Ok(0);
    }

    let mut status = 0;
    for arg in args {
        if let Some((name, value)) = arg.split_once('=') {
            shell.aliases.insert(name.to_string(), value.to_string());
        } else if let Some(value) = shell.aliases.get(arg) {
            writeln!(out, "alias {arg}='{value}'")?;
        } else {
            writeln!(err, "msh: alias: {arg}: not found")?;
            status = 1;
        }
    }
    Ok(status)
}
