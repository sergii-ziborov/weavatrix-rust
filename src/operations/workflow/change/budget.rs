//! Fit the public impact reply without separating a dependent from its witness.

use crate::operations::{health::is_non_product, token_budget};
use blazingly_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn apply(report: &mut Value, args: &Value) -> Result<(), String> {
    let Some(budget) = token_budget::requested(args)? else {
        return Ok(());
    };
    let room = token_budget::room(budget);
    let sizes = Sizes::new(report);
    sizes.annotate(report);
    let mut dropped = 0;
    // The cheapest rows go first: Git and documentation context. When the
    // reply still overflows, the changed files and unresolved seeds step aside
    // so the dependents are fitted against the room they leave, and whatever
    // room remains afterwards is given back to those cheap rows.
    for path in ["/git/changes", "/documentation"] {
        dropped += token_budget::fit_array(report, room, path, None);
    }
    let mut cheap = Vec::new();
    if token_budget::estimate(report) > room {
        for path in ["/changed_files", "/unresolved_seeds"] {
            if let Some(rows) = report.pointer_mut(path).and_then(Value::as_array_mut) {
                cheap.push((path, std::mem::take(rows)));
            }
        }
        trim_dependents(report, room);
        // Edited symbols are cut only once the dependents are down to the
        // smallest allowed reply, and the last dependent goes after them.
        while token_budget::estimate(report) > room && count(report, "/changed_symbols") > 1 {
            pop(report, "/changed_symbols");
            dropped += 1;
        }
        if token_budget::estimate(report) > room {
            trim_dependents_to(report, 0);
        }
    }
    for (path, rows) in cheap {
        let total = rows.len();
        dropped += total - refill(report, room, path, &rows);
    }
    sizes.annotate(report);
    if token_budget::estimate(report) > room {
        return Err("token_budget is too small for the minimum change_impact reply".to_owned());
    }
    dropped += sizes.impacts - count(report, "/impacted_nodes");
    dropped += sizes.witnesses - count(report, "/impact_witnesses");
    token_budget::receipt(report, budget, dropped);
    Ok(())
}

/// Keeps the longest prefix of the ranked dependents that fits, found by
/// bisection so a large reply costs a logarithmic number of re-estimates.
/// Production dependents with a witness rank first, and the first one is
/// kept here: edited symbols are cut before it is given up.
fn trim_dependents(report: &mut Value, room: usize) {
    let witnesses = report["impact_witnesses"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let by_node = witnesses
        .iter()
        .filter_map(|row| Some((witness_node(row)?, row)))
        .collect::<BTreeMap<_, _>>();
    let mut nodes = report["impacted_nodes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let rank = |node: &Value| {
        let witness = node["id"].as_str().and_then(|id| by_node.get(id));
        let non_product = node["span"]["file"]
            .as_str()
            .or_else(|| {
                (node["kind"] == "file")
                    .then(|| node["label"].as_str())
                    .flatten()
            })
            .is_some_and(is_non_product);
        (
            non_product,
            witness.is_none(),
            witness
                .and_then(|row| row["distance"].as_u64())
                .unwrap_or(u64::MAX),
            witness.is_none_or(|row| row["relation"] != "calls"),
        )
    };
    nodes.sort_by_cached_key(rank);
    let keeps_product = nodes.first().is_some_and(|node| !rank(node).0);
    let floor = usize::from(keeps_product);
    let fit = |keep: usize, report: &mut Value| {
        let kept = nodes[..keep]
            .iter()
            .filter_map(|node| node["id"].as_str())
            .collect::<BTreeSet<_>>();
        report["impacted_nodes"] = json!(nodes[..keep].to_vec());
        report["impact_witnesses"] = json!(
            witnesses
                .iter()
                .filter(|row| witness_node(row).is_some_and(|id| kept.contains(id)))
                .cloned()
                .collect::<Vec<_>>()
        );
        token_budget::estimate(report) <= room
    };
    let (mut low, mut high) = (floor, nodes.len());
    // `low` is the smallest allowed reply; search the largest `keep` that fits.
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        if fit(middle, report) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    fit(low, report);
}

/// Puts back the longest prefix of `rows` that still fits the room, found by
/// bisection, and returns how many rows it restored.
fn refill(report: &mut Value, room: usize, pointer: &str, rows: &[Value]) -> usize {
    let set = |keep: usize, report: &mut Value| {
        if let Some(target) = report.pointer_mut(pointer) {
            *target = json!(rows[..keep].to_vec());
        }
        token_budget::estimate(report) <= room
    };
    let (mut low, mut high) = (0, rows.len());
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        if set(middle, report) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    set(low, report);
    low
}

fn pop(report: &mut Value, pointer: &str) {
    if let Some(rows) = report.pointer_mut(pointer).and_then(Value::as_array_mut) {
        rows.pop();
    }
}

fn trim_dependents_to(report: &mut Value, keep: usize) {
    if let Some(nodes) = report["impacted_nodes"].as_array_mut() {
        nodes.truncate(keep);
    }
    let nodes = report["impacted_nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|node| node["id"].as_str().map(str::to_owned))
        .collect::<BTreeSet<_>>();
    if let Some(rows) = report["impact_witnesses"].as_array_mut() {
        rows.retain(|row| witness_node(row).is_some_and(|id| nodes.contains(id)));
    }
}

fn witness_node(row: &Value) -> Option<&str> {
    row["node_id"]
        .as_str()
        .or_else(|| row["node"]["id"].as_str())
}

fn count(report: &Value, pointer: &str) -> usize {
    report
        .pointer(pointer)
        .and_then(Value::as_array)
        .map_or(0, Vec::len)
}

struct Sizes {
    impacts: usize,
    witnesses: usize,
    documentation: usize,
    unresolved: usize,
}

impl Sizes {
    fn new(report: &Value) -> Self {
        Self {
            impacts: count(report, "/impacted_nodes"),
            witnesses: count(report, "/impact_witnesses"),
            documentation: count(report, "/documentation"),
            unresolved: count(report, "/unresolved_seeds"),
        }
    }

    fn annotate(&self, report: &mut Value) {
        for (name, total) in [
            ("impacted_nodes", self.impacts),
            ("documentation", self.documentation),
            ("unresolved_seeds", self.unresolved),
        ] {
            report[format!("{name}_total").as_str()] = json!(total);
            report[format!("{name}_truncated").as_str()] =
                json!(count(report, &format!("/{name}")) < total);
        }
        report["impact_witnesses_budget_omitted"] =
            json!(self.witnesses - count(report, "/impact_witnesses"));
        for (pointer, field) in [
            ("", "changed_symbols"),
            ("", "changed_files"),
            ("/git", "changes"),
        ] {
            let path = format!("{pointer}/{field}");
            let total = report
                .pointer(&format!("{path}_total"))
                .and_then(Value::as_u64);
            if let Some(total) = total
                && let Some(parent) = report.pointer_mut(pointer)
            {
                let size = parent[field].as_array().map_or(0, Vec::len);
                parent[format!("{field}_truncated").as_str()] = json!((size as u64) < total);
            }
        }
    }
}
