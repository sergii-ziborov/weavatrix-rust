//! The route registration an `exposes` edge points at, read back from source.
//!
//! The span of an endpoint's `exposes` edge is where the route was written:
//! the call name (`get` in `app.get(...)`), a whole router expression
//! (`Router::new().route(...)`), a decorator, or the route string itself. The
//! registration is the argument list that holds the route string; the names
//! and function literals passed in it are the handler chain.

use crate::engine::RepositoryState;
use crate::operations::syntax::matching_delimiter;
use std::path::Path;
use weavatrix_graph::{SourcePosition, SourceSpan};
use weavatrix_parse::{Token, TokenKind};

/// How many tokens past the span start the route string may be written.
const LOOKAHEAD: usize = 96;
const VERBS: &[&str] = &["get", "post", "put", "patch", "delete", "head", "options"];
/// Tokens that make an argument a function literal rather than a name.
const LITERAL_MARKS: &[&str] = &["function", "lambda", "fn", "def", "|"];

pub(super) struct Registration {
    file: String,
    text: String,
    tokens: Vec<Token>,
    line_starts: Vec<usize>,
    /// The `(` that opens the registration's argument list, and its `)`.
    open: usize,
    close: usize,
}

/// Where one name inside the registration sits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Slot {
    /// A name passed as argument `argument`, written at token `token`.
    Named { argument: usize, token: usize },
    /// Written inside a function literal passed as argument `argument`.
    Inline { argument: usize, token: usize },
    /// Passed to a method-router call of another verb, such as
    /// `post(update_user)` when GET is traced.
    OtherVerb,
}

impl Registration {
    pub(super) fn read(state: &RepositoryState, span: &SourceSpan, path: &str) -> Option<Self> {
        let text = std::fs::read_to_string(state.root().join(&span.file)).ok()?;
        let extension = Path::new(&span.file).extension()?.to_str()?;
        let language = weavatrix_parse::Language::from_extension(extension)?;
        let tokens = weavatrix_parse::tokenize_lite(&text, language);
        let line_starts = line_starts(&text);
        let start = offset(&line_starts, span.start);
        let end = offset(&line_starts, span.end).max(start);
        let first = tokens.iter().position(|token| token.end > start)?;
        let last = tokens
            .iter()
            .rposition(|token| token.start < end)
            .unwrap_or(first)
            .max(first + LOOKAHEAD)
            .min(tokens.len());
        let literal = (first..last).find(|index| {
            tokens[*index].kind == TokenKind::String
                && route_matches(unquote(tokens[*index].text(&text)), path)
        });
        let open = match literal {
            Some(literal) => enclosing_open(&tokens, &text, literal)?,
            None => (first..last).find(|index| tokens[*index].text(&text) == "(")?,
        };
        let close = matching_delimiter(&tokens, &text, open, ("(", ")"))?;
        Some(Self {
            file: span.file.clone(),
            text,
            tokens,
            line_starts,
            open,
            close,
        })
    }

    /// Whether `position` lies between the registration's callee and its
    /// closing parenthesis. Languages that record a passed name at the call
    /// name (`r.GET("/x", h)` in Go) place it on the callee.
    pub(super) fn contains(&self, span: &SourceSpan) -> bool {
        if span.file != self.file {
            return false;
        }
        let at = offset(&self.line_starts, span.start);
        let from = self.tokens[self.open.saturating_sub(1)].start;
        (from..self.tokens[self.close].end).contains(&at)
    }

    /// Where `name`, recorded at `span`, sits inside the registration.
    pub(super) fn slot(&self, name: &str, span: &SourceSpan, method: &str) -> Option<Slot> {
        let at = offset(&self.line_starts, span.start);
        let inside = self.open + 1..self.close;
        let named = |index: &usize| {
            self.tokens[*index].kind == TokenKind::Identifier && self.text_at(*index) == name
        };
        let token = inside
            .clone()
            .filter(named)
            .find(|index| self.tokens[*index].start >= at)
            .or_else(|| inside.clone().rfind(named))
            .or_else(|| inside.clone().find(|index| self.tokens[*index].end > at))?;
        if self.other_verb(token, method) {
            return Some(Slot::OtherVerb);
        }
        let (argument, from, to) = self.argument(token);
        let literal = (from..to).any(|index| {
            let text = self.text_at(index);
            LITERAL_MARKS.contains(&text)
                || (text == "=" && index + 1 < to && self.text_at(index + 1) == ">")
        });
        Some(if literal {
            Slot::Inline { argument, token }
        } else {
            Slot::Named { argument, token }
        })
    }

    fn text_at(&self, index: usize) -> &str {
        self.tokens[index].text(&self.text)
    }

    /// The argument holding `token`: its ordinal and token range.
    fn argument(&self, token: usize) -> (usize, usize, usize) {
        let mut depth = 0_i32;
        let mut ordinal = 0_usize;
        let mut start = self.open + 1;
        for index in self.open + 1..self.close {
            match self.text_at(index) {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                "," if depth == 0 => {
                    if index > token {
                        return (ordinal, start, index);
                    }
                    ordinal += 1;
                    start = index + 1;
                }
                _ => {}
            }
        }
        (ordinal, start, self.close)
    }

