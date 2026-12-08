mod alias;
mod builtins;
mod io;
mod pipeline;
mod prepare;

use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use std::thread::{self, JoinHandle};

use crate::syntax::ast::{Chain, Connector, Script, Statement};
use io::Io;

pub use builtins::names as builtin_names;

pub struct Shell {
    variables: HashMap<String, String>,
    aliases: BTreeMap<String, String>,
    pwd: PathBuf,
    last_status: i32,
    exit_requested: bool,
    is_subshell: bool,
    jobs: Vec<JoinHandle<()>>,
    io: Io,
}

impl Shell {
    pub fn new() -> std::io::Result<Self> {
        Ok(Self {
            variables: HashMap::new(),
            aliases: BTreeMap::new(),
            pwd: initial_pwd()?,
            last_status: 0,
            exit_requested: false,
            is_subshell: false,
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
        let io = self.io.try_clone().and_then(|mut io| {
            io.detach_stdin()?;
            Ok(io)
        });
        self.last_status = match io {
            Ok(io) => {
                let mut subshell = self.subshell(io);
                let chain = chain.clone();
                self.jobs
                    .push(thread::spawn(move || subshell.run_chain(&chain)));
                0
            }
            Err(error) => {
                eprintln!("msh: {error}");
                1
            }
        };
    }

    pub fn wait_for_jobs(&mut self) {
        for job in self.jobs.drain(..) {
            let _ = job.join();
        }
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

    fn subshell(&self, io: Io) -> Shell {
        Shell {
            variables: self.variables.clone(),
            aliases: self.aliases.clone(),
            pwd: self.pwd.clone(),
            last_status: self.last_status,
            exit_requested: false,
            is_subshell: true,
            jobs: Vec::new(),
            io,
        }
    }

    fn change_directory(&mut self, path: &str) -> std::io::Result<()> {
        let path = normalize(&self.pwd.join(path));
        std::fs::read_dir(&path)?;
        if !self.is_subshell {
            std::env::set_current_dir(&path)?;
        }
        self.pwd = path;
        Ok(())
    }

    fn variable(&self, name: &str) -> String {
        match name {
            "?" => self.last_status.to_string(),
            "PWD" => self.pwd.to_string_lossy().into_owned(),
            _ => self
                .variables
                .get(name)
                .cloned()
                .or_else(|| std::env::var(name).ok())
                .unwrap_or_default(),
        }
    }
}

fn initial_pwd() -> std::io::Result<PathBuf> {
    let current = std::env::current_dir()?;
    Ok(match std::env::var_os("PWD").map(PathBuf::from) {
        Some(pwd) if pwd.canonicalize().ok() == current.canonicalize().ok() => pwd,
        _ => current,
    })
}

fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other),
        }
    }
    normalized
}
