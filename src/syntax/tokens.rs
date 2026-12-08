use std::ops::Range;

use pest::Parser;
use pest::iterators::Pair;

use super::{Grammar, Rule};

#[derive(Debug, Clone, Copy)]
pub enum TokenKind {
    Command,
    Quoted,
    Variable,
    Operator,
}

pub struct Token {
    pub span: Range<usize>,
    pub kind: TokenKind,
}
pub fn tokens(line: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    if let Ok(pairs) = Grammar::parse(Rule::program, line) {
        pairs.for_each(|pair| collect(pair, &mut tokens));
    }
    tokens
}

fn collect(pair: Pair<Rule>, tokens: &mut Vec<Token>) {
    let kind = match pair.as_rule() {
        Rule::single_quoted | Rule::double_quoted => Some(TokenKind::Quoted),
        Rule::variable => Some(TokenKind::Variable),
        Rule::separator
        | Rule::background
        | Rule::pipe
        | Rule::and
        | Rule::or
        | Rule::redirect_op => Some(TokenKind::Operator),
        _ => None,
    };
    if let Some(kind) = kind {
        let span = pair.as_span();
        tokens.push(Token {
            span: span.start()..span.end(),
            kind,
        });
        return;
    }

    let is_command = pair.as_rule() == Rule::command;
    let mut first_word = true;
    for child in pair.into_inner() {
        if is_command && first_word && child.as_rule() == Rule::word {
            first_word = false;
            let span = child.as_span();
            tokens.push(Token {
                span: span.start()..span.end(),
                kind: TokenKind::Command,
            });
        } else {
            collect(child, tokens);
        }
    }
}
