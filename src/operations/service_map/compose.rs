use super::{Basis, Diagram, DiagramLink, DiagramNode, Scope, Site, repository_id};
use crate::RepositoryState;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use yaml_rust2::{Yaml, YamlLoader};

pub(super) fn attach(states: &[&RepositoryState], diagram: &mut Diagram) {
    for (repository, state) in states.iter().enumerate() {
        let paths = state.evidence().paths().filter(|path| {
            matches!(
                path.rsplit('/').next().unwrap_or(path),
                "compose.yaml" | "compose.yml" | "docker-compose.yml" | "docker-compose.yaml"
            )
        });
        for path in paths {
            let Some(text) = state.evidence().text(path) else {
                continue;
            };
            match YamlLoader::load_from_str(text) {
                Ok(documents) => {
                    for doc in documents {
                        add_file(states, diagram, repository, path, text, &doc);
                    }
                }
                Err(_) => diagram
                    .notes
                    .push(format!("{path}: Compose YAML could not be read.")),
            }
        }
    }
}

fn add_file(
    states: &[&RepositoryState],
    diagram: &mut Diagram,
    repository: usize,
    path: &str,
    text: &str,
    doc: &Yaml,
) {
    let Some(services) = doc["services"].as_hash() else {
        return;
    };
    let mut ids = BTreeMap::new();
    for (key, service) in services {
        let Some(name) = key.as_str() else { continue };
        let image = service["image"].as_str().unwrap_or_default();
        let scope = build_scope(states, repository, path, service);
        let site = Site {
            repository,
            file: path.into(),
            line: key_line(text, name),
        };
        if let Some(root) = scope.as_ref().filter(|scope| scope.directory.is_empty())
            && let Some(node) = diagram.nodes.get_mut(root.repository)
            && node.title == name
            && node.site.is_none()
        {
            node.kind = image_kind(image).into();
            node.site = Some(site.clone());
            ids.insert(name, (node.id.clone(), site));
            continue;
        }
        let id = format!("compose:{repository}:{path}:{name}");
        diagram.nodes.push(DiagramNode {
            id: id.clone(),
            title: name.into(),
            kind: image_kind(image).into(),
            subtitle: if image.is_empty() {
                "Compose service".into()
            } else {
                image.into()
            },
            scope,
            site: Some(site.clone()),
            weight: 1,
        });
        ids.insert(name, (id, site));
    }
    for (key, service) in services {
        let Some((from, site)) = key.as_str().and_then(|name| ids.get(name)) else {
            continue;
        };
        let dependencies = &service["depends_on"];
        let names = match dependencies {
            Yaml::Array(items) => items.iter().filter_map(Yaml::as_str).collect::<Vec<_>>(),
            Yaml::Hash(items) => items.keys().filter_map(Yaml::as_str).collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        for name in names {
            if let Some((to, _)) = ids.get(name) {
                diagram.links.push(DiagramLink::new(
                    from.clone(),
                    to.clone(),
                    "depends on".into(),
                    Basis::Declaration,
                    Some(site.clone()),
                ));
            }
        }
        if let Some(scope) = diagram
            .nodes
            .iter()
            .find(|node| &node.id == from)
            .and_then(|node| node.scope.as_ref())
            && *from != repository_id(scope.repository)
        {
            diagram.links.push(DiagramLink::new(
                from.clone(),
                repository_id(scope.repository),
                "builds from".into(),
                Basis::Declaration,
                Some(site.clone()),
            ));
        }
    }
}

fn build_scope(
    states: &[&RepositoryState],
    repository: usize,
    file: &str,
    service: &Yaml,
) -> Option<Scope> {
    let build = &service["build"];
    let context = build.as_str().or_else(|| build["context"].as_str())?;
    if context.contains("${") || context.contains("://") || Path::new(context).is_absolute() {
        return None;
    }
    let directory = Path::new(file).parent().unwrap_or(Path::new(""));
    let real = states[repository]
        .root()
        .join(directory)
        .join(context)
        .canonicalize()
        .ok()?;
    let (repo, relative) = states
        .iter()
        .enumerate()
        .filter_map(|(repo, state)| {
            real.strip_prefix(state.root())
                .ok()
                .map(|path| (repo, path))
        })
        .min_by_key(|(_, path)| path.components().count())?;
    Some(Scope {
        repository: repo,
        directory: path_label(relative),
    })
}

fn path_label(path: &Path) -> String {
    path.components()
        .map(|part| {
            PathBuf::from(part.as_os_str())
                .to_string_lossy()
                .into_owned()
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn image_kind(image: &str) -> &'static str {
    let name = image.rsplit('/').next().unwrap_or_default();
    let name = name.split([':', '@']).next().unwrap_or_default();
    match name {
        "postgres" | "mysql" | "mariadb" | "mongo" | "mongodb" | "clickhouse-server" | "redis" => {
            "data store"
        }
        "kafka" | "rabbitmq" | "nats" | "redpanda" => "message broker",
        "keycloak" => "identity",
        _ => "service",
    }
}

fn key_line(text: &str, key: &str) -> u32 {
    text.lines()
        .position(|line| {
            line.split_once(':')
                .is_some_and(|(name, _)| name.trim().trim_matches(['\'', '"']) == key)
        })
        .map_or(1, |index| u32::try_from(index + 1).unwrap_or(u32::MAX))
}
