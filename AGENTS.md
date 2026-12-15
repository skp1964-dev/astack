# AGENTS.md — astack

Hand-off document for agents working on this repository. Read this before
changing code. It records verified facts about the external tools, the
invariants this project depends on, and how to check your work.

---

## 1. What this repo is

`astack` is a Rust CLI that wraps three code knowledge-graph tools:

- **CodeGraph** — symbols, call paths, impact, affected tests.
- **GitNexus** — execution flows, blast radius, change detection, Cypher.
- **Graphify** — code + docs graph, architecture queries, visual map.

`astack` gives agents one small command surface and hides which tool answers
which question. It also owns index creation, health checks, and graceful
degradation.

The original prototype `astack.sh` was deleted after the Rust MVP reached parity.
Do not resurrect it; extend the Rust CLI instead.

---

## 2. Current state

- Phase 1: Rust MVP complete and verified (`fmt`, `clippy -D warnings`, 19 tests,
  and a real `astack index` smoke test on a scratch repo).
- Implemented: `status`, `index`, `sync`, `explore`, `flows`, `impact`,
  `changes`, `ask`, `hubs`, `help`, `completions`.
- Debian packaging: `debian/` (debhelper, native 3.0), manual page, and
  bash/zsh/fish completions.
- Not implemented yet: `context`, `verify`, `review`, `handoff`, `setup`,
  `init`, `reverse`, `memory`, `watch`.

---

## 3. Ground rules (invariants)

1. **Never commit generated indexes.** `.codegraph/`, `.gitnexus/`, and
   `graphify-out/` stay out of git. `astack` does not add them to `.gitignore`
   yet; `astack init` will.
2. **Do not let GitNexus rewrite agent files.** `astack index` passes
   `--skip-agents-md --skip-skills` by default. Only `--with-agents-md` removes
   `--skip-agents-md`.
3. **No shell interpolation.** Build `CommandSpec` with an argv array. Never
   invoke `sh -c` with user input.
4. **Sequential index builds.** CodeGraph, GitNexus, and Graphify are heavy.
   Do not run them concurrently by default.
5. **Degrade, do not panic.** A missing tool or index is a hint plus exit code
   3, not an `unwrap`.
6. **Dry-run is part of the contract.** Every external command must be
   printable with `--dry-run`.
7. **Help is deterministic.** No pager unless `--pager` is passed and stdout is
   a TTY.

---

## 4. Verified external tool surface

Verified on this machine, 2026-12-16. Re-verify with `astack status` after
upgrades.

### CodeGraph 1.6.2 (`.codegraph/`)

- `codegraph init [path] [-y]` — create index. Indexing runs by default.
- `codegraph index [path]` — full rebuild.
- `codegraph sync [path] [-q]` — incremental.
- `codegraph status [path] --json` — clean JSON:
  `initialized`, `fileCount`, `nodeCount`, `edgeCount`, `languages`,
  `reindexRecommended`, `pendingChanges`.
- `codegraph explore <query...> [--max-files N]` — source + call paths.
- `codegraph context <task...> [-f markdown|json]` — context pack.
- `codegraph impact <symbol> [--depth N]`, `callers`, `callees`.
- `codegraph affected [files...] [-j] [-q]` — affected tests.
- `codegraph install` — MCP setup for agents.

### GitNexus 1.6.12 (`.gitnexus/`)

- `gitnexus analyze [path] [-f] [--skip-agents-md] [--skip-skills]`.
- `gitnexus status --json` — **prints a banner line before the JSON**
  (`GitNexus Status (1.6.12)`). Parse from the first `{`.
- `gitnexus query <concept> -r <repo>` — execution flows.
- `gitnexus impact <symbol> -r <repo> --direction upstream|downstream --depth N`.
- `gitnexus detect-changes -r <repo> --scope unstaged|staged|all|compare`.
- `gitnexus trace <from> <to>`, `cypher <query>`, `check --cycles`,
  `wiki`, `group`.
- `gitnexus analyze` may re-exec itself with a larger heap and emit JSON log
  lines. Treat output as noisy.
- **License: PolyForm Noncommercial 1.0.0.** Commercial use needs a license
  from Akon Labs. Document this; do not imply astack grants a license.

### Graphify 0.9.126 (`graphify-out/`)

- `graphify update <path> [--force]` — re-extract code, update graph. Works on
  a fresh directory (creates `graphify-out/`).
- `graphify query "<question>" [--budget N] [--depth N]` — BFS traversal.
  Exit 3 = ambiguous name, 4 = no match.