    /// A name whose outermost enclosing call inside the registration is a
    /// method router of a verb other than the traced one.
    fn other_verb(&self, token: usize, method: &str) -> bool {
        if method == "ANY" {
            return false;
        }
        let mut openers = Vec::new();
        for index in self.open + 1..token {
            match self.text_at(index) {
                "(" | "[" | "{" => openers.push(index),
                ")" | "]" | "}" => {
                    openers.pop();
                }
                _ => {}
            }
        }
        let Some(outermost) = openers.first().copied() else {
            return false;
        };
        let callee = self.text_at(outermost.saturating_sub(1));
        self.text_at(outermost) == "("
            && VERBS.contains(&callee.to_ascii_lowercase().as_str())
            && !callee.eq_ignore_ascii_case(method)
    }
}

/// The function literal a route table writes after a route key or a verb:
/// `GET: async (req) => ...` or `'/health': function () { ... }`. Only the
/// calls written inside it stand for the handler.
pub(super) struct Literal {
    /// Names written as a call inside the literal. An edge keeps one span per
    /// caller and callee, so the calls are matched by name, not by position.
    called: Vec<String>,
}

impl Literal {
    /// `span` is the key or verb the route table registers; `None` when its
    /// value is not a function literal.
    pub(super) fn read(state: &RepositoryState, span: &SourceSpan) -> Option<Self> {
        let text = std::fs::read_to_string(state.root().join(&span.file)).ok()?;
        let extension = Path::new(&span.file).extension()?.to_str()?;
        let language = weavatrix_parse::Language::from_extension(extension)?;
        let tokens = weavatrix_parse::tokenize_lite(&text, language);
        let line_starts = line_starts(&text);
        let end = offset(&line_starts, span.end);
        let colon = tokens.iter().position(|token| token.start >= end)?;
        let word = |index: usize| tokens.get(index).map(|token| token.text(&text));
        if word(colon) != Some(":") {
            return None;
        }
        let first = colon + 1;
        let mut depth = 0_i32;
        let mut last = first;
        while let Some(token) = word(last) {
            match token {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => {
                    depth -= 1;
                    if depth < 0 {
                        break;
                    }
                }
                "," if depth == 0 => break,
                _ => {}
            }
            last += 1;
        }
        let head = first + usize::from(word(first) == Some("async"));
        let arrow = |at: usize| {
            word(at) == Some("=>") || (word(at) == Some("=") && word(at + 1) == Some(">"))
        };
        let literal = match word(head)? {
            "function" => true,
            "(" => matching_delimiter(&tokens, &text, head, ("(", ")"))
                .is_some_and(|close| arrow(close + 1)),
            name if tokens[head].kind == TokenKind::Identifier => {
                arrow(head + 1) && name != "async"
            }
            _ => false,
        };
        (literal && last > first).then(|| Self {
            called: (first..last)
                .filter(|index| {
                    tokens[*index].kind == TokenKind::Identifier && word(index + 1) == Some("(")
                })
                .map(|index| tokens[index].text(&text).to_owned())
                .collect(),
        })
    }

    pub(super) fn calls(&self, name: &str) -> bool {
        self.called.iter().any(|called| called == name)
    }
}

fn enclosing_open(tokens: &[Token], text: &str, index: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for cursor in (index.saturating_sub(LOOKAHEAD)..index).rev() {
        match tokens[cursor].text(text) {
            ")" => depth += 1,
            "(" if depth == 0 => return Some(cursor),
            "(" => depth -= 1,
            _ => {}
        }
    }
    None
}

/// Whether a route string written in source serves `path`: equal, the local
/// tail of a mounted path, or the root of a mounted router.
fn route_matches(local: &str, path: &str) -> bool {
    let local = local.trim().trim_end_matches('/');
    let path = path.trim_end_matches('/');
    if local.is_empty() {
        return true;
    }
    let local = local.strip_prefix('/').unwrap_or(local);
    path.strip_suffix(local)
        .is_some_and(|rest| rest.ends_with('/'))
}

fn unquote(text: &str) -> &str {
    let text = text.trim_start_matches(['r', 'b', 'f', 'u', '#']);
    text.trim_matches(['"', '\'', '`', '#'])
}

fn line_starts(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect()
}

fn offset(line_starts: &[usize], position: SourcePosition) -> usize {
    let line = usize::try_from(position.line.saturating_sub(1)).unwrap_or(usize::MAX);
    let column = usize::try_from(position.column.saturating_sub(1)).unwrap_or(0);
    line_starts
        .get(line)
        .or_else(|| line_starts.last())
        .map_or(0, |start| start + column)
}

#[cfg(test)]
mod tests {
    use super::route_matches;

    #[test]
    fn route_strings_match_their_own_mounted_paths() {
        assert!(route_matches("/api/items", "/api/items"));
        assert!(route_matches("/users/:id", "/admin/users/:id"));
        assert!(route_matches("/", "/reports"));
        assert!(route_matches("py/items", "/py/items"));
        assert!(!route_matches("/items", "/api/orders"));
        assert!(!route_matches("/ems", "/api/items"));
    }
}
