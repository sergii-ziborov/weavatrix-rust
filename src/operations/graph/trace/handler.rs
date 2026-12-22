//! The handler an endpoint runs, resolved from the facts the analyzer drew.
//!
//! An `exposes` edge starts at whatever wrote the route: the route file, a
//! function that builds a router, or the handler itself when a decorator or an
//! attribute declares the route. Inside the registration, the names passed
//! are `references` edges from that same source: the last one is the handler
//! and the earlier ones are middleware. A function literal passed instead is
//! represented by the calls written inside it.

use super::registration::{Literal, Registration, Slot};
use crate::engine::RepositoryState;
use crate::language::{HANDLED_BY, ROUTE_TABLE_REGISTRATION};
use blazingly_json::{Value, json};
use weavatrix_graph::{EdgeIndex, EdgeKind, GraphView, NodeIndex, NodeKind, SourceSpan};

#[derive(Default)]
pub(super) struct Resolution {
    /// Handler symbols, the walk's distance-zero seeds.
    pub handlers: Vec<NodeIndex>,
    /// Calls written inside a handler passed as a function literal.
    pub inline_calls: Vec<NodeIndex>,
    /// Middleware passed before the handler, in registration order.
    pub middleware: Vec<NodeIndex>,
    /// `exposes` edges whose source is itself a handler.
    pub exposes: Vec<EdgeIndex>,
    pub bindings: Vec<EdgeIndex>,
    pub missing_route_binding: bool,
    kind: Option<&'static str>,
    registered_at: Vec<String>,
}

impl Resolution {
    pub(super) fn is_resolved(&self) -> bool {
        self.kind.is_some()
    }

    pub(super) fn is_route_table(&self) -> bool {
        !self.bindings.is_empty() || self.missing_route_binding
    }

    pub(super) fn describe(&self, state: &RepositoryState) -> Value {
        let ids = |items: &[NodeIndex]| {
            items
                .iter()
                .filter_map(|index| state.graph().node_at(*index))
                .map(|node| node.id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        json!({
            "resolution": self.kind.unwrap_or("unresolved"),
            "ids": ids(&self.handlers),
            "middleware": ids(&self.middleware),
            "registered_at": self.registered_at
        })
    }
}

#[derive(Default)]
struct Chain {
    named: Vec<(usize, usize, NodeIndex)>,
    inline: Vec<(usize, usize, NodeIndex)>,
}

pub(super) fn resolve(
    state: &RepositoryState,
    endpoint: NodeIndex,
    sources: &[NodeIndex],
) -> Resolution {
    let mut resolution = Resolution::default();
    let Some(label) = state
        .graph()
        .node_at(endpoint)
        .map(|node| node.label.as_str())
    else {
        return resolution;
    };
    let (method, path) = label.split_once(' ').unwrap_or(("ANY", label));
    for edge in state.graph().incoming_edges(endpoint) {
        let Some(item) = state.graph().edge_at(edge) else {
            continue;
        };
        let source = state.graph().node_index(item.source.as_str());
        let (Some(source), Some(span)) = (source, item.provenance.span.as_ref()) else {
            continue;
        };
        if item.kind != EdgeKind::Exposes || !sources.contains(&source) {
            continue;
        }
        resolution
            .registered_at
            .push(format!("{}:{}", span.file, span.start.line));
        if item.provenance.detail.as_deref() == Some(ROUTE_TABLE_REGISTRATION) {
            let mut bound = false;
            for (edge, target) in route_binding_edges(state, endpoint, span) {
                resolution.bindings.push(edge);
                push_unique(&mut resolution.handlers, [target]);
                bound = true;
            }
            if bound {
                resolution.kind.get_or_insert("route_table_binding");
            } else if let Some(literal) = Literal::read(state, span) {
                // A function literal binds no name; the calls written inside
                // it stand for the handler, as for any inline one.
                resolution.kind.get_or_insert("inline_function");
                push_unique(
                    &mut resolution.inline_calls,
                    literal_calls(state, source, &literal),
                );
            } else {
                resolution.missing_route_binding = true;
            }
            continue;
        }
        let chain = Registration::read(state, span, path)
            .map(|registration| chain(state, source, &registration, method))
            .unwrap_or_default();
        apply(state, &mut resolution, source, edge, chain);
    }
    resolution.registered_at.sort();
    resolution.registered_at.dedup();
    resolution
}

pub(super) fn route_binding_edges<'state>(
    state: &'state RepositoryState,
    endpoint: NodeIndex,
    span: &'state SourceSpan,
) -> impl Iterator<Item = (EdgeIndex, NodeIndex)> + 'state {
    state
        .graph()
        .outgoing_edges(endpoint)
        .filter_map(move |index| {
            let edge = state.graph().edge_at(index)?;
            (edge.kind.as_str() == HANDLED_BY && edge.provenance.span.as_ref() == Some(span))
                .then(|| {
                    state
                        .graph()
                        .node_index(edge.target.as_str())
                        .map(|target| (index, target))
                })
                .flatten()
        })
}

