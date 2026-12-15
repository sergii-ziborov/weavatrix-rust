mod agent;
mod architecture;
mod args;
mod build;
mod catalog;
mod ci;
mod diagram;
mod dify;
mod domain_walk;
mod graph;
mod health;
mod history;
// Library adapter. The MCP catalog does not dispatch it.
#[allow(dead_code)]
mod memory;
mod n8n;
mod node_match;
mod occurrence;
pub(crate) mod parallel;
mod perf;
mod semantic;
#[cfg(feature = "semantic")]
mod semantic_query;
pub mod service_map;
mod source;
mod syntax;
mod token_budget;
mod transport_contracts;
// Library adapter. The MCP catalog does not dispatch it.
#[allow(dead_code)]
mod vector;
mod visibility;
mod web3;
mod workflow;

pub use catalog::{ToolDefinition, ToolProfile, catalog, catalog_for_profile, server_instructions};
use catalog::{attach_repository_context, repository_context};
pub(crate) use catalog::{reject_unknown_arguments, require_valid_output_format};

pub(crate) use args::{
    arg_str, arg_u64, optional_bool, optional_str, optional_u64, repository_path,
    require_graph_precision, top_n,
};
pub(crate) use occurrence::ambiguous_label;
pub(crate) use visibility::{node_is_visible, node_path};

use crate::engine::{Weavatrix, display_root};
use blazingly_json::{Value, json};
use std::path::{Path, PathBuf};

/// Executes one bounded read-only repository tool.
///
/// # Errors
///
/// Returns invalid arguments, unavailable optional capabilities, or analysis
/// failures without mutating repository source.
#[allow(clippy::needless_pass_by_value)]
pub fn call(weavatrix: &mut Weavatrix, name: &str, arguments: Value) -> Result<Value, String> {
    weavatrix.prepare();
    require_valid_output_format(&arguments)?;
    catalog::reject_undeclared_arguments(name, &arguments)?;
    expect_repository(weavatrix, &arguments)?;
    if let Some(root) = scoped_repository(weavatrix, name, &arguments)? {
        let _envelope = token_budget::Envelope::hold(&arguments, || {
            let state = weavatrix.known_state(&root)?;
            Some(repository_context(state, name, &arguments))
        });
        let mut report = dispatch_scoped(weavatrix, &root, name, &arguments)?;
        token_budget::annotate_unapplied(name, &arguments, &mut report)?;
        if let Some(state) = weavatrix.known_state(&root) {
            attach_repository_context(state, name, &arguments, &mut report);
        }
        token_budget::finalize(&mut report);
        return Ok(report);
    }
    let _envelope = token_budget::Envelope::hold(&arguments, || {
        Some(repository_context(weavatrix.state(), name, &arguments))
    });
    let mut report = dispatch(weavatrix, name, &arguments)?;
    // A budget an operation cannot apply is reported, not refused: the answer
    // itself is never withheld.
    token_budget::annotate_unapplied(name, &arguments, &mut report)?;
    // Every answer names the repository it came from, so a caller can detect a
    // wrong active repository without a second round trip.
    attach_repository_context(weavatrix.state(), name, &arguments, &mut report);
    token_budget::finalize(&mut report);
    Ok(report)
}

/// Any tool except `open_repo` may name a child directory. The process pin
/// stays on the launch root.
fn scoped_repository(
    weavatrix: &mut Weavatrix,
    name: &str,
    args: &Value,
) -> Result<Option<PathBuf>, String> {
    if name == "open_repo" {
        return Ok(None);
    }
    let Some(requested) = optional_str(args, "repository")? else {
        return Ok(None);
    };
    let requested = requested.trim();
    if requested.is_empty() {
        return Ok(None);
    }
    let active = weavatrix.state().root().to_path_buf();
    let active = active.canonicalize().unwrap_or(active);
    let raw = Path::new(requested);
    let joined = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        active.join(raw)
    };
    let canonical = joined.canonicalize().map_err(|_| {
        format!(
            "repository {requested} is not a directory inside {}",
            display_root(&active)
        )
    })?;
    if !canonical.is_dir() {
        return Err(format!("repository {requested} is not a directory"));
    }
    if canonical != active && !canonical.starts_with(&active) {
        return Err(format!(
            "repository {requested} is outside the launch root {}",
            display_root(&active)
        ));
    }
    if canonical == active {
        return Ok(None);
    }
    weavatrix
        .ensure_repository_state(&canonical)
        .map_err(|error| error.to_string())?;
    Ok(Some(canonical))
}

fn dispatch_scoped(
    weavatrix: &mut Weavatrix,
    root: &Path,
    name: &str,
    arguments: &Value,
) -> Result<Value, String> {
    let state = weavatrix
        .known_state(root)
        .cloned()
        .ok_or_else(|| format!("child repository {} is not loaded", display_root(root)))?;
    let mut local = Weavatrix::from_state(state);
    let mut arguments = arguments.clone();
    if let Some(object) = arguments.as_object_mut() {
        object.remove("repository");
    }
    let report = dispatch(&mut local, name, &arguments)?;
    if name == "rebuild_graph" {
        weavatrix.store_child(local.state().clone());
    }
    Ok(report)
}

