# Changelog

## Unreleased

- Stop `god_nodes` from aborting on non-ASCII file names: the stylesheet suffix
  is compared as bytes. YAML parse diagnostics and the Xcode target window no
  longer split a multi-byte letter either.
- Fit `change_impact` token budgets by dropping Git and documentation rows
  first, finding the dependents that fit by bisection instead of a quadratic
  trim, and giving the room left over back to changed files and unresolved
  seeds. Edited symbols are cut only after the dependents reach their floor.
- Trace a Bun route-table entry whose value is a function literal through the
  calls written inside it. A route registered for any method (`ANY`, `ALL`,
  or a direct Bun route value) now answers a `GET` filter in `trace_endpoint`
  when no route of the exact method shares its path, and gives `select_tests`
  plans an HTTP witness.
- A trailing slash is significant only for Bun route tables. Express, FastAPI
  and Django routes match a client URL with or without it, as before 2.17.20.
  `trace_api_contract` reports the two slash spellings of one such
  registration as a single endpoint.
- `verified_change` still blocks on new health findings when only the
  candidate side of the comparison was cut at its cap; a cut baseline remains
  a limitation because newness cannot be proven.

## 2.17.23 - 2026-12-03

- Follow JavaScript and TypeScript test requests through HTTP helpers to an
  exact served route, its handler, and changed backend declarations.
  Both test plans show the client call sites and the server registration.
- Enforce `change_impact` token budgets, preserving edited symbols, production
  dependents, their listed witnesses, and counts when trimming is needed.

## 2.17.22 - 2026-12-03

- Test plans verify the argument at a dispatcher call site and follow it
  through forwarding parameters. They show the source position of the key
  and report dispatch they cannot resolve. `verified_change` uses the same plan.

## 2.17.21 - 2026-12-03

- Add a compact `select_tests` plan with revision-bound static call paths
  and explicit gaps. Reuse the same plan in `verified_change`.
- Apply `token_budget` to `trace_endpoint`, keeping the registration and
  resolved handler and prioritizing one static call chain.

## 2.17.20 - 2026-12-03

- Preserve Bun route aliases ending in a slash and inventory direct route
  values as `ANY`. HTTP contract traces distinguish explicit slash aliases.
- Bound hot-path metrics to parser-provided function extents, including
  JavaScript and TypeScript arrow expressions.
- Preserve callers and callees in context bundles, prioritize the requested
  category, and keep bounded source previews aligned with their metadata.

## 2.17.19 - 2026-12-03

- Bind the handler of each method in Bun-style route tables and share the
  binding with cross-repository HTTP contract filters. An unresolved method
  value yields an incomplete trace at the registration site.
- Select changed Bun E2E and integration suites, recognize Swift and C/C++
  naming conventions, and keep module mentions as corroboration or fallback.
  Report when the output cap cuts suites.
- Compare health findings against the requested Git revisions in
  `verified_change`. Existing and uncomparable findings request review.
  New findings include compact file and line witnesses in `blocker_evidence`.

## 2.17.18 - 2026-11-30

- n8n_context now shows the selected node's own definition on a real n8n
  export. The fragment was the line of the node's `name` plus one line before
  and twelve after, but the editor writes `parameters` first and `id`, `name`,
  `type` after it, so on a pretty-printed export the fragment began at `id`
  and ran into the next node (a Code node's program and a Set node's
  expressions were never shown, and the last node of the file showed the
  connections), and on a minified export the one-line file came back whole,
  without a bound. The node is now found by its enclosing braces, so the
  fragment carries the object's real `start_line` and `end_line`, the same on
  CRLF files, and the node's `id`, `name`, `type` and `type_version`. A Code
  node adds `code`, its `jsCode` or `pythonCode` decoded line by line (first
  30 and last 10 lines of a long program, with `total_lines`). A string over
  160 characters is shortened inside its quotes and listed in `shortened`, so
  the keys after it stay visible; a tall object keeps its first 30 and last 10
  lines with an omitted-lines row, and a one-line object is cut only after a
  whole value. A cut adds `fragment` to `bounds.reasons`. Secret values are
  replaced by value rather than by whole line, so a node named `Get Token`
  keeps its name. A workflow shows its top-level keys with nodes and
  connections collapsed.
- shortest_path now finds the paths that exist by default and says plainly
  when a bound, not absence, ended the search. `max_edges` defaulted to 4096
  examined edges, so on this repository's 31000-edge graph the real six-call
  chain from `tool` in `src/main.rs` to `adjacent` in `walk.rs` and the
  three-import chain from `src/main.rs` to `src/operations/graph/walk.rs`
  answered found false (MAX_EDGES) until `max_edges` was raised past 8000.
  The default is now 1000000, enough to cover the whole graph of a repository
  with several hundred thousand edges (a search is linear in the graph), and
  `max_edges` is declared in the schema with its default and minimum (the
  schema had called it a plain integer from 0, while 0 is an error). Every
  answer carries `edges_examined`, and a search that found no path carries
  `stop_detail`: a cut by `max_edges` or `max_hops` names the bound, what was
  examined, and the parameter to raise, and says it is not evidence of no
  path; a complete search says no path exists for these relations and
  direction. A search is no longer reported as cut by `max_edges` when it
  examined exactly that many edges and ran out of edges, or by `max_hops`
  when the nodes at the hop limit had no edge left to follow.

- web3_trace now walks breadth-first over real edges, lists every call site
  as its own row, and cites only artifacts that exist. The walk was a stack
  depth-first search, so a hop count was whatever route it met first (a node
  two edges away could be reported at 3, and hops ran 8 then back to 5), and
  it crossed file and repository container nodes, so one call site led to
  every file in the repository and to the domain bookkeeping nodes each
  symbol owns. It now follows `web3.binds` edges, calls, imports, and the
  function enclosing a call site, nothing else: a step's `hop` is its fewest
  edges from the label, steps come nearest first, each carries `via` and
  `at` (`file:line`), and `call_sites` repeats every consumer reached with
  `api`, `member_name`, `enclosing`, `binding`, and `artifact`. The
  extractor took the next object literal after a call's name as that call's
  argument, so in `writeContract(wallet, approval.request)` followed by
  `writeContract(wallet, { ... })` the first call swallowed the second: one
  row started on the first call's line and the real call site was gone. It
  now reads only a top-level object-literal argument of the call itself, and
  a call that passes a variable is listed as an unresolved call site. A
  consumer whose import resolved textually to a file that is not in the
  repository was labelled `matched_artifact`; the extractor now records only
  `web3.binding:import_resolved`, and the binding is `matched_artifact` only
  when a `web3.binds` edge proves it, otherwise `artifact_not_found`,
  `member_not_found`, `ambiguous_member`, or `unresolved`, with `artifact`
  null. The default `depth` is now 8 (it was 1 and described nowhere), the
  schema and description state the 1 to 32 and 1 to 500 ranges, `max_nodes`
  accepts up to 500 (the code capped it at 200), and a bound error names its
  argument (`max_nodes must be between 1 and 500`, not `count`). web3_impact
  accepts `max_results` up to the 500 its description gives, and
  web3_context consumer rows carry the same `at`, `binding`, and `artifact`
  fields.
- list_communities and get_community no longer split most files into
  one-file communities. The subsystem view called any file with three
  coupled neighbours in two directories a shared utility and gave it a
  community of its own, so a file that merely imported from three modules,
  and the module files it imported, each stood alone: on this repository 387
  of 410 communities held one file. A utility is now a file that
  `hub_degree` or more files depend on from two or more other directories;
  it stays in its own directory and its edges never merge two directories.
  Directories merge when they share `resolution` coupled file pairs and the
  merge raises modularity within their connected part, so a group that
  couples with nothing else never moves an existing key. A directory with
  one coupled file joins the group it couples with most, and files with no
  coupling are counted in `isolated` instead of being dropped silently. On
  this repository the view now gives 75 communities of 2 to 17 files and 2
  isolated files. `communities_total` counts the communities beyond `top_n`,
  and the algorithm is named `directory-modularity`.
- select_tests sees through dispatch hubs. A function whose calls fan out
  through 6 or more match or switch arms keyed by string literals (`"name" =>
  handler(..)`, `case "name":`) is a dispatch hub; a symbol walk up from the
  changed file finds the keys whose handler reaches it within `depth`, and a
  suite that names such a key as a string literal is selected with
  `dispatch_key` (`key`, `hub`, `via`), even when it imports nothing. A suite
  that reaches the change only through the hub's file without naming a
  reaching key is a `hub_dependent`: it moves out of `tests` into the
  path-only `weak_tests` tail, counted by `weak_total`. On this repository a
  change to `health/clones/threshold.rs` now ranks its own two `#[test]`
  functions and the six suites that name `find_duplicates` first, instead of
  101 suites that sat mostly in alphabetical order. A changed source file with `#[test]` or other
  test-only functions selects itself with `in_file_tests`. Suites order by
  code evidence before parent-module mentions, then by the distance of that
  evidence, the strongest reason, the number of reasons and path, never by
  path alone; each lists at most 3 reasons with `reasons_total`, which bounds
  a merge-range answer. `status` is `INCOMPLETE` with `limits` when a bound
  cut a walk (it always said `COMPLETE`), `unindexed_files` lists changed
  files the graph does not hold, `dispatch_keys` lists the reaching keys,
  `max_nodes` defaults to 1000 (was 200, which cut the walk on this
  repository), and suite text is read from disk for the languages the
  snapshot does not capture, so module mentions and keys in JavaScript and
  TypeScript suites are found.
