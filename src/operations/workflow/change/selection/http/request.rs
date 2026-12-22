//! Recover the method and path actually handed to a global fetch call.

use super::script::{Call, Script};
use std::collections::BTreeMap;
use std::ops::Range;

pub(super) const DYNAMIC: char = '\0';
const SERVER: char = '\u{1}';
pub(super) const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
pub(super) type Bindings = BTreeMap<String, Option<String>>;

pub(super) struct Request {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) server: Option<String>,
}

pub(super) struct Eval<'a> {
    pub(super) script: &'a Script,
    pub(super) scope: Range<usize>,
    pub(super) bindings: &'a Bindings,
}

impl Eval<'_> {
    pub(super) fn request(&self, call: &Call<'_>) -> Option<Request> {
        if self.bindings.contains_key("fetch")
            || self.script.binds("fetch")
            || !self.stable(call.at, "fetch")
        {
            return None;
        }
        let url = self.value(call.args.first()?.clone(), call.at)?;
        let method = match call.args.get(1) {
            Some(options) => self.method(options.clone(), call.at)?,
            None => "GET".to_owned(),
        };
        if !METHODS.contains(&method.as_str()) {
            return None;
        }
        let (path, server) = path(&url)?;
        Some(Request {
            method,
            path: path.to_owned(),
            server: server.map(str::to_owned),
        })
    }

    pub(super) fn value(&self, arg: Range<usize>, before: usize) -> Option<String> {
        let source = &self.script.source;
        let mut result = String::new();
        let mut start = arg.start;
        for plus in source
            .top_level(arg.clone())
            .filter(|at| source.at(*at) == "+")
            .chain([arg.end])
        {
            if start == plus {
                return None;
            }
            result.push_str(&self.operand(start..plus, before)?);
            start = plus + 1;
        }
        (!arg.is_empty()).then_some(result)
    }

    fn operand(&self, arg: Range<usize>, before: usize) -> Option<String> {
        let source = &self.script.source;
        if arg.len() == 1 {
            if let Some(text) = source.literal(arg.start) {
                return (!text.contains([DYNAMIC, SERVER])).then(|| text.to_owned());
            }
            let raw = source.at(arg.start);
            if let Some(template) = raw
                .strip_prefix('`')
                .and_then(|part| part.strip_suffix('`'))
            {
                return self.template(template, before);
            }
            if source.identifier(arg.start) {
                return self.name(raw, before);
            }
            if raw.bytes().all(|byte| byte.is_ascii_digit()) && !raw.is_empty() {
                return Some(raw.to_owned());
            }
        }
        if arg.len() >= 3
            && (arg.len() % 2 == 1)
            && arg.enumerate().all(|(slot, at)| {
                if slot % 2 == 0 {
                    source.identifier(at)
                } else {
                    source.at(at) == "."
                }
            })
        {
            return Some(DYNAMIC.to_string());
        }
        None
    }

    fn template(&self, mut text: &str, before: usize) -> Option<String> {
        if text.contains(['\\', DYNAMIC, SERVER, '\n', '\r']) {
            return None;
        }
        let mut out = String::new();
        while let Some((head, rest)) = text.split_once("${") {
            out.push_str(head);
            let (name, tail) = rest.split_once('}')?;
            if !name.split('.').all(identifier) {
                return None;
            }
            if name.contains('.') {
                out.push(DYNAMIC);
            } else {
                out.push_str(&self.name(name, before)?);
            }
            text = tail;
        }
        out.push_str(text);
        Some(out)
    }

    fn name(&self, name: &str, before: usize) -> Option<String> {
        if !self.stable(before, name) {
            return None;
        }
        if let Some(value) = self.bindings.get(name) {
            return Some(value.clone().unwrap_or_else(|| DYNAMIC.to_string()));
        }
        if let Some(at) = self.script.constants.get(name) {
            return self.script.source.literal(*at).map(str::to_owned);
        }
        if let Some(server) = self.script.local_server(name) {
            return Some(format!("{SERVER}{server}{SERVER}"));
        }
        Some(DYNAMIC.to_string())
    }

    fn stable(&self, before: usize, name: &str) -> bool {
        self.script
            .source
            .if_stable(self.scope.clone(), before, name)
    }

    pub(super) fn stable_call(&self, call: &Call<'_>) -> bool {
        if self.bindings.contains_key(call.name) || !self.stable(call.at, call.name) {
            return false;
        }
        call.member.is_none_or(|member| {
            let source = &self.script.source;
            !(self.scope.start..call.at).any(|at| {
                source.at(at) == call.name
                    && source.at(at + 1) == "."
                    && source.at(at + 2) == member
                    && matches!(source.at(at + 3), "=" | "+=" | "-=" | "++" | "--")
                    && !matches!(source.at(at + 4), "=" | ">")
            })
        })
    }

    fn method(&self, options: Range<usize>, before: usize) -> Option<String> {
        let source = &self.script.source;
        let object = if options.len() == 1 && source.identifier(options.start) {
            let alias = source.at(options.start);
            let mut declarations = (self.scope.start..before).filter(|&at| {
                source.at(at) == "const"
                    && source.at(at + 1) == alias
                    && source.at(at + 2) == "="
                    && source.at(at + 3) == "{"
            });
            let declared = declarations.next()?;
            let end = source.close(declared + 3)?;
            if declarations.next().is_some()
                || (end + 1..before).any(|at| {
                    source.at(at) == alias
                        && !(source.at(at + 1) == "."
                            && source.at(at + 2) == "body"
                            && source.at(at + 3) == "=")
                })
            {
                return None;
            }
            declared + 3
        } else if source.at(options.start) == "{" && source.close(options.start)? + 1 == options.end
        {
            options.start
        } else {
            return None;
        };
        method_field(self, object)
    }
}

fn method_field(eval: &Eval<'_>, object: usize) -> Option<String> {
    let source = &eval.script.source;
    let mut method = None;
    for part in source.arguments(object)? {
        let key = source
            .literal(part.start)
            .unwrap_or_else(|| source.at(part.start));
        if !identifier(key) || (part.len() != 1 && source.at(part.start + 1) != ":") {
            return None;
        }
        if key != "method" {
            continue;
        }
        if method.is_some() {
            return None;
        }
        method = Some(if part.len() == 1 {
            eval.name(key, object)?
        } else {
            eval.value(part.start + 2..part.end, object)?
        });
    }
    Some(method.unwrap_or_else(|| "GET".to_owned()))
}

fn identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$'))
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$'))
}

fn path(url: &str) -> Option<(&str, Option<&str>)> {
    let (path, server) = if let Some(url) = url.strip_prefix(SERVER) {
        let (server, path) = url.split_once(SERVER)?;
        (path, Some(server))
    } else {
        let url = url
            .strip_prefix("http://")
            .or_else(|| url.strip_prefix("https://"))?;
        let (authority, tail) = url.split_at(url.find('/')?);
        let (host, port) = authority.split_once(':').unwrap_or((authority, ""));
        if !matches!(host, "127.0.0.1" | "localhost")
            || !port.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        (tail, None)
    };
    let path = path.split(['?', '#']).next()?;
    if !path.starts_with('/')
        || path.contains("//")
        || path.contains(['%', '\\', SERVER])
        || path.split('/').any(|part| {
            matches!(part, "." | "..") || (part.contains(DYNAMIC) && part != DYNAMIC.to_string())
        })
    {
        return None;
    }
    Some((path, server))
}
