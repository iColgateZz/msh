use std::collections::HashSet;
use std::io::Read;

use super::Shell;
use crate::syntax::{self, ast::Command, ast::Part, ast::Script, ast::Stream, ast::Word};
use crate::sys::glob;

pub struct Prepared {
    pub argv: Vec<String>,
    pub assignments: Vec<(String, String)>,
    pub redirects: Vec<(Stream, String)>,
}

impl Shell {
    pub(super) fn prepare(&mut self, command: &Command) -> Prepared {
        Prepared {
            argv: self
                .resolve_aliases(&command.words)
                .iter()
                .flat_map(|word| self.expand_fields(word))
                .collect(),
            assignments: command
                .assignments
                .iter()
                .map(|assignment| {
                    (
                        assignment.name.clone(),
                        self.expand_string(&assignment.value),
                    )
                })
                .collect(),
            redirects: command
                .redirects
                .iter()
                .map(|redirect| (redirect.stream, self.expand_string(&redirect.target)))
                .collect(),
        }
    }

    fn resolve_aliases(&self, words: &[Word]) -> Vec<Word> {
        let mut words = words.to_vec();
        let mut used = HashSet::new();
        while let Some([Part::Literal(name)]) = words.first().map(Vec::as_slice)
            && let Some(value) = self.aliases.get(name)
            && used.insert(name.clone())
            && let Some(replacement) = syntax::parse_words(value)
        {
            words.splice(0..1, replacement);
        }
        words
    }

    fn expand_fields(&mut self, word: &Word) -> Vec<String> {
        let mut fields = Fields::default();
        for (index, part) in word.iter().enumerate() {
            match part {
                Part::Literal(text) if index == 0 => fields.push(&self.expand_prefix(text), false),
                Part::Literal(text) => fields.push(text, false),
                Part::Quoted(text) => fields.push(text, true),
                Part::Variable { name, quoted } => {
                    fields.push_expansion(&self.variable(name), *quoted)
                }
                Part::Substitution { script, quoted } => {
                    fields.push_expansion(&self.capture_output(script), *quoted)
                }
            }
        }
        fields.finish().into_iter().flat_map(Field::glob).collect()
    }

    fn expand_string(&mut self, word: &Word) -> String {
        let mut value = String::new();
        for (index, part) in word.iter().enumerate() {
            match part {
                Part::Literal(text) if index == 0 => value += &self.expand_prefix(text),
                Part::Literal(text) | Part::Quoted(text) => value += text,
                Part::Variable { name, .. } => value += &self.variable(name),
                Part::Substitution { script, .. } => value += &self.capture_output(script),
            }
        }
        value
    }

    fn expand_prefix(&self, text: &str) -> String {
        for (prefix, name) in [("~", "HOME"), (".", "PWD")] {
            if let Some(rest) = text.strip_prefix(prefix)
                && (rest.is_empty() || rest.starts_with('/'))
            {
                return self.variable(name) + rest;
            }
        }
        text.to_string()
    }

    fn capture_output(&mut self, script: &Script) -> String {
        let mut run = || -> std::io::Result<String> {
            let (mut reader, writer) = std::io::pipe()?;
            let child = self.fork(|shell| {
                shell.io.stdout = writer.into();
                shell.run(script);
                shell.last_status
            })?;

            let mut output = Vec::new();
            reader.read_to_end(&mut output)?;
            child.wait();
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

    fn push_expansion(&mut self, text: &str, quoted: bool) {
        if quoted {
            self.push(text, true);
        } else {
            self.push_split(text);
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
        let matches = glob::expand(&self.pattern);
        if matches.is_empty() {
            vec![self.text]
        } else {
            matches
        }
    }
}
