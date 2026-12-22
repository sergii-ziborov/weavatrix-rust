# weavatrix-rust

<img src="https://weavatrix.com/assets/weavatrix-mark.png" alt="Weavatrix" width="64" height="64">

[![CI](https://github.com/sergii-ziborov/weavatrix-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/sergii-ziborov/weavatrix-rust/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/weavatrix-rust.svg)](https://crates.io/crates/weavatrix-rust)
[![docs.rs](https://docs.rs/weavatrix-rust/badge.svg)](https://docs.rs/weavatrix-rust)
[![MSRV](https://img.shields.io/badge/MSRV-1.89.0-orange.svg)](https://www.rust-lang.org/)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/sergii-ziborov/weavatrix-rust/blob/main/LICENSE)

The protocol-independent evidence engine of the [Weavatrix ecosystem](https://weavatrix.com/ecosystem); MCP remains in the separate `weavatrix` product.

The Rust library builds a graph of files, symbols and their relationships.
A `Snapshot` records source spans and extractor information so a caller can
inspect the evidence behind a result. The CLI uses the same engine.

Version 2.17.23 exposes [66 operations](#operations) in the default full
build. Rust callers pass an operation name and JSON arguments to
`operations::call`. For example, use `go_to_definition` with a `label`
to locate a declaration, then `find_references` to inspect its callers.
The separate [MCP host](https://github.com/sergii-ziborov/weavatrix)
1.17.20 bundles engine 2.17.18. The two versions share operation names,
but arguments and results can differ across releases.

[Operation reference](#how-to-call-each-operation) · [Engine benchmark](docs/benchmarks.md)

Use it to:

- embed repository analysis in a Rust application;
- serialize a `Snapshot` for CI, indexing, or review;
- identify changed declarations by a content-safe symbol fingerprint and retain
  parser-proven `exported` evidence for public-surface consumers;
- run 66 bounded operations in the default full build;
- enforce the current v1 architecture contract foundation;
- hang a measured LCOV / Istanbul / Tarpaulin / LLVM report onto the same
  graph with `coverage_map` (the crate does not run the tests);
- power the separate `weavatrix` MCP product.

### What the new domains actually answer

These are the questions the crate now closes with typed evidence, not a
grep hit or a green checkbox:

| Ask | Operation | Honest limit |
| --- | --- | --- |
| Will this MCP schema still accept yesterday’s request? | `agent_change_impact` | Supported-subset proof only. Unsupported keywords stay `undetermined`. Duplicate tool labels are `ambiguous-identity`. Skill hits are declared `allowed-tools`, not proven calls. |
| Who calls this ABI after an event layout change? | `web3_impact` | Consumers stay on the paired artifact files. A missing candidate is `missing_input`, not `MEMBER_REMOVED`. Comment properties inside a call are not the callee. |
| Who reads this field in an exported n8n workflow? | `n8n_trace` / `n8n_context` | Array documents keep `/0/nodes/…` pointers. Secrets stay off the graph. |
| Which Dify nodes consume `start_node.query`? | `dify_trace` | Conversation variables are directed edges, not string presence. |
| Does this Mermaid arrow prove a code call? | `diagram_*` | Arrows are `declared_architecture`, never `Calls`. They do not clear dead code. |
| Does `.weavatrix/architecture.json` still hold? | `verify_architecture` | Unknown rules fail closed. Transitive hits include the path that crossed the boundary. |
| Which CI checks are declared for this change? | `ci_restrictions` / `explain_restriction` | Local GitHub Actions and literal commands only. Applicability can be unknown; no run or remote merge rule is inferred. |

> This crate is an engine, not an MCP server. Protocol transport, npm
> packaging, profiles, and filesystem watching live in
> [`weavatrix`](https://github.com/sergii-ziborov/weavatrix).

## What this crate is not

These tools show up in the same buyer conversations. They are not substitutes
for this crate, and this crate is not a substitute for them. The
[2026-09-17 competitor round](docs/benchmarks.md#216x-working-tree-competitor-round)
times whatever was installable on this repository; the contracts below are why
the times are not ranked as a race.

| Adjacent tool | What it actually produces | Why it is not this crate |
| --- | --- | --- |
| Serena | LSP-over-MCP symbols, refs, and edits | Weavatrix never starts a language server and never writes source. |
| Aider `RepoMap` | A token-budget ranked tag map for one chat | This crate keeps every proven node, not the slice that fits a prompt. |
| Repomix / `Gitingest` | One packed XML/text blob for an LLM | A packer is a prompt I/O tool. This crate answers bounded operations. |
| `GitNexus` / `CodeGraph` MCP | Daemon or SQLite/Neo4j agent graphs | This crate is embeddable Rust: no service, no extra database process. |
| ast-grep | Structural search matches | Search is one operation here, beside impact and architecture verdicts. |
| `CodeQL` | A compiled vulnerability-query database | This crate does not run that toolchain or claim a security proof. |
| madge / dependency-cruiser | JavaScript import graphs | The snapshot is polyglot typed evidence, not imports-only. |
| ripgrep / tokei | Text matches and line counts | They are faster at listing and counting. They do not emit a typed graph. |

The unique surface is the combination: one deterministic `Snapshot`, exact
provenance, an enforceable `.weavatrix/architecture.json` firewall, and domain
extractors (n8n, Dify, Agent catalogs, Mermaid, Web3 ABI) on the same graph.

## Architecture Firewall

Architecture Firewall evaluates `.weavatrix/architecture.json` against the
repository evidence graph. It supports direct and transitive component
forbids, direct dependency allow-lists, required direct or transitive
dependencies, unresolved-import policy, relation and coupling filters,
runtime-cycle and source-size budgets, stable fingerprints, baselines,
exceptions, capability verification, and change preflight.

Transitive violations include the deterministic shortest file path that
crossed the declared boundary. Unknown rule actions, reachability modes, and
relation kinds are rejected rather than silently skipped.

See [Architecture Firewall](docs/architecture-firewall.md) for the contract,
rule semantics, budgets, ratchet behavior, and operation reference.

`architecture_inventory` separately reports observed packages, nested
components, declared memberships, typed edges, and evidence-bounded style
hypotheses. Its independent dimensions distinguish modular source organization,
onion dependency direction, ports-and-adapters, layered dependencies, and
deployment uncertainty. Each hypothesis has required and observed signals,
counter-evidence, unknowns, and a `SUPPORTED`, `CANDIDATE`, `CONTRADICTED`, or
`INSUFFICIENT_EVIDENCE` status. The declared contract's `style` field is never
used as evidence of the actual architecture. Rust `impl Trait for Type` provides
an explicit typed implementation signal for onion and ports-and-adapters
hypotheses; an inherent `impl Type` does not.

The Rust library also exposes `operations::service_map::workspace_map` for
diagram clients. It projects local repository snapshots, Compose and Kubernetes
declarations, HTTP route matches, and typed GraphQL/gRPC contracts into nodes
and links with file and line evidence. Shared protobuf declarations use an
undirected link. `module_map` applies the same diagram shape inside a selected
repository directory.

Its default `detail: "summary"` is a bounded orientation view: complete graph
totals, representative components, dominant coupling, and clearly labeled
cycle candidates with readable paths. Use `detail: "full"` for the evidence
graph and paged edges (`max_results`, `edge_cursor`). Passing `max_results`
or `edge_cursor` without `detail` selects full, and summary together with
either key is an error. When the `max_results` key is present, the page also
caps components, packages, cycles, workspaces, and runners. `analysis_id`
and status are computed before that cap. `output_format: "text"`
changes the MCP envelope, not the amount of architectural detail.
Its collision-free component identities and evidence spans come from the same
typed build model as `build_graph`. Cargo, npm/TypeScript, Go, and Python
adapters preserve nested ownership and configuration context; totals and
SCC/cycle witnesses are computed before response pagination, so a page cap does
not change the graph verdict.

`ci_restrictions` reuses that target-aware topology while reading local GitHub
Actions workflows, local composite actions, supported helper scripts, and
literal package scripts. It reports checks, conditions, matrix declarations,
source digests, and exact evidence spans. Presence of a workflow is not proof
that a job ran or that a remote merge rule requires it. Dynamic commands,
remote enforcement, and mutually exclusive configuration unions stay explicit
unknowns rather than being promoted to facts.

## Quick start

Use the default native engine:

```toml
[dependencies]
weavatrix-rust = "2.17.23"
```

```rust
use std::path::Path;
use weavatrix_rust::{Analyzer, AnalyzerConfig};

let snapshot = Analyzer::new(AnalyzerConfig::default())
    .analyze(Path::new("."))?;

println!("{} nodes, {} edges", snapshot.nodes.len(), snapshot.edges.len());
# Ok::<(), weavatrix_rust::Error>(())
```

Call the bounded operation catalog used by the CLI and MCP adapter:

```rust
use weavatrix_rust::{Weavatrix, operations};

let mut engine = Weavatrix::open(".")?;
let report = operations::call(
    &mut engine,
    "verify_architecture",
    blazingly_json::json!({}),
)?;

println!("{}", blazingly_json::to_string_pretty(&report)?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Minimal builds keep the analyzer, lossless parser, graph, snapshot model, and
standalone CLI:

```toml
[dependencies]
weavatrix-rust = { version = "2.17.23", default-features = false }
```

## Where data is stored

The 66 operations leave source files unchanged. The following storage behavior applies to the MCP host. The graph they answer from is process memory. A lane that sits unused for 20 minutes unloads. There is no database. `rebuild_graph` replaces that in-memory lane. A child `repository` argument reads that child and does not move the process pin.

`search_code` keeps a resident index for the life of the process and an on-disk index at `~/.weavatrix/search/<fingerprint>/index` (`USERPROFILE` on Windows, otherwise `HOME`). Set `WEAVATRIX_SEARCH_HOME` to move it. A repository under the temp directory uses the temp directory's `weavatrix-search-indexes` instead. The directory is created on the first search.

`git_fetch` writes a depth-1 checkout under `~/.weavatrix/fetches` and a marker file `.weavatrix-fetch` inside that checkout. Set `WEAVATRIX_FETCH_HOME` to move it. A repository under the temp directory uses the temp directory's `weavatrix-fetches`. The fetch does not move the process pin and does not replace a checkout you already have.

The CLI command `weavatrix-rust report` is the only command that writes a report. The default directory is `<repo>/.weavatrix/report/` and the only files are `index.html`, `REPORT.md`, and `data.json`. `--out=` overrides the directory. It removes nothing. The MCP server does not run this command.

The tools read `.weavatrix/architecture.json` and do not write it. `propose_architecture_exception` returns `PROPOSAL_ONLY` and `write` `NONE`.

`coverage_map` reads the first existing report among `lcov.info`, `coverage/lcov.info`, `.weavatrix/coverage/lcov.info`, `tarpaulin-report.json`, `target/tarpaulin/tarpaulin-report.json`, `target/llvm-cov/coverage.json`, and `coverage/coverage-final.json`. It does not run tests and does not write the report. Weavatrix Quality writes `.weavatrix/coverage/lcov.info`.

`trace_api_contract` may read `.weavatrix/transport-runtime.json` or `.weavatrix/reports/transport-runtime.json` when that file is already present. It does not call the network.

## MCP product

The canonical MCP distribution wraps this engine with stdio, profiles,
incremental refresh, and native filesystem watching:

```sh
npx -y weavatrix mcp . --profile=code
```

Codex configuration:

```toml
[mcp_servers.weavatrix]
command = "npx"
args = ["-y", "weavatrix", "mcp", ".", "--profile=code"]
```

The adapter delegates its catalog and operations to this engine. The crate
itself remains protocol-independent and does not open stdio or start a watcher.

## Architecture

```text
repository path or SourceInput[]
             |
             v
 language and contract adapters
             |
             v
      analysis pipeline
             |
             v
 evidence model and Snapshot
             |
             v
      repository engine
             |
             v
 read-only operations --> Rust facade / CLI / adapters
```

Focused first-party crates provide the reusable foundations:

| Crate | Responsibility |
| --- | --- |
| [`weavatrix-scan`](https://crates.io/crates/weavatrix-scan) | Deterministic traversal and manifests. |
| [`weavatrix-parse`](https://crates.io/crates/weavatrix-parse) | Lossless tokenization and extraction. |
| [`weavatrix-graph`](https://crates.io/crates/weavatrix-graph) | Typed evidence graph and traversal. |
| [`weavatrix-git`](https://crates.io/crates/weavatrix-git) | Direct Git-object history and comparison. |
| [`weavatrix-search`](https://crates.io/crates/weavatrix-search) | Bounded text and structure search. |
| [`weavatrix-clone`](https://crates.io/crates/weavatrix-clone) | Type-1/2/3 clone evidence. |
| [`weavatrix-search-vector`](https://crates.io/crates/weavatrix-search-vector) | Exact and approximate vector candidates. |
| [`weavatrix-semantic`](https://crates.io/crates/weavatrix-semantic) | Semantic and SEO link policy. |
| [`weavatrix-memory`](https://crates.io/crates/weavatrix-memory) | Revision-aware temporal memory. |

## Feature selection

| Feature | Adds |
| --- | --- |
| core | Analyzer, scanner, parser, graph, snapshots, contracts, CLI. |
| `lang-rust` | Richer Rust extraction through `syn`. |
| `git` | History, diffs, and cross-repository operations. |
| `search` | Repository search. |
| `clone` | Clone-family review. |
| `vector` | Vector search. |
| `semantic` | Semantic and SEO link analysis. |
| `memory` | Temporal memory context. |
| `full` | All optional analysis capabilities. |

The default is `full + lang-rust`. Disabled capabilities disappear from the
operation catalog instead of being advertised as unavailable stubs.

## Evidence and supported surfaces

Relationships can carry extractor identity, evidence class, confidence,
source file and exact span, and extractor detail. Static reachability is never
relabeled as measured coverage, and missing artifacts stay explicit.

The engine extracts evidence from Rust, JavaScript, TypeScript, Python, Go,
Java, C#, C/C++, Bash, SQL, Solidity, Swift, HTML/CSS, Terraform, XML,
Markdown-family sources, HTTP/GraphQL/gRPC APIs, common messaging systems,
JSON/JSONC, YAML, Kubernetes, manifests, lockfiles, architecture contracts,
and coverage artifacts.

See the [evidence model](docs/evidence-model.md) and
[language support](docs/language-support.md) for exact interpretation limits.

## Operations

The default full build exposes 66 operations:

| Workflow | Operations |
| --- | --- |
| Graph | `graph_stats`, `get_node`, `get_neighbors`, `query_graph`, `god_nodes`, `shortest_path`, `get_community`, `list_communities`, `module_map`, `build_graph` |
| Change | `get_dependents`, `change_impact`, `select_tests`, `verified_change`, `prepare_change`, `graph_diff` |
| Source | `search_code`, `read_source`, `inspect_symbol`, `go_to_definition`, `find_references`, `context_bundle`, `map_stacktrace` |
| Health | `find_duplicates`, `find_dead_code`, `run_audit`, `coverage_map`, `hot_path_review` |
| Measurement | `perf_attribution` |
| APIs | `list_endpoints`, `trace_endpoint`, `trace_api_contract` |
| Architecture | `architecture_inventory`, `get_architecture_contract`, `verify_architecture`, `verify_capabilities`, `explain_architecture_violation`, `propose_architecture_exception` |
| Local CI | `ci_restrictions`, `ci_protection`, `explain_restriction` |
| Repository | `git_history`, `git_read_blob`, `cross_repo_git`, `git_fetch`, `open_repo`, `list_known_repos`, `rebuild_graph` |
| Extensions | `semantic_link`. Vector search, SEO page links, and the event journal stay in their library crates |
| n8n | `n8n_inventory`, `n8n_trace`, `n8n_context` |
| Dify | `dify_inventory`, `dify_trace`, `dify_context` |
| Agent | `agent_inventory`, `agent_trace`, `agent_context`, `agent_change_impact` |
| Diagrams | `diagram_inventory`, `diagram_trace`, `diagram_context` |
| Web3 | `web3_inventory`, `web3_trace`, `web3_impact`, `web3_context` |

`query_graph` ranks a question against names, paths, and kinds; exact
seeds stay exact. Walk answers are witness subgraphs: every returned edge
has shown endpoints, or the hop is on `frontier`. `change_impact`
finishing (`status: COMPLETE`) is not the same as a complete blast radius
(`evidence_completeness`). That flag is COMPLETE only when no bound cut the
answer and no known extraction limit applies to the seed (a Rust method's
receiver calls, a same-name twin, a call or `use` line the graph does not
link); otherwise it is INCOMPLETE and `limits` names each cause.
`context_bundle` keeps caller, callee, contract,
and test quotas so a large fan-in cannot hide one important callee.
`search_code` keeps a resident content index for the process: the first
search builds it, and later searches read it. A `glob` filters that index.
The filesystem is scanned only when the widened search is truncated and the
filter kept fewer hits than requested.

The complete schemas live in the [operation reference](docs/tool-reference.md).

## How to call each operation

These descriptions come from `weavatrix-rust list-tools` on 2.17.23. Inspect the returned `inputSchema` for each operation. The MCP host has its own versioned catalog. Every call may also pass `output_format` (`json` by default; `structured` drops the text mirror), `expected_repository` (the call fails when the active root differs), `repository` (a child directory of the launch root; the process pin does not move), and `agent` (stored on `list_known_repos`, default `unset`). Each schema states those four in one line; `tools::server_instructions()` is the full explanation, written for a host to send once as the MCP `initialize` instructions. Every answer carries `repository_context`: by default its `root` and `head` (the first 12 hex digits of Git HEAD), and the full block (`root`, `git_head`, `graph_age_seconds`, `scan_revision`) on `graph_stats`, `list_known_repos`, `open_repo`, `rebuild_graph`, and any call with `response_detail` full. `run_audit` and `trace_api_contract` always carry `scan_revision`, which revision-bound evidence names; a revision the answer already prints is not repeated.

**`graph_stats`.** Graph size, relation counts, the evidence split, and build freshness for the active repository. evidence counts edges that carry extractor evidence; `evidence_share` is that split, not a coverage percentage. freshness.state CURRENT means the loaded snapshot still matches the revision it was built from, not that a disk walk just ran. `include_capabilities` attaches the compiled capability matrix. revision is the scan revision; `repository_context` adds the root, Git HEAD, and `graph_age_seconds` (wall-clock age). Every walk skips .git, .hg, .svn, .venv, __pycache__, `node_modules`, target, vendor, and agent worktrees (.worktrees, .claude/worktrees) at any depth, and build, dist, and coverage only directly under the root; a nested build/ is source. `scan_exclusions.directories` lists, at most 20, skipped directories holding files the graph would read that the repository's own ignore files do not exclude, each with path, reason, and `candidate_files`; reason `git_info_exclude` or `git_global_excludes` marks a directory only .git/info/exclude or the global excludes file removes (honoured at a work tree root, as Git does); truncated says more may qualify. `non_product_node_kinds` counts nodes from tests, fixtures, data files and cfg(test) modules; `node_kinds` minus it is the product census.

**`get_node`.** Resolve one exact graph node by symbol label or exact graph id. One match returns the node plus its incoming and outgoing degree. A missing label is an error, node not found. A label matching several nodes is an error listing up to eight ids; pass one of them. There is no AMBIGUOUS candidate list here: use `find_references` or `go_to_definition` for candidates.

**`get_neighbors`.** Direct typed incoming and outgoing edges of one node (symbol label or exact graph id). The seed and each neighbor are id, label, kind, language, and span unless `response_detail` is full; a compact row adds direction, relation, and, when present, coupling and the call line. `relation_filter` keeps named relations; a name no edge carries is an error. `max_results` pages the rows (default 50, maximum 500) and cursor continues. Test and classified neighbors stay out unless `include_tests` or `include_classified` is set. A missing or ambiguous label is an error; pass an id from the error text.

**`query_graph`.** Bounded BFS or DFS from exact seeds or a ranked question (query is an alias of question). Tokens rank nodes by label hits, then tokens matched, then score; a file whose stem equals an on-label token outranks a function with one exact label match. `seed_symbols` and `seed_files` stay exact and are not re-ranked. mode dfs is depth-first and bfs (the default) breadth-first; a chosen mode is echoed as traversal. Nodes are id, label, kind, language, and span; edges are source, target, kind, and, when present, coupling and the call line; call `get_node` for more. intent callers walks incoming edges and callees or imports outgoing ones unless `flow_direction` is set; the word call in the question can set it. `max_nodes` caps nodes beyond the seeds; omitted.count counts the hops it cut and `include_frontier` lists them. `token_budget` trims the frontier, then alternatives, then edges, then nodes; fit is measured on the whole answer.

**`god_nodes`.** Rank high-connectivity production nodes, preferring callers in other files. Files, modules, constants, stylesheets, and ubiquitous type names are skipped. Each node is id, label, kind, language, and span. `top_n` limits the list; `include_classified` adds nodes the default view hides. A static connectivity rank, not a runtime profile: use `hot_path_review` for complexity times call fan-in and `perf_attribution` for your own measurements.

**`shortest_path`.** Shortest typed path from `source` to `target`, each a label or exact graph id. An ambiguous end returns state AMBIGUOUS, found false, role `source` or `target`, and up to 32 candidates (the `source` side first when both are); pass a candidate id next. A missing label is an error, node not found; no near name is chosen. `path_kind` restricts hop relations. A mixed path is never an execution chain: read `path_kind` and `is_execution_chain`. `max_hops` defaults to 8 and `max_edges`, the edges the search may examine (at least 1), to 1000000, enough for the whole graph of a `repository` with several hundred thousand edges; `edges_examined` says how many were looked at. `bounded_out` with `evidence_completeness` INCOMPLETE means a cap stopped the search: `stop_reason` `MAX_EDGES` or `MAX_HOPS` names it and `stop_detail` says which parameter to raise, so found false there is not evidence of no path. found false with COMPLETE means the graph holds no path for these relations and direction.

**`get_dependents`.** Bounded transitive reverse blast radius: who depends on one symbol (label) or on the declarations in one file (path). With both, an ambiguous label is the declaration in that file. The seed and each dependent are id, label, kind, language, and span. depth and `max_nodes` bound the walk; `seed_count` counts the seeds and omitted.count the hops the cap cut. A missing label, or an ambiguous one without a distinguishing path, is an error that lists ids.

**`change_impact`.** Read-only blast radius of a change. `files` (or the deprecated `target` alias) names `files`: a file with no measured `diff` seeds its symbols as change `file_scope`, a hypothetical scope and not a git edit. `base`, `base_ref`, `head_ref`, or `diff` selects a measured change. status stays COMPLETE when the tool ran: read `evidence_completeness` and `stop_reason` (`MAX_NODES` means the combined `max_nodes` cap omitted nodes). Impacted nodes are id, label, kind, language, and span; `impact_witnesses` rows name their node by `node_id`, and contains rows are counted on `impact_witnesses_contains_omitted` instead of listed. `changed_symbols` lists walked edits first; a `line_shift` only moved and is never walked. `changed_files` keeps 100 rows and git.changes 20, each with _total and _truncated, unless `response_detail` is full. `token_budget` fits the top-level answer, prioritizing changed symbols, nearby production dependents and their witnesses. It reports omitted rows, and a budget below the minimum reply is an error. Measured coverage and `ci_protection` are not included.

**`map_stacktrace`.** Map stack-trace text onto repository files and symbols; text is the raw trace and is required. A frame that names a repository file resolves when its line maps onto a node; frames outside the repository stay unresolved. `max_frames` caps the mapped frames; `total_frames` counts them all and a cut is INCOMPLETE. No debugger is attached, no remote symbol is fetched, and no code runs.

**`select_tests`.** Select the test `files` a change most plausibly needs to run. `detail`=plan reports at most five tests by default, starting with changed suites and then concrete calls to changed symbols. It lists symbols without a static witness and checks literal dispatcher arguments through forwarding calls. A dispatch witness gives the key and its call-site location. HTTP witnesses follow supported JavaScript and TypeScript fetch helpers to an exact served method and route, its registration and handler, and the changed symbols reached by the handler. `detail`=candidates (default) keeps the broader signals below. Pass `files` (or the deprecated `target` alias) or a git range through `base`, `base_ref`, `head_ref`, or `diff`. Evidence: a changed test file; a changed source file's own tests (`in_file_tests`, with the test names); runner name overlap; a dependent within `depth` (default and maximum 6); a `dispatch_key`. A dispatch hub is a function whose calls fan out through 6 or more match or switch arms keyed by string literals, such as a tool registry: a suite that names, as a string literal, a key whose handler reaches the change gets `dispatch_key` (key, hub, via), and a suite that reaches the change only through the hub's file without naming such a key is a `hub_dependent`, listed by path in `weak_tests` and counted in `weak_total`, never in tests. `dispatch_keys` lists the reaching keys. A parent-directory mention (at least 5 characters, not generic such as src or tests) corroborates code evidence or introduces a suite when there is no stronger evidence for the changed file; suites order by their evidence's distance, strongest reason, reason count, then path. Each suite lists 3 reasons and `reasons_total`. status is INCOMPLETE when a bound in limits (`max_depth`, `max_nodes`, `max_work`, `max_symbols`, `max_tests`) cut a walk or the listed suites; `unindexed_files` are changed `files` the graph lacks. An empty tests array means no static match, not that the `repository` has no tests. `coverage_evidence.present` stays false: no per-test coverage is read. `max_tests` caps tests plus `weak_tests` (default 100, maximum 500); `max_nodes` caps the dependent walk (default 1000, maximum 2000) and 4 times it the symbol walk. Tests are not run.

**`git_history`.** Bounded Git history from the object store; the git executable is not launched. path selects commits touching that file or directory; omit it for HEAD history. `history_truncated` true means a parent commit is missing (the shallow-clone boundary); a missing start object is still an error. Hitting `max_commits` leaves `history_truncated` false on a repository-wide walk; a file history also treats the scan cap as truncation. months limits repository history and revision picks the start commit. `include_analytics` adds hotspots and co-change by diffing every selected commit; `first_parent`, `min_pair_count`, `max_pairs`, and `top_n` tune it. `token_budget` trims commits from the tail. status COMPLETE means the walk answered.

**`git_read_blob`.** Bounded UTF-8 file content at an immutable Git revision or blob oid, without a checkout. Pass path plus revision (default HEAD), or oid for a blob object. A non-blob or binary object is an error: only text evidence is served. `max_bytes` defaults to 262144 (1 to 2000000); truncated true means the cap cut the text on a character boundary. lines is the text split on newlines; `token_budget` can trim it. Use `read_source` for the current worktree.

**`cross_repo_git`.** Parallel histories, shared commits, or diffs across named local repositories. repositories is required and must not be empty; each entry is a path string or an object with path. action selects the comparison. Reads local git data only and keeps the launch root pinned; call `git_fetch` first when the other repository is only a remote URL.

**`git_fetch`.** Shallow-clone one Git URL at one ref (depth 1) into a local cache and return that checkout. url is required; a URL that embeds credentials is refused. ref defaults to the remote HEAD. This launches git and writes only the cache. The process root stays pinned and `open_repo` still needs --allow-retarget; `git_history` still reads the active repository, and the cache is no substitute for a checkout you already have open.

**`verified_change`.** Composite pre-commit evidence and a conservative verdict; source is never written (`source_mutation` NONE). `task` is required and stored on the report. `phase` plan (the default) embeds at most 4 edit contexts (editContextsTotal and editContextsTruncated report more), each with at most 8 relationship rows, and leaves audit, duplicates, architecture, and the graph baseline PLANNED. `phase` verify runs the audit, duplicate ratchet, and architecture check; `duplicate_ratchet`, `api_contract`, `tests`, and `run_tests` choose those `sections`. `impact_depth` and `max_impact_nodes` bound the blast radius. Selected symbols are compact nodes; data-flow edges are source, target, kind, and, when present, coupling and the call line, bounded by `data_flow_depth` and `max_data_flow_edges`. verdict PASS can show zero `changed_files` when the scope is hypothetical. `detail` summary shortens `sections` (a plan architecture keeps the first `files` and groups the rest by component with rule ids); `detail`.summarized lists the shortened ones, and a PLANNED or SKIPPED stub stays as it is. `tests`.selection reuses the change `diff` and its revision graphs for a short test plan. The verdict and blockers always read the complete checks.

**`trace_api_contract`.** Cross-repository HTTP, GraphQL, gRPC, and event-transport contract evidence. backend (the provider root) and clients (one path string or 1 to 20 client roots) are required. A client with no static call matching the backend returns `NO_STATIC_CLIENT_MATCH`: an honest miss, not a fabricated binding. HTTP endpoints are routes a visible backend source exposes. A client URL (a literal, a ${...} template, or a + concatenation) matches a route segment by segment: a leading dynamic part is a base URL (`TEMPLATE_PREFIX`) and a segment, literal or computed, that fills a route parameter is `TEMPLATE_PARAM`, so /api/orders never matches /api/orders-archive. Like a router, a call binds to the most specific route that accepts its method (/api/users/me before /api/users/:id), and it is a method mismatch only when no served endpoint of a matching route accepts its method; filters and bounds never change that decision, they only choose the rows shown. transport filters the blocks; method (upper-cased) and path compare exactly against the route label; `changed_files` keeps endpoints exposed in, or bound to a handler in, those files, and the filters block names files not in the graph. `response_detail` full adds the backend endpoint node and callsite text; `include_tests` and `include_classified` add those nodes. `max_endpoints`, `max_matches`, `max_source_files`, `max_source_file_bytes`, `page_size`, `per_item_limit`, and cursor bound the answer; a bound that drops rows is INCOMPLETE with a reason. `unmatched_endpoint_rows` lists, on the same page and cursor, the method, path, and declaring file and line of each endpoint no client reaches; `unmatched_endpoints` counts them all. `runtime_evidence_files` is evidence you already have (no network call), limited by `runtime_evidence_max_age_hours`. Event rows whose transport comes only from a file-level import are `inferred_transport_evidence` and do not block the release gate.

**`get_community`.** Return one community. `community_id` is the `list_communities` index as a non-negative integer or digit string ("00" is 0); an empty string, sign, float, underscore, or negative is an error, and an index past the end is community not found. Omitting `community_id` returns the `list_communities` answer. The answer is that community without a communities array; `max_nodes` and cursor page its members. view, resolution, and `hub_degree` tune the cut; `include_non_product` keeps non-product nodes.

**`search_code`.** Literal or Rust-regex (`is_regex`) search of the process-resident content index (backend liveindex); query is required, and the first search in a process builds the index. glob filters the index and does not force-include paths the snapshot skipped. The filesystem is scanned only when the widened index search is truncated and the filter kept fewer hits than requested. before and after add context lines to each match; `max_results` and `token_budget` cap the hits. File text only: use `query_graph` or `semantic_link` for graph symbols.

**`read_source`.** Bounded source text from the current worktree: label for the span of one graph node, or path for a repository file. A node with no span, or a missing or ambiguous label, is an error; pass an id. `start_line`, before, and after choose the window around that span or line 1; with a label, after counts from the span's last line. `token_budget` trims the text from the tail and reports what was dropped. Use `git_read_blob` for another revision.

**`inspect_symbol`.** Definition, direct relationships, and a source window for one symbol. Pass label, or path, line, and column together (1-based); a partial position is an error. A position with no occurrence returns state UNRESOLVED and does not guess by name. A label resolves exactly: missing is node not found, and several matches is an error that lists ids. `max_references` caps relationship edges, `context_lines` sets the source window, precision accepts only graph, and `scip_path` reads an existing SCIP index only.

**`go_to_definition`.** Resolve a symbol to its definition. Pass label, or path, line, and column together (1-based); a source position never guesses by name, and an unresolved one omits definition. One label match resolves. Several return state AMBIGUOUS, up to 32 candidates, and `candidates_total` without picking; pass a candidate id next. A missing label is state UNRESOLVED, not an error. `scip_path` reads an existing SCIP index only.

**`find_references`.** Occurrences of one symbol from the graph and, when present, an on-disk SCIP index; no language server is spawned and no index is written. Pass label, or path, line, and column together (1-based); a partial position is an error. An ambiguous label returns state AMBIGUOUS and candidates instead of failing (pass a candidate id next); a missing label is an error. Test and classified rows stay out unless `include_tests` or `include_classified` is set; the definition row stays. `max_results` and cursor page the rows.

**`context_bundle`.** Task-aware source bundle with category quotas and deduplication. Pass `label` for one exact node (a file `label` resolves the file node), or `path`, `line`, and `column` together (1-based) for the symbol on that `line`; a partial position is an error, and an unresolved one returns the inspection with `related_source` empty. The subject is id, `label`, kind, language, and span; relationship rows match compact `get_neighbors`. `intent` prioritizes callers, callees, imports, or types. `max_related` defaults to 10. Related source previews include `next_line` for a longer definition. `token_budget` trims relationships and related previews with their metadata, and keeps the target's own source. `scip_path` reads an existing index only.

**`find_duplicates`.** Deterministic Type-1, Type-2, and Type-3 clone families: a structural review that deletes nothing. Files named .gen. or .generated., or whose header says openapi-generator.tech generated them, are boilerplate unless `include_boilerplate` is set. repositories (one to eight local directories) compares those trees and reports when a Cargo, npm, Go, or Python package from one is required by another; an empty list is an error. `include_strings` and generated-header detection apply to the single-repository call only. That call reads exactly the files the graph scanner selected, so agent worktrees and directories Git excludes are not compared; files under a nested build, dist, or coverage directory get a function-fragment pass of their own (`statistics.nested_output_files`). `statistics.detector_runs` and `fragment_only_files` appear when the detector had to run below the root, and `statistics.skipped_common_buckets` counts token sequences too common to pair on. A detector limit is an error that names the limit, never an empty result.

**`find_dead_code`.** Conservative unreferenced-symbol review queue: a candidate is a review item, not proof that deleting it is safe. Go main.go and func main are entry points. A node no entry point reaches scores 25 as a file, 50 when exported and 85 otherwise; a Rust, JavaScript or TypeScript function in a reachable file that nothing calls, references or imports scores 85, or 25 when exported, and tests, main and the exports of an entry file are skipped. Bounded static analysis never reaches 100. A type-only import does not keep its target live; a file compiled in by `include_str!`, `include_bytes!` or `include!` does. Each candidate is id, label, kind, language, and span. Candidates are sorted strongest first, so `top_n` cuts the weakest tier; `total_candidates` counts them all. `entry_points` holds at most 10 of the `entry_point_count` entry points, those under path when path is set. path and kinds narrow the queue, and `include_tests` and `include_classified` add those nodes.

**`run_audit`.** Repository structure and evidence-completeness audit. Cycles are production file-level runtime dependencies, not containment edges or type-only imports. category collects one section; `min_severity` and `max_findings` bound the findings. At least 200 parsed edges with resolved edges under one fifth of them is REVIEW. `include_capabilities` adds the build capability matrix. `include_tests` attaches revision-bound external test evidence from `test_evidence` or `test_evidence_path`; the engine never runs the suite. `base_ref` and debt scope the audit to a change, the usable size; an unscoped call on a large tree is the full census. `include_classified` adds hidden nodes. Dependency and runtime rules read production files only; scope counts production, test, and classified files, names the largest classified directories it did not read, and carries `scan_exclusions` when the directory policy skipped readable files.

**`coverage_map`.** Hang an existing LCOV, Istanbul, Tarpaulin, or LLVM report onto graph nodes; tests are not run and no percentage is invented. Opens the first of lcov.info, coverage/lcov.info, .weavatrix/coverage/lcov.info, tarpaulin-report.json, target/tarpaulin/tarpaulin-report.json, target/llvm-cov/coverage.json, and coverage/coverage-final.json. `measured_coverage.present` true means a report was parsed; false with a complete status is unmeasured, not 0% and not a pass. path limits the map to one file; `top_n` caps the rows.

**`hot_path_review`.** Rank functions by static complexity times resolved call fan-in (the score is defined on `min_score`). `min_score`, `cyclomatic_threshold`, `call_threshold`, and `loop_depth_threshold` are floors. path limits the ranking to one file, `top_n` caps the rows, and `include_tests` and `include_classified` add those nodes. Graph only, no profiler: use `perf_attribution` when you have a measurement table.

**`perf_attribution`.** Correlate a measurement table you already wrote with the declarations that changed between its revisions; the engine measures nothing itself. `measurements_file` and metric are required. A missing file is a read error naming the path, not an empty attribution. Unresolvable revisions are skipped. `revision_column`, `min_delta_percent`, and `max_revisions` shape the walk, and each distinct revision costs one analysis. A declaration that only moved with identical text is counted per step in `line_shifted_symbols` or `moved_symbols` and is not blamed.

**`list_communities`.** List derived subsystems, or weak-coupling components with view connectivity. Subsystems start as directories; two merge when they share at least resolution (default 2) coupled file pairs and the merge raises modularity within their connected part, so a group coupled to nothing else never moves a key. A shared utility (`hub_degree`, default 3, or more dependent files from two or more other directories) stays in its directory and its edges never merge; a group of mostly utilities is kind utility. A directory with one coupled file joins the group it couples with most (a utility, only its parent directory's). Files with no coupling are counted in isolated, never listed as one-file communities. Each row carries `community_id` for `get_community`; `communities_total` counts them all. `top_n` limits the communities (default 20), the isolated sample, and the boundaries to edges touching them; `boundaries_total` and `boundaries_truncated` report the cut. resolution and `hub_degree` must be at least 1. `include_non_product` keeps test and generated nodes. A graph clustering: use `module_map` for folders and `build_graph` for package workspaces.

**`module_map`.** Production folder map at one directory depth (default 1, the top-level folders). Rows are directories and their files, not communities (`list_communities`) or package workspaces (`build_graph`). `top_n` caps the modules; `include_non_product` adds test and other non-product trees. `scan_exclusions` appears only when the directory policy skipped a directory holding readable files; see `graph_stats`.

**`build_graph`.** Workspace, target, and runner topology from manifest evidence; no lockfile is read and no build tool runs. Without `max_members`, full member records are capped at 500 members, 16 targets, 32 dependencies, and 24 modules. `max_members` (1 to 2000; another value is an error) sets the member cap, is echoed, and shortens each member to 4 targets, 8 dependencies, and 4 modules without condition trees. Tasks stay full objects capped at 50; runners are capped at 200. `internal_dependencies` follow the dependency cap with _total and _truncated. A registry dependency (an npm range or tag, a Cargo version, a Python requirement) is `EXTERNAL_DECLARATION`; a local spec no member claims (npm workspace:, file:, link:) stays unresolved. A Cargo build.rs or package.build is a custom-build target that build-dependencies name as `source_target`. Entity ids name the repository by a 64-bit digest of its root. status is INCOMPLETE when a cap drops rows, capture is incomplete, diagnostics exist, or a dependency stays unresolved (`analysis.unknowns_total`). The same model feeds `architecture_inventory`.

**`list_endpoints`.** Inventory statically extracted HTTP endpoints as compact nodes: id, label, kind, language, and span. `max_results` and cursor page the list; `endpoints_total` is the full count and `has_more` says more exist. method and path filter it. An empty list means no extracted route, not a failure. Extraction covers hand-rolled method and pathname checks, a Next.js App Router file exporting an HTTP method (the URL comes from the file path), a Go struct embedding Unimplemented*Server (gRPC Service/Method), and a file whose first statement is "use server" (ACTION /path/name per exported function); page, layout, and route modules keep their own rules. `include_classified` adds hidden nodes.

**`trace_endpoint`.** Resolve one HTTP endpoint to its handler and return the handler's bounded outgoing call `path`; `path` is required, and `method`, `match`, and `handler_file` narrow the candidates. The handler is the last name passed to the route registration (earlier names are middleware), the function a decorator or route attribute is written on, the `method` value in a script route table, or the calls inside a function literal passed inline; handler reports resolution, ids, middleware and `registered_at`. Rows are ranked by call distance from the handler. A route mounted under a router prefix resolves by its full URL. A miss returns state `NOT_FOUND`, an empty `path`, and up to 25 `available_endpoints` labels. Several handlers return state AMBIGUOUS and candidates; pass `handler_file` to pick one, and a `handler_file` that matches several files is an error listing them. A route written only by test code is traced with `test_sourced` true and a note; production routes win over it. A registration whose handler the graph cannot resolve is state INCOMPLETE and shows only where it is registered. `max_depth` (default 4), `max_nodes` (default 30), `max_excerpts` (default 8), and `context_lines` bound the walk and the source excerpts; compact route tables default to 12 nodes and two short source windows; a capped walk is state INCOMPLETE with `omitted_count`. `token_budget` keeps the registration and resolved handler, then favors one static call chain. A cut is INCOMPLETE and a budget below the minimum evidence is an error. `response_detail` sets the row shape. `include_classified` adds hidden nodes. Dynamic dispatch that is not proved stays unresolved.

**`rebuild_graph`.** Rebuild the in-memory graph of the active repository and store it on the session lane; no source file is written. Returns node and edge counts before and after, plus mode, precision, scope, `files_scanned`, and `files_parsed`. mode full (the default) parses every scanned file, no-tests drops test paths, and tests-only keeps only them. scope limits parsing to one repository-relative file or directory; an empty scope, an absolute path, or .. is an error, and a cut marks the snapshot incomplete. precision must be graph or omitted. A child repository argument rebuilds that child without moving the process pin. Call `graph_stats` for the census.

**`graph_diff`.** Compare the current snapshot with an immutable Git revision. `base_ref` is required; `head_ref` defaults to the worktree. detail `file_pairs` (the default) aggregates edge churn by source file, target file, and relation; detail edges returns edge provenance and is larger. A declaration that only moved line is paired by file, kind and name: identical content is counted in `relocations.nodes_line_shifted`, changed content is in nodes.changed (`matched_by` `line_free_id`), and a unique same-text declaration elsewhere is in nodes.moved; edges that only moved are counted in `relocations.edges_line_shifted`. path limits the diff to the nodes of one file or directory and the edges that touch them (a path with no node in either revision is an error), `max_results` pages, and `token_budget` trims the tail. Reads git objects without a checkout. `ci_protection` is not included.

**`get_architecture_contract`.** Read the local target-architecture contract .weavatrix/architecture.json. state CONFIGURED returns the contract, its `contract_diagnostics`, and a bounded observed summary; no file returns not-configured guidance and a starter. action preview with no file returns state PREVIEW, the derived starter, and write NONE. This server never writes the contract, so action approve is an error; action preview with `candidate_contract` normalizes and validates that candidate as the file would be and returns state PREVIEW with the verdict it would produce, each list capped at 20 rows beside its _total; an invalid candidate is an error. The declared style is not evidence: call `architecture_inventory` for hypotheses and `verify_architecture` for the verdict.

**`architecture_inventory`.** Evidence-bounded architecture hypotheses from observed code and typed dependencies: modular source, onion, ports-and-adapters, layered, and deployment topology; the declared target style is not evidence. detection names the highest-ranked observed style and every design pattern whose cues hit, with a structure cue when the title differs; detection.gaps names unfinished patterns and proved ones that should replace a weaker one; detection.health summarizes style, proved and named patterns, and open gaps (uncontrolled code is counted but does not by itself raise health; style smells stay on health.smells); `detection.rule_reference` counts the rule table by proof. A cross-directory port or an inward directory chain can name the style when the folder title is wrong, and mvc, mvp, mvvm, or cqrs can name it when no ranked style cleared. architecture.idiom names a language layout present in the tree, and names the style only after ranked styles miss. The summary and a compact page carry the same hypotheses overview. `architecture_hypotheses.evidence` is inline up to 6000 bytes and past that a digest of hypothesis, pattern, gap, and health names and statuses; `response_detail` full returns it unabridged on the first page with signals, smell paths, notes, `pattern_catalog`, `style_rank`, and detection.closure (each pattern proved from structure, hinted, or only titled). repositories, one to eight, adds detection.services with nodes, package links, a topology, gaps, and weak spots. Names and cues are the replaceable rule table weavatrix.architecture-rules.v1. The default summary has complete graph totals, representative paths, dominant coupling, and cycle candidates; detail full pages every list in step, hypotheses on the first page only (later pages name them in `repeated_sections_omitted`). `analysis_id` is computed before paging. status is INCOMPLETE on a diagnostic, incomplete capture, rows past the page, more than 50 cyclic SCCs, or a condensation past its component, edge, or generation cap. `token_budget` can trim a summary or page and mark it INCOMPLETE; a cut list resumes at its first dropped row on the next page.

**`ci_restrictions`.** Local GitHub Actions jobs, literal check invocations, configured restrictions, and the enforcement this tree does not show. A workflow is not a run and not a remote required check. Each && or ; command of a run line is recognised (`cargo doc` counts as warnings-denied only when `RUSTDOCFLAGS` from workflow, job, or step env or an inline prefix holds -D warnings; `cargo package` and `cargo publish --dry-run` are packaging checks), and an npm run script a step names is followed one level; a check nested in a script never applies where its invoking step does not. ${{ }} run commands, shell control flow (if, case, loops, a || fallback other than true), and mutually exclusive configuration unions stay unknown in unresolved, and status stays INCOMPLETE while unresolved entries remain. Every run step is a restriction or an unresolved entry. `continue_on_error` is FALSE when absent, TRUE only for a literal true, and EXPRESSION otherwise. Without `max_results` the restrictions array is capped at 100 (maximum 500); `max_results` caps restrictions and slims the workflow and config side channels (a job's steps become a count). scope is a substring of the workflow path; one matching no workflow returns `NOT_FOUND` with up to 20 `scope_available` paths. scenario selects the changed-path case: event is a GitHub Actions event name in any case, refs/heads/ is dropped from branch, tag (push only, or a refs/tags/ branch) names a pushed tag, and `changed_files` are repository-relative (an empty, absolute, or .. path is an error). A push filter listing only tags never runs for a branch push, one listing only branches never runs for a tag push, and paths are not checked for a tag push. `config_inputs.read` lists the files the answer cites; `inventory_total` counts every config input. `token_budget` trims `config_inputs.read`, workflows, and unresolved before restrictions, and each cut list's _truncated flag says so. A `cargo_test` row's `target_kinds` lists the Cargo target kinds its flags build and is omitted when empty. Pass a restrictions row id to `explain_restriction`. This is not `ci_protection`.

**`ci_protection`.** Candidate local checks and declared architecture-rule bindings for an explicit file list; files is required. No git diff is read and no workflow runs. A worktree file the graph does not hold is `in_graph` false and UNMATCHED with an `unmatched_reason`, binds to no member, is counted in `unmatched_total`, and makes the answer INCOMPLETE. Membership and component ids are path labels. A cargo test candidate selects the targets its flags build: plain cargo test the lib, bin, test, and example targets, --all-targets benches too, and --test NAME only that test. A file whose binding cannot be proved returns INCOMPLETE with an explicit reason. `change_impact`, `graph_diff`, `verified_change`, and `prepare_change` do not include this block.

**`explain_restriction`.** Explain one local restriction: its invocation, when it applies, and the evidence it lacks. id is required and comes from a `ci_restrictions` row. A known id returns status FOUND, an unknown one `NOT_FOUND`. INCOMPLETE means the restriction list was truncated past 500, so the id might be on a later page. scenario is forwarded to the same report. A local workflow is not execution and not remote merge enforcement.

**`prepare_change`.** Select the architecture rules that name an intended edit. files is a required array of repository paths; intent is an optional note, echoed and not executed. Each file returns its contract component and the rules that apply to it. No contract yields state `NOT_CONFIGURED`, a starter contract, and write NONE. It neither verifies the graph nor writes .weavatrix/architecture.json: call `verify_architecture` for the verdict.

**`verify_architecture`.** Verify graph dependencies against the active .weavatrix/architecture.json; the contract is not edited. No contract returns state `NOT_CONFIGURED`, enforceable false, empty new, a starter, and write NONE. A loaded contract is enforceable unless an error row in `contract_diagnostics` says why not: state BLOCKED means new is non-empty or the contract cannot be enforced, and is the verdict on the current tree; PASS means new is empty. new[].fingerprint is the argument to `explain_architecture_violation` and `propose_architecture_exception`. Each blocking row carries rule.id, rule.action, and rule.severity; unknown rule actions fail closed. warnings are warn-severity rules that do not block, existing are baselined fingerprints, excepted are accepted exceptions, and fixed are baseline fingerprints no longer present. enforcement strict blocks baselined fingerprints too; `exceptions_ignored` and `exceptions_stale` name expired and unmatched exceptions. Each runtime cycle is its own budget.runtimeCycles row fingerprinted by its member set, so an exception accepts that cycle only. A warn row `component_files_not_scanned` names a directory inside a component that the scan policy excludes. `max_results` (default 50, 0 for all) caps each list beside its _total.

**`verify_capabilities`.** Resolve declared capabilities in .weavatrix/architecture.json against the static endpoints this revision exposes, in both directions; nothing is deployed. No contract returns state `NOT_CONFIGURED` with the unmapped endpoints; a contract without a capabilities section returns `NOT_DECLARED`, enforceable false, and a starter. Otherwise BLOCKED or PASS reports served, drifted, and orphaned claims. `max_results` trims unmapped, and `unmapped_total` is the full count. `include_tests` and `include_classified` add those endpoints.

**`explain_architecture_violation`.** Explain one active contract violation; fingerprint is required and comes from `verify_architecture` new or another active row. A fingerprint that is not an active violation, including a placeholder such as none, returns state `NOT_FOUND` and invents nothing. A hit returns state EXPLAINED, the fingerprint, its bucket, whether it blocks, and a brief violation. No contract returns the not-configured response. Nothing is written.

**`propose_architecture_exception`.** Return a reviewable exception proposal; nothing is written or approved. fingerprint (from an active `verify_architecture` violation) and reason are required. An unknown fingerprint returns state `NOT_FOUND`. A hit returns state `PROPOSAL_ONLY`, write NONE, its bucket with notes, and a proposal echoing fingerprint, reason, the optional expires, and a brief violation; an excepted one returns `ALREADY_EXCEPTED`. reason must not be empty and expires is a YYYY-MM-DD date. Save and review the exception yourself in .weavatrix/architecture.json.

**`open_repo`.** Retarget this process to another local repository; path is required. Refused unless the process was started with --allow-retarget; otherwise the launch root stays fixed and a child graph is read with the repository argument of the tool you want. build defaults to true; a build uses mode full (the default), no-tests, or tests-only, and precision graph or omitted (anything else is an error). scope is not an `open_repo` argument. With build false and that root already loaded, the cached graph is reused and `mode_applied` is false; a fresh build sets `mode_applied` true and reports `files_scanned` and `files_parsed`. Graphs unused for 20 minutes unload. This is not a way to escape a pin.

**`list_known_repos`.** The graphs this process has open and the recent request log: a session log, not a scan of the disk. `recent_requests` rows carry agent, repository, tool, time, reused, and ok, newest first; `recent_requests_total` counts the retained log and `requests_total` counts completed calls. A repository inside the launch root is named by its relative path, and . is the launch root. agent comes from each call's agent argument, truncated to about 80 characters, and is unset when omitted. There is no separate request id.

**`semantic_link`.** Rank symbols for a text query with the deterministic, local, lexical token hash weavatrix-token-hash-v1 over the symbol name, the path, up to 12 nearby doc-comment lines, the declaration line, and up to 24 body lines; test paths rank lower. A neural embedding is a different input: pass caller-supplied vectors instead, and omit query only then.

**`n8n_inventory`.** List n8n workflows, nodes, entry points, and analysis bounds from exported JSON already in the repository. path is an optional file or path fragment; a fragment can match tests/fixtures, which are real exports, not hidden. `max_results` is 1 to 500 (default 200); bounds.found, bounds.shown, and bounds.truncated describe the page. An empty workflows array means nothing matched. Secrets stay off the graph; n8n is not called and nothing is deployed.

**`n8n_trace`.** Upstream and downstream n8n port flow, output dependencies, and static subworkflow links for one node; label is required. No match returns state EMPTY, reason no matching node, and items []; an ambiguous label is an error that lists ids. depth and `max_nodes` (1 to 500) bound the walk; cursor continues from `page.next_cursor`. Unproved expression sites stay explicit gaps. Secrets stay off the graph.

**`n8n_context`.** Bounded n8n context for one node or workflow: proved dependencies, expression sites, consumers (including Execute Workflow callers in other workflows), and the unknowns that remain; label is required and resolves among n8n nodes only. A missing label returns state EMPTY; an ambiguous one is an error. `max_related` is 1 to 200 (default 24) per section. fragments holds the selected node's own JSON object from the export, found by its enclosing braces (n8n writes parameters before id, name, and type): path, `start_line`, `end_line`, the lines shown, and the node's id, name, type, and `type_version`. A Code node adds code, its program decoded line by line; a workflow shows its top-level keys with nodes and connections collapsed. A string over 160 characters is shortened inside its quotes and listed in shortened, a tall object keeps its first 30 and last 10 lines, and a cut sets `bounds.reasons` to include fragment. Secret values are replaced by `[redacted]`. Static export structure, not a workflow run.

**`dify_inventory`.** List Dify apps, nodes, modes, and analysis bounds from exported YAML already in the repository. path is an optional file or path fragment and can match tests/fixtures. `max_results` is 1 to 500 (default 200). An empty list means nothing matched. Dify is not called and no app runs.

**`dify_trace`.** Upstream and downstream Dify port flow, selectors, and typed data relations for one node; label is required: a Dify node title, raw node id, app name, or graph id; non-Dify nodes never match. No match returns state EMPTY and items []; an ambiguous label is an error. Conversation variables are directed edges; a string that merely contains the name is not a consumer. depth, `max_nodes` (1 to 500), and cursor (`v1:<offset>`) bound the walk.

**`dify_context`.** Bounded Dify context for one node or app: dependencies, selector sites, downstream consumers (`flows_to` successors and readers of its output or of a variable it writes), its own YAML lines, and explicit gaps; label is required. label is a Dify node title, raw node id, app name, or graph id; non-Dify nodes never match. A missing label returns state EMPTY; an ambiguous one is an error. Every section is always computed; task is echoed and filters nothing. `max_related` is 1 to 200 (default 24) per section; `bounds.sections` gives found, shown, and truncated for each. Reads the export; the app is not executed.

**`agent_inventory`.** List Agent Plugins, Skills, and MCP server bindings from local package files; nothing is launched. path is an optional plugin, skill, or MCP config fragment and can match tests/fixtures. `max_results` is 1 to 500 (default 200). An empty list means no package file matched. Skill tool names are declared bindings, not proved calls.

**`agent_trace`.** Declared origin, profile, transforms, and package bindings for one plugin, skill, or MCP server; label is required. A missing label returns state EMPTY; an ambiguous one is an error that lists ids. `max_related` caps the attached rows. Undeclared authorization stays a gap. The server described is not started.

**`agent_context`.** Bounded agent-package context: declared bindings, source fragments, and explicit authorization gaps; label is required. A missing label returns state EMPTY; an ambiguous one is an error. `max_related` is 1 to 200 (default 24). allowed-tools hits are declarations, not proved calls into those tools.

**`agent_change_impact`.** Compare two MCP catalog snapshots you supply and report contract changes, adapter compensation, and declared consumers; before and after are required repository-relative paths. A missing file matches no tools: the call succeeds with empty changes and bounds.found 0, which is not a removal. A tool missing from a partial catalog is unconfirmed, not removed. A schema change such as string to integer is incompatible; duplicate tool labels are ambiguous-identity. `max_results` is 1 to 500 (default 100). Neither catalog is launched.

**`diagram_inventory`.** List Mermaid flowchart diagrams, native elements, and explicit sidecar bindings. path is an optional Mermaid file, Markdown fence, or path fragment and can match tests/fixtures. `max_results` is 1 to 500 (default 200). An empty list means no diagram matched. Arrows are not code calls.

**`diagram_trace`.** Walk `declared_architecture` arrows inside one Mermaid diagram; label is required. A missing label returns state EMPTY; an ambiguous one is an error. Hops are declared architecture, never Calls: they neither clear dead code nor prove a production edge. depth, `max_nodes` (1 to 500), and cursor (`v1:<offset>`) bound the walk.

**`diagram_context`.** Bounded Mermaid context: source fragments, explicit bindings, and gaps that remain unproved; label is required. A missing label returns state EMPTY; an ambiguous one is an error. `max_related` is 1 to 200 (default 24). An arrow without an explicit binding stays a gap.

**`web3_inventory`.** List contract ABIs, compiler artifacts, and static viem or wagmi consumers already in the repository; no chain is contacted. path is an optional ABI, artifact, or consumer fragment and can match tests/fixtures. `max_results` is 1 to 500 (default 200). An empty list means nothing matched. Comment or string mentions are not consumers.

**`web3_trace`.** Walk proved ABI, artifact, and consumer bindings for one Web3 member, contract artifact, or call site; `label` is required. A missing `label` returns state EMPTY; an ambiguous one is an error. The walk is breadth-first over web3.binds edges, calls, imports, and a call site's enclosing function, so a step's hop is its fewest edges from the `label` and steps come nearest first; a file, `repository`, or package node never links two call sites. `call_sites` lists every call site reached as its own row with file, line, at (`file:line`), api, `member_name`, the enclosing function, and binding: `matched_artifact` with the artifact path that exists in the `repository`, or `artifact_not_found`, `member_not_found`, `ambiguous_member`, or unresolved with no artifact. `depth` is 1 to 32 (default 8), `max_nodes` is 1 to 500 (default 64), and `cursor` (`v1:<offset>`) pages the steps. A binding that is only a comment is not a consumer, and a call whose argument is not an object literal is an unresolved call site. Deployment is not queried.

**`web3_impact`.** Compare two ABI revisions and report consumer-specific interface deltas, including silent event-misdecode risk. baseline and candidate are required repository-relative ABI or artifact paths; provider is an alias for candidate. A missing file still succeeds with one changes row of kind `missing_input`, which is not `MEMBER_REMOVED` and not an empty ABI. Otherwise each change names the member, whether the topic signature stayed the same, `silent_misdecode`, and the static consumers on those files. `max_results` is 1 to 500. task is stored and does not change the diff. bounds.deployment is `not_provided`; no chain is read.

**`web3_context`.** Bounded Web3 context for one member: the ABI fragment, proved call or decoder sites, and explicit deployment gaps; label is required. A missing label returns state EMPTY; an ambiguous one is an error. task defaults to inspect; `max_related` is 1 to 200 (default 24). Deployment and chain state are gaps unless the repository holds that evidence; no RPC call is made.

## Measured coverage

`coverage_map` is useful when you need hit maps on the same graph as
impact and architecture — which files a runner actually touched, not
which tests *look* related. It is not a test runner and not a CI gate
by itself.

**What you need**

1. A measured report already on disk. The engine opens the first of:
   `lcov.info`, `coverage/lcov.info`, `.weavatrix/coverage/lcov.info`,
   `tarpaulin-report.json`, `target/tarpaulin/tarpaulin-report.json`,
   `target/llvm-cov/coverage.json`, `coverage/coverage-final.json`.
2. A producer. Weavatrix Quality (`quality_run` / `wvq run`) writes
   `.weavatrix/coverage/lcov.info` with the project's own frozen runner
   (llvm-cov or tarpaulin when installed; Vitest/Jest/Bun/Go coverage;
   Playwright only if no other JS runner owns the package). You can
   also write that file yourself.
3. A toolchain that can actually instrument. `windows-gnu` rustc cannot
   link `profiler_builtins`, so `cargo llvm-cov` fails there. Use an
   MSVC toolchain, or `cargo tarpaulin`, or a JS/Go coverage reporter.

**Produce, then ingest**

```sh
# Sibling product — builds the file this crate searches for
npx -y @weavatrix/wvq run --repo . --change current \
  --base origin/main --head WORKTREE --scope all

# Or the same LCOV path without Quality (MSVC rustc on this tree)
cargo +stable-x86_64-pc-windows-msvc llvm-cov test \
  -p weavatrix-rust --lib --lcov \
  --output-path .weavatrix/coverage/lcov.info

weavatrix-rust tool coverage_map .
weavatrix-rust tool coverage_map . --select=/measured_coverage
```

`measured_coverage.present = true` means a report was parsed. `present =
false` with `status: COMPLETE` is unmeasured plus labeled static
reachability — not 0%, not a pass. `source` always says Weavatrix did
not execute tests.

## Standalone CLI

```sh
cargo install weavatrix-rust
weavatrix-rust analyze . --pretty
weavatrix-rust list-tools
weavatrix-rust tool verify_architecture .
```

For an unattended loop, `tool` writes one-line JSON with `--compact`, takes
its arguments from standard input with `--stdin`, and prints a single field
with `--select=/pointer` so a result can be written straight into a table.
Exit `0` means the operation answered, `1` that it could not run, and `2` that
it answered with a `BLOCKED` state or verdict.

## Report

```sh
weavatrix-rust report .
```

Writes `index.html`, `REPORT.md`, and `data.json` into `.weavatrix/report`.
The page is self-contained: it carries its own stylesheet, script, and module
map, references no external host, and escapes everything it reads out of the
repository. It leads with the architecture verdict, which is the part a
discovery tool cannot produce, and the map outlines the modules carrying a
violation.

The composer is `report::compose`, which returns bytes and writes nothing.
Publishing a document is an explicit act by a person at a command line, never
a side effect of a query, so the read-only operation surface stays read-only
and the CLI is the only component with a write path. It writes those three
names and removes nothing.

## Product boundary

This repository owns analysis, evidence, repository state, and read-only
operations. MCP transport and npm packaging belong to `weavatrix`; source
editing belongs to
[`weavatrix-refactor`](https://github.com/sergii-ziborov/weavatrix-refactor),
and licensed network workflows belong to
[`weavatrix-online`](https://github.com/sergii-ziborov/weavatrix-online).

## Safety boundary

- `#![forbid(unsafe_code)]` in the engine;
- no network implementation and no application-source writes; the standalone
  CLI writes only the report a person asks for by name, and nothing in the
  crate deletes;
- no execution of analyzed repository code;
- no spawning ripgrep, Node, Python, or language servers; `git_fetch` is the
  one operation that launches Git, and it writes only the fetch cache;
- canonical-path containment for repository reads;
- deterministic pagination and bounded results;
- explicit limitations instead of fabricated certainty.

## Development gates

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --test architecture
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
```

## Documentation

- [Getting started](docs/getting-started.md)
- [Architecture Firewall](docs/architecture-firewall.md)
- [Operation reference](docs/tool-reference.md)
- [Evidence model](docs/evidence-model.md)
- [Languages and repository surfaces](docs/language-support.md)
- [Engine, CLI, and product boundary](docs/engine-and-cli.md)
- [Architecture](docs/architecture.md)
- [Dependencies and feature boundaries](docs/dependencies.md)
- [Benchmark methodology and evidence](docs/benchmarks.md)

## License

MIT. Third-party crates retain their own licenses.
