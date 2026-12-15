//! Evidence-backed diagrams for a workspace and its nested source modules.

mod compose;
#[cfg(feature = "search")]
mod http;
mod modules;
mod typed;

use crate::engine::RepositoryState;
use serde::Serialize;
use std::collections::BTreeSet;
use weavatrix_graph::{NodeKind, SourceSpan};

pub use modules::module_map;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Diagram {
    pub nodes: Vec<DiagramNode>,
    pub links: Vec<DiagramLink>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Scope {
    pub repository: usize,
    /// A slash-separated directory or source file relative to the repository.
    pub directory: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    Dependency,
    Declaration,
    RouteMatch,
    Contract,
    Inference,
}

impl Basis {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dependency => "Source dependency",
            Self::Declaration => "Configuration",
            Self::RouteMatch => "Static route match",
            Self::Contract => "Static contract match",
            Self::Inference => "Inferred dependency",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Site {
    pub repository: usize,
    pub file: String,
    pub line: u32,
}

impl Site {
    fn at(repository: usize, span: &SourceSpan) -> Self {
        Self {
            repository,
            file: span.file.replace('\\', "/"),
            line: span.start.line,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DiagramNode {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub subtitle: String,
    pub scope: Option<Scope>,
    pub site: Option<Site>,
    /// File or declaration count in this diagram, used for the tower view.
    pub weight: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct DiagramLink {
    pub from: String,
    pub to: String,
    pub directed: bool,
    pub label: String,
    pub basis: Basis,
    pub sites: Vec<Site>,
    pub occurrences: usize,
}

impl DiagramLink {
    fn new(from: String, to: String, label: String, basis: Basis, site: Option<Site>) -> Self {
        Self {
            from,
            to,
            directed: true,
            label,
            basis,
            sites: site.into_iter().collect(),
            occurrences: 1,
        }
    }
}

fn repository_id(index: usize) -> String {
    format!("repo:{index}")
}

/// Projects the repositories and their observed architecture into one diagram.
/// Site indices refer to the order of `states`.
#[must_use]
pub fn workspace_map(states: &[&RepositoryState]) -> Diagram {
    let mut diagram = Diagram::default();
    let mut roots = Vec::with_capacity(states.len());
    for (repository, state) in states.iter().enumerate() {
        let id = repository_id(repository);
        let title = state
            .root()
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Repository");
        if !state.scan_report().complete || !state.snapshot().diagnostics.is_empty() {
            diagram.notes.push(format!(
                "{title}: the scan or parser reported incomplete evidence."
            ));
        }
        roots.push(DiagramNode {
            id: id.clone(),
            title: title.to_owned(),
            kind: "repository".into(),
            subtitle: format!("{} indexed files", state.scan_report().files.len()),
            scope: Some(Scope {
                repository,
                directory: String::new(),
            }),
            site: None,
            weight: state.scan_report().files.len(),
        });
        let mut seen = BTreeSet::new();
        for node in &state.snapshot().nodes {
            if node.kind != NodeKind::KubernetesResource || !seen.insert(&node.label) {
                continue;
            }
            let resource = format!("kubernetes:{repository}:{}", node.id);
            let site = node.span.as_ref().map(|span| Site::at(repository, span));
            diagram.nodes.push(DiagramNode {
                id: resource.clone(),
                title: node.label.clone(),
                kind: "kubernetes".into(),
                subtitle: "Kubernetes declaration".into(),
                scope: None,
                site: site.clone(),
                weight: 1,
            });
            diagram.links.push(DiagramLink::new(
                id.clone(),
                resource,
                "declares".into(),
                Basis::Declaration,
                site,
            ));
        }
    }
    diagram.nodes.splice(..0, roots);
    compose::attach(states, &mut diagram);
    #[cfg(feature = "search")]
    http::attach(states, &mut diagram);
    typed::attach(states, &mut diagram);
    diagram
}

#[cfg(test)]
mod tests;
