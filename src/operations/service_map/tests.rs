
use super::*;
use crate::engine::Weavatrix;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("service-map-{}-{sequence}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, text: &str) {
        let target = self.0.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn compose_and_nested_modules_use_local_evidence() {
    let fixture = Fixture::new();
    fixture.write("compose.yml", "services:\n  api:\n    build: ./service\n    depends_on: [database]\n  database:\n    image: mongo:7\n");
    fixture.write(
        "service/src/http/server.ts",
        "import { load } from '../data/store';\nexport function handler() { return load(); }\n",
    );
    fixture.write(
        "service/src/data/store.ts",
        "export function load() { return 42; }\n",
    );
    let engine = Weavatrix::open(&fixture.0).unwrap();
    let workspace = workspace_map(&[engine.state()]);
    let api = workspace
        .nodes
        .iter()
        .find(|node| node.title == "api")
        .unwrap();
    let database = workspace
        .nodes
        .iter()
        .find(|node| node.title == "database")
        .unwrap();
    assert_eq!(database.kind, "data store");
    let scope = api.scope.as_ref().unwrap();
    assert_eq!(scope.directory, "service");
    assert!(workspace.links.iter().any(|edge| edge.from == api.id
        && edge.to == database.id
        && edge.basis == Basis::Declaration
        && edge.sites[0].file == "compose.yml"));
    let modules = module_map(engine.state().snapshot(), scope);
    let src = modules
        .nodes
        .iter()
        .find(|node| node.title == "src")
        .unwrap();
    let inner = module_map(engine.state().snapshot(), src.scope.as_ref().unwrap());
    assert!(
        inner
            .links
            .iter()
            .any(|edge| edge.from == "service/src/http"
                && edge.to == "service/src/data"
                && edge.label == "imports")
    );
    let file = module_map(
        engine.state().snapshot(),
        &Scope {
            repository: 0,
            directory: "service/src/http/server.ts".into(),
        },
    );
    assert!(file.nodes.iter().any(|node| node.title == "handler"));
    assert!(file.links.iter().any(|edge| edge.label == "calls"));
}

#[test]
fn shared_grpc_schemas_do_not_imply_call_direction() {
    let fixture = Fixture::new();
    let proto = "syntax = \"proto3\";\npackage shop;\nservice Inventory { rpc Get(Request) returns (Reply); }\nmessage Request {}\nmessage Reply {}\n";
    fixture.write("producer/service.proto", proto);
    fixture.write("consumer/service.proto", proto);
    let producer = Weavatrix::open(fixture.0.join("producer")).unwrap();
    let consumer = Weavatrix::open(fixture.0.join("consumer")).unwrap();
    let map = workspace_map(&[producer.state(), consumer.state()]);
    let links = map
        .links
        .iter()
        .filter(|edge| edge.basis == Basis::Contract)
        .collect::<Vec<_>>();
    assert_eq!(links.len(), 1);
    assert!(!links[0].directed);
    assert_eq!(links[0].sites.len(), 2);
}

#[cfg(feature = "search")]
#[test]
fn routes_require_source_calls_and_unique_repo_matches() {
    let fixture = Fixture::new();
    let service = "import express from 'express';\nconst app = express();\napp.get('/api/items', handler);\nfunction handler() {}\n";
    fixture.write("api/server.js", service);
    fixture.write("other/server.js", service);
    fixture.write(
        "client/web.js",
        "export function items() { return fetch('/api/items'); }\n",
    );
    let api = Weavatrix::open(fixture.0.join("api")).unwrap();
    let client = Weavatrix::open(fixture.0.join("client")).unwrap();
    let other = Weavatrix::open(fixture.0.join("other")).unwrap();
    let workspace = workspace_map(&[api.state(), client.state()]);
    let edge = workspace
        .links
        .iter()
        .find(|edge| edge.basis == Basis::RouteMatch)
        .unwrap();
    assert_eq!(edge.label, "GET /api/items");
    assert_eq!(edge.from, "repo:1");
    assert_eq!(edge.to, "repo:0");
    assert!(
        edge.sites
            .iter()
            .any(|site| site.file == "web.js" && site.line == 1)
    );
    let workspace = workspace_map(&[api.state(), client.state(), other.state()]);
    assert!(
        !workspace
            .links
            .iter()
            .any(|edge| edge.basis == Basis::RouteMatch)
    );
    assert!(
        workspace
            .notes
            .iter()
            .any(|note| note.contains("more than one repository"))
    );
}
