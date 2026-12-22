//! Which registration is traced: an ambiguous `handler_file` is refused, and
//! a route written by test code is never passed off as production.

use super::handlers::{labels, trace};
use crate::tool_fixture::Fixture;
use blazingly_json::json;
use weavatrix_rust::{Weavatrix, tools};

#[test]
fn ambiguous_handler_file_suffix_is_an_error_listing_candidates() {
    let fixture = Fixture::new();
    for (path, value) in [
        ("src/AppConfig/Settings.js", 1),
        ("src/Legacy/Settings.js", 2),
    ] {
        fixture.write(
            path,
            &format!(
                "export function getSettings() {{ return {value}; }}\nrouter.get('/api/settings', getSettings);\n"
            ),
        );
    }
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    let error = tools::call(
        &mut engine,
        "trace_endpoint",
        json!({"path": "/api/settings", "method": "GET", "handler_file": "Settings.js"}),
    )
    .unwrap_err();
    assert!(
        error.contains("src/AppConfig/Settings.js") && error.contains("src/Legacy/Settings.js"),
        "{error}"
    );

    let picked = trace(
        &mut engine,
        json!({"path": "/api/settings", "method": "GET", "handler_file": "Legacy/Settings.js"}),
    );
    assert_eq!(picked["state"], "COMPLETE", "{picked}");
    assert_eq!(picked["query"]["handler_file"], "Legacy/Settings.js");
    assert!(
        picked["handler"]["ids"][0]
            .as_str()
            .is_some_and(|id| id.contains("src/Legacy/Settings.js")),
        "{picked}"
    );
}

#[test]
fn route_string_inside_a_test_function_is_flagged_test_sourced() {
    let fixture = Fixture::new();
    fixture.write(
        "src/frameworks.rs",
        "#[test]\nfn detects_fastapi() {\n    let api = \"from fastapi import FastAPI\\n@app.get('/health')\\ndef health(): pass\";\n    assert!(!api.is_empty());\n}\n",
    );
    // A hidden test file writing the same string is not a second candidate.
    fixture.write(
        "tests/fixture.rs",
        "#[test]\nfn again() {\n    let api = \"from fastapi import FastAPI\\n@app.get('/health')\";\n    assert!(!api.is_empty());\n}\n",
    );
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    let report = trace(
        &mut engine,
        json!({"path": "/health", "method": "GET", "include_classified": true}),
    );
    assert_ne!(report["state"], "AMBIGUOUS", "{report}");
    assert_eq!(report["test_sourced"], true, "{report}");
    assert_eq!(
        report["handler"]["registered_at"],
        json!(["src/frameworks.rs:3"]),
        "{report}"
    );
    assert!(
        report["note"]
            .as_str()
            .is_some_and(|note| note.contains("test-sourced")),
        "{report}"
    );
}

#[test]
fn production_registration_wins_over_a_test_one() {
    let fixture = Fixture::new();
    fixture.write(
        "src/server.js",
        "function health() { return 'ok'; }\nrouter.get('/health', health);\n",
    );
    fixture.write(
        "test/server.test.js",
        "function fakeHealth() { return 'stub'; }\nrouter.get('/health', fakeHealth);\n",
    );
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    let report = trace(
        &mut engine,
        json!({"path": "/health", "method": "GET", "include_tests": true}),
    );
    assert_eq!(report["state"], "COMPLETE", "{report}");
    assert_eq!(report["test_sourced"], false, "{report}");
    assert_eq!(labels(&report), ["GET /health", "health"], "{report}");
}
