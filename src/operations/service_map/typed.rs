use super::{Basis, Diagram, DiagramLink, Site, repository_id};
use crate::engine::RepositoryState;
use crate::operations::transport_contracts::typed_api_contracts;
use blazingly_json::{Value, json};
use std::collections::BTreeSet;
use weavatrix_graph::NodeKind;

pub(super) fn attach(states: &[&RepositoryState], diagram: &mut Diagram) {
    if states.len() < 2 {
        return;
    }
    let mut shared = BTreeSet::new();
    for (provider, backend) in states.iter().enumerate() {
        let clients = states
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != provider)
            .map(|(index, state)| (index.to_string(), *state))
            .collect::<Vec<_>>();
        for (transport, prefix) in [("grpc", "GRPC "), ("graphql", "GRAPHQL ")] {
            if !backend
                .graph()
                .nodes()
                .iter()
                .any(|node| node.kind == NodeKind::Endpoint && node.label.starts_with(prefix))
            {
                continue;
            }
            let args = json!({"max_endpoints": 80, "per_item_limit": 8});
            let report = match typed_api_contracts(backend, &clients, &args, transport) {
                Ok(report) => report,
                Err(error) => {
                    diagram
                        .notes
                        .push(format!("{}: {error}", diagram.nodes[provider].title));
                    continue;
                }
            };
            if report["status"].as_str() == Some("INCOMPLETE") {
                diagram.notes.push(format!(
                    "{}: {transport} evidence reached a scan limit.",
                    diagram.nodes[provider].title
                ));
            }
            for contract in report["matches"].as_array().into_iter().flatten() {
                let Some(signature) = contract["signature"].as_str() else {
                    continue;
                };
                let endpoint = location(&contract["backend"][0], provider);
                for client in contract["clients"].as_array().into_iter().flatten() {
                    let Some(index) = client["repository"]
                        .as_str()
                        .and_then(|value| value.parse::<usize>().ok())
                    else {
                        continue;
                    };
                    let declared = client["role"].as_str() == Some("declares");
                    let pair = (
                        index.min(provider),
                        index.max(provider),
                        signature.to_owned(),
                    );
                    if declared && !shared.insert(pair) {
                        continue;
                    }
                    let label = if declared {
                        format!("Shared {signature}")
                    } else {
                        signature.to_owned()
                    };
                    let mut link = DiagramLink::new(
                        repository_id(index),
                        repository_id(provider),
                        label,
                        Basis::Contract,
                        location(client, index),
                    );
                    link.sites.extend(endpoint.clone());
                    link.directed = !declared;
                    diagram.links.push(link);
                }
            }
        }
    }
}

fn location(value: &Value, repository: usize) -> Option<Site> {
    Some(Site {
        repository,
        file: value["file"].as_str()?.to_owned(),
        line: u32::try_from(value["line"].as_u64()?).ok()?,
    })
}
