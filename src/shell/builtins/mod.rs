mod alias;
mod cd;
mod exit;
mod wait;

use std::fs::File;
use std::io::{self, Write};

use super::{Io, Shell};

type Builtin = fn(&mut Shell, &[String], &mut dyn Write, &mut dyn Write) -> io::Result<i32>;

const BUILTINS: [(&str, Builtin); 4] = [
    ("alias", alias::run),
    ("cd", cd::run),
    ("exit", exit::run),
    ("wait", wait::run),
];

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
