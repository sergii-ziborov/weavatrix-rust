//! A route match is a source-level candidate. Suppress it when the same
//! callsite and method match endpoints in more than one selected repository.

use super::{Basis, Diagram, DiagramLink, Site, repository_id};
use crate::engine::RepositoryState;
use crate::operations::transport_contracts::http_contracts;
use blazingly_json::json;
use std::collections::BTreeMap;
use weavatrix_graph::NodeKind;

type CallKey = (Site, String, String);

type Calls = BTreeMap<CallKey, Targets>;
type Targets = BTreeMap<usize, (String, Option<Site>)>;

pub(super) fn attach(states: &[&RepositoryState], diagram: &mut Diagram) {
    if states.len() < 2 {
        return;
    }
    let calls = collect_calls(states, diagram);
    add_links(diagram, calls);
}

fn collect_calls(states: &[&RepositoryState], diagram: &mut Diagram) -> Calls {
    let clients = states
        .iter()
        .enumerate()
        .map(|(i, state)| (i.to_string(), *state))
        .collect::<Vec<_>>();
    let mut calls = Calls::new();
    for (target, state) in states.iter().enumerate() {
        if !state
            .snapshot()
            .nodes
            .iter()
            .any(|node| node.kind == NodeKind::Endpoint)
        {
            continue;
        }
        let report = match http_contracts(
            state,
            &clients,
            &json!({
                "max_endpoints": 80, "max_matches": 100, "per_item_limit": 8, "response_detail": "full"
            }),
        ) {
            Ok(report) => report,
            Err(error) => {
                diagram.notes.push(format!(
                    "{}: HTTP evidence unavailable ({error}).",
                    diagram.nodes[target].title
                ));
                continue;
            }
        };
        if report["status"].as_str() == Some("INCOMPLETE") {
            diagram.notes.push(format!(
                "{}: HTTP evidence reached a scan limit.",
                diagram.nodes[target].title
            ));
        }
        for contract in report["contracts"].as_array().into_iter().flatten() {
            let Some(method) = contract["method"].as_str() else {
                continue;
            };
            let Some(path) = contract["path"].as_str() else {
                continue;
            };
            let endpoint = contract["backend_endpoint_id"]
                .as_str()
                .and_then(|id| state.graph().node(id))
                .and_then(|node| node.span.as_ref())
                .map(|span| Site::at(target, span));
            for call in contract["callsites"].as_array().into_iter().flatten() {
                if call["method_mismatch"].as_bool() != Some(false) {
                    continue;
                }
                let Some(repository) = call["client"]
                    .as_str()
                    .and_then(|id| id.parse::<usize>().ok())
                else {
                    continue;
                };
                let Some(file) = call["file"].as_str() else {
                    continue;
                };
                let Some(line) = call["line"]
                    .as_u64()
                    .and_then(|value| u32::try_from(value).ok())
                else {
                    continue;
                };
                let site = Site {
                    repository,
                    file: file.into(),
                    line,
                };
                let text = call["text"].as_str().unwrap_or_default();
                calls
                    .entry((site, method.into(), text.into()))
                    .or_default()
                    .insert(target, (path.into(), endpoint.clone()));
            }
        }
    }
    calls
}

fn add_links(diagram: &mut Diagram, calls: Calls) {
    let mut ambiguous = 0;
    let mut links = BTreeMap::new();
    for ((site, method, _), targets) in calls {
        if targets.len() != 1 {
            ambiguous += 1;
            continue;
        }
        let Some((target, (path, endpoint))) = targets.into_iter().next() else {
            continue;
        };
        if target == site.repository {
            continue;
        }
        let link = links
            .entry((site.repository, target, method.clone(), path.clone()))
            .or_insert_with(|| {
                let mut link = DiagramLink::new(
                    repository_id(site.repository),
                    repository_id(target),
                    format!("{method} {path}"),
                    Basis::RouteMatch,
                    endpoint,
                );
                link.occurrences = 0;
                link
            });
        link.occurrences += 1;
        if link.sites.len() < 8 {
            link.sites.push(site);
        }
    }
    diagram.links.extend(links.into_values());
    if ambiguous > 0 {
        diagram.notes.push(format!("{ambiguous} HTTP callsites matched more than one repository; their destinations remain unresolved."));
    }
}
