use std::collections::{BTreeMap, HashSet};

use crate::syntax::{self, ast::Part, ast::Word};

pub fn resolve(aliases: &BTreeMap<String, String>, words: &[Word]) -> Vec<Word> {
    let mut words = words.to_vec();
    let mut used = HashSet::new();
    while let Some([Part::Literal(name)]) = words.first().map(Vec::as_slice)
        && let Some(value) = aliases.get(name)
        && used.insert(name.clone())
        && let Some(replacement) = syntax::parse_words(value)
    {
        words.splice(0..1, replacement);
    }
    words
}