- trace_endpoint walks from the route's handler, not from the file that
  registers the route. The registration is read back from source: the last
  name passed (`app.get('/x', auth, listItems)`) is the handler and earlier
  names are middleware, a function literal passed inline is traced through
  the calls written inside it, an axum `get(get_user).post(update_user)`
  router gives each method its own handler, and a decorator or route
  attribute names the function it is written on. Rows are ranked by call
  distance from the handler, so `max_nodes` keeps the handler and its direct
  callees first, and the new `handler` block reports `resolution`, `ids`,
  `middleware` and `registered_at`. A registration whose handler cannot be
  resolved is `INCOMPLETE` and shows only where it is registered, instead of
  every function of every module the route file imports. A `handler_file`
  suffix that matches several files is an error listing them, and candidate
  paths keep their case. A route written only by test code (a test file, a
  test-only declaration, or a string inside a `#[test]` function) is traced
  with `test_sourced: true` and a note; production routes win over it and
  `test_sourced_skipped` counts the ones left out.
- A decorator or annotation route (`@app.get("/x")`, `@GetMapping("/x")`)
  is exposed by the function it decorates, not by the declaration before it,
  and `app.use('/admin', requireAuth, adminRouter)` mounts every imported
  router it passes, so a router behind middleware is found by its full URL.

- find_dead_code: a JavaScript or TypeScript function or class named as a
  value (`handler = onClick`, `{ run: start, stop }`, `[a, b]`,
  `cond ? a : b`, `export { later }`, `export default App`) now carries a
  `references` edge, and so does a Rust path passed to a function or method
  (`apply(render)`, `.and_then(manifests::parse)`). `include_str!`,
  `include_bytes!` and `include!` add an `imports` edge to the embedded file,
  with the detail `repository file embedded at compile time` and the new
  `ImportFact::embedded` flag, so embedded assets are reachable. Candidates
  are sorted strongest first before `top_n` cuts them, and `total_candidates`
  counts them all. `entry_points` is at most 10 ids, under `path` when it is
  set, beside the new `entry_point_count`, instead of every entry point. A
  Rust, JavaScript or TypeScript function inside a reachable file that
  nothing calls, references or imports is now a candidate: 85 when private,
  25 when exported. Tests, `main`, the exports of an entry file, a name its
  file declares twice and methods are not reviewed, nor are Rust functions in
  a build without `lang-rust`.
- Rust imports follow the module tree rustc builds. `use super::cycles`
  reaches the file a `#[path = "graph/cycles.rs"] mod cycles;` loads, a
  `mod roots;` inside a `#[path]`-loaded file resolves beside that file (rustc
  treats it as a `mod.rs`), and `#[path]` inside an inline module starts from
  that module's directory. A `crate`, `self` or `super` path that matches no
  file is an `import.unresolved` diagnostic instead of a `package:rust:super`
  node. A local passed to a method (`set.insert(key)`) no longer references
  a same-named item, so find_dead_code and get_neighbors stop reporting
  `#[path]` children as unreachable and locals as uses of imported functions.
- select_tests follows reverse dependencies to depth 6 by default (was 3).
  Now that a barrel import reaches only the modules that provide its names,
  a suite that calls a deep module through a crate or package root sits
  4 to 6 hops away, so depth 3 missed it. `depth` still accepts 1 to 6.
- verify_architecture: an import through a re-exporting barrel (a JavaScript
  `export { x } from`, a Rust `pub use`) gets an import edge only to the
  modules that provide the names it imports, so `import { a } from
  './index'` no longer violates a rule against a sibling module the barrel
  also forwards; a namespace or side-effect import of a barrel names the
  barrel only. Each runtime cycle is its own `budget.runtimeCycles` row,
  fingerprinted by its member set, so an exception accepts one cycle instead
  of every cycle. A directory inside a component that the scan policy
  excludes, such as a nested `vendor/`, is named by the warn diagnostic
  `component_files_not_scanned`. A contract, tsconfig or jsconfig saved with
  a UTF-8 BOM is read.
- Every tool refuses an argument its input schema does not declare, and the
  schemas now say `additionalProperties: false`. Arguments that were declared
  but never read are retired with a reason in the error: `timeout_ms`,
  `max_references` and `include_container_importers` on the walks,
  `augment_seeds`, `context_filter` and `include_low_signal` on query_graph,
  `max_reexports`, `max_source_files` and `include_classified` on
  context_bundle, `changed_files` on run_audit, `baseline_mode` and
  `confirm_token` on get_architecture_contract, `test_timeout_ms` on
  verified_change, and `task` on the agent and Mermaid context tools.
  Arguments that were honoured but undeclared are declared:
  `include_tests` and `include_classified` on get_neighbors and
  find_references, `include_tests` on query_graph, god_nodes, list_endpoints
  and trace_endpoint, `direction` on the n8n, Dify and Mermaid traces, and
  `task` on n8n_context and dify_context, where an impact, change, rename,
  remove, delete or consumer goal lists the consuming nodes. `token_budget`
  stays accepted by every tool; one that cannot apply it answers in full and
  says so.
- Out-of-range and unknown values are errors instead of plausible answers: a
  `relation_filter` name no edge carries, `top_n` 0 (god_nodes,
  list_communities, module_map), `max_members` outside 1 to 2000, `top_k`
  outside 1 to 30 for a semantic_link query, an unknown `mode`,
  `flow_direction`, `intent`, `response_detail`, `selection` or `action`, and
  a wrongly typed number. Parameters that were accepted and ignored now take
  effect: query_graph `intent` sets the walk direction and a chosen `mode` is
  echoed as `traversal`, search_code `before`/`after` return context lines,
  read_source `after` counts from a label's last line, semantic_link
  `min_similarity` filters a query's hits, graph_diff `path` limits the diff,
  and get_architecture_contract previews a `candidate_contract` with the
  verdict it would produce. prepare_change and ci_protection normalize
  backslash, `./` and in-root absolute paths; ci_protection refuses an empty
  list and a path missing from the worktree.
- `repository_context` is compact by default: `root` and `head` (the first
  12 hex digits of Git HEAD). `graph_stats`, `list_known_repos`, `open_repo`,
  `rebuild_graph` and any call with `response_detail` full carry the full
  block (`root`, `git_head`, `graph_age_seconds`, `scan_revision`), and a
  revision the answer already prints is not repeated, so `graph_stats` no
  longer prints its hash twice. `run_audit` and `trace_api_contract` keep
  `scan_revision`, the value their revision-bound evidence names.
- `tools/list` for the 66-tool catalog is 40.7% smaller on the wire
  (155,130 to 92,017 bytes through the 1.17.19 host). The four envelope arguments are one line each in every schema, and
  `tools::server_instructions()` holds the full explanation for a host to send
  once in the MCP `initialize` result. Tool and field descriptions no longer
  repeat what another field's schema states, and an empty `required` list is
  omitted. Every tool, field, enum and default is unchanged.
- Snapshot comparisons no longer report a declaration that only moved as
  removed and added. Symbol ids keep their encoded start line; `graph_diff`,
  `change_impact` (and the impact inside `verified_change`) and
  `perf_attribution` first pair what only one side has by file, kind and the
  id without its position (an owner-scoped `domain:*` id by its owner without
  the position), namesakes by unique content and then in order of occurrence;
  an uneven group stays removed and added. A pair is a pure line shift only
  when its content and start column are equal, so `fn f` becoming
  `pub(super) fn f` is a change. The one removed and the one added
  declaration with the same kind and declaration-text fingerprint in another
  file or under another name is a move.
- `graph_diff` counts exclude these pairs. A new `relocations` object counts
  `nodes_line_shifted`, `nodes_moved` and `edges_line_shifted` (an edge equal
  once its paired endpoints are renamed, apart from its provenance line);
  `nodes.moved` lists the moves, and each `nodes.changed` row states `change`
  and `matched_by` (`id`, `line_free_id`, or `fingerprint` for a move whose
  declaration line also changed). A same-id node whose only difference is
  its span is a line shift, not a change. `change_impact` reports a moved
  declaration with the same fingerprint as `relocated`, an owner-scoped
  domain node that only followed its owner as `line_shift`, and a
  declaration whose text before the name changed as `signature`.
  `perf_attribution` steps gain `line_shifted_symbols` and `moved_symbols`;
  those declarations are not credited with the step delta.
- Completeness flags no longer overclaim. `get_dependents` (label seed),
  `find_references`, `shortest_path` and `query_graph` say
  `evidence_completeness` INCOMPLETE, with a `limits` list naming why, when a
  bound cut the answer (`max_nodes`, `max_depth`, `max_work`, `max_hops`,
  `max_edges`, `token_budget`) or a known extraction limit applies to the seed:
  `receiver_calls_partial` for a Rust method, `same_name_twin` for a same-kind,
  same-name declaration in the same file, `unlinked_call_sites` when the
  seed's own file calls it on a line no edge records, and (references only)
  `unlisted_use_imports` for `use` lines that are not rows. The last two carry
  their `file:line` evidence. `stop_reason` still says whether a bound stopped
  the walk. A `query_graph` budget trims edges farthest from the seeds first.
- `map_stacktrace` counts every frame: `total_frames` is the full count and a
  `max_frames` cut is INCOMPLETE with `omitted_frames`. `diagram_context` and
  `agent_context` bounds count the relations `max_related` cut, and
  `diagram_context` matches bindings over all of them before its cap.
  `run_audit` takes its verdict and `findings_total` from the full finding set,
  so `max_findings: 0` no longer turns findings into PASS. `search_code` keeps
  its first match when `token_budget` is below one match and names the cut in
  `limits`.

- The scan honours `.git/info/exclude` (including a linked worktree's shared
  one) and the global `core.excludesFile` at a work tree root, as Git does,
  and `scan_exclusions` names what they and the directory policy left out.
  `find_duplicates` compares exactly the graph scanner's files: when the
  clone scanner's own walk of the root would read more, it runs on the
  largest directories whose walk does not (`statistics.detector_runs`), so
  agent worktree copies no longer push the default call over the candidate
  limit or hide the main tree's pairs. Nothing is written to disk for it. A
  detector limit is reported as a limit, and skipped over-common buckets are
  counted in `statistics`.
