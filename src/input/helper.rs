use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fs;

use rustyline::completion::{Completer, FilenameCompleter, Pair, extract_word};
use rustyline::highlight::{CmdKind, Highlighter};
use rustyline::validate::{ValidationContext, ValidationResult, Validator};
use rustyline::{Context, Helper, Hinter};

use crate::syntax::{self, TokenKind};

#[derive(Helper, Hinter, Default)]
pub struct EditorHelper {
    files: FilenameCompleter,
}

impl Completer for EditorHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        ctx: &Context,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let (start, word) =
            extract_word(line, pos, None, |c| c.is_whitespace() || "|&;".contains(c));
        let before = line[..start].trim_end();
        if word.contains('/') || !(before.is_empty() || before.ends_with(['|', '&', ';'])) {
            return self.files.complete(line, pos, ctx);
        }
        let candidates = commands()
            .into_iter()
            .filter(|name| name.starts_with(word))
            .map(|name| Pair {
                display: name.clone(),
                replacement: name,
            })
            .collect();
        Ok((start, candidates))
    }
}

fn commands() -> BTreeSet<String> {
    let mut names: BTreeSet<String> = crate::shell::builtin_names().map(String::from).collect();
    let path = std::env::var_os("PATH").unwrap_or_default();
    for directory in std::env::split_paths(&path) {
        if let Ok(entries) = fs::read_dir(directory) {
            names.extend(entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()));
        }
    }
    names
}

impl Highlighter for EditorHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        let mut highlighted = String::new();
        let mut end = 0;
        for token in syntax::tokens(line) {
            let color = match token.kind {
                TokenKind::Command => "1;32",
                TokenKind::Quoted => "33",
                TokenKind::Variable => "36",
                TokenKind::Operator => "35",
            };
            highlighted += &line[end..token.span.start];
            highlighted += &format!("\x1b[{color}m{}\x1b[0m", &line[token.span.clone()]);
            end = token.span.end;
        }
        highlighted += &line[end..];
        Cow::Owned(highlighted)
    }

    fn highlight_char(&self, _line: &str, _pos: usize, _kind: CmdKind) -> bool {
        true
    }
}

impl Validator for EditorHelper {
    fn validate(&self, ctx: &mut ValidationContext) -> rustyline::Result<ValidationResult> {
        Ok(if syntax::is_incomplete(ctx.input()) {
            ValidationResult::Incomplete
        } else {
            ValidationResult::Valid(None)
        })
    }
}
