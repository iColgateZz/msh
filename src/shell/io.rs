use std::fs::File;
use std::io;
use std::os::fd::{AsFd, OwnedFd};

use crate::syntax::ast::Stream;

pub struct Io {
    pub stdin: OwnedFd,
    pub stdout: OwnedFd,
    pub stderr: OwnedFd,
}

impl Io {
    pub fn inherit() -> io::Result<Self> {
        Ok(Self {
            stdin: io::stdin().as_fd().try_clone_to_owned()?,
            stdout: io::stdout().as_fd().try_clone_to_owned()?,
            stderr: io::stderr().as_fd().try_clone_to_owned()?,
        })
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        Ok(Self {
            stdin: self.stdin.try_clone()?,
            stdout: self.stdout.try_clone()?,
            stderr: self.stderr.try_clone()?,
        })
    }

    pub fn redirect(&mut self, stream: Stream, path: &str) -> io::Result<()> {
        let file = File::create(path)?.into();
        match stream {
            Stream::Stdout => self.stdout = file,
            Stream::Stderr => self.stderr = file,
        }
        Ok(())
    }

    pub fn detach_stdin(&mut self) -> io::Result<()> {
        self.stdin = File::open("/dev/null")?.into();
        Ok(())
    }
}