- `graphify affected "X" [--depth N]` — reverse traversal.
- `graphify god-nodes [--top N] [--json]` — hubs.
- `graphify path`, `explain`, `section`, `cycles`, `diagnose`.
- `graphify save-result`, `reflect` — memory feedback loop.
- `graphify export {html,svg,graphml,obsidian,wiki,neo4j,falkordb}`.
- `graphify hook install` — git hooks.
- PyPI package is `graphifyy` (two y's).

---

## 5. Architecture map

```
src/main.rs          parse CLI, dispatch, map errors to exit codes
src/cli.rs           clap types (global flags, subcommands, args)
src/config.rs        .astack.toml discovery, env overrides
src/exec.rs          CommandSpec, Runner trait, RealRunner, DryRunRunner
src/ui.rs            color + labels, TTY detection
src/guide.rs         embedded docs/GUIDE.md, topic extraction
src/tools/mod.rs     Tool enum (binary, index path, install hint)
src/tools/*.rs       per-tool command builders and status parsers
src/commands/mod.rs  Context construction
src/commands/*.rs    one subcommand per module
docs/GUIDE.md        the manual printed by `astack help`
docs/astack.1        manual page shipped in the Debian package
debian/              debhelper packaging (native 3.0)
tests/cli.rs         fake-tool integration tests
```

Flow: `main` → `Cli::parse` → `Context::new` (root, config, runner, UI) →
command module → `CommandSpec` → `Runner`.

---

## 6. Command surface

```
astack status [--json]
astack index [--only code|flows|graph] [--force] [--with-agents-md]
astack sync
astack explore <query> [--max-files N] [-- <extra>]
astack flows <concept> [--limit N] [-- <extra>]
astack impact <symbol> [--depth N] [--direction upstream|downstream] [--include-tests]
astack changes [unstaged|staged|all|compare] [--base-ref REF] [--branch NAME]
astack ask <question> [--budget N] [--depth N] [--save]
astack hubs [--top N]
astack help [topic] [--pager]
astack completions <bash|zsh|fish|powershell|elvish>
```

Global flags: `--dry-run`, `-v/--verbose`, `--no-color`, `--json`.

---

## 7. Build, test, run

```bash
cargo build                 # debug binary at target/debug/astack
cargo test                  # unit + integration tests (fake tools, no indexing)
cargo fmt --check
cargo clippy -- -D warnings
cargo run -- status         # run against this repo
cargo run -- help
```

Install locally: `cargo install --path .`.

Build the Debian package:

```bash
mise run package       # dpkg-buildpackage -us -uc -b
mise run package-clean # remove ../astack_*.deb and build metadata
```

The repository uses mise (see `mise.toml`), matching the `prj` conventions in
`~/dotfiles`. `prj` has no plain Rust binary stack, so the `rust-ffi` stack's
mise/task layout was adapted. Prefer the mise tasks:

```bash
mise trust
mise install
mise run check      # fmt --check + clippy -D warnings + test
mise run build
mise run run -- status
```

Smoke test on a scratch repo:

```bash
mkdir -p /tmp/astack-smoke && cd /tmp/astack-smoke
git init -q && echo 'fn main() {}' > main.rs
astack index
astack status
astack explore main
```

---

## 8. Coding conventions

- Rust 2024 edition; `cargo fmt` is authoritative.
- Errors: `anyhow::Result` in commands, `thiserror` only if a typed error is
  genuinely needed. Add context with `.with_context(...)`.
- No `unwrap`/`expect` on external input or process output. Tests may unwrap.
- Keep command builders pure: `fn build_*(...) -> CommandSpec` so argv can be
  asserted in unit tests.
- User-facing output goes through `Ui`; no raw ANSI codes in command modules.
- Prefer explicit match arms over boolean flags in command dispatch.
- Keep `docs/GUIDE.md` and `cli.rs` in sync: every command has a guide section.

---

## 9. Traps and gotchas

- `gitnexus status --json` is not pure JSON. Find the first `{`.
- `gitnexus analyze` can re-exec with `NODE_OPTIONS` and print a JSON log line.
  Do not parse analyze output; use `status --json`.
- `gitnexus` commands generally need `-r <path>` when more than one repo is
  indexed. `astack` always passes the project root.
- `graphify update` works on a fresh directory; no prior `/graphify` run needed.
- `codegraph init` is interactive-capable; pass `-y` for unattended use.
- Graphify query "no match" is exit 4, not a crash. Propagate it.
- Graphify's `graph.json` stores edges under `links`, not `edges`. `graph_counts`
  accepts both.
- `mise.toml` pins Rust 1.100.1. Run `mise trust && mise install` once, then use
  `mise run check`.
- `debian/rules` uses the `cargo` on `PATH`. Debian's rustc 1.93.1 is new
  enough for edition 2024; mise's 1.100.1 also works.
- `dpkg-buildpackage` writes the `.deb` to the parent directory, not the repo.
  Generated `debian/.debhelper/`, `debian/astack/`, and substvars are ignored.
- `debian/install` destinations are always directories, so each completion is
  generated under a staging dir with its installed name
  (`target/completions/bash/astack`, `zsh/_astack`, `fish/astack.fish`).
- The changelog distribution is `UNRELEASED` while the package is local. Set a
  real Debian distribution before uploading anywhere.
- Cargo's release profile carries no debug info, so `dh_strip` runs with
  `--no-automatic-dbgsym`; otherwise debhelper emits an empty `-dbgsym`
  package and lintian flags it.
- GitNexus is source-available, not open source. Do not describe it as MIT.
- Do not run two graph tools against the same agent without routing; that is
  the problem astack exists to solve.

---

## 10. How to verify a change

1. `cargo fmt --check && cargo clippy -- -D warnings && cargo test`.
2. Add or update a fake-tool test for any new external command.
3. Run `cargo run -- --dry-run <command>` and confirm the argv.
4. Run `cargo run -- status` against a real repo.
5. If you touched the guide, run `cargo run -- help <topic>`.
6. If you touched indexing, smoke-test on a scratch repo (section 7).

---

## 11. Roadmap

See `PLAN.md` section 5.2 and section 10. Next up: `context`, `verify`,
`review`, `handoff`.

---

## 12. Decisions

| Date | Decision |
|---|---|
| 2026-12-16 | Binary is `astack`; `index` is the umbrella build command. |
| 2026-12-16 | Delete `astack.sh` after Rust parity. |
| 2026-12-16 | Embedded plain-text guide for `astack help`. |
| 2026-12-16 | Sequential indexing; `--only` to scope. |
| 2026-12-16 | GitNexus agent-file rewrites are opt-in. |
| 2026-12-16 | mise + prj-style tasks for the toolchain. |
| 2026-12-16 | Debian package via debhelper (native 3.0). |