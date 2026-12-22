use super::request::{DYNAMIC, METHODS, Request};
use crate::language::{HANDLED_BY, ROUTE_TABLE_REGISTRATION};
use crate::operations::{health::is_non_product, transport_contracts::test_route};
use weavatrix_graph::{EdgeKind, Graph, NodeIndex, NodeKind, SourceSpan};

pub(super) struct Route<'graph> {
    pub(super) method: &'graph str,
    pub(super) path: &'graph str,
    /// Only a route table keeps `/x` and `/x/` apart.
    strict_slash: bool,
    pub(super) registrations: Vec<&'graph SourceSpan>,
    pub(super) handlers: Vec<(NodeIndex, &'graph SourceSpan)>,
}

pub(super) fn registered(graph: &Graph) -> Vec<Route<'_>> {
    graph
        .nodes()
        .iter()
        .filter_map(|node| {
            if node.kind != NodeKind::Endpoint {
                return None;
            }
            let (method, path) = node.label.split_once(' ')?;
            if !(METHODS.contains(&method) || matches!(method, "ALL" | "ANY"))
                || !path.starts_with('/')
            {
                return None;
            }
            let index = graph.node_index(node.id.as_str())?;
            let strict_slash = graph.incoming_at(index).any(|edge| {
                edge.kind == EdgeKind::Exposes
                    && edge.provenance.detail.as_deref() == Some(ROUTE_TABLE_REGISTRATION)
            });
            let registrations = graph
                .incoming_at(index)
                .filter(|edge| edge.kind == EdgeKind::Exposes)
                .filter_map(|edge| edge.provenance.span.as_ref())
                .filter(|span| !is_non_product(&span.file))
                .collect::<Vec<_>>();
            if registrations.is_empty() {
                return None;
            }
            let handlers = graph
                .outgoing_at(index)
                .filter(|edge| edge.kind.as_str() == HANDLED_BY)
                .filter_map(|edge| {
                    let span = edge.provenance.span.as_ref()?;
                    (registrations.contains(&span))
                        .then(|| {
                            graph
                                .node_index(edge.target.as_str())
                                .map(|handler| (handler, span))
                        })
                        .flatten()
                })
                .collect();
            Some(Route {
                method,
                path: if strict_slash { path } else { relaxed(path) },
                strict_slash,
                registrations,
                handlers,
            })
        })
        .collect()
}

pub(super) fn select<'a, 'graph>(
    routes: &'a [Route<'graph>],
    request: &Request,
    server: Option<&str>,
) -> Option<(&'a Route<'graph>, NodeIndex, &'graph SourceSpan)> {
    let mut candidates = routes
        .iter()
        .filter_map(|route| {
            let exact = route.method == request.method;
            if !exact && !matches!(route.method, "ALL" | "ANY") {
                return None;
            }
            if server.is_some_and(|file| !route.registrations.iter().any(|span| span.file == file))
            {
                return None;
            }
            let wanted = if route.strict_slash {
                request.path.as_str()
            } else {
                relaxed(&request.path)
            };
            let (specificity, proven) = test_route(wanted, route.path, DYNAMIC)?;
            Some(((specificity, !exact), proven, route))
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|(left, ..), (right, ..)| left.cmp(right));
    let (rank, proven, first) = candidates.first()?;
    // A route registered for any method serves the requested one; an exact
    // method of the same specificity ranks first, and a tie stays ambiguous.
    if !proven
        || first.path.contains('*')
        || candidates.get(1).is_some_and(|(second, ..)| second == rank)
    {
        return None;
    }
    let mut registrations = first
        .registrations
        .iter()
        .copied()
        .filter(|span| server.is_none_or(|file| span.file == file));
    let site = registrations.next()?;
    if registrations.any(|other| other != site) {
        return None;
    }
    let mut bindings = first.handlers.iter().filter(|(_, span)| *span == site);
    let (handler, _) = bindings.next()?;
    if bindings.any(|(other, _)| other != handler) {
        return None;
    }
    Some((first, *handler, site))
}

/// The path without a trailing slash, as Express and Django match.
fn relaxed(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() { "/" } else { trimmed }
}
