use std::fs::File;
use std::io::{self, Write};
use std::mem;
use std::os::fd::OwnedFd;
use std::process::{self, Child};

use super::{Io, Shell, builtins};
use crate::syntax::ast::{Command, Pipeline};

enum Stage {
    Process(Child),
    Done(i32),
}

impl Shell {
    pub(super) fn run_pipeline(&mut self, pipeline: &Pipeline, background: bool) {
        let stages = match self.start_pipeline(pipeline, background) {
            Ok(stages) => stages,
            Err(error) => {
                eprintln!("msh: {error}");
                self.last_status = 1;
                return;
            }
        };
        for stage in stages {
            self.last_status = match stage {
                Stage::Process(child) if background => {
                    self.jobs.push(child);
                    0
                }
                Stage::Process(mut child) => child
                    .wait()
                    .map_or(1, |status| i32::from(!status.success())),
                Stage::Done(status) => status,
            };
        }
    }

    pub(super) fn wait_for_jobs(&mut self) {
        for mut job in self.jobs.drain(..) {
            let _ = job.wait();
        }
    }

    fn start_pipeline(&mut self, pipeline: &Pipeline, background: bool) -> io::Result<Vec<Stage>> {
        let mut io = self.io.try_clone()?;
        if background {
            io.detach_stdin()?;
        }

        let (last, rest) = pipeline.split_last().unwrap();
        let mut stages = Vec::new();
        for command in rest {
            let (reader, writer) = io::pipe()?;
            let stage_io = Io {
                stdin: mem::replace(&mut io.stdin, reader.into()),
                stdout: writer.into(),
                stderr: io.stderr.try_clone()?,
            };
            stages.push(self.start(command, stage_io)?);
        }
        stages.push(self.start(last, io)?);
        Ok(stages)
    }

    fn start(&mut self, command: &Command, mut io: Io) -> io::Result<Stage> {
        let command = self.prepare(command);
        for (stream, path) in &command.redirects {
            if let Err(error) = io.redirect(*stream, path) {
                return fail(&io.stderr, format!("{path}: {error}"));
            }
        }

        let Some((program, args)) = command.argv.split_first() else {
            self.variables.extend(command.assignments);
            return Ok(Stage::Done(0));
        };

        if let Some(builtin) = builtins::find(program) {
            return Ok(Stage::Done(builtins::run(builtin, self, args, io)));
        }

        let child = process::Command::new(program)
            .args(args)
            .env("PWD", &self.pwd)
            .stdin(io.stdin)
            .stdout(io.stdout)
            .stderr(io.stderr.try_clone()?)
            .spawn();
        match child {
            Ok(child) => Ok(Stage::Process(child)),
            Err(error) => fail(&io.stderr, format!("{program}: {error}")),
        }
    }
}

fn fail(stderr: &OwnedFd, message: impl std::fmt::Display) -> io::Result<Stage> {
    writeln!(File::from(stderr.try_clone()?), "msh: {message}")?;
    Ok(Stage::Done(1))
}
