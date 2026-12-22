//! Call sites: the receiver a call was written on, and the names passed to
//! it, each at its own position.
//!
//! The parser lists `register(handler)`'s `handler` as a name argument of the
//! call and nothing more, so a reference built from it would sit at the
//! callee's position - two targets under one cursor. It also lists a name
//! that is itself called, `outer(inner(x))`, which is a call with its own
//! reference rather than a function handed over. Each argument is located by
//! reading the call's argument list exactly as the parser did.

use super::reconcile::Lines;
use weavatrix_parse::{
    Facts, Language, Mode, Reference, ReferenceKind, Token, TokenKind, Tokenizer,
};

/// The parser reads at most this many tokens of one call.
const CALL_TOKENS: usize = 256;

enum Argument {
    At(usize, usize),
    Called,
}

/// Writes a receiver that is itself a member - `helper` in
/// `this.helper.run()` - as the chain before the call, `this.helper`, so that
/// only a receiver written as the root of its expression can name a local
/// binding such as an import. A chain whose root is an expression keeps a
/// leading dot: `.helper` for `load().helper.run()`.
pub(super) fn qualify_receivers(facts: &mut Facts, text: &str) {
    for reference in &mut facts.references {
        let Some(receiver) = reference.receiver.as_deref() else {
            continue;
        };
        if let Some(chain) = receiver_chain(text, reference.span.start, receiver) {
            reference.receiver = Some(chain);
        }
    }
}

/// The member chain that ends in `receiver` before the name at `name`, when
/// `receiver` is not the chain's root.
fn receiver_chain(text: &str, name: usize, receiver: &str) -> Option<String> {
    let member = |before: &str| {
        let before = before.trim_end();
        let dot = before.strip_suffix('.')?;
        (!dot.ends_with('.')).then(|| dot.strip_suffix('?').unwrap_or(dot).trim_end().len())
    };
    let before = text.get(..name)?;
    let rest = before.get(..member(before)?)?.strip_suffix(receiver)?;
    if rest.chars().next_back().is_some_and(identifier_part) {
        return None;
    }
    let mut chain = vec![receiver];
    let mut cursor = rest;
    while let Some(end) = member(cursor) {
        let head = &cursor[..end];
        let start = head.trim_end_matches(identifier_part).len();
        chain.push(&head[start..]);
        if start == end {
            break;
        }
        cursor = &head[..start];
    }
    if chain.len() == 1 {
        return None;
    }
    chain.reverse();
    Some(chain.join("."))
}

fn identifier_part(character: char) -> bool {
    character.is_alphanumeric() || character == '_' || character == '$'
}

/// Turns every call's name arguments into references of their own, placed
/// right after the call, and drops the ones that are calls themselves.
pub(super) fn split(facts: &mut Facts, text: &str, language: Language, lines: &Lines<'_>) {
    let references = std::mem::take(&mut facts.references);
    let mut split = Vec::with_capacity(references.len());
    for reference in references {
        let passed = passed_names(&reference, text, language, lines);
        split.push(reference);
        split.extend(passed);
    }
    facts.references = split;
}

fn passed_names(
    call: &Reference,
    text: &str,
    language: Language,
    lines: &Lines<'_>,
) -> Vec<Reference> {
    if call.name_arguments.is_empty() {
        return Vec::new();
    }
    let located =
        locate(call, text, language).filter(|located| located.len() == call.name_arguments.len());
    call.name_arguments
        .iter()
        .enumerate()
        .filter_map(|(slot, name)| {
            let span = match located.as_ref().map(|located| &located[slot]) {
                Some(Argument::Called) => return None,
                Some(Argument::At(start, end)) => lines.span(*start, *end),
                None => call.span,
            };
            Some(Reference {
                name: name.clone(),
                kind: ReferenceKind::Uses,
                receiver: None,
                span,
                owner: call.owner.clone(),
                string_arguments: Vec::new(),
                name_arguments: Vec::new(),
            })
        })
        .collect()
}

/// Tokens read on demand from one call site onwards.
struct Lazy<'source> {
    tokens: Vec<Token>,
    source: Tokenizer<'source>,
    tail: &'source str,
}

impl Lazy<'_> {
    fn get(&mut self, index: usize) -> Option<&Token> {
        while self.tokens.len() <= index {
            self.tokens.push(self.source.next()?);
        }
        self.tokens.get(index)
    }

    fn punct(&mut self, index: usize, mark: &str) -> bool {
        let tail = self.tail;
        self.get(index)
            .is_some_and(|token| token.kind == TokenKind::Punctuation && token.text(tail) == mark)
    }

    fn text(&mut self, index: usize) -> &str {
        let tail = self.tail;
        self.get(index).map_or("", |token| token.text(tail))
    }

    /// Length of a balanced type-argument list before a call's `(`.
    fn type_arguments(&mut self, index: usize) -> usize {
        if !self.punct(index, "<") {
            return 0;
        }
        let mut cursor = index + 1;
        let mut depth = 1_i32;
        while cursor < index + 64 && depth > 0 && self.get(cursor).is_some() {
            if self.punct(cursor, "<") {
                depth += 1;
            } else if self.punct(cursor, ">") {
                depth -= 1;
            } else if depth == 1 && matches!(self.text(cursor), ";" | "{" | "}") {
                return 0;
            }
            cursor += 1;
        }
        if depth == 0 && self.punct(cursor, "(") {
            cursor - index
        } else {
            0
        }
    }

    fn called(&mut self, index: usize) -> bool {
        let open = index + 1 + self.type_arguments(index + 1);
        self.punct(open, "(")
    }
}

/// Every name argument of `call`, in the order the parser listed them.
fn locate(call: &Reference, text: &str, language: Language) -> Option<Vec<Argument>> {
    let base = call.span.start;
    let tail = text.get(base..)?;
    let mut tokens = Lazy {
        tokens: Vec::new(),
        source: Tokenizer::new(tail, language).mode(Mode::Lite),
        tail,
    };
    if tokens.text(0) != call.name {
        return None;
    }
    let open = 1 + tokens.type_arguments(1);
    if !tokens.punct(open, "(") {
        return None;
    }
    let mut located = Vec::new();
    let mut scan = open + 1;
    let mut depth = 1_i32;
    let mut nested = 0_i32;
    while scan < CALL_TOKENS && depth > 0 {
        let Some(token) = tokens.get(scan).cloned() else {
            break;
        };
        match (token.kind, token.text(tail)) {
            (TokenKind::Punctuation, "(") => depth += 1,
            (TokenKind::Punctuation, ")") => depth -= 1,
            (TokenKind::Punctuation, "{" | "[") => nested += 1,
            (TokenKind::Punctuation, "}" | "]") => nested -= 1,
            (TokenKind::Identifier, _)
                if depth == 1 && nested == 0 && !tokens.punct(scan - 1, ".") =>
            {
                located.push(if tokens.called(scan) {
                    Argument::Called
                } else {
                    Argument::At(base + token.start, base + token.end)
                });
            }
            _ => {}
        }
        scan += 1;
    }
    Some(located)
}