- Production views treat `testdata`/`__fixtures__` directories, benchmark and
  result data files, and Rust files only a `#[cfg(test)] mod` declares as
  non-product: `module_map`, `list_communities` (both views),
  `get_community`, `architecture_inventory` components, `god_nodes` and
  `hot_path_review` fan-in, which now counts only visible callers.
  `graph_stats` adds `non_product_node_kinds`; `include_non_product: true`
  still shows everything.
- Rust calls resolve through the module tree the source declares.
  `spans::trim_pairs()`, `super::m::f()`, `crate::a::b::f()`, `self::f()`,
  `use x as y` aliases, `pub use` re-exports, unambiguous glob imports,
  `#[path]` modules, `Type::assoc()` and `Self::assoc()` are calls edges. A
  module reference that only restates such a call is no longer emitted.
- `mod x;` in `tests/*.rs`, `benches/*.rs`, `examples/*.rs` and
  `src/bin/*.rs` resolves next to that file, as Cargo builds it.
- `Type::assoc()` binds only to a method of an impl whose self type is the
  type the path names. A same-named type elsewhere, or a method that only a
  derive provides, is not the target.
- A bare Rust name never binds to a method. A name the file sees only through
  the prelude, the standard library or another crate (`Result`, `Option`,
  `weavatrix_graph::Node`) no longer binds to a repository item that shares
  it. Rust and Go no longer use the "unique repository symbol match" rule;
  Python and Java still do.
- Go imports resolve through the module path in `go.mod`, so import edges
  survive a checkout whose directory name differs from the module. Inside a
  `go.mod` module, an import path outside every module is external.
- Go calls bind in package scope. A call through an import of the standard
  library or a third-party module never binds to a repository method; that
  includes versioned paths (`math/rand/v2` is `rand`, `gopkg.in/yaml.v3` is
  `yaml`). A call on a value binds to a method of the same file, else the one
  method of that name in its package, else the one in the repository packages
  the file imports. A bare call never binds to a method.
- New `provenance.detail` values: `resolved through the Rust module path`,
  `resolved as an associated function of the named type`, `resolved through
  a Rust use declaration`, `resolved in the Go package scope`, `resolved
  through a Go package import`, `resolved as the one method of this name in
  the Go package`, `resolved as the one method of this name in the imported
  Go packages`. A target in a file the source imports keeps `resolved through
  an import of the defining module`, which runtime cycles trust.
- The Rust module walk remembers each lookup for one reference, so glob
  cycles (`pub use child::*` with `use super::*`) cost one visit per module.
- Rust method calls through a receiver are calls edges. `self.m()` binds to
  `m` of the implementing type in any of its impls, in any file
  (`resolved as a method on the implementing type`). `state.m()` binds to the
  method of the type a parameter or `let` declares (`state: &RepositoryState`;
  `resolved through the receiver's declared type`); a shadowing `let`, closure
  parameter or pattern ends that type. Any other receiver binds only to the
  one repository method of that name, never for a common standard-library
  name (`clone`, `len`, `get`, `push`, ...), only when the method's type is in
  scope of the calling file, and never on what another method returned
  (`state.graph().node(..)`); those edges say `resolved as the only repository
  method of this name` with `medium` confidence. A declared type that is not a
  repository type never falls back to that rule. A method call edge starts at
  the method name, so `go_to_definition` and `find_references` work at the
  call column and a chained call is on the line that names it.
- Calls inside `json!` (keys and values of nested objects and arrays),
  `assert!`/`assert_eq!`/`assert_ne!` and their `debug_` forms, `panic!`,
  `unreachable!`, `todo!`, `unimplemented!` and `vec!` are calls edges of the
  enclosing function. An item declared once per `#[cfg]` variant in one module
  (`changes` under `feature = "git"` and `not(feature = "git")`) is no longer
  an ambiguity: a reference to it is an edge to every variant, since the build
  compiles exactly one of them. A variant calling its own name reaches only
  itself.

- One directory policy for every repository walk: the graph build and
  refresh, `search_code`, `find_duplicates`, and revision blobs for
  `change_impact`, `graph_diff`, `select_tests` and `verified_change`.
  `build`, `dist` and `coverage` are skipped only directly under the
  repository root, so a nested module such as `src/operations/build/` is in
  the graph, the search index and every tool. Package stores, environments,
  VCS metadata, `target` and agent worktrees stay out at any depth.
- `graph_stats.scan_exclusions` lists skipped directories that hold readable
  files and that Git does not ignore; `module_map` and `run_audit.scope` carry
  it when it is not empty. `run_audit.scope` also counts production, test and
  classified files and names the largest classified directories. Rust modules
  under `src/` named `build`, `ci`, `docs` or `scripts` count as product code.
- Worktree changes match `git diff <base>`: a CRLF checkout of an LF blob is
  no change under `core.autocrlf` (read from the system config of the `git`
  on `PATH`, including Scoop and portable installs) or a `text`/`eol`
  attribute; a tracked file that is ignored since and edited is still a
  change. `graph_diff` compares such files without their byte length and
  source fingerprints instead of reporting every declaration as changed.
- `find_duplicates` gives files under nested `build`/`dist`/`coverage` a
  function-fragment pass (`statistics.nested_output_files`) and reports pairs
  dropped inside agent worktrees as `suppressed.policy_excluded_pairs`.
- A truncated `search_code` answer over nested roots keeps the first matches
  by repository path.
- Every Git-reading tool resolves revisions through one resolver with Git's
  syntax and precedence: full and abbreviated object ids (an ambiguous prefix
  is an error that lists every candidate), `origin/main`, `remotes/origin/main`,
  `origin` (its `HEAD`), tags (annotated tags peel to their commit), `@`,
  `~N`, `^N`, `^{commit}`-style peels and mixed chains such as `HEAD~2^2~1`.
  A full id that is not in the object store is refused instead of failing
  later, so `perf_attribution` skips it. `A..B` is accepted where a tool
  compares two revisions (`git_history` revision, `graph_diff` base_ref,
  `change_impact`/`select_tests` base, `cross_repo_git` diff) and refused by
  name elsewhere; `A...B`, reflog and `REV:PATH` forms are refused.
  `git_read_blob` says when a path names a directory rather than a file.
- `git_history` analytics and `cross_repo_git` histories and shared_commits
  stop at a shallow-clone boundary instead of failing: commits whose parent
  is missing report `parent_missing`, analytics add `shallow_boundary`, and
  cross-repo answers set `history_truncated`. A root commit's changed files
  are its whole tree, as `git log --name-only` lists them.
- JavaScript and TypeScript structure is corrected by an in-engine script
  pass: an expression-bodied arrow, an interface method signature or an
  overload no longer owns the declarations and calls after it, arrows with
  destructured parameters are functions, files without semicolons split
  statements correctly, a passed function name has its own position, and a
  member call on a whole imported module (default export, namespace or
  `require`) resolves to that module's declaration. A column inside a name
  resolves like its first column, and a usage of the name under the cursor
  wins over an alias or a definition of the same size.
- An Agent plugin overlay (`.claude-plugin/`, `.codex-plugin/` and the
  others) or a `skills/` directory at the repository root is recognised as
  a native manifest, and its package is the repository root rather than the
  overlay directory itself.
- n8n: a `workflow_id:` reference is a join point (`n8n.workflow_ref`), not
  a workflow, so n8n_inventory no longer lists it; n8n_trace lands a call or
  `settings.errorWorkflow` hop on the providing export's entry node, and a
  reference nothing provides says so. Containment binds exact locators, an
  `onError: continueErrorOutput` node's last output is its error path, a
  model, tool or memory attached to an agent configures it instead of
  flowing into it, and a connection to a missing or ambiguous display name
  is named. A walk reports `depth` only when something lies beyond it, and
  parallel arrows that differ only in detail stay separate. Mermaid reads
  every link form (`-.->`, `==>`, `~~~`, `o`/`x` heads, inline text), and a
  non-flowchart diagram keeps its own kind. Dify reads selectors on every
  node type and assigner writes; YAML flow collections are parsed.
