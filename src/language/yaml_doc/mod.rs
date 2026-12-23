//! Source-aware YAML subset used by Dify exports. Not a second `.yml` adapter.

mod block;
mod flow;
mod parse;
mod scan;
mod value;

pub(crate) use parse::parse;
pub(crate) use value::{Node, Scalar, span_for};

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn literal_and_folded_scalars_keep_yaml_values() {
        let docs = parse(
            "scalars.yml",
            "literal: |\n  alpha\n  beta\nfolded: >\n  alpha\n  beta\nurl: http://x#frag\n",
        )
        .unwrap();
        assert_eq!(
            docs[0].get("literal").and_then(|node| node.as_str()),
            Some("alpha\nbeta\n")
        );
        assert_eq!(
            docs[0].get("folded").and_then(|node| node.as_str()),
            Some("alpha beta\n")
        );
        assert_eq!(
            docs[0].get("url").and_then(|node| node.as_str()),
            Some("http://x#frag")
        );
        assert!(
            docs[0]
                .get("url")
                .is_some_and(|node| !node.strings().is_empty())
        );
    }

    #[test]
    fn block_scalar_headers_cover_chomp_and_indent() {
        let docs = parse(
            "chomp.yml",
            "keep: |+\n  a\n\nstrip: |-\n  a\n\nhinted: |2\n    a\n",
        )
        .unwrap();
        assert!(docs[0].get("keep").and_then(|node| node.as_str()).is_some());
        assert_eq!(
            docs[0].get("strip").and_then(|node| node.as_str()),
            Some("a")
        );
        assert!(parse("bad.yml", "x: |?\n  a\n").is_err());
    }

    #[test]
    fn invalid_unicode_escape_is_a_diagnostic() {
        let error = parse("bad.yml", "name: \"\\uD800\"\n").unwrap_err();
        assert_eq!(error.code, "yaml.limit");
        assert!(
            error.message.contains("invalid \\u") || error.message.contains("unsupported"),
            "{}",
            error.message
        );
    }

    #[test]
    fn quoted_scalars_with_colons_and_hashes_stay_scalars() {
        let raw = "a: \"note: with colon\"\nb: 'time 10:30'\nc: \"x # y\" # tail\n\
d: 'it''s: fine'\ne: \"esc \\\": q\"\nf: Answer in JSON: {{#s1.q#}}\n\
items:\n- \"k: v\": 1\n- 'plain: text'\n";
        let docs = parse("quoted.yml", raw).unwrap();
        let text = |key: &str| {
            docs[0]
                .get(key)
                .and_then(|node| node.as_str())
                .map(str::to_owned)
        };
        assert_eq!(text("a").as_deref(), Some("note: with colon"));
        assert_eq!(text("b").as_deref(), Some("time 10:30"));
        assert_eq!(text("c").as_deref(), Some("x # y"));
        assert_eq!(text("d").as_deref(), Some("it's: fine"));
        assert_eq!(text("e").as_deref(), Some("esc \": q"));
        assert_eq!(text("f").as_deref(), Some("Answer in JSON: {{#s1.q#}}"));
        let items = docs[0].get("items").and_then(|node| node.items()).unwrap();
        assert_eq!(
            items[0].get("k: v").and_then(|node| node.as_str()),
            Some("1")
        );
        assert_eq!(items[1].as_str(), Some("plain: text"));
    }

    #[test]
    fn flow_collections_of_scalars_parse() {
        let raw = "allowed-tools: [Read, Glob, \"Bash(ls *)\"]\nempty: []\n\
meta: {name: x, tags: [a, b], url: http://h:1/p}\nnone: {}\n";
        let docs = parse("SKILL.md", raw).unwrap();
        let tools = docs[0]
            .get("allowed-tools")
            .and_then(|node| node.items())
            .unwrap();
        let names = tools
            .iter()
            .filter_map(|node| node.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Read", "Glob", "Bash(ls *)"]);
        assert!(
            docs[0]
                .get("empty")
                .and_then(|node| node.items())
                .is_some_and(<[_]>::is_empty)
        );
        let meta = docs[0].get("meta").unwrap();
        assert_eq!(meta.get("name").and_then(|node| node.as_str()), Some("x"));
        assert_eq!(
            meta.get("url").and_then(|node| node.as_str()),
            Some("http://h:1/p")
        );
        assert_eq!(
            meta.get("tags")
                .and_then(|node| node.items())
                .map(<[_]>::len),
            Some(2)
        );
        assert!(
            docs[0]
                .get("none")
                .and_then(|node| node.entries())
                .is_some()
        );
    }

    #[test]
    fn parse_errors_name_the_file_and_line() {
        let error = parse("apps/bad.yml", "a: 1\nb: [x, y\n").unwrap_err();
        let span = error.span.expect("a parse error carries a span");
        assert_eq!(span.file, "apps/bad.yml");
        assert!(
            error.message.starts_with("apps/bad.yml:"),
            "{}",
            error.message
        );
        let trailing = parse("apps/bad.yml", "a: 1\nb: [x] y\n").unwrap_err();
        assert_eq!(trailing.span.map(|span| span.start.line), Some(2));
    }

    #[test]
    fn sequence_item_mapping_keeps_sibling_keys() {
        let raw = "items:\n- id: start\n  type: custom\n";
        let docs = parse("demo.yml", raw).unwrap();
        let item = docs[0]
            .get("items")
            .and_then(|items| items.items())
            .and_then(|items| items.first())
            .unwrap();
        assert_eq!(item.get("id").and_then(|node| node.as_str()), Some("start"));
        assert_eq!(
            item.get("type").and_then(|node| node.as_str()),
            Some("custom")
        );
    }

    /// A diagnostic covers one byte from where parsing stopped; a Cyrillic
    /// letter there is two bytes wide and used to abort the process.
    #[test]
    fn a_parse_failure_on_a_multi_byte_letter_is_reported() {
        let error = parse("broken.yml", "ключ: [\"a\" ы]\n").unwrap_err();
        assert!(
            error.message.starts_with("broken.yml:1:"),
            "{}",
            error.message
        );
    }
}
