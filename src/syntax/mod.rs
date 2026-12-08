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

pub enum Error {
    Incomplete,
    Invalid,
}

pub fn parse(input: &str) -> Result<ast::Script, Error> {
    match Grammar::parse(Rule::program, input) {
        Ok(mut pairs) => Ok(build::program(pairs.next().unwrap())),
        Err(error) => {
            let (InputLocation::Pos(position) | InputLocation::Span((position, _))) =
                error.location;
            if input[position..].trim().is_empty() {
                Err(Error::Incomplete)
            } else {
                Err(Error::Invalid)
            }
        }
    }
}

pub fn parse_words(input: &str) -> Option<Vec<ast::Word>> {
    let mut pairs = Grammar::parse(Rule::alias_value, input).ok()?;
    Some(build::words(pairs.next().unwrap()))
}
