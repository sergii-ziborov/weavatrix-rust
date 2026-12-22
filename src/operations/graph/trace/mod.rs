//! Exact endpoint lookup and bounded execution-path tracing.

mod budget;
mod execution;
mod handler;
mod lookup;
mod origin;
mod registration;
mod shadow;

use crate::engine::RepositoryState;
use crate::operations::{arg_u64, optional_str};
use blazingly_json::{Value, json};
use execution::{execution_path, source_excerpts};
use lookup::{
    ambiguous, ambiguous_handlers, distinct_handler_files, endpoint_matches_handler,
    exposing_handlers, matching_endpoints, normalize_hint, normalize_method, normalize_path,
    not_found, path_match,
};
use shadow::drop_shadowed_any;
use weavatrix_graph::NodeIndex;

pub fn endpoint(state: &RepositoryState, args: &Value) -> Result<Value, String> {
    let limit = crate::operations::token_budget::requested(args)?;
    let mut response = trace(state, args)?;
    if let Some(limit) = limit {
        budget::apply(&mut response, limit)?;
    }
    Ok(response)
}

fn trace(state: &RepositoryState, args: &Value) -> Result<Value, String> {
    let path = normalize_path(crate::operations::arg_str(args, "path")?);
    let method = optional_str(args, "method")?.map(normalize_method);
    let match_mode = path_match(args)?;
    let raw_hint = optional_str(args, "handler_file")?.map(str::trim);
    let handler_hint = raw_hint.map(normalize_hint);
    let query = json!({
        "path": path,
        "method": method,
        "match": match_mode.as_str(),
        "handler_file": raw_hint
    });

    let mut candidates = matching_endpoints(state, args, &path, method.as_deref(), match_mode);
    if let Some(hint) = handler_hint.as_deref() {
        candidates.retain(|index| endpoint_matches_handler(state, *index, hint));
    }
    if method.is_some() {
        drop_shadowed_any(state, &mut candidates);
    }
    let (candidates, test_sourced, test_skipped) = prefer_production(state, candidates);
    if candidates.is_empty() {
        return Ok(not_found(state, &query));
    }
    if candidates.len() > 1 {
        let mut answer = ambiguous(state, &query, &candidates);
        annotate(&mut answer, test_sourced, test_skipped);
        return Ok(answer);
    }

    let endpoint_index = candidates[0];
    let sources = origin::production_sources(
        state,
        args,
        endpoint_index,
        exposing_handlers(state, endpoint_index, handler_hint.as_deref()),
    );
    if sources.is_empty() && handler_hint.is_some() {
        return Ok(not_found(state, &query));
    }
    let handler_files = distinct_handler_files(state, &sources);
    if handler_files.len() > 1 {
        if let Some(hint) = raw_hint {
            let files = handler_files.into_iter().collect::<Vec<_>>();
            return Err(format!(
                "handler_file `{hint}` matches {} files that expose this endpoint: {}; pass a longer path suffix",
                files.len(),
                files.join(", ")
            ));
        }
        let mut answer = ambiguous_handlers(&query, &handler_files);
        annotate(&mut answer, test_sourced, test_skipped);
        return Ok(answer);
    }

    let depth = usize::try_from(arg_u64(args, "max_depth").unwrap_or(4)).unwrap_or(4);
    let resolution = handler::resolve(state, endpoint_index, &sources);
    let full = optional_str(args, "response_detail")? == Some("full");
    let compact_route = !full && resolution.is_route_table();
    let default_nodes = if compact_route { 12 } else { 30 };
    let max_nodes =
        usize::try_from(arg_u64(args, "max_nodes").unwrap_or(default_nodes)).unwrap_or(30);
    let mut walk = execution_path(
        state,
        endpoint_index,
        &resolution,
        &sources,
        (depth, max_nodes.max(1)),
    );
    if args.get("token_budget").is_some() {
        walk.prioritize_chain(state, &resolution);
    }
    report(
        state,
        args,
        &query,
        &Traced {
            endpoint: endpoint_index,
            resolution,
            walk,
            test_sourced,
            test_skipped,
        },
    )
}

struct Traced {
    endpoint: NodeIndex,
    resolution: handler::Resolution,
    walk: execution::Walk,
    test_sourced: bool,
    test_skipped: usize,
}

