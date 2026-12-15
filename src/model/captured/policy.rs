use std::{collections::BTreeSet, path::Path};
use weavatrix_scan::ScanReport;

const MAX_WALKED_CONFIGS: usize = 500;

const PROBED_NAMES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "package.json",
    "pnpm-workspace.yaml",
    "lerna.json",
    "go.mod",
    "go.sum",
    "go.work",
    "pyproject.toml",
    "turbo.json",
    "nx.json",
];

pub(super) fn candidates(root: &Path, scan: &ScanReport) -> BTreeSet<String> {
    let mut candidates = BTreeSet::from([
        ".gitignore".to_owned(),
        ".weavatrix/architecture.json".to_owned(),
    ]);
    let mut directories = BTreeSet::from([String::new()]);
    for file in &scan.files {
        let relative = file.relative.replace('\\', "/");
        if should_capture_scanned(&relative) {
            candidates.insert(relative.clone());
        }
        let mut parent = Path::new(&relative).parent();
        while let Some(path) = parent {
            directories.insert(path.to_string_lossy().replace('\\', "/"));
            parent = path.parent();
        }
    }
    for directory in directories {
        for name in PROBED_NAMES {
            candidates.insert(join(&directory, name));
        }
    }
    let mut walked = 0;
    collect_tree(root, &root.join(".github"), &mut candidates, &mut walked);
    collect_tree(root, &root.join("scripts"), &mut candidates, &mut walked);
    candidates
}

fn collect_tree(
    root: &Path,
    directory: &Path,
    candidates: &mut BTreeSet<String>,
    walked: &mut usize,
) {
    if *walked >= MAX_WALKED_CONFIGS || !directory.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        if *walked >= MAX_WALKED_CONFIGS {
            return;
        }
        *walked += 1;
        let path = entry.path();
        if path.is_dir() {
            collect_tree(root, &path, candidates, walked);
        } else if let Some(relative) = relative(root, &path)
            && should_capture_scanned(&relative)
        {
            candidates.insert(relative);
        }
    }
}

fn should_capture_scanned(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let source_extension = Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| matches!(extension, "go" | "py" | "rs"));
    PROBED_NAMES.contains(&name)
        || is_compose(path)
        || source_extension
        || name.starts_with("tsconfig")
            && Path::new(name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        || path.starts_with(".github/")
        || path.starts_with("scripts/")
        || path.starts_with("tests/architecture/")
        || matches!(
            name,
            "rustfmt.toml" | ".rustfmt.toml" | "clippy.toml" | ".clippy.toml"
        )
}

fn relative(root: &Path, path: &Path) -> Option<String> {
    Some(path.strip_prefix(root).ok()?.to_str()?.replace('\\', "/"))
}

fn join(directory: &str, name: &str) -> String {
    if directory.is_empty() {
        name.to_owned()
    } else {
        format!("{directory}/{name}")
    }
}

/// Compose files are the source of declared workspace service dependencies.
pub(crate) fn is_compose(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    matches!(
        name,
        "compose.yaml" | "compose.yml" | "docker-compose.yaml" | "docker-compose.yml"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanned_capture_policy_includes_p2_inputs_and_verifier_sources() {
        assert!(should_capture_scanned("packages/a/Cargo.toml"));
        assert!(should_capture_scanned("packages/a/tsconfig.build.json"));
        assert!(should_capture_scanned(".github/workflows/ci.yml"));
        assert!(should_capture_scanned("src/lib.rs"));
        assert!(!should_capture_scanned("src/app.js"));
    }
}