- Architecture contracts are normalised and shape-checked on load: component
  paths lose `./`, `\`, repeated and trailing `/`; a rule with empty `kinds`,
  `from` written as a string or an undeclared component is refused instead
  of selecting nothing. `contract_diagnostics` (on get_architecture_contract
  and verify_architecture) name a component that selects no file and an
  unread top-level section; an error row keeps the verdict from passing.
  `enforcement: strict` blocks baselined fingerprints too. An exception past
  its `expires` date, switched off or malformed is listed in
  `exceptions_ignored`, and one matching no violation in `exceptions_stale`.
  verify_architecture takes `max_results` (default 50, 0 for all) and adds
  `_total` and `truncated`; a candidate preview normalises the candidate and
  carries the same diagnostics. explain_architecture_violation and
  propose_architecture_exception read the verdict's own buckets (`bucket`,
  `blocking`, `notes`, `ALREADY_EXCEPTED`), name a verify_capabilities
  fingerprint, and refuse an empty reason or a malformed `expires`.
  verify_capabilities lists unmapped endpoints without a contract. The
  starter and architecture_inventory count only code: data files, a lone
  `plugin` file and non-resource YAML no longer name a style or a role.
- build_graph says it reads no lockfile, echoes the applied `max_members`,
  marks a registry dependency `EXTERNAL_DECLARATION` and leaves only a local
  spec no member claims (npm `workspace:`, `file:`, `link:`) unresolved,
  which `analysis.unknowns_total` counts and which makes the status
  INCOMPLETE. A Cargo `build.rs` (or `package.build`) is a `custom-build`
  target that build-dependencies name as `source_target`. ci_restrictions
  recognises every `&&`/`;` command of a run line and follows `npm run`
  scripts one level, keeps `${{ }}` commands and shell control flow in
  `unresolved`, answers a `scope` matching no workflow with `NOT_FOUND` and
  `scope_available`, validates `scenario` (event name, `refs/heads/`,
  repository-relative `changed_files`), trims config digests, workflows and
  unresolved before restrictions under `token_budget`, and gives a
  `cargo_test` row its `target_kinds`. ci_protection marks a worktree file
  the graph does not hold `in_graph: false` and `UNMATCHED` instead of
  binding it to the root member, counts it in `unmatched_total`, and selects
  the Cargo targets a `cargo test` command's flags build.
- trace_api_contract proves an HTTP call segment by segment: a client URL is
  a literal, a `${...}` template or a `+` concatenation, a leading dynamic
  part is a base URL (`TEMPLATE_PREFIX`) and an inner one fills one route
  parameter (`TEMPLATE_PARAM`), so `/api/orders` no longer matches
  `/api/orders-archive`, and a method mismatch needs every endpoint of the
  path to refuse the method. Only routes a visible backend source exposes
  are endpoints. `method` is upper-cased and exact, `changed_files` selects
  endpoints by exposing or handler file and names files not in the graph,
  `page_size` bounds every contract array, `response_detail` full adds the
  endpoint node and callsite text, and a `max_endpoints` or
  `max_source_files` cut makes the answer INCOMPLETE with its reason. An
  event whose transport comes only from a file-level import is listed as
  `inferred_transport_evidence` and does not block the release gate. The
  never-read `client_names`, `client_wrappers`, `auto_discover_wrappers`,
  `max_impact_depth`, `max_affected_files` and `top_n` are retired, and
  `runtime_config` is refused in favour of `runtime_evidence_files`.
- n8n_context always lists consumers, whatever the `task` wording, and a
  workflow or its Execute Workflow trigger lists the Execute Workflow and
  error-workflow nodes of other workflows that call it. Exactly
  `max_related` rows is no longer a cut, `bounds.found` counts the rows
  before the cut, and dependency and consumer rows are one per relation,
  target and evidence span: an expression read points at its own line and
  carries its `detail` (`first`, `linked-item`). A label resolves among n8n
  nodes only, so a Dify node or code symbol with the same title is never
  selected.
- trace_api_contract decides HTTP method mismatches and route precedence
  against every served endpoint: a `method`, `path`, `changed_files` or
  `max_endpoints` cut only chooses the rows shown, so a PUT filter no longer
  flags the DELETE calls another endpoint of the path serves. Like a router,
  a call binds to the most specific route that accepts its method
  (`/api/users/me` before `/api/users/:id`), and a literal that fills a route
  parameter is `TEMPLATE_PARAM`, not `EXACT_LITERAL`. A `per_item_limit` that
  cuts callsites, and a GraphQL/gRPC `max_endpoints` or `per_item_limit` cut,
  makes the answer INCOMPLETE with a reason. `unmatched_endpoint_rows` lists
  the method, path, and declaring file and line of every endpoint no client
  reaches, paged with the same `page_size` and `cursor` as the contract rows.
- ci_restrictions reports `continue_on_error` FALSE when the key is absent,
  which is GitHub's default; it was TRUE on every job and step. `cargo doc`
  (warnings denied when `RUSTDOCFLAGS` from workflow, job or step env or an
  inline prefix holds `-D warnings`), `cargo package` and `cargo publish
  --dry-run` are restrictions, and a run step that is not a recognised check
  is listed in `unresolved` instead of vanishing. Push filters follow
  GitHub's ref rules: a tags-only workflow is NOT_TRIGGERED for a branch push,
  a branches-only one for a tag push, and `scenario.tag` (or a `refs/tags/`
  branch) describes a tag push. `*`, `**` and `!` filter patterns, and
  `branches-ignore`, `tags-ignore` and `paths-ignore`, are evaluated.
  `config_inputs.read` lists only the files the answer cites, with
  `inventory_total` for the rest, and an empty `target_kinds` is omitted.

## 2.17.17 - 2026-11-13

- `rebuild_graph` applies `mode`, `precision`, and `scope`. `full` parses every
  scanned file. `no-tests` drops test paths. `tests-only` keeps test paths.
  `scope` is a repository-relative file or directory. `precision` is `graph`
  or omitted. A bad value is an error and does not rebuild. A cut that leaves
  files out marks the snapshot incomplete.
- `open_repo` applies `mode` and `precision` when a build runs. `scope` is not
  an `open_repo` argument. `build: false` reuses a graph that is already
  loaded and does not apply `mode` to that cache. The catalog stays 66 tools.

## 2.17.16 - 2026-11-13

- Every MCP tool description now states the arguments, the answer, and the
  honest empty or error result. The same text is in the README.
- Paged `architecture_inventory`, `build_graph`, `verify_architecture`,
  `ci_restrictions`, `list_communities`, `select_tests`, `verified_change`,
  and `query_graph` keep the bounds shipped with this description pass.
  The catalog stays 66 tools.

## 2.17.15 - 2026-11-12

- `git_history` returns the commits that are present when a parent object is
  missing, and sets `history_truncated`. A missing start revision stays an
  error.
- `get_community` accepts `community_id` as a number or a numeric string and
  returns that one community. An invalid id is an error. Omitting the id
  still lists communities.

## 2.17.14 - 2026-11-12

- `shortest_path` returns `AMBIGUOUS` and a candidate list when a label matches
  more than one node. An exact node id still resolves. A missing label stays
  an error.
- `architecture_inventory` caps the bulk lists when `max_results` is set.
  `get_architecture_contract` attaches the summary view, and that sample keeps
  component `id` and `declared_id`.
- `explain_architecture_violation` and `propose_architecture_exception` return
  one fingerprint and the rule id, source, target, and evidence kind.
- n8n, Dify, diagram, Web3, and agent trace and context return `EMPTY` when
  the label matches nothing. An ambiguous label stays an error.
- `web3_impact` requires `baseline` and `candidate`. `cross_repo_git`
  repositories accept a path string or an object with `path`. `query_graph`
  accepts `query` as an alias of `question`. `trace_api_contract` resolves a
  relative repository against the launch root and accepts one client path.

## 2.17.13 - 2026-11-12

- App Store targets, StoreKit products, entitlements, privacy manifests, and a
  Swift `@main` entry become application nodes.
- Android applications, NDK builds, and package frameworks (Next.js, Nuxt,
  React Native, Expo, Electron), plus Django, Flask, FastAPI, Gin, Fiber,
  Nest, ASP.NET, PyTorch, and Hugging Face models, become `FRAMEWORK`, `APP`,
  and `MODEL` nodes. A client and a server of the same `METHOD /path` share
  one endpoint.
- C and C++ frameworks and bindings from Python, Java, Go, C#, Node, and Rust
  share those nodes. Studio specs do too: Visual Studio, Qt, Unreal, JUCE,
  Godot, Unity, CMake, Meson, Conan, vcpkg, Code::Blocks, and Xcode.
  `CMakeLists.txt`, `Makefile`, `meson.build`, and `conanfile.txt` are read
  by file name.
- The registry recognizes 92 extensions.

## 2.17.12 - 2026-11-12

- The launch root is scanned on the first call that uses it. A child
  `repository` from another MCP does not wait for that scan.
  `list_known_repos` lists loaded lanes without building the pin.

## 2.17.11 - 2026-11-12

- `find_references` and `go_to_definition` return `AMBIGUOUS` and a candidate
  list when a label matches more than one node. An exact node id still
  resolves. A source position is unchanged.
- `list_endpoints` and `get_dependents` accept `repository`, a child directory
  of the launch root. The process pin stays put.
- `get_dependents` accepts `path` and seeds the nodes in that file. A label
  plus that path keeps the declaration that lives in the file.
- Every tool except `open_repo` accepts `repository`, a child directory of the
  launch root. The process pin stays put. Calls for one repository share a
  lane: an unchanged scan revision reuses the graph, and calls within one
  second share that scan.
- `list_known_repos` adds `recent_requests` (agent, repository, tool, time,
  reused, ok, elapsed_ms) and `requests_total`. Pass `agent` on any call.
  Omitted agents are stored as `unset`.

## 2.17.10 - 2026-11-12

- Depend on `weavatrix-parse` 0.3.5. A protobuf field or enum value named
  `message`, `enum`, `service`, `package`, or `import` keeps the file.
- Generated `protoc-gen-go` files (`.pb.go`) contribute no symbols, so they
  stay out of hubs and the method census. `.pb.go` paths and an OpenAPI
  Generator header stay out of duplicate families unless `include_boilerplate`
  is set.
- A Go struct that embeds `Unimplemented*Server` contributes
  `GRPC Service/Method` for each exported method.
- Next.js App Router `route` files contribute HTTP methods from the path. A
  file whose first statement is `"use server"` contributes `ACTION /path/name`.
  Page, layout, and route modules stay on their own rules.
- `git_fetch` shallow-clones one Git URL at one ref, depth 1, into a cache.
  The process root stays pinned. A URL with credentials is refused.
- `get_neighbors`, `query_graph`, `get_dependents`, `context_bundle`, and
  `verified_change` return compact nodes and edges. A compact edge keeps
  source, target, kind, and, when present, coupling and the call line.
- `verified_change` accepts `impact_depth` and `max_impact_nodes`.
- The default full build exposes 66 operations.

## 2.17.9 - 2026-11-11

- `graph_stats` counts edges in `evidence`, adds `evidence_share`, and sets
  freshness to `CURRENT` only for a complete loaded snapshot.
- `god_nodes` skips files, constants, and stylesheets and ranks by incoming
  files from other files. The scan skips `.worktrees` and `.claude/worktrees`.
- `search_code` applies a glob to the resident index.
- `change_impact` nodes are id, label, kind, language, and span. Status stays
  `COMPLETE`; a cap is `evidence_completeness` and `stop_reason`.
- `get_neighbors` returns a compact seed unless `response_detail` is `full`.
  Hidden neighbors are not counted in the page.
- An unresolved definition omits `definition`. `find_references` hides test
  and classified rows unless opted in.
- `.gen.` and `.generated.` paths stay out of duplicate families unless
  `include_boilerplate` is set. A type-only import does not keep a dead-code
  target live.
- `run_audit` with a named category collects that section. A thin
  parsed/resolved edge ratio is `REVIEW`.
- Mermaid drops unread bookkeeping nodes. Remaining diagram meta is
  `mermaid.meta`.
- `list_endpoints` returns compact nodes. `max_results` pages them and reports
  `endpoints_total`.
- `ci_protection` membership and component ids are path labels.
  `restrictions_unresolved` returns at most 20 strings.
- Phrase `semantic_link` scores a short doc comment, the declaration line, and
  a short body. Test paths rank lower.

## 2.17.8 - 2026-11-11

- `ci_protection` is its own operation. Pass `files`. `change_impact`,
  `graph_diff`, `verified_change`, and `prepare_change` no longer embed that
  block.
- `search_code` reports match counts once, under `totals`.
- `graph_stats` omits `capabilities` unless `include_capabilities` is set.
- `coverage_map` without a report is `UNMEASURED`. The test-suite count stays
  in `static_reachability` and is not measured coverage.
- `change_impact` no longer carries a constant `coverage_evidence` object.
  Diagram bindings stay in `documentation`.
- `verified_change` keeps the blast radius once, as `changeImpact`.
- `run_audit` omits the static cycle prose, the duplicated `evidence` copies,
  and a null `capability_matrix`. Pass `include_capabilities` for the matrix.
- `query_graph` and `god_nodes` return id, label, kind, language, and span.
  Node attributes stay on `get_node`.
- `rebuild_graph` returns node and edge counts before and after.

## 2.17.7 - 2026-11-11

- `ci_restrictions` keeps the `token_budget` receipt it computed. A following
  annotation no longer replaces a real trim with `applied: false` and
  `dropped_items: 0`.

## 2.17.6 - 2026-11-09

- Depend on `weavatrix-parse` 0.3.4. Go methods own the calls in their bodies,
  and a column inside an identifier resolves to that reference.
- `change_impact` on an explicit file with no measured symbol diff reports
  `file_scope` (`change_basis: "explicit_file"`). `max_nodes` caps the combined
  impact of every seed. Production callers stay ahead of tests. The answer
  reports `MAX_NODES` when nodes were omitted.
- `find_dead_code` treats every `main.go` and every Go `func main` as an entry.
  Exported symbols stay at confidence 50, so they stay out of a min-confidence
  85 review.
- `git_history` accepts `path`. `commits_scanned` is the window that was read.
  A path query does not apply the default six-month window unless `months` is
  set.
- `semantic_link` ranks a text query with the deterministic token hash
  `weavatrix-token-hash-v1` when `vectors` is empty. That hash is not a neural
  embedding. Empty `vectors` without a query is an error. Supplied vectors
  still build pair links.
- `go.mod`, `Cargo.toml`, `package.json`, and `pyproject.toml` count as module
  markers on disk. One marker stays `CANDIDATE`. `go.sum` is not a marker.
- A mismatched `expected_repository` names the active root and says to relaunch.
  `open_repo` changes that root only when the process was started with
  `--allow-retarget`.
- `vector_search`, `seo_link_suggestions`, and `memory_context` stay callable
  inside their library crates and are not MCP tools. The full catalog is 64
  tools. `semantic_link` remains. A direct call names the crate that owns the
  method.
- `search_code` keeps one resident content index for the process. The first
  search builds it (`backend` is `liveindex`); later searches read it. The
  snapshot is stored under `~/.weavatrix/search`, or `WEAVATRIX_SEARCH_HOME`.
  A `glob` still walks the filesystem, because that override can include a
  file the index skipped.

## 2.17.5 - 2026-10-03

- Bound each `search_code` match excerpt around its first hit before fitting
  the whole response to `token_budget`. A long generated line can no longer
  consume the budget and erase short matches from later files. Budgeted hits
  now report `text_truncated`; unbudgeted search retains complete lines.

## 2.17.2 - 2026-09-21

- Make `architecture_inventory` return a bounded architectural summary by
  default, with complete graph totals, readable component paths, dominant
  coupling, and explicitly qualified cycle candidates. The detailed evidence
  graph remains available through `detail: "full"` and edge pagination.
- Advertise the summary/full contract and pagination arguments in the tool
  schema. Clarify that `output_format: "text"` changes MCP representation,
  not the amount of architectural detail.

## 2.17.1 - 2026-09-21

- Recover nested architecture from a shared typed build model instead of
  collapsing every source file to its first directory or first declaration.
  Cargo, npm/TypeScript, Go, and Python adapters retain nested component
  ownership, many-to-many declared memberships, collision-free identities,
  and exact configuration evidence.
- Keep immutable source evidence on recovered components and dependency edges.
  Edge totals and SCC/cycle witnesses are computed on the complete projection
  before pagination, so a presentation cap cannot hide a cycle.
- Reuse the same target-aware build topology in architecture and local CI
  analysis. Root files, repeated commands, UTF-8 BOM offsets, and conditional
  build configurations now keep the correct evidence spans and applicability;
  remote execution and mutually exclusive configuration unions remain explicit
  unknowns instead of inferred facts.

## 2.17.0 - 2026-09-20

- Add local GitHub Actions job/step and check evidence through
  `ci_restrictions` and `explain_restriction`. Resolve bounded local composite
  actions, literal helper and npm scripts, and simple branch/path scenarios;
  leave dynamic execution and remote enforcement unknown.
- Add compact CI candidates and declared architecture rule bindings to change
  reports. Inventory hashes local scripts and package metadata and reports
  skipped or unsafe configuration paths.

- `query_graph` ranks question tokens against labels, paths, and kinds
  instead of requiring the whole phrase in one label. Exact seeds stay
  exact. The walk no longer returns edges to unshown nodes.
- `context_bundle` fills caller/callee/contract/test quotas so a large
  fan-in cannot hide the one important callee.
- `change_impact` keeps transport `COMPLETE` but reports
  `evidence_completeness` (`INCOMPLETE`) and `unresolved_seeds` when a changed file is
  missing from the current graph.
- `change_impact` maps hunks to declarations when a Git baseline is
  available: one edited function is not the whole file, a deletion keeps
  callers from the base graph, and a comment-only edit is not a proven
  body change. File-level fallback is marked `coarse`.
- `shortest_path` applies `max_hops` and `max_edges` during search, returns
  per-hop witnesses (including parallel relations), and names `path_kind`.
  A mixed path is not an execution chain.
- `list_communities` / `get_community` default to a derived subsystem
  projection: a single bridge or a shared utility does not merge two
  modules. Weak coupling connectivity remains `view=connectivity`.
  Community keys stay stable when an unrelated group is added.
- `build_graph` reports `analysis_identity` and `config_inputs` for local
  CI/config files. Changing a workflow invalidates the digest; a
  `.gitignore` hit is `excluded`, not a silent read. Snapshot schema
  stays `1`.
- `architecture_inventory` reports observed packages, production folders,
  and typed edges. `get_architecture_contract` attaches the same facts as
  `observed`. Neither assigns a style; the starter still does.

## 2.16.4 - 2026-09-19

- Agent schema comparison keeps enum values and numeric bounds without
  CSV/i64 collapse. Unsupported keywords, including property `pattern`,
  stay `undetermined`. A boolean `enum: [true, false]` is not a
  restriction. `integer` Ã¢â€ â€™ `number` is a widening. A new typed property
  on an open object is a restriction.
- Skill consumers are declared `allowed-tools` links, scoped by package.
  Duplicate tool labels are `ambiguous-identity`, not the first match.
- Web3 impact scopes consumers to the paired artifact files. A missing
  candidate is `missing_input`, not `MEMBER_REMOVED`. `web3_trace` walks
  the requested depth. Inventory and context report real truncation.
- Call-site property search ignores comments inside the argument object.

## 2.16.3 - 2026-09-19

- `coverage_map` MCP text states it only ingests a report. Weavatrix
  Quality writes `.weavatrix/coverage/lcov.info`. A missing report is
  unmeasured, not 0%. Skills and the evidence model say the same so an
  agent does not treat this operation as a test runner.

## 2.16.2 - 2026-09-19

- Agent schema impact treats the first AFTER-only enum on an unrestricted
  string as a breaking restriction. A witness valid as a free string and
  invalid after `enum: [safe]` is no longer reported as compatible.
- Skill consumers of `agent_change_impact` stay inside the toolÃ¢â‚¬â„¢s package
  root. Observation import keeps `event_time`, sequence, boot, and phase,
  and still does not promote a reported success to a verified effect.
- Crate README names the 64 operations and the n8n / Dify / Agent /
  Mermaid / Web3 answers they actually give.

## 2.16.1 - 2026-09-17

- Session state shares the snapshot, graph, and scan through `Arc`, so
  retargeting a repository no longer clones node and edge vectors.
- `graph_stats` reuses a once-built kind/relation/evidence census instead of
  walking the graph on every call.
- One-pass parse workers share the language registry and flush per worker,
  not per file.
- Competitor wall-clock round and in-process speed gate for this working
  tree are recorded in `docs/benchmarks.md`.

## 2.16.0 - 2026-09-17

- Agent schema impact compares a supported JSON Schema subset. A type,
  enum, or bound change is not `proven-compatible`. Unsupported constructs
  stay `undetermined`. Tool removal requires a complete comparable AFTER
  catalog. Transforms and skill consumers are scoped, not global name
  matches. `@mcp.tool(name=Ã¢â‚¬Â¦)` keeps the public name and the impl identity.
- `web3_impact` pairs explicit baseline/candidate artifacts and uses the
  shared ABI compare. Event order no longer follows node IDs. Educational
  silent-misdecode text is not a computed witness. Consumers ignore
  comments/strings, first-JSON fallbacks, and prefix ABI lookup.
- n8n array documents keep JSON Pointer selectors. Mermaid checks fan-out
  before materializing edges and applies the latest explicit label.
  Domain cycle detection uses the same port-owner projection as traversal.

## 2.15.1 - 2026-09-16

- Keep the catalog profile assertions inside the 100-line function budget so
  the crates.io quality gate can publish Web3 Integration Impact.

## 2.15.0 - 2026-09-16

- Web3 Integration Impact for supplied ABI JSON, solc/Foundry artifacts, and
  static viem/wagmi consumers. `web3_inventory`, `web3_trace`, `web3_impact`,
  and `web3_context` report interface deltas and proven call sites without
  compiling contracts, calling RPC, or treating ABI equality as a deployment
  proof. An indexed-mask event change can be a silent misdecode.

## 2.14.3 - 2026-09-16

- Gate the Rust dispatcher overlay on `lang-rust` so the no-default-features
  clippy quality gate does not treat it as dead code.

## 2.14.2 - 2026-09-16

- Domain evidence spans no longer classify an endpoint as a production file.
  A route owned only by a `#[cfg(test)]` symbol stays off the served surface
  until `include_tests` asks for it.

