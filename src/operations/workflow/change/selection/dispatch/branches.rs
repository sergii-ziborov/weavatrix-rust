//! Literal-key branches with token bounds. Default and guarded patterns
//! cannot establish a key and are reported as unresolved.

use super::{Source, object};
use std::ops::Range;

pub(super) struct Branch {
    pub(super) range: Range<usize>,
    pub(super) slot: Option<usize>,
    pub(super) keys: Vec<String>,
    pub(super) field: Option<object::Field>,
}

pub(super) fn find(
    source: &Source,
    extent: Range<usize>,
    params: &[Option<String>],
) -> Vec<Branch> {
    let mut branches = Vec::new();
    for at in extent.clone() {
        let word = source.at(at);
        let Some((selector, open)) = header(source, at, extent.end) else {
            continue;
        };
        let Some(close) = source.close(open).filter(|end| *end < extent.end) else {
            continue;
        };
        let slot = |index| {
            let name = source.at(index);
            params
                .iter()
                .position(|param| param.as_deref() == Some(name))
                .filter(|_| source.if_stable(extent.start..at, at, name))
        };
        if word == "if" {
            if let Some(key) = compared_literal(source, &selector)
                && let Some(slot) = slot(selector.start)
            {
                branches.push(Branch {
                    range: open + 1..close,
                    slot: Some(slot),
                    keys: vec![key.to_owned()],
                    field: None,
                });
            }
            continue;
        }
        // This walk proves a key passed as an argument. A match on a
        // call's result (such as a configuration lookup) has no such slot.
        if selector.len() > 1
            && !params
                .iter()
                .any(|param| param.as_deref() == Some(source.at(selector.start)))
        {
            continue;
        }
        let field = object::selector(source, &selector);
        let slot = if selector.len() == 1 || field.is_some() {
            slot(selector.start)
        } else {
            None
        };
        let body = open + 1..close;
        let found = if word == "match" {
            match_arms(source, body, slot, field.as_ref())
        } else {
            switch_arms(source, body, slot)
        };
        if found.iter().any(|branch| !branch.keys.is_empty()) {
            branches.extend(found);
        }
    }
    branches
}

fn header(source: &Source, at: usize, end: usize) -> Option<(Range<usize>, usize)> {
    let word = source.at(at);
    if !matches!(word, "match" | "switch" | "if") {
        return None;
    }
    let begin = at + 1;
    if source.at(begin) == "(" && word != "match" {
        let close = source.close(begin)?;
        return (source.at(close + 1) == "{").then_some((begin + 1..close, close + 1));
    }
    let open = source
        .top_level(begin..end)
        .take_while(|index| !matches!(source.at(*index), ";" | "}"))
        .find(|index| source.at(*index) == "{")?;
    (open > begin).then_some((begin..open, open))
}

fn compared_literal<'a>(source: &'a Source, selector: &Range<usize>) -> Option<&'a str> {
    let subject = selector.start;
    let value = selector.end.checked_sub(1)?;
    if subject >= value || !source.identifier(subject) {
        return None;
    }
    let operators = (subject + 1..value)
        .map(|at| source.at(at))
        .collect::<String>();
    matches!(operators.as_str(), "==" | "===")
        .then(|| source.literal(value))
        .flatten()
}

fn match_arms(
    source: &Source,
    body: Range<usize>,
    slot: Option<usize>,
    field: Option<&object::Field>,
) -> Vec<Branch> {
    let mut at = body.start;
    let mut branches = Vec::new();
    while at < body.end {
        let Some((arrow, value)) = source
            .top_level(at..body.end)
            .find_map(|index| source.arrow(index).map(|value| (index, value)))
        else {
            break;
        };
        let end = if source.at(value) == "{" {
            source.close(value).map_or(body.end, |closing| closing + 1)
        } else {
            source
                .top_level(value..body.end)
                .find(|index| source.at(*index) == ",")
                .unwrap_or(body.end)
        };
        branches.push(Branch {
            range: value..end,
            slot,
            keys: pattern_keys(source, at..arrow),
            field: field.cloned(),
        });
        at = end + usize::from(source.at(end) == ",");
    }
    branches
}

fn pattern_keys(source: &Source, pattern: Range<usize>) -> Vec<String> {
    if pattern.is_empty() || pattern.len() & 1 == 0 {
        return Vec::new();
    }
    let mut keys = Vec::new();
    for (offset, at) in pattern.enumerate() {
        if offset % 2 == 0 {
            let Some(key) = source.literal(at) else {
                return Vec::new();
            };
            keys.push(key.to_owned());
        } else if source.at(at) != "|" {
            return Vec::new();
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

fn switch_arms(source: &Source, body: Range<usize>, slot: Option<usize>) -> Vec<Branch> {
    let mut labels = source
        .top_level(body.clone())
        .filter(|at| matches!(source.at(*at), "case" | "default"))
        .peekable();
    let mut branches = Vec::new();
    let mut stacked = Vec::new();
    while let Some(at) = labels.next() {
        let end = labels.peek().copied().unwrap_or(body.end);
        let Some(colon) = source
            .top_level(at + 1..end)
            .find(|index| source.at(*index) == ":")
        else {
            continue;
        };
        if source.at(at) == "case"
            && colon == at + 2
            && let Some(key) = source.literal(at + 1)
        {
            stacked.push(key.to_owned());
        }
        if colon + 1 < end {
            stacked.sort();
            stacked.dedup();
            branches.push(Branch {
                range: colon + 1..end,
                slot,
                keys: std::mem::take(&mut stacked),
                field: None,
            });
        }
    }
    branches
}
