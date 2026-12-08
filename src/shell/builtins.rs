use std::fs::File;
use std::io::{self, Write};

use super::{Io, Shell};

type Builtin = fn(&mut Shell, &[String], &mut File, &mut File) -> io::Result<i32>;

const BUILTINS: [(&str, Builtin); 4] =
    [("alias", alias), ("cd", cd), ("exit", exit), ("wait", wait)];

pub fn names() -> impl Iterator<Item = &'static str> {
    BUILTINS.iter().map(|(name, _)| *name)
}

pub fn find(name: &str) -> Option<Builtin> {
    BUILTINS
        .iter()
        .find(|(builtin, _)| *builtin == name)
        .map(|(_, run)| *run)
}

pub fn run(builtin: Builtin, shell: &mut Shell, args: &[String], io: Io) -> i32 {
    let mut out = File::from(io.stdout);
    let mut err = File::from(io.stderr);
    builtin(shell, args, &mut out, &mut err).unwrap_or_else(|error| {
        let _ = writeln!(err, "msh: {error}");
        1
    })
}

fn alias(shell: &mut Shell, args: &[String], out: &mut File, err: &mut File) -> io::Result<i32> {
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

fn cd(shell: &mut Shell, args: &[String], _: &mut File, err: &mut File) -> io::Result<i32> {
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

fn exit(shell: &mut Shell, args: &[String], _: &mut File, _: &mut File) -> io::Result<i32> {
    shell.exit_requested = true;
    Ok(args
        .first()
        .map_or(shell.last_status, |status| i32::from(status != "0")))
}

fn wait(shell: &mut Shell, _: &[String], _: &mut File, _: &mut File) -> io::Result<i32> {
    for job in shell.jobs.drain(..) {
        let _ = job.join();
    }
    Ok(0)
}