## 2.14.1 - 2026-09-16

- rustfmt the Mermaid and diagram sources so the tag-triggered crates.io
  publish quality gate can pass. Behavior matches 2.14.0.

## 2.14.0 - 2026-09-16

- Agent Plugins 1.0.0, Agent Skills, and native MCP/plugin overlays become
  graph evidence. `agent_inventory`, `agent_trace`, `agent_context`, and
  `agent_change_impact` list packages, catalog exposures, registrations,
  and supplied observations without launching commands or treating
  `allowed-tools` as a grant. Display names stay scoped to the package
  path. A known inject transform can keep one exposure compatible while
  the upstream contract grew.
- Mermaid flowcharts in `.mmd`, `.mermaid`, and Markdown/MDX fences become
  `declared_architecture` evidence. Native IDs stay distinct from labels.
  Parallel arrows and fence-in-fence examples are preserved. Drawn arrows
  are not Calls and do not clear dead-code findings. `diagram_inventory`,
  `diagram_trace`, and `diagram_context` plus `change_impact.documentation`
  use explicit `.weavatrix/diagram-links.json` bindings only. The default
  catalog is 60 operations. `--profile=diagram` is available.

## 2.13.2 - 2026-09-16

- Owner-scope only local workflow domain labels (`ConfigKey`, `Binding`,
  `Column`, `Unknown`). Shared contract domains such as GraphQL endpoints
  keep one identity across files, and each owner still attaches its
  `Exposes`/`Calls` edge when the node already exists.

