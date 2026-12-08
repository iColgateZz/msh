use std::fs::File;
use std::io::{self, Write};
use std::mem;
use std::os::fd::OwnedFd;
use std::process::{self, Child};

use super::{Io, Shell, builtins};
use crate::syntax::ast::{Command, Pipeline};
use crate::sys;

enum Stage {
    External(Child),
    Subshell(sys::process::Child),
    Done(i32),
}

impl Shell {
    pub(super) fn run_pipeline(&mut self, pipeline: &Pipeline) {
        match self.spawn_pipeline(pipeline) {
            Ok(stages) => {
                for stage in stages {
                    self.last_status = stage.wait();
                }
            }
            Err(error) => {
                eprintln!("msh: {error}");
                self.last_status = 1;
            }
        }
    }

    fn spawn_pipeline(&mut self, pipeline: &Pipeline) -> io::Result<Vec<Stage>> {
        let mut io = self.io.try_clone()?;

        let (last, rest) = pipeline.split_last().unwrap();
        let mut stages = Vec::new();
        for command in rest {
            let (reader, writer) = io::pipe()?;
            let stage_io = Io {
                stdin: mem::replace(&mut io.stdin, reader.into()),
                stdout: writer.into(),
                stderr: io.stderr.try_clone()?,
            };
            stages.push(self.spawn(command, stage_io, true)?);
        }
        stages.push(self.spawn(last, io, !rest.is_empty())?);
        Ok(stages)
    }

    fn spawn(&mut self, command: &Command, mut io: Io, in_pipe: bool) -> io::Result<Stage> {
        let command = self.prepare(command);
        for (stream, path) in &command.redirects {
            if let Err(error) = io.redirect(*stream, path) {
                return fail(&io.stderr, format!("{path}: {error}"));
            }
        }

        let Some((program, args)) = command.argv.split_first() else {
            if !in_pipe {
                self.variables.extend(command.assignments);
            }
            return Ok(Stage::Done(0));
        };

        if let Some(builtin) = builtins::find(program) {
            return Ok(if in_pipe {
                Stage::Subshell(self.fork(|shell| builtins::run(builtin, shell, args, io))?)
            } else {
                Stage::Done(builtins::run(builtin, self, args, io))
            });
        }

        let child = process::Command::new(program)
            .args(args)
            .stdin(io.stdin)
            .stdout(io.stdout)
            .stderr(io.stderr.try_clone()?)
            .spawn();
        match child {
            Ok(child) => Ok(Stage::External(child)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fail(&io.stderr, format!("{program}: command not found"))
            }
            Err(error) => fail(&io.stderr, format!("{program}: {error}")),
        }
    }
}

impl Stage {
    fn wait(self) -> i32 {
        match self {
            Stage::External(mut child) => child
                .wait()
                .map_or(1, |status| i32::from(!status.success())),
            Stage::Subshell(child) => child.wait(),
            Stage::Done(status) => status,
        }
    }
}

fn fail(stderr: &OwnedFd, message: impl std::fmt::Display) -> io::Result<Stage> {
    writeln!(File::from(stderr.try_clone()?), "msh: {message}")?;
    Ok(Stage::Done(1))
}
