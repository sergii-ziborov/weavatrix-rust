//! Which backend endpoints an HTTP contract trace examines.
//!
//! Only an endpoint that a visible source serves counts: its node needs an
//! incoming `exposes` edge from a production (or explicitly included) file or
//! symbol. A client call that merely names the same route is not a backend
//! endpoint. method and path compare exactly against the label, and
//! `changed_files` selects an endpoint through the files that expose it or hold
//! a handler bound to it.

use super::{BTreeMap, BTreeSet, EdgeKind, NodeKind, RepositoryState, Value, json, optional_str};
use crate::language::{HANDLED_BY, ROUTE_TABLE_REGISTRATION};
use weavatrix_graph::{Node, NodeIndex};

const HTTP_METHODS: &[&str] = &[
    "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "ANY", "ALL",
];

pub(super) struct HttpEndpoint<'graph> {
    pub(super) node: &'graph Node,
    pub(super) method: String,
    pub(super) route: String,
    /// Only a route table keeps `/x` and `/x/` apart; every other router
    /// serves both from one registration.
    strict_slash: bool,
}

/// Every served endpoint, and which of them the filters keep. Method
/// mismatches and route precedence are decided against all served
/// endpoints; the filters only choose the rows a trace shows.
pub(super) struct Selection<'graph> {
    pub(super) endpoints: Vec<HttpEndpoint<'graph>>,
    pub(super) selected: Vec<usize>,
    pub(super) filters: Option<Value>,
}

pub(super) fn select<'graph>(
    backend: &'graph RepositoryState,
    args: &Value,
) -> Result<Selection<'graph>, String> {
    let method = optional_str(args, "method")?.map(|value| value.trim().to_ascii_uppercase());
    let path = optional_str(args, "path")?.map(normalize_route);
    let changed = changed_files(args)?;
    let mut served = Vec::new();
    for (slot, node) in backend.graph().nodes().iter().enumerate() {
        if node.kind != NodeKind::Endpoint {
            continue;
        }
        let Some((label_method, route)) = http_label(&node.label) else {
            continue;
        };
        let index = NodeIndex::new(u32::try_from(slot).unwrap_or(u32::MAX));
        let files = serving_files(backend, index, args);
        if files.is_empty() {
            continue;
        }
        let strict_slash = route_table_endpoint(backend, index);
        served.push((
            HttpEndpoint {
                node,
                method: label_method.to_owned(),
                route: if strict_slash {
                    route.to_owned()
                } else {
                    relaxed_route(route).to_owned()
                },
                strict_slash,
            },
            files,
        ));
    }
    let served = merge_slash_spellings(served);
    let before = served.len();
    let graph_files = changed
        .iter()
        .filter(|file| {
            backend
                .graph()
                .node(&format!("file:{file}"))
                .is_some_and(|node| node.kind == NodeKind::File)
        })
        .cloned()
        .collect::<BTreeSet<_>>();
    let selected = served
        .iter()
        .enumerate()
        .filter(|(_, (endpoint, _))| {
            method
                .as_ref()
                .is_none_or(|wanted| endpoint.method == *wanted)
        })
        .filter(|(_, (endpoint, _))| {
            path.as_ref().is_none_or(|wanted| {
                endpoint.route
                    == if endpoint.strict_slash {
                        wanted.as_str()
                    } else {
                        relaxed_route(wanted)
                    }
            })
        })
        .filter(|(_, (_, files))| changed.is_empty() || !files.is_disjoint(&changed))
        .map(|(position, _)| position)
        .collect::<Vec<_>>();
    let endpoints = served
        .into_iter()
        .map(|(endpoint, _)| endpoint)
        .collect::<Vec<_>>();
    let filtered = method.is_some() || path.is_some() || !changed.is_empty();
    let filters = filtered.then(|| {
        let missing = changed.difference(&graph_files).collect::<Vec<_>>();
        json!({
            "method": method,
            "path": path,
            "changed_files": changed,
            "changed_files_not_in_graph": missing,
            "endpoints_before_filters": before,
            "endpoints_after_filters": selected.len(),
            "note": (selected.is_empty() && before > 0).then_some(
                "the filters removed every served endpoint; method and path compare exactly, and changed_files must name a file that exposes the route or holds its bound handler"
            )
        })
    });
    Ok(Selection {
        endpoints,
        selected,
        filters,
    })
}