## 2.13.1 - 2026-09-16

- Split domain walk, Dify variable scan, YAML block scalars, and domain
  indexing so the crate stays inside the 300-line file budget and clippy
  `-D warnings` gate.

## 2.13.0 - 2026-09-16

- Domain links keep exact endpoints (`BoundEdgeFact`) and owner-scoped
  domain IDs, so two Dify nodes titled `LLM` stay distinct and ports or
  conversation variables do not collapse globally.
- `n8n_trace` / `dify_trace` treat a DAG merge as a merge: every edge
  witness is kept, cycles are detected on the relation projection, and
  n8n port hops continue to sibling outputs. Work and page cuts report
  `found`/`shown`/`reasons`/`revision`.
- Inventory and context declare `max_results` / `max_related` cuts.
  Context returns source fragments, consumer lists for impact tasks, and
  domain ids/spans.
- n8n expressions bind through the document JSON Pointer and decoded
  character ranges; nested `.json.customer.email` and literal brackets
  stay intact.
- Dify Assigner v2 `data.items[]` is read; description/title markers are
  documentary. Conversation variables are scoped symbols that reads and
  writes both target.
- YAML `|` vs `>`, chomping, `#` only after whitespace, and bounded
  `\\u` escapes no longer silently rewrite scalars.
- Coverage counters aggregate per app/workflow instead of last-write-wins.

## 2.12.0 - 2026-09-16

- Close n8n expression gaps: every `$('Name')` / `$node` / `$items` occurrence
  is bound, not the first match only, and duplicate display names or ids are
  recorded instead of overwriting the name map.
- Read-only Dify DSL evidence after YAML parse: app/node identities, ports,
  control flow, iteration scopes, selectors, `{{#id.field#}}` markers,
  conversation reads/writes, Code/Template inventory, models, tools, and
  knowledge. New operations `dify_inventory`, `dify_trace`, and
  `dify_context`. The default full catalog is 53 operations. This is not a
  live Dify API, editor, or executor.
- Kubernetes YAML inventory stays on the same `.yml` adapter. Dify is a
  domain after parse, not a second YAML language. Chat and other modes are
  recognized without pretending an empty graph succeeded.
- Analyzer admission accepts Dify-shaped YAML up to 16 MiB, matching n8n
  JSON. Secrets, env values, and credential-shaped labels stay off the
  default inventory and context.

## 2.11.0 - 2026-09-15

- Read-only n8n workflow evidence after JSON parse: identities, typed ports,
  connections, expressions, embedded JS/Python, versioned node-family
  semantics, and static subworkflow resolution. New operations
  `n8n_inventory`, `n8n_trace`, and `n8n_context`. The default full catalog
  is 50 operations. This is not a live n8n API, editor, or executor.
- Analyzer admission accepts n8n-shaped JSON up to 16 MiB even when the
  general file cap is 1.5 MiB, so large exported workflows are not dropped
  before parse.
- Pin `weavatrix-memory` 0.3.3 and lock `weavatrix-scan` 0.5.3. The crate
  still depends on `weavatrix-scan` 0.5; the lockfile still carries 0.4.6
  through published `weavatrix-search` 0.3.1 and `weavatrix-clone` 0.1.4.

## 2.10.0 - 2026-09-02

- F2: HTTP contract linking no longer treats comment-only route mentions as
  proven callsites, keeps whitespace-insensitive `fetch` method literals as
  POST/GET, and reports dynamic options as `UNRESOLVED` instead of a false
  method mismatch.
- F3: `trace_endpoint` defaults to exact method/path matching (with explicit
  prefix/suffix opt-in), accepts `handler_file` to disambiguate same-route
  declarations, and documents those parameters in the catalog schema.
- F4: `change_impact` accepts legacy `target` as a single-path alias for
  `files`, rejects unknown tool-specific arguments (and `select_tests` does
  the same), and fails invalid `output_format` values instead of returning an
  empty `COMPLETE` when a typo such as `max_reslts` is the only argument.
- Catalog schemas for `vector_search`, `semantic_link`, `seo_link_suggestions`,
  and `memory_context` document real item shapes (`node`/`values`, SEO
  `node`/`site`/`canonical`, StoredEvent metadata) so agents do not send
  `id`/`vector` or empty `[{}]` events.
- Short-name `resolve_node` prefers a unique non-`test_only` match when a label
  collides with test fixtures, and still reports ambiguity among production
  ids when more than one remains.
- `find_dead_code` skips obvious plugin packaging manifests (`plugin.json`,
  `marketplace.json`, root `server.json`) and file nodes under
  `.cursor-plugin` / `.claude-plugin` / `.agents` / `.grok-plugin`.

- New `go_to_definition` and `find_references` operations, and
  `inspect_symbol` / `context_bundle` now accept a source position as well as
  a label. An agent that holds a usage at `(path, line, column)` resolves the
  occurrence already recorded on the graph - not a same-named overload or
  re-export - and `find_references` lists those occurrences. When an `index.scip`
  or `.scip/index.scip` file is already on disk it is read; `scip-*` is never
  spawned. github/stack-graphs was archived on 2025-09-09 and is not taken as
  a live dependency. A position the graph (and SCIP, if present) cannot pin
  stays `UNRESOLVED`; a unique repository name is not a definition.

- Rust calls no longer bind by their final path segment. A method call carries
  its receiver and is qualified, so `values.push(item)` is `Vec::push` rather
  than an unrelated `fn push` in the same file, and a path call binds only when
  it is written in the referencing file's own scope - a bare name, or a `self`,
  `super` or `crate` path. `self.method()` still resolves, because inside an
  impl block the receiver type is proven by position, and it resolves only to a
  method. The 2.8.0 release removed exactly this repository-wide unique-name
  fallback for JavaScript and TypeScript; the Rust adapter had kept it, and
  `visit_type_path` had already refused to bind a qualified path by its final
  segment for types.

  On this repository the fix removes 2242 false call edges (4050 to 1808) and
  1573 of the total. `god_nodes` and `hot_path_review` were both dominated by
  standard-library method names - `push` reported 237 incoming calls to a
  private four-line helper - and now rank real declarations. `get_dependents`
  and `change_impact` were affected by the same edges.

  The rule under-approximates rather than guesses: an associated call to a type
  this repository does own, such as `Analyzer::default()`, is now left
  unresolved. The owning segment of a two-segment path is still recorded as a
  type reference, so the coupling survives.

