//! Exact-method routes outrank a route registered for any method.

use super::lookup::{normalize_path, split_endpoint_label};
use crate::engine::RepositoryState;
use std::collections::BTreeSet;
use weavatrix_graph::NodeIndex;

/// A route registered for any method answers a method filter only where no
/// route of the exact method shares its path, as a router prefers the
/// exact method over `ANY`; `app.use(path, middleware)` must not make the
/// `app.get` on the same path ambiguous.
pub(super) fn drop_shadowed_any(state: &RepositoryState, matched: &mut Vec<NodeIndex>) {
    let labels = matched
        .iter()
        .map(|index| {
            state
                .graph()
                .node_at(*index)
                .map(|node| node.label.as_str().to_owned())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>();
    let exact_routes = labels
        .iter()
        .map(|label| split_endpoint_label(label))
        .filter(|(method, _)| !matches!(*method, "ANY" | "ALL"))
        .map(|(_, route)| normalize_path(route))
        .collect::<BTreeSet<_>>();
    let mut keep = labels.iter().map(|label| {
        let (method, route) = split_endpoint_label(label);
        !matches!(method, "ANY" | "ALL") || !exact_routes.contains(&normalize_path(route))
    });
    matched.retain(|_| keep.next().unwrap_or(true));
}