fn report(
    state: &RepositoryState,
    args: &Value,
    query: &Value,
    traced: &Traced,
) -> Result<Value, String> {
    let Traced {
        resolution,
        walk,
        test_sourced,
        test_skipped,
        ..
    } = traced;
    let (test_sourced, test_skipped) = (*test_sourced, *test_skipped);
    let truncated = walk.omitted() > 0;
    let endpoint = state
        .graph()
        .node_at(traced.endpoint)
        .ok_or_else(|| "endpoint node missing".to_owned())?;
    let nodes = walk
        .ordered
        .iter()
        .filter_map(|index| state.graph().node_at(*index))
        .collect::<Vec<_>>();
    let edges = walk
        .edges
        .iter()
        .filter_map(|index| state.graph().edge_at(*index))
        .collect::<Vec<_>>();
    let full = optional_str(args, "response_detail")?.unwrap_or("compact") == "full";
    let excerpts = source_excerpts(state, args, &nodes, !full && resolution.is_route_table());
    let (shown_nodes, shown_edges) = rows(&nodes, &edges, full);
    let complete = !truncated && resolution.is_resolved() && !resolution.missing_route_binding;
    let mut report = json!({
        "state": if complete { "COMPLETE" } else { "INCOMPLETE" },
        "query": query,
        "endpoint": if full { json!(endpoint) } else { super::compact_node(endpoint) },
        "handler": resolution.describe(state),
        "nodes": shown_nodes,
        "edges": shown_edges,
        "source_excerpts": excerpts,
        "truncated": truncated,
        "omitted_count": walk.omitted(),
        "has_more": truncated,
        "completeness": {
            "complete": complete,
            "reason": if truncated {
                "bounded execution-path cap reached"
            } else if resolution.missing_route_binding {
                "a route table method value could not be bound to a handler"
            } else if !resolution.is_resolved() {
                "the route registration names no handler the graph resolves; only where it is registered is shown"
            } else {
                "bounded outgoing call graph of the handler exhausted"
            }
        },
        "precision": "bounded_static_execution_path",
        "dynamic_dispatch": {
            "evaluated": true,
            "scope": "repository_static_and_declared_runtime_evidence",
            "matches": 0,
            "runtime_evidence_present": false,
            "static_evidence_preserved": true
        }
    });
    annotate(&mut report, test_sourced, test_skipped);
    Ok(report)
}

/// Says whether the answer rests on test code: `test_sourced` always, a note
/// when only test-sourced endpoints matched, and how many test-sourced
/// endpoints production ones displaced.
fn annotate(answer: &mut Value, test_sourced: bool, test_skipped: usize) {
    let Some(object) = answer.as_object_mut() else {
        return;
    };
    object.insert("test_sourced".to_owned(), json!(test_sourced));
    if test_sourced {
        object.insert(
            "note".to_owned(),
            json!("only test-sourced endpoints match: this route is written by test code, not served by production code"),
        );
    } else if test_skipped > 0 {
        object.insert("test_sourced_skipped".to_owned(), json!(test_skipped));
    }
}

/// Production endpoints win over test-sourced ones; a test-sourced endpoint
/// is traced only when nothing else matches, and is flagged.
fn prefer_production(
    state: &RepositoryState,
    candidates: Vec<NodeIndex>,
) -> (Vec<NodeIndex>, bool, usize) {
    let (tests, production): (Vec<_>, Vec<_>) = candidates
        .into_iter()
        .partition(|index| origin::is_test_sourced(state, *index));
    if production.is_empty() {
        let any = !tests.is_empty();
        (tests, any, 0)
    } else {
        let skipped = tests.len();
        (production, false, skipped)
    }
}

/// Compact rows match `get_neighbors`; attributes and provenance come with
/// `response_detail: "full"`.
fn rows(
    nodes: &[&weavatrix_graph::Node],
    edges: &[&weavatrix_graph::Edge],
    full: bool,
) -> (Vec<Value>, Vec<Value>) {
    let nodes = nodes
        .iter()
        .map(|node| {
            if full {
                json!(node)
            } else {
                super::compact_node(node)
            }
        })
        .collect();
    let edges = edges
        .iter()
        .map(|edge| {
            if full {
                json!(edge)
            } else {
                super::compact_edge(edge)
            }
        })
        .collect();
    (nodes, edges)
}
