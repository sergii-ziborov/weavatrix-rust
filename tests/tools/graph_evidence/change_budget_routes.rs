use crate::language_fixture::Fixture;
use crate::support::GitFixture;
use blazingly_json::json;
use weavatrix_rust::{Weavatrix, tools};

#[test]
fn change_impact_budget_drops_changed_file_rows_before_any_production_dependent() {
    use std::fmt::Write;

    let fixture = Fixture::new();
    fixture.write("src/subject.js", "export function subject() { return 1; }");
    let mut callers = String::from("import {subject} from './subject.js';\n");
    for index in 0..12 {
        writeln!(
            callers,
            "export function caller{index}() {{ return subject(); }}"
        )
        .unwrap();
    }
    fixture.write("src/callers.js", &callers);
    let mut files = vec![json!("src/subject.js")];
    for index in 0..80 {
        let path = format!("src/unrelated_module_with_a_long_name_{index}.js");
        fixture.write(&path, "// no declarations\n");
        files.push(json!(path));
    }
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    let args = json!({"files": files, "max_nodes": 40, "max_changed_symbols": 20});
    let full = tools::call(&mut engine, "change_impact", args.clone()).unwrap();
    let dependents = full["impacted_nodes"].as_array().unwrap().len();
    assert!(dependents >= 12, "{full}");
    let rows = full["changed_files"].as_array().unwrap().len();
    assert!(rows > 40, "{full}");
    let mut budgeted = args;
    budgeted["token_budget"] = json!(2_000);
    let trimmed = tools::call(&mut engine, "change_impact", budgeted).unwrap();
    assert!(
        trimmed["changed_files"].as_array().unwrap().len() < rows,
        "{trimmed}"
    );
    assert_eq!(
        trimmed["impacted_nodes"].as_array().unwrap().len(),
        dependents,
        "{trimmed}"
    );
    assert_eq!(trimmed["impacted_nodes_truncated"], false, "{trimmed}");
    assert_eq!(trimmed["token_budget"]["fit"], true, "{trimmed}");
    // The room the dependents leave is given back to the changed-file rows.
    assert!(
        !trimmed["changed_files"].as_array().unwrap().is_empty(),
        "{trimmed}"
    );
}

#[test]
fn change_impact_budget_trims_edited_symbols_instead_of_failing() {
    use std::fmt::Write;

    let fixture = Fixture::new();
    let mut subject = String::new();
    for index in 0..300 {
        writeln!(
            subject,
            "export function function_with_a_long_name_{index}() {{ return {index}; }}"
        )
        .unwrap();
    }
    fixture.write("src/subject.js", &subject);
    fixture.write(
        "src/user.js",
        "import {function_with_a_long_name_0} from './subject.js';\n\
         export function user() { return function_with_a_long_name_0(); }\n",
    );
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    for budget in [1_000, 3_000] {
        let report = tools::call(
            &mut engine,
            "change_impact",
            json!({"files": ["src/subject.js"], "max_changed_symbols": 300, "token_budget": budget}),
        )
        .unwrap();
        let kept = report["changed_symbols"].as_array().unwrap().len();
        assert!((1..300).contains(&kept), "{budget}: {report}");
        assert_eq!(report["changed_symbols_total"], 300, "{budget}: {report}");
        assert_eq!(
            report["changed_symbols_truncated"], true,
            "{budget}: {report}"
        );
        assert_eq!(report["token_budget"]["fit"], true, "{budget}: {report}");
    }
}

#[test]
fn plan_follows_a_direct_route_value_registered_for_any_method() {
    let fixture = GitFixture::new();
    fixture.write(
        "src/service.js",
        "export function save() { return 'old'; }\n",
    );
    fixture.write(
        "src/server.js",
        "import { save } from './service.js';\nfunction health() { return save(); }\n\
         export const start = () => Bun.serve({routes: {'/health': health}});\n",
    );
    fixture.write(
        "tests/health.e2e.js",
        "import {it} from 'bun:test';\nit('case', async () => { await fetch('http://127.0.0.1:8123/health'); });\n",
    );
    fixture.commit("baseline");
    fixture.write(
        "src/service.js",
        "export function save() { return 'new'; }\n",
    );
    fixture.commit("changed service");
    let mut engine = Weavatrix::open(&fixture.root).unwrap();
    let report = tools::call(
        &mut engine,
        "select_tests",
        json!({"detail":"plan", "base_ref":"HEAD~1", "head_ref":"HEAD"}),
    )
    .unwrap();
    let paths = report["tests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, ["tests/health.e2e.js"], "{report}");
    assert_eq!(
        report["tests"][0]["http_witnesses"][0]["route"], "/health",
        "{report}"
    );
}
