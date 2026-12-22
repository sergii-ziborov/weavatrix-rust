use super::{Basis, Diagram, DiagramLink, DiagramNode, Scope, Site};
use crate::model::Snapshot;
use crate::operations::node_path;
use std::collections::{BTreeMap, BTreeSet};
use weavatrix_graph::{EdgeKind, EvidenceKind, NodeId, NodeKind};

mod symbols;

/// Groups files one level below a repository-relative directory. Opening
/// a module node produces the same projection at the next level.
#[must_use]
pub fn module_map(snapshot: &Snapshot, scope: &Scope) -> Diagram {
    if snapshot
        .nodes
        .iter()
        .any(|node| node.kind == NodeKind::File && node.label == scope.directory)
    {
        return symbols::file_map(snapshot, scope);
    }
    let (nodes, buckets) = group_nodes(snapshot, scope);
    Diagram {
        nodes,
        links: group_links(snapshot, &buckets, scope.repository),
        notes: Vec::new(),
    }
}

fn group_nodes<'graph>(
    snapshot: &'graph Snapshot,
    scope: &Scope,
) -> (Vec<DiagramNode>, BTreeMap<&'graph NodeId, String>) {
    let prefix = if scope.directory.is_empty() {
        String::new()
    } else {
        format!("{}/", scope.directory)
    };
    let mut nodes = BTreeMap::<String, DiagramNode>::new();
    let mut buckets = BTreeMap::new();
    let files_with_symbols = snapshot
        .nodes
        .iter()
        .filter(|node| symbols::meaningful(node))
        .filter_map(node_path)
        .collect::<BTreeSet<_>>();
    for node in &snapshot.nodes {
        let Some(path) = node_path(node) else {
            continue;
        };
        let Some(relative) = path.strip_prefix(&prefix).filter(|path| !path.is_empty()) else {
            continue;
        };
        if matches!(
            node.kind,
            NodeKind::Table
                | NodeKind::Collection
                | NodeKind::Topic
                | NodeKind::Queue
                | NodeKind::Exchange
        ) {
            let id = format!("resource:{}", node.id);
            buckets.insert(&node.id, id.clone());
            nodes.entry(id.clone()).or_insert_with(|| DiagramNode {
                id,
                title: node.label.clone(),
                kind: node.kind.as_str().into(),
                subtitle: "Source reference".into(),
                scope: None,
                site: node
                    .span
                    .as_ref()
                    .map(|span| Site::at(scope.repository, span)),
                weight: 1,
            });
            continue;
        }
        let (name, is_directory) = relative
            .split_once('/')
            .map_or((relative, false), |(name, _)| (name, true));
        let id = format!("{prefix}{name}");
        buckets.insert(&node.id, id.clone());
        let bucket = nodes.entry(id.clone()).or_insert_with(|| DiagramNode {
            title: name.into(),
            kind: if is_directory { "module" } else { "file" }.into(),
            subtitle: id.clone(),
            scope: (is_directory || files_with_symbols.contains(path)).then(|| Scope {
                repository: scope.repository,
                directory: id.clone(),
            }),
            site: (!is_directory).then(|| Site {
                repository: scope.repository,
                file: id.clone(),
                line: 1,
            }),
            id,
            weight: 0,
        });
        if node.kind == NodeKind::File {
            bucket.weight += 1;
        }
    }
    for bucket in nodes.values_mut().filter(|node| node.kind == "module") {
        bucket.subtitle = format!("{} indexed files", bucket.weight);
    }
    (nodes.into_values().collect(), buckets)
}

fn group_links(
    snapshot: &Snapshot,
    buckets: &BTreeMap<&NodeId, String>,
    repository: usize,
) -> Vec<DiagramLink> {
    let mut edges = BTreeMap::<_, DiagramLink>::new();
    for edge in &snapshot.edges {
        if !matches!(
            edge.kind,
            EdgeKind::Imports
                | EdgeKind::Calls
                | EdgeKind::DependsOn
                | EdgeKind::Implements
                | EdgeKind::Inherits
                | EdgeKind::Reads
                | EdgeKind::Writes
                | EdgeKind::Publishes
                | EdgeKind::Consumes
        ) {
            continue;
        }
        let Some(from) = buckets.get(&edge.source) else {
            continue;
        };
        let Some(to) = buckets.get(&edge.target) else {
            continue;
        };
        if from == to {
            continue;
        }
        let basis = if matches!(
            edge.provenance.evidence,
            EvidenceKind::Inferred | EvidenceKind::Conflict
        ) {
            Basis::Inference
        } else {
            Basis::Dependency
        };
        let label = edge.kind.as_str().replace('_', " ");
        let key = (from, to, edge.kind.as_str(), basis);
        let link = edges.entry(key).or_insert_with(|| {
            let mut link = DiagramLink::new(from.clone(), to.clone(), label, basis, None);
            link.occurrences = 0;
            link
        });
        link.occurrences += 1;
        if let Some(span) = &edge.provenance.span {
            let site = Site::at(repository, span);
            if link.sites.len() < 8 && !link.sites.contains(&site) {
                link.sites.push(site);
            }
        }
    }
    edges.into_values().collect()
}