/// The calls `source` wrote inside a route table's function literal.
fn literal_calls(state: &RepositoryState, source: NodeIndex, literal: &Literal) -> Vec<NodeIndex> {
    let mut calls = state
        .graph()
        .outgoing_edges(source)
        .filter_map(|edge| {
            let item = state.graph().edge_at(edge)?;
            if item.kind != EdgeKind::Calls {
                return None;
            }
            let target = state.graph().node_index(item.target.as_str())?;
            let node = state.graph().node_at(target)?;
            (matches!(node.kind, NodeKind::Function | NodeKind::Method)
                && literal.calls(&node.label))
            .then_some(target)
        })
        .collect::<Vec<_>>();
    calls.sort_unstable();
    calls
}

/// The names and inline calls `source` wrote inside one registration.
fn chain(
    state: &RepositoryState,
    source: NodeIndex,
    registration: &Registration,
    method: &str,
) -> Chain {
    let mut chain = Chain::default();
    for edge in state.graph().outgoing_edges(source) {
        let Some(item) = state.graph().edge_at(edge) else {
            continue;
        };
        let Some(span) = item.provenance.span.as_ref() else {
            continue;
        };
        if !matches!(item.kind, EdgeKind::References | EdgeKind::Calls)
            || !registration.contains(span)
        {
            continue;
        }
        let Some(target) = state.graph().node_index(item.target.as_str()) else {
            continue;
        };
        let Some(node) = state.graph().node_at(target) else {
            continue;
        };
        if !matches!(node.kind, NodeKind::Function | NodeKind::Method) {
            continue;
        }
        match registration.slot(&node.label, span, method) {
            Some(Slot::Named { argument, token }) if item.kind == EdgeKind::References => {
                chain.named.push((argument, token, target));
            }
            Some(Slot::Inline { argument, token }) if item.kind == EdgeKind::Calls => {
                chain.inline.push((argument, token, target));
            }
            _ => {}
        }
    }
    chain.named.sort_unstable();
    chain.inline.sort_unstable();
    chain
}

/// The last argument is the handler: a name, or a function literal whose
/// calls stand for it. A registration that passes nothing is the handler's
/// own decorator or attribute, so a function source is the handler.
fn apply(
    state: &RepositoryState,
    resolution: &mut Resolution,
    source: NodeIndex,
    exposes: EdgeIndex,
    chain: Chain,
) {
    let last_named = chain.named.last().map(|(argument, _, _)| *argument);
    let last_inline = chain.inline.last().map(|(argument, _, _)| *argument);
    let mut named = chain
        .named
        .into_iter()
        .map(|(_, _, target)| target)
        .collect::<Vec<_>>();
    named.dedup();
    let inline = chain.inline.into_iter().map(|(_, _, target)| target);
    if last_inline.is_some() && last_inline > last_named {
        resolution.kind.get_or_insert("inline_function");
        push_unique(&mut resolution.inline_calls, inline);
        push_unique(&mut resolution.middleware, named);
    } else if let Some(handler) = named.pop() {
        resolution.kind.get_or_insert("named_reference");
        push_unique(&mut resolution.handlers, [handler]);
        push_unique(&mut resolution.middleware, named);
        push_unique(&mut resolution.middleware, inline);
    } else if state
        .graph()
        .node_at(source)
        .is_some_and(|node| matches!(node.kind, NodeKind::Function | NodeKind::Method))
    {
        resolution.kind.get_or_insert("exposing_symbol");
        push_unique(&mut resolution.handlers, [source]);
        resolution.exposes.push(exposes);
    }
    let handlers = resolution.handlers.clone();
    resolution
        .middleware
        .retain(|index| !handlers.contains(index));
}

fn push_unique(into: &mut Vec<NodeIndex>, items: impl IntoIterator<Item = NodeIndex>) {
    for item in items {
        if !into.contains(&item) {
            into.push(item);
        }
    }
}
