use std::io::Read;
use std::thread;

use super::{Shell, alias};
use crate::glob;
use crate::syntax::ast::{Command, Part, Script, Stream, Word};

pub struct Prepared {
    pub argv: Vec<String>,
    pub assignments: Vec<(String, String)>,
    pub redirects: Vec<(Stream, String)>,
}

impl Shell {
    pub(super) fn prepare(&self, command: &Command) -> Prepared {
        Prepared {
            argv: alias::resolve(&self.aliases, &command.words)
                .iter()
                .flat_map(|word| self.expand(word))
                .collect(),
            assignments: command
                .assignments
                .iter()
                .map(|assignment| {
                    (
                        assignment.name.clone(),
                        self.expand_single(&assignment.value),
                    )
                })
                .collect(),
            redirects: command
                .redirects
                .iter()
                .map(|redirect| (redirect.stream, self.expand_single(&redirect.target)))
                .collect(),
        }
    }

    fn expand(&self, word: &Word) -> Vec<String> {
        let mut fields = Fields::default();
        for (index, part) in word.iter().enumerate() {
            match part {
                Part::Literal(text) if index == 0 => fields.push(&self.expand_prefix(text), false),
                Part::Literal(text) => fields.push(text, false),
                Part::Quoted(text) => fields.push(text, true),
                Part::Variable { quoted: true, name } => fields.push(&self.variable(name), true),
                Part::Variable {
                    quoted: false,
                    name,
                } => fields.push_split(&self.variable(name)),
                Part::Substitution {
                    quoted: true,
                    script,
                } => fields.push(&self.capture(script), true),
                Part::Substitution {
                    quoted: false,
                    script,
                } => fields.push_split(&self.capture(script)),
            }
        }
        fields.finish().into_iter().flat_map(Field::glob).collect()
    }

    fn expand_single(&self, word: &Word) -> String {
        let mut value = String::new();
        for (index, part) in word.iter().enumerate() {
            match part {
                Part::Literal(text) if index == 0 => value += &self.expand_prefix(text),
                Part::Literal(text) | Part::Quoted(text) => value += text,
                Part::Variable { name, .. } => value += &self.variable(name),
                Part::Substitution { script, .. } => value += &self.capture(script),
            }
        }
        value
    }

    fn expand_prefix(&self, text: &str) -> String {
        let replace = |prefix: &str, value: String| match text.strip_prefix(prefix) {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => Some(value + rest),
            _ => None,
        };
        replace("~", self.variable("HOME"))
            .or_else(|| replace(".", self.variable("PWD")))
            .unwrap_or_else(|| text.to_string())
    }

    fn capture(&self, script: &Script) -> String {
        let run = || -> std::io::Result<String> {
            let (mut reader, writer) = std::io::pipe()?;
            let mut io = self.io.try_clone()?;
            io.stdout = writer.into();
            let mut subshell = self.subshell(io);
            let script = script.clone();
            let worker = thread::spawn(move || subshell.run(&script));

            let mut output = Vec::new();
            reader.read_to_end(&mut output)?;
            let _ = worker.join();
            Ok(String::from_utf8_lossy(&output)
                .trim_end_matches('\n')
                .to_string())
        };
        run().unwrap_or_default()
    }
}

#[derive(Default)]
struct Fields {
    done: Vec<Field>,
    current: Option<Field>,
}

#[derive(Default)]
struct Field {
    text: String,
    pattern: String,
}

impl Fields {
    fn push(&mut self, text: &str, quoted: bool) {
        let field = self.current.get_or_insert_default();
        field.text.push_str(text);
        for c in text.chars() {
            if quoted && matches!(c, '*' | '?' | '[' | '\\') {
                field.pattern.push('\\');
            }
            field.pattern.push(c);
        }
    }

    fn push_split(&mut self, text: &str) {
        for (index, piece) in text.split(char::is_whitespace).enumerate() {
            if index > 0 {
                self.done.extend(self.current.take());
            }
            if !piece.is_empty() {
                self.push(piece, false);
            }
        }
    }

    fn finish(mut self) -> Vec<Field> {
        self.done.extend(self.current.take());
        self.done
    }
}

impl Field {
    fn glob(self) -> Vec<String> {
        match glob::expand(&self.pattern) {
            Ok(matches) if matches != [self.pattern.as_str()] => matches,
            _ => vec![self.text],
        }
    }
}
