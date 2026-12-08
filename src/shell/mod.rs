mod builtins;
mod io;
mod pipeline;
mod prepare;

use std::collections::{BTreeMap, HashMap};
use std::fs::File;

use crate::syntax::ast::{Chain, Connector, Script, Statement};
use crate::sys::process::{self, Fork};
use io::Io;

pub use builtins::names as builtin_names;

pub struct Shell {
    variables: HashMap<String, String>,
    aliases: BTreeMap<String, String>,
    last_status: i32,
    exit_requested: bool,
    jobs: Vec<process::Child>,
    io: Io,
}

impl Shell {
    pub fn new() -> std::io::Result<Self> {
        builtins::sync_pwd()?;
        Ok(Self {
            variables: HashMap::new(),
            aliases: BTreeMap::new(),
            last_status: 0,
            exit_requested: false,
            jobs: Vec::new(),
            io: Io::inherit()?,
        })
    }

    pub fn last_status(&self) -> i32 {
        self.last_status
    }

    pub fn set_last_status(&mut self, status: i32) {
        self.last_status = status;
    }

    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    pub fn run(&mut self, script: &Script) {
        for statement in script {
            if self.exit_requested {
                break;
            }
            match statement {
                Statement::Foreground(chain) => self.run_chain(chain),
                Statement::Background(chain) => self.run_in_background(chain),
            }
        }
        self.jobs.retain(|job| !job.is_finished());
    }

    fn run_in_background(&mut self, chain: &Chain) {
        let child = File::open("/dev/null").and_then(|null| {
            self.fork(|shell| {
                shell.io.stdin = null.into();
                shell.run_chain(chain);
                shell.last_status
            })
        });
        self.last_status = match child {
            Ok(child) => {
                self.jobs.push(child);
                0
            }
            Err(error) => {
                eprintln!("msh: {error}");
                1
            }
        };
    }

    fn run_chain(&mut self, chain: &Chain) {
        self.run_pipeline(&chain.first);
        for (connector, pipeline) in &chain.rest {
            let proceed = match connector {
                Connector::And => self.last_status == 0,
                Connector::Or => self.last_status != 0,
            };
            if proceed && !self.exit_requested {
                self.run_pipeline(pipeline);
            }
        }
    }

    fn fork(&mut self, run: impl FnOnce(&mut Shell) -> i32) -> std::io::Result<process::Child> {
        match process::fork()? {
            Fork::Parent(child) => Ok(child),
            Fork::Child => {
                self.jobs.clear();
                let status = run(self);
                process::exit(status)
            }
        }
    }

    fn variable(&self, name: &str) -> String {
        match name {
            "?" => self.last_status.to_string(),
            _ => self
                .variables
                .get(name)
                .cloned()
                .or_else(|| std::env::var(name).ok())
                .unwrap_or_default(),
        }
    }
}