/// One `FastAPI` or Express registration yields a node per slash spelling
/// ('GET /items' and 'GET /items/'); once the route is relaxed they are one
/// endpoint, so they merge and keep the files of both.
fn merge_slash_spellings(
    served: Vec<(HttpEndpoint<'_>, BTreeSet<String>)>,
) -> Vec<(HttpEndpoint<'_>, BTreeSet<String>)> {
    let mut slots: BTreeMap<(String, String, bool), usize> = BTreeMap::new();
    let mut merged: Vec<(HttpEndpoint, BTreeSet<String>)> = Vec::new();
    for (endpoint, files) in served {
        let key = (
            endpoint.method.clone(),
            endpoint.route.clone(),
            endpoint.strict_slash,
        );
        if let Some(slot) = slots.get(&key) {
            merged[*slot].1.extend(files);
        } else {
            slots.insert(key, merged.len());
            merged.push((endpoint, files));
        }
    }
    merged
}

/// `METHOD /path` labels of HTTP verbs; GraphQL, gRPC, server actions, and
/// workflow nodes keep their own transports.
fn http_label(label: &str) -> Option<(&str, &str)> {
    let (method, route) = label.split_once(' ')?;
    (HTTP_METHODS.contains(&method) && route.starts_with('/')).then_some((method, route))
}

fn route_table_endpoint(backend: &RepositoryState, index: NodeIndex) -> bool {
    backend.graph().incoming_at(index).any(|edge| {
        edge.kind == EdgeKind::Exposes
            && edge.provenance.detail.as_deref() == Some(ROUTE_TABLE_REGISTRATION)
    })
}

/// The route without a trailing slash, as Express and Django match.
fn relaxed_route(route: &str) -> &str {
    let trimmed = route.trim_end_matches('/');
    if trimmed.is_empty() { "/" } else { trimmed }
}

/// Files of the visible sources that expose the endpoint, plus the files of
/// handlers bound to it when it is served at all.
fn serving_files(backend: &RepositoryState, index: NodeIndex, args: &Value) -> BTreeSet<String> {
    let graph = backend.graph();
    let mut files = BTreeSet::new();
    for edge in graph.incoming_at(index) {
        if edge.kind != EdgeKind::Exposes {
            continue;
        }
        if let Some(file) = visible_file(backend, edge.source.as_str(), args) {
            files.insert(file);
        }
    }
    if files.is_empty() {
        return files;
    }
    for edge in graph.outgoing_at(index) {
        if edge.kind.as_str() != HANDLED_BY {
            continue;
        }
        if let Some(file) = visible_file(backend, edge.target.as_str(), args) {
            files.insert(file);
        }
    }
    files
}

fn visible_file(backend: &RepositoryState, id: &str, args: &Value) -> Option<String> {
    let index = backend.graph().node_index(id)?;
    if !super::super::node_is_visible(backend, index.index(), args) {
        return None;
    }
    let node = backend.graph().node_at(index)?;
    super::super::node_path(node).map(normalize_file)
}

pub(super) fn normalize_route(route: &str) -> String {
    let trimmed = route.trim();
    if trimmed.is_empty() {
        "/".to_owned()
    } else if trimmed.starts_with('/') {
        trimmed.to_owned()
    } else {
        format!("/{trimmed}")
    }
}

fn normalize_file(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_owned()
}

fn changed_files(args: &Value) -> Result<BTreeSet<String>, String> {
    args.get("changed_files")
        .map(|value| {
            value
                .as_array()
                .ok_or_else(|| "changed_files must be an array of strings".to_owned())?
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(normalize_file)
                        .ok_or_else(|| "changed_files must contain only strings".to_owned())
                })
                .collect()
        })
        .transpose()
        .map(Option::unwrap_or_default)
}
