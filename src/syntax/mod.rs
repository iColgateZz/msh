pub mod ast;
mod build;
mod tokens;

use pest::Parser;
use pest::error::InputLocation;
use pest_derive::Parser;

pub use tokens::{TokenKind, tokens};

#[derive(Parser)]
#[grammar = "syntax/grammar.pest"]
struct Grammar;

pub fn parse(input: &str) -> Option<ast::Script> {
    let mut pairs = Grammar::parse(Rule::program, input).ok()?;
    Some(build::program(pairs.next().unwrap()))
}

pub fn is_incomplete(input: &str) -> bool {
    let continued = input.strip_suffix('\n').unwrap_or(input).ends_with('\\');
    continued
        || Grammar::parse(Rule::program, input).is_err_and(|error| {
            let (InputLocation::Pos(position) | InputLocation::Span((position, _))) =
                error.location;
            position == input.len()
        })
}

pub fn parse_words(input: &str) -> Option<Vec<ast::Word>> {
    let mut pairs = Grammar::parse(Rule::alias_value, input).ok()?;
    Some(build::words(pairs.next().unwrap()))
}
