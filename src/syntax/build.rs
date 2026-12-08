use pest::iterators::Pair;

use super::Rule;
use super::ast::*;

pub fn program(pair: Pair<Rule>) -> Script {
    script(pair.into_inner().next().unwrap())
}

pub fn words(pair: Pair<Rule>) -> Vec<Word> {
    pair.into_inner()
        .filter(|pair| pair.as_rule() == Rule::word)
        .map(word)
        .collect()
}

fn script(pair: Pair<Rule>) -> Script {
    pair.into_inner()
        .filter(|pair| pair.as_rule() == Rule::statement)
        .map(statement)
        .collect()
}

fn statement(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let chain = chain(inner.next().unwrap());
    match inner.next() {
        Some(_) => Statement::Background(chain),
        None => Statement::Foreground(chain),
    }
}

fn chain(pair: Pair<Rule>) -> Chain {
    let mut inner = pair.into_inner();
    let first = pipeline(inner.next().unwrap());
    let mut rest = Vec::new();
    while let (Some(connector), Some(next)) = (inner.next(), inner.next()) {
        let connector = match connector.as_rule() {
            Rule::and => Connector::And,
            _ => Connector::Or,
        };
        rest.push((connector, pipeline(next)));
    }
    Chain { first, rest }
}

fn pipeline(pair: Pair<Rule>) -> Pipeline {
    pair.into_inner()
        .filter(|pair| pair.as_rule() == Rule::command)
        .map(command)
        .collect()
}

fn command(pair: Pair<Rule>) -> Command {
    let mut command = Command::default();
    for item in pair.into_inner() {
        match item.as_rule() {
            Rule::assignment => command.assignments.push(assignment(item)),
            Rule::redirect => command.redirects.push(redirect(item)),
            _ => command.words.push(word(item)),
        }
    }
    command
}

fn assignment(pair: Pair<Rule>) -> Assignment {
    let mut inner = pair.into_inner();
    let name = inner.next().unwrap().as_str().to_string();
    let value = inner.next().map(word).unwrap_or_default();
    Assignment { name, value }
}

fn redirect(pair: Pair<Rule>) -> Redirect {
    let mut inner = pair.into_inner();
    let stream = match inner.next().unwrap().as_str() {
        "2>" => Stream::Stderr,
        _ => Stream::Stdout,
    };
    Redirect {
        stream,
        target: word(inner.next().unwrap()),
    }
}

fn word(pair: Pair<Rule>) -> Word {
    let mut parts = Vec::new();
    for part in pair.into_inner() {
        match part.as_rule() {
            Rule::literal => parts.push(Part::Literal(part.as_str().to_string())),
            Rule::escaped => parts.push(Part::Quoted(part.as_str()[1..].to_string())),
            Rule::single_quoted => {
                parts.push(Part::Quoted(part.as_str().trim_matches('\'').to_string()))
            }
            Rule::double_quoted => parts.extend(double_quoted(part)),
            _ => parts.push(expansion(part, false)),
        }
    }
    parts
}

fn double_quoted(pair: Pair<Rule>) -> Vec<Part> {
    let mut parts = vec![Part::Quoted(String::new())];
    for part in pair.into_inner() {
        match part.as_rule() {
            Rule::double_text => parts.push(Part::Quoted(unescape(part.as_str()))),
            _ => parts.push(expansion(part, true)),
        }
    }
    parts
}

fn expansion(pair: Pair<Rule>, quoted: bool) -> Part {
    match pair.as_rule() {
        Rule::substitution => Part::Substitution {
            script: script(pair.into_inner().next().unwrap()),
            quoted,
        },
        _ => Part::Variable {
            name: inner_text(pair),
            quoted,
        },
    }
}

fn inner_text(pair: Pair<Rule>) -> String {
    pair.into_inner().next().unwrap().as_str().to_string()
}

fn unescape(text: &str) -> String {
    let mut result = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&next @ ('"' | '\\' | '$')) if c == '\\' => {
                result.push(next);
                chars.next();
            }
            _ => result.push(c),
        }
    }
    result
}
