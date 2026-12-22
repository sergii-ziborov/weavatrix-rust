use super::handlers::{labels, trace};
use crate::tool_fixture::Fixture;
use blazingly_json::json;
use weavatrix_rust::Weavatrix;

#[test]
fn method_entries_bind_their_own_callbacks_and_share_the_binding_with_api_trace() {
    let backend = Fixture::new();
    backend.write(
        "src/routes.js",
        "import handlers from './handlers.js';\n\
         const timeout = (handler) => (req, server) => { server.timeout(req, 10); return handler(req); };\n\
         const opaque = (handler) => () => null;\n\
         function unrelated() {}\n\
         const routes = () => ({\n\
           '/items/:id': {\n\
             GET: handlers.read,\n\
             PUT: timeout(handlers.update),\n\
             POST: opaque(handlers.read),\n\
             DELETE: handlers.privateHandler,\n\
           },\n\
           '/other': { GET: unrelated },\n\
         });\n\
         Bun.serve({routes: routes()});\n",
    );
    backend.write(
        "src/handlers.js",
        "import { save, load } from './db.js';\n\
         const handle = (fn, context) => async (req) => { try { return await fn(req); } catch {} };\n\
         const updateItem = handle(async (req) => { return save(req); }, 'update');\n\
         function read(req) { return load(req); }\n\
         function privateHandler() {}\n\
         export default {read, update: updateItem};\n",
    );
    backend.write(
        "src/db.js",
        "export function save() {}\nexport function load() {}\n",
    );
    let mut engine = Weavatrix::open(&backend.root).unwrap();
    let put = trace(
        &mut engine,
        json!({"path": "/items/:id", "method": "PUT", "handler_file": "src/handlers.js"}),
    );
    assert_eq!(put["state"], "COMPLETE", "{put}");
    assert_eq!(put["handler"]["resolution"], "route_table_binding", "{put}");
    assert!(labels(&put).contains(&"updateItem"), "{put}");
    assert!(labels(&put).contains(&"save"), "{put}");
    for label in ["routes", "unrelated", "load", "read"] {
        assert!(!labels(&put).contains(&label), "{put}");
    }
    assert!(
        put["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|edge| edge["kind"] == "handled_by")
    );
    let get = trace(&mut engine, json!({"path": "/items/:id", "method": "GET"}));
    assert!(labels(&get).contains(&"load"), "{get}");
    assert!(!labels(&get).contains(&"save"), "{get}");
    for method in ["POST", "DELETE"] {
        let unknown = trace(&mut engine, json!({"path": "/items/:id", "method": method}));
        assert_eq!(unknown["state"], "INCOMPLETE", "{unknown}");
        assert_eq!(unknown["handler"]["resolution"], "unresolved", "{unknown}");
        assert!(!labels(&unknown).contains(&"read"), "{unknown}");
    }

    #[cfg(feature = "search")]
    {
        let client = Fixture::new();
        client.write("web.js", "fetch('/items/42', {method: 'PUT'});\n");
        let api = weavatrix_rust::tools::call(
            &mut engine,
            "trace_api_contract",
            json!({
                "backend": backend.root, "clients": [client.root], "transport": "http",
                "method": "PUT", "path": "/items/:id", "changed_files": ["src/handlers.js"]
            }),
        )
        .unwrap();
        assert_eq!(api["matches_total"], 1, "{api}");
    }
}

#[test]
fn bun_inventory_retains_aliases_and_shorthand_registrations() {
    let fixture = Fixture::new();
    fixture.write(
        "app.js",
        "function primary() {}\nfunction alias() {}\nfunction ready() {}\n\
         const unrelated = {'/decoy': ready};\n\
         const buildRoutes = () => ({\n\
           '/items': { GET: primary },\n\
           '/items/': { GET: alias },\n\
           '/ready': ready,\n\
           '/disabled': false,\n\
         });\n\
         Bun.serve({routes: buildRoutes()});\n\
         Bun.serve({routes: {'/live': () => new Response('ok')}});\n",
    );
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    let report = weavatrix_rust::tools::call(&mut engine, "list_endpoints", json!({})).unwrap();
    assert_eq!(report["endpoints_total"], 4, "{report}");
    for (path, method, handler) in [
        ("/items", "GET", "primary"),
        ("/items/", "GET", "alias"),
        ("/ready", "ANY", "ready"),
    ] {
        let result = trace(&mut engine, json!({"path": path, "method": method}));
        assert_eq!(
            result["handler"]["resolution"], "route_table_binding",
            "{result}"
        );
        assert!(labels(&result).contains(&handler), "{result}");
    }

    #[cfg(feature = "search")]
    {
        let client = Fixture::new();
        client.write("web.js", "fetch('/items');\nfetch('/items/?limit=1');\n");
        let api = weavatrix_rust::tools::call(
            &mut engine,
            "trace_api_contract",
            json!({"backend": fixture.root, "clients": [client.root], "transport": "http", "path": "/items/"}),
        )
        .unwrap();
        assert_eq!(api["matches_total"], 1, "{api}");
        assert!(api.to_string().contains("/items/"), "{api}");
        assert!(!api.to_string().contains("fetch('/items');"), "{api}");
    }
}

#[test]
fn route_table_function_values_trace_their_calls_and_a_direct_value_serves_any_method() {
    let fixture = Fixture::new();
    fixture.write("src/store.js", "export function count() { return 1; }\n");
    fixture.write(
        "src/server.js",
        "import { count } from './store.js';\n\
         Bun.serve({\n  routes: {\n\
           '/api/inline': {\n    GET: async (req) => Response.json(count()),\n  },\n\
           '/api/direct': async (req) => Response.json(count()),\n\
         },\n});\n",
    );
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    for (path, method) in [("/api/inline", "GET"), ("/api/direct", "GET")] {
        let report = trace(&mut engine, json!({"path": path, "method": method}));
        assert_eq!(report["state"], "COMPLETE", "{report}");
        assert_eq!(
            report["handler"]["resolution"], "inline_function",
            "{report}"
        );
        assert!(labels(&report).contains(&"count"), "{report}");
    }
}

#[test]
fn an_exact_method_route_outranks_an_any_route_on_the_same_path() {
    let fixture = Fixture::new();
    fixture.write(
        "src/store.js",
        "function count() { return 2; }\nmodule.exports = { count };\n",
    );
    fixture.write(
        "src/app.js",
        "const express = require('express');\n\
         const { count } = require('./store');\n\
         const app = express();\n\
         function auth(req, res, next) { next(); }\n\
         function listUsers(req, res) { res.json([count()]); }\n\
         app.use('/api/users', auth);\n\
         app.get('/api/users', listUsers);\n\
         app.all('/api/health', listUsers);\n\
         module.exports = app;\n",
    );
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    let report = trace(&mut engine, json!({"path": "/api/users", "method": "GET"}));
    assert_eq!(report["state"], "COMPLETE", "{report}");
    assert_eq!(report["endpoint"]["label"], "GET /api/users", "{report}");
    // An ANY route with no exact-method sibling still answers the filter.
    let health = trace(&mut engine, json!({"path": "/api/health", "method": "GET"}));
    assert_eq!(health["state"], "COMPLETE", "{health}");
}

#[cfg(feature = "search")]
#[test]
fn one_registration_with_two_slash_spellings_is_one_contract() {
    let backend = Fixture::new();
    backend.write(
        "api/main.py",
        "from fastapi import FastAPI\napp = FastAPI()\n\n@app.get(\"/items/\")\ndef list_items():\n    return []\n",
    );
    backend.write(
        "api/server.js",
        "const express = require('express');\nconst app = express();\n\
         app.get('/orders/', function listOrders(req, res) { res.json([]); });\n",
    );
    let client = Fixture::new();
    client.write(
        "web/client.js",
        "export async function load() {\n  const a = await fetch('/items');\n  const b = await fetch('/orders');\n  return [a, b];\n}\n",
    );
    let mut engine = Weavatrix::open(&backend.root).unwrap();
    let api = weavatrix_rust::tools::call(
        &mut engine,
        "trace_api_contract",
        json!({"backend": backend.root, "clients": [client.root], "transport": "http"}),
    )
    .unwrap();
    assert_eq!(api["http"]["totals"]["matches"], 2, "{api}");
    assert_eq!(api["http"]["totals"]["callsites"], 2, "{api}");
    assert_eq!(api["http"]["totals"]["unmatched_endpoints"], 0, "{api}");
}