/// Fails fast when the caller names the repository it expects and this
/// process is targeting a different one. A stateful server that silently
/// answers about the previously opened repository produces confidently wrong
/// evidence, which is worse than an error.
fn expect_repository(weavatrix: &Weavatrix, args: &Value) -> Result<(), String> {
    let Some(expected) = optional_str(args, "expected_repository")? else {
        return Ok(());
    };
    let active = weavatrix.state().root();
    let canonical = std::path::Path::new(expected).canonicalize().ok();
    if canonical.as_deref() == Some(active) {
        return Ok(());
    }
    let folder = |path: &std::path::Path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
    };
    if folder(std::path::Path::new(expected)) == folder(active) {
        return Ok(());
    }
    Err(format!(
        "active repository is {}, not the expected {expected}. This process answers about its launch root. Relaunch it on the expected repository. open_repo changes that root only when the process was started with --allow-retarget",
        display_root(active)
    ))
}

fn closed_library_tool(name: &str) -> String {
    let (crate_name, inputs) = match name {
        "vector_search" => (
            "weavatrix-search-vector",
            "the numeric query and the vectors to search",
        ),
        "seo_link_suggestions" => ("weavatrix-semantic", "page profiles and their vectors"),
        "memory_context" => ("weavatrix-memory", "an event journal and a context request"),
        _ => ("its library crate", "caller-supplied inputs"),
    };
    format!(
        "{name} is not an MCP tool. It uses only {inputs}. Call it from the {crate_name} crate in a product that already has those inputs. semantic_link remains the repository tool for a phrase or for caller-supplied embeddings over the code graph."
    )
}

fn dispatch(weavatrix: &mut Weavatrix, name: &str, arguments: &Value) -> Result<Value, String> {
    if name == "trace_api_contract" {
        return workflow::trace_api_cached(weavatrix, arguments);
    }
    if name == "rebuild_graph" {
        return graph::rebuild(weavatrix, arguments);
    }
    if name == "open_repo" {
        return graph::open_repository(weavatrix, arguments);
    }
    let state = weavatrix.state();
    match name {
        "graph_stats" => graph::stats(state, arguments),
        "get_node" => graph::get_node(state, arguments),
        "get_neighbors" => graph::neighbors(state, arguments),
        "query_graph" => graph::query(state, arguments),
        "god_nodes" => graph::hubs(state, arguments),
        "shortest_path" => graph::path(state, arguments),
        "get_dependents" => graph::dependents(state, arguments),
        "change_impact" => workflow::change_impact(state, arguments),
        "map_stacktrace" => workflow::map_stacktrace(state, arguments),
        "select_tests" => workflow::select_tests(state, arguments),
        "git_history" => history::history(state, arguments),
        "git_read_blob" => history::read_blob(state, arguments),
        "cross_repo_git" => history::cross_repo(state, arguments),
        "git_fetch" => history::fetch(state, arguments),
        "verified_change" => workflow::verified_change(state, arguments),
        "get_community" | "list_communities" => graph::communities(state, arguments),
        "search_code" => source::search(state, arguments),
        "read_source" => source::read_source(state, arguments),
        "inspect_symbol" => source::inspect(state, arguments),
        "go_to_definition" => occurrence::go_to_definition(state, arguments),
        "find_references" => occurrence::find_references(state, arguments),
        "context_bundle" => source::context(state, arguments),
        "find_duplicates" => health::duplicates(state, arguments),
        "find_dead_code" => health::dead_code(state, arguments),
        "run_audit" => health::audit(state, arguments),
        "coverage_map" => health::coverage(state, arguments),
        "hot_path_review" => health::hot_paths(state, arguments),
        "perf_attribution" => perf::attribution(state, arguments),
        "module_map" => graph::module_map(state, arguments),
        "build_graph" => build::build_graph(state, arguments),
        "list_endpoints" => graph::endpoints(state, arguments),
        "trace_endpoint" => graph::trace_endpoint(state, arguments),
        "graph_diff" => history::graph_diff(state, arguments),
        "get_architecture_contract" => architecture::contract(state, arguments),
        "architecture_inventory" => architecture::inventory(state, arguments),
        "ci_restrictions" => ci::restrictions(state, arguments),
        "ci_protection" => ci::protection(state, arguments),
        "explain_restriction" => ci::explain(state, arguments),
        "prepare_change" => architecture::prepare(state, arguments),
        "verify_architecture" => architecture::verify(state, arguments),
        "verify_capabilities" => architecture::verify_capabilities(state, arguments),
        "explain_architecture_violation" => architecture::explain(state, arguments),
        "propose_architecture_exception" => architecture::propose_exception(state, arguments),
        "semantic_link" => semantic::semantic_link(state, arguments),
        "vector_search" | "seo_link_suggestions" | "memory_context" => {
            Err(closed_library_tool(name))
        }
        "n8n_inventory" => n8n::inventory(state, arguments),
        "n8n_trace" => n8n::trace(state, arguments),
        "n8n_context" => n8n::context(state, arguments),
        "dify_inventory" => dify::inventory(state, arguments),
        "dify_trace" => dify::trace(state, arguments),
        "dify_context" => dify::context(state, arguments),
        "agent_inventory" => agent::inventory(state, arguments),
        "agent_trace" => agent::trace(state, arguments),
        "agent_context" => agent::context(state, arguments),
        "agent_change_impact" => agent::change_impact(state, arguments),
        "diagram_inventory" => diagram::inventory(state, arguments),
        "diagram_trace" => diagram::trace(state, arguments),
        "diagram_context" => diagram::context(state, arguments),
        "web3_inventory" => web3::inventory(state, arguments),
        "web3_trace" => web3::trace(state, arguments),
        "web3_impact" => web3::impact(state, arguments),
        "web3_context" => web3::context(state, arguments),
        "list_known_repos" => Ok(json!({
            "repositories": weavatrix.known_roots().map(display_root).collect::<Vec<_>>(),
        })),
        _ => Err(format!("unknown tool: {name}")),
    }
}