- New `perf_attribution` tool: correlate a caller-supplied measurement series
  with the declarations that changed between the revisions that produced it.
  It reads a repository-relative tab- or comma-separated table, reports every
  row it could not use instead of shortening the series, walks adjacent
  measurements as steps, and credits each changed declaration with the step
  delta divided by its co-change count. A step whose two revisions are
  identical measures the harness, not the code, and is collected into a
  `noise_floor` block rather than attributed. Body rewrites that move no span
  are detected by comparing each declaration's own source extent, read only
  from the files whose Git blob IDs differ.
- The standalone CLI is drivable by an unattended loop. `tool` accepts
  `--compact` for one appendable line of JSON, `--stdin` for arguments that do
  not pass through the shell's quoting rules, and `--select=POINTER` to print
  one RFC 6901 field - strings unquoted for a results column, everything else
  as JSON. A pointer that is absent from the report is an error rather than a
  blank line that would be recorded as a measurement.
- **Behaviour change:** the `tool` exit code now separates a negative verdict
  from a failure. `0` means the operation answered, `1` that it could not run,
  and `2` that it answered with a top-level `state` or `verdict` of
  `BLOCKED`. Previously a blocked `verify_architecture` or
  `verify_capabilities` exited `1`, which a loop could not tell apart from a
  crash. Scripts that test for success or failure are unaffected; scripts that
  compare the code to `1` exactly must now accept `2`.
- New `weavatrix-rust report` command and public `report::compose`. It writes
  `index.html`, `REPORT.md` and `data.json` into `.weavatrix/report`: the
  architecture verdict and its violations, a deterministic module-coupling
  map, connectivity, hot paths, the dead-code review queue, clone families and
  endpoints. The page carries its own stylesheet, script and map inline,
  reaches no external host, and escapes everything it reads out of the
  repository. Two runs over one revision produce the same page byte for byte.
  The composer returns bytes and writes nothing; the CLI is the only component
  in the crate with a write path, it writes those three names, and nothing in
  the crate deletes. The application-boundary test now asserts that rather than
  banning writes outright.
- `src/report` is a component of the self-verified architecture contract, and
  a new rule forbids it from depending on the public facade or the CLI.
- The canonical-path containment reader is shared by architecture budgets and
  the measurement series instead of being written twice.
- The operation count in `README.md` and `docs/tool-reference.md` was two and
  three behind the catalog; both now state the verified 47.

## 2.9.0 - 2026-08-31

- New `git_read_blob` tool: bounded UTF-8 file content at an immutable Git
  revision (`path` plus optional `revision`, default `HEAD`, `~N` supported)
  or by blob `oid`, so a diff can be followed by "the file as it was"
  without a checkout. Reports kind, true size and truncation; binary blobs
  fail closed; `token_budget` is honoured.
- The idle-unload engine test no longer subtracts the idle window from the
  monotonic clock, which underflowed on freshly booted Windows CI hosts.

## 2.8.0 - 2026-08-31

- JavaScript/TypeScript references no longer fall back to a repository-wide
  unique-name match: `body.join("\n")` cannot bind to an unrelated `join`
  function in another file, and a bare parameter such as `lines` cannot bind
  across files. Property reads now carry the same member-operator refusal as
  member calls, and script function-local `const`/`let` bindings are no
  longer graph symbols.
- HTML `src`/`href` and CSS `@import` resolve relative to the referencing
  document (a leading `/` anchors at the repository root), so local page
  resources become import edges instead of npm packages. References to
  non-indexed assets - images, fonts, URLs - are dropped rather than
  reported, and `dependency.missing` is emitted only for languages with a
  supported manifest ecosystem.
- Script and page imports accept a unique case-insensitive file match, the
  way Node and browsers load these files from the filesystems they run on.
- Hand-rolled Node routes are extracted from `req.method === "GET" &&
  url.pathname === "/x"` conditions inside files that build their own
  server, and `BrowserWindow.loadFile("renderer/index.html")` plus the
  page's `<script src>` chain now make desktop renderer code reachable for
  dead-code review.
- `get_neighbors` applies an array-valued `relation_filter` (an empty array
  is an error); `context_bundle` and `inspect_symbol` apply
  `max_references`; `hot_path_review` applies `min_score`,
  `cyclomatic_threshold`, `call_threshold` and `loop_depth_threshold`. The
  undeliverable `time_rank_threshold` and `max_containers` parameters are
  withdrawn from the schema.
- `context_bundle` trims relationships and related source first and never
  drops the target's own source. A budget below the target symbol itself is
  an explicit error, and pagination counters describe the trimmed answer.
- `hot_path_review` ranks functions by `complexity_cost x (1 + resolved call
  fan-in)`, with cyclomatic and loop-nesting metrics measured from source;
  the old lines-plus-graph-degree score is gone.
- `find_dead_code` confidence is evidence-tiered across the advertised
  0-100 scale: 25 for whole files, 50 for exported symbols, 85 for private
  symbols nothing references.
- An empty `catch`/`except` carrying an inline comment reports as `low`
  severity - stated best-effort intent is review, not an error; silent ones
  stay `high`.
- Every answer carries a `repository_context` block naming its root, scan
  revision, Git `HEAD` and graph age, and the new `expected_repository`
  argument fails the call when the active repository differs.
- `list_communities` and `get_community` are computed over coupling edges
  only: containment, method membership and shared external packages no
  longer merge the repository into one component. `module_map` accepts
  `depth` for maps below the top-level folders.
- Duplicate review classifies `mockup/`/`mockups/` as auxiliary content, and
  the derived architecture starter builds components from production modules
  only - documentation and tool configuration are inventory, not components.
- Repository scans no longer retain a `SkippedEntry` for every ignored path.
  `EvidenceMode::Complete` kept skip evidence for `target/`, `node_modules/`,
  `.git/`, and the rest of the tree in the in-memory `ScanReport` for the
  lifetime of the process, which could grow into multiple gigabytes.
- Cached graphs that are not requested for 20 minutes are unloaded. A later
  request for that root scans the folder from disk again. The live repository
  and any root used in that window stay loaded.

## 2.7.4 - 2026-08-24

- Symbol nodes from the shared JavaScript, TypeScript, Go, and other tokenized
  parsers now expose the parser-owned full declaration extent. Consumers can
  map line coverage to a function body without mistaking the name token for
  the entire declaration. Symbol ids and containment provenance remain stable.

## 2.7.1 - 2026-08-23

- Swift is a first-class language, not a generic braced table. Files in one
  Xcode target see each other without `import`: `Features/` sits under the
  target root, `Shared/` is visible to sibling targets, and a `*Tests` folder
  can see the production target it names.
- Client routes become `Consumes` endpoints: `path = "/ws"` is `WS /ws`,
  `endpoint(..., "/push/register")` is `ANY /push/register`, and a bare
  `webSocketTask` is `WS /ws`. `httpMethod = "PUT"` supplies the verb.
- Qualified Swift calls such as `.map` are not bound repo-wide; unqualified
  calls stay inside the same-module file scope. Function-local `let`/`var`
  bindings are dropped so they cannot become false god-nodes.
- Foundation, Swift, SwiftUI, UIKit, WatchKit, WatchConnectivity, CryptoKit,
  Combine, and CoreData are treated as standard-library surfaces.
- Swift client-route helpers live in their own module so `domains.rs` stays
  under the 300-line architecture budget.

## 2.4.0 - 2026-08-10

- Rust route attributes are read past their first argument. `#[get("/users/{id}",
  id = "users.read", summary = "Read a user")]` is the ordinary shape wherever a
  framework records operation identity beside the path - blazingly writes it on
  every route, Rocket adds `rank` and `format`, actix-web spells the verb as
  `#[route("/p", method = "GET")]` - and the extractor accepted a lone string
  literal only, so a second argument dropped the route entirely. A workspace
  whose routes are all declared that way reported none of them: `blazingly` at
  873db4a went from 0 endpoint nodes to 78. The path now comes from the first
  positional literal or from the `path`/`uri` key, the verb from the attribute
  name or from a `method` argument, and `#[operation(method = PUT, path =
  "/users/{id}")]` resolves like the method-specific form.

- an axum `MethodRouter` chain exposes every verb it serves.
  `.route("/users", get(list).post(create))` reported nothing, because the
  handler was read as a single call whose name was neither verb; it now yields
  `GET /users` and `POST /users`, and a chain ending in `.layer(...)` keeps the
  verbs underneath it. A route whose handler names no verb is still `ANY`.

- `verify_capabilities` resolves a declared served surface against the
  endpoints a revision actually exposes. The architecture contract gains an
  optional `capabilities` section, and each entry is answered in both
  directions: `served` resolved, `drifted` resolves but out of the components
  the entry named, `orphaned` names an endpoint this revision does not expose,
  and `unmapped` is an exposed endpoint no entry claims - the half a declared
  catalog cannot see about itself. A capability with no `id`, no `endpoints`,
  or a duplicate `id` is rejected rather than skipped, because a skipped entry
  reports a passing verification for a claim nothing checked. Findings carry
  the same stable fingerprints the dependency violations use. `unmapped` and
  the derived starter grow with the repository rather than with the contract,
  so both are trimmed to `max_results` (50 by default, 0 for all) and always
  report the total they were trimmed from. Nothing is written: an unconfigured
  or undeclared repository gets the section it would need and `write: NONE`.

- every operation advertises `output_format: "structured"` beside `text` and
  `json`. An MCP result carries the payload twice - once as `structuredContent`
  and once mirrored into a text block for clients that read only `content` -
  and the mirror is the pretty-printed copy, so it is the larger of the two.
  The new value drops it. Measured on `run_audit` over a real repository the
  response fell from 8931 to 3589 bytes, 59.8% smaller. The default is
  unchanged, because a client that ignores `structuredContent` would see an
  empty result; the transport that honours the value is the separate
  `weavatrix` product on `mcport` 0.5.0.

