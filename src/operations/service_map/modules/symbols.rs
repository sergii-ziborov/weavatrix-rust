use super::super::{Basis, Diagram, DiagramLink, DiagramNode, Scope, Site};
use crate::model::Snapshot;
use crate::operations::node_path;
use std::collections::{BTreeMap, BTreeSet};
use weavatrix_graph::{EdgeKind, EvidenceKind, Node, NodeKind};

pub(super) fn file_map(snapshot: &Snapshot, scope: &Scope) -> Diagram {
    let mut nodes = BTreeMap::new();
    let mut links = Vec::new();
    let mut seen = BTreeSet::new();
    let index = snapshot
        .nodes
        .iter()
        .map(|node| (&node.id, node))
        .collect::<BTreeMap<_, _>>();
    for node in &snapshot.nodes {
        if node_path(node) == Some(&scope.directory) && meaningful(node) {
            add(&mut nodes, node, scope);
        }
    }
    for edge in &snapshot.edges {
        let (Some(source), Some(target)) = (index.get(&edge.source), index.get(&edge.target))
        else {
            continue;
        };
        if source == target
            || node_path(source) != Some(&scope.directory)
            || !meaningful(source)
            || !meaningful(target)
        {
            continue;
        }
        if !matches!(
            edge.kind,
            EdgeKind::Calls
                | EdgeKind::Imports
                | EdgeKind::References
                | EdgeKind::Exposes
                | EdgeKind::Implements
                | EdgeKind::Reads
                | EdgeKind::Writes
                | EdgeKind::Publishes
                | EdgeKind::Consumes
        ) {
            continue;
        }
        let site = edge
            .provenance
            .span
            .as_ref()
            .map(|span| Site::at(scope.repository, span));
        if !seen.insert((&edge.source, &edge.target, edge.kind.as_str(), site.clone())) {
            continue;
        }
        add(&mut nodes, target, scope);
        let basis = if matches!(
            edge.provenance.evidence,
            EvidenceKind::Inferred | EvidenceKind::Conflict
        ) {
            Basis::Inference
        } else {
            Basis::Dependency
        };
        links.push(DiagramLink::new(
            source.id.to_string(),
            target.id.to_string(),
            edge.kind.as_str().into(),
            basis,
            site,
        ));
    }
    Diagram {
        nodes: nodes.into_values().collect(),
        links,
        notes: Vec::new(),
    }
}

pub(super) fn meaningful(node: &Node) -> bool {
    !matches!(
        node.kind,
        NodeKind::File | NodeKind::Repository | NodeKind::Package
    ) && node.span.is_some()
}

fn add(nodes: &mut BTreeMap<String, DiagramNode>, node: &Node, scope: &Scope) {
    let Some(span) = &node.span else { return };
    let site = Site::at(scope.repository, span);
    let id = node.id.to_string();
    nodes.entry(id.clone()).or_insert_with(|| DiagramNode {
        id,
        title: node.label.clone(),
        kind: node.kind.as_str().into(),
        subtitle: format!("{}:{}", site.file, site.line),
        scope: (site.file != scope.directory).then(|| Scope {
            repository: scope.repository,
            directory: site.file.clone(),
        }),
        site: Some(site),
        weight: 1,
    });
}
