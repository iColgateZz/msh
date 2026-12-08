pub type Script = Vec<Statement>;

#[derive(Clone)]
pub enum Statement {
    Foreground(Chain),
    Background(Pipeline),
}

#[derive(Clone)]
pub struct Chain {
    pub first: Pipeline,
    pub rest: Vec<(Connector, Pipeline)>,
}

#[derive(Clone, Copy)]
pub enum Connector {
    And,
    Or,
}

pub type Pipeline = Vec<Command>;

#[derive(Clone, Default)]
pub struct Command {
    pub assignments: Vec<Assignment>,
    pub words: Vec<Word>,
    pub redirects: Vec<Redirect>,
}

#[derive(Clone)]
pub struct Assignment {
    pub name: String,
    pub value: Word,
}

#[derive(Clone)]
pub struct Redirect {
    pub stream: Stream,
    pub target: Word,
}

#[derive(Clone, Copy)]
pub enum Stream {
    Stdout,
    Stderr,
}

pub type Word = Vec<Part>;

#[derive(Clone)]
pub enum Part {
    Literal(String),
    Quoted(String),
    Variable { name: String, quoted: bool },
    Substitution { script: Script, quoted: bool },
}