## 2.3.0 - 2026-08-09

- `run_audit` and `graph_stats` return the capability matrix only when asked for
  it with `include_capabilities`. The matrix is a static property of the build:
  the same list for every repository and every call. It was also the largest
  single block of both answers - 56% of `run_audit` and 87% of `graph_stats` on
  a 66-file repository - so every caller paid for it repeatedly to learn nothing
  about the repository it had asked about. Measured on that repository the
  default answers drop from 2872 to 1379 and from 1748 to 252 estimated tokens.
  Callers that need the matrix pass the argument and get exactly what they got
  before. `rebuild_graph` and `open_repo` forward their own arguments, so the
  graph blocks they nest shed the matrix too.

## 2.2.1 - 2026-08-05

- an operation that cannot apply `token_budget` answers and records that in
  the response instead of refusing the call. 2.2.0 turned the ignored argument
  into an error, which withheld evidence a read-only tool had already produced
  and broke every caller that passed the argument uniformly. The budget block
  now appears on every operation that was given one, carrying `applied: false`
  and the estimated cost beside the same `fit` field the applying operations
  report, so a caller reads one shape everywhere and nothing is lost.

## 2.2.0 - 2026-08-05

Three contract repairs found by hand-verifying the engine's own reports, and
the clone option the schema promised.

- `token_budget` is refused by the operations that cannot apply it instead of
  being accepted and ignored. Four operations trim their answer to the budget
  and account for what they dropped; the catalog offers the argument to those
  four only, but every other operation still took it in silence and answered
  unbounded - a caller that set a budget to protect its context window spent
  several times that budget with nothing to attribute the overrun to. A parity
  test now pins the declared budget surface to the implemented one, so the two
  cannot drift apart again.

- `find_duplicates` implements `include_strings`, which the schema accepted
  and the engine ignored. A string literal is one token to the code pass
  however much it carries, so a duplicated inline SQL statement, C# or
  PowerShell template, or embedded script never reached `min_tokens` and was
  invisible to clone review. The opt-in lifts every multi-line literal out as
  its own fragment, strips the host language's delimiters so the same payload
  matches across languages, and compares long literals in blocks so a shared
  section is not diluted by the rest.
- `find_duplicates` reports only the lines a clone covers completely, and
  carries the matching `start_byte`/`end_byte` so the evidence can be
  reproduced directly. Token windows start and end mid-line, so the reported
  first and last line used to include text the matcher never compared: a
  `strict_equal` pair could be diffed line by line and come out different,
  which is exactly the reading that turns two distinct cases into one. Needs
  `weavatrix-clone` 0.1.4, which snaps both sites of a block match to the
  same line-aligned run.
- `run_audit` runtime rules no longer attribute a finding to the wrong line.
  String literals and comments are blanked before the rules run, and blanking
  used to consume their line breaks as well, so every line after a multi-line
  literal or block comment shifted. On a repository with multi-line SQL this
  reported `unwrap`/`expect` findings against lines holding neither.

## 2.1.1 - 2026-08-03

- manifests saved with a UTF-8 BOM parse correctly: `build_graph` workspace
  discovery and the dependency audit no longer miss `[package]` or
  `[dependencies]` sections behind `\u{feff}` (found by running the released
  build against this repository's own BOM-saved Cargo.toml);
- standalone `go.mod` modules appear in `build_graph` without a `go.work`
  aggregator, which is the common single-module Go repository shape.

## 2.1.0 - 2026-08-03

Three new operations, token budgets, dependency-injection graph evidence,
and grounded health verdicts.

- `map_stacktrace`: V8/Node, JVM, CPython and Rust panic/backtrace frames from
  supplied text are mapped onto repository files and the nearest graph symbol;
  runtime and dependency frames classify from their own text and nothing is
  executed;
- `select_tests`: static suite selection for a change - changed suites, runner
  naming conventions in reverse, and suites reached through bounded reverse
  dependencies, ranked by graph distance;
- `build_graph`: npm/pnpm/lerna, Cargo and go.work workspace topology from
  manifest evidence - aggregators, members, script and Cargo targets,
  workspace-internal dependency edges, and a runner-configuration inventory;
- `token_budget` on `read_source`, `search_code`, `context_bundle` and
  `query_graph`: results trim from the tail to fit an approximate token
  ceiling and the report states exactly what was dropped;
- dependency-injection wiring is graph evidence through `weavatrix-parse`
  0.3.0: Spring `@Autowired` field and constructor injection and NestJS
  constructor injection appear in blast-radius, impact and dead-code answers;
- health verdicts are grounded in scoped, evidence-bound analysis:
  `find_dead_code`/`hot_path_review` honor a `path` scope, tool configuration
  is classified inventory, callback name arguments count as references, bare
  Node builtins are recognized, installed required peer dependencies count as
  npm usage evidence, dotted module stems resolve, `change_impact` populates
  `impacted_nodes` again, unsupported `precision` values are explicit errors,
  duplicate families keep model/schema/contract clones visible by default,
  and `run_audit` accepts revision-bound external test evidence with teardown
  and open-handle findings.

## 2.0.2 - 2026-07-30

- rebuild clone families from the pairs that remain after test, classified,
  and low-signal filtering, so excluded members and dangling pair identifiers
  cannot survive in `find_duplicates` output;
- repeat family rebuilding after `top_n` truncation to keep every returned
  member, pair, and connected component mutually consistent;
- delegate deterministic component clustering and stable family identities to
  `weavatrix-clone` 0.1.3 and cover the published Semantic-repository
  regression with focused all-feature and no-default-feature gates;
- make the standalone binary report the unambiguous `weavatrix-rust` engine
  identity from `--version`, rather than the separate MCP product name.

## 2.0.1 - 2026-07-30

- recognize a Cargo package's sibling library target as project-local during
  dependency audits, so binaries importing their own crate never appear as a
  missing external dependency;
- remove a near-duplicate fallback in API-contract tracing while preserving
  the exact structured `NOT_APPLICABLE` result;
- add a regression test for hyphenated Cargo package-to-library imports and
  repeat the architecture, audit, dead-code, duplicate, test, and Clippy
  release gates.

## 2.0.0 - 2026-07-30

- establish `weavatrix-rust` as the protocol-independent repository-
  intelligence engine; move MCP transport, filesystem watching, and npm
  distribution to the canonical `weavatrix` product;
- expose the 39 read-only capabilities through the `operations` module while
  retaining `tools` as a source-compatibility re-export;
- enforce a ports-and-adapters dependency contract with 300-line file,
  100-line function, and zero-runtime-cycle release gates;
- split analysis, language, engine, graph, health, history, workflow,
  architecture, catalog, and transport-contract logic into focused domain
  modules with one unambiguous Rust module layout;
- rename the standalone diagnostic binary to `weavatrix-rust` so its identity
  cannot be confused with the MCP/npm product.

## 1.0.3 - 2026-07-30

- correct the crate positioning: `weavatrix-rust` is an embeddable
  repository-intelligence engine, not an MCP SDK;
- lead crates.io, GitHub, and docs.rs with the typed Rust API, feature
  boundaries, architecture, evidence model, and library-first quick start;
- document MCP as an optional `mcp` transport over the same analysis-operation
  catalog while retaining the standalone CLI and `--no-default-features`
  library build.

## 1.0.2 - 2026-07-30

- replace the minimal package copy with a product-first README covering all 39
  MCP tools, supported languages, evidence semantics, safety boundaries, client
  setup, library usage, and the verified native-versus-JavaScript benchmark;
- add dedicated getting-started, tool-reference, evidence-model,
  language-support, and MCP/standalone documentation;
- publish the full README as the docs.rs crate landing page and add explicit
  docs.rs package metadata;
- keep the native engine and npm wrapper release identities synchronized.

## 1.0.1 - 2026-07-30

- expose 39 read-only tools spanning graph, source, Git, cross-repository
  impact, Health, architecture, clones, search, vectors, semantic/SEO links,
  coverage, and temporal memory;
- replace lexical fallbacks with the lossless `weavatrix-parse` pipeline and
  add typed GraphQL, Protobuf/gRPC, JSON/JSONC, YAML/Kubernetes, Kafka,
  RabbitMQ/AMQP, NATS, SNS/SQS, and JMS evidence;
- resolve repository-relative Rust modules, re-exports, cross-file impl
  ownership, import aliases, call owners, test-only symbols, and production
  entry points before dead-code review;
- add cross-repository HTTP, GraphQL, gRPC, and event-contract tracing with
  concrete transport identities and source spans;
- integrate `mcport` 0.3.0 discovery, structured results, older MCP protocol
  compatibility, graph-first startup, bounded refresh, and filesystem
  watching;
- keep the library and CLI usable without MCP through
  `--no-default-features`, including Rust parsing through the lossless parser
  fallback;
- ship the native engine inside `weavatrix@1.0.0` as one zero-runtime-
  dependency package for Windows, macOS, and Linux on x64 and arm64;
- enforce installed-package identity, correctness, a 24x cold MCP speed gate,
  a 30x warm gate, npm provenance, crates.io verification, and immutable
  release evidence in CI.

## 0.2.0 - 2026-07-27

- compose scan, graph, Git, search, vector, clone, semantic, and memory crates;
- add one read-only stdio MCP with `all`, `code`, and `seo` profiles;
- cover the JavaScript read-only tool surface and add cross-repository Git,
  vector, semantic, SEO, and memory tools;
- add multi-language/domain extraction, measured coverage ingestion,
  incremental refresh, direct Git graph diff, and architecture checks;
- add same-revision JavaScript and component competitor benchmarks;
- recognize Axum, Actix, and Rocket-style Rust endpoints.

## 0.1.0 - 2026-07-22

- initial deterministic repository analyzer and graph snapshot.
