# PLAN — astack (agent stack helper)

**Status:** Phase 1 complete (verified 2026-12-16)
**Updated:** 2026-12-16
**Repo:** `idx4agents`

---

## 1. Purpose

`astack` is a single command-line entry point for agent-assisted software work.
It builds and queries the code knowledge graphs that coding agents use to
understand a repository, so the agent spends fewer tokens re-discovering
structure and more tokens solving the actual problem.

It is aimed at three workflows:

1. **Understanding an unfamiliar codebase** — find symbols, call paths, flows.
2. **Changing code safely** — blast radius, affected tests, diff impact.
3. **Reverse engineering a legacy system** — inventory, flows, evidence-linked
   documentation, and a resumable pipeline instead of one giant prompt.

The original `astack.sh` proved the idea with nine shell functions. This
project turns it into a tested Rust CLI and grows it into a workflow toolkit.

---

## 2. Problem

An agent without a graph explores by grep-and-read. On a large repository that
loop branches faster than it converges. Published benchmarks show the scale of
the waste: one refactoring task took a baseline agent 96 tool calls and 84
minutes (score 0.32), while an MCP-equipped agent used 5 targeted calls in 4.4
minutes (score 0.68).

The graph tools solve that, but each has a different query surface, index
location, and failure mode. Running several of them directly against an agent
also causes tool-selection thrash: their descriptions overlap. `astack` owns the
routing: one small, predictable command surface, with fan-out and graceful
degradation behind it.

---

## 3. Research summary

### 3.1 Tool landscape (verified locally, December 2026)

| Tool | Version | Strength | Index | License |
|---|---|---|---|---|
| **CodeGraph** | 1.6.2 | Symbol graph, call paths, impact, affected tests; one MCP tool by default | `.codegraph/` | MIT |
| **GitNexus** | 1.6.12 | Execution flows, blast radius with confidence, change detection, Cypher, cross-repo groups | `.gitnexus/` | PolyForm Noncommercial 1.0.0 |
| **Graphify** | 0.9.126 | Code + docs/PDFs/images in one graph, visual map, architecture queries, memory loop | `graphify-out/` | Apache-2.0 |

Adjacent tools worth knowing: **codebase-memory-mcp** (158 languages, bundled
embeddings), **Serena** (LSP-based symbol editing, no graph), **Sourcegraph**
(cross-repo search + MCP).

### 3.2 Agent workflow findings

- **Context engineering** is now treated as a discipline: selection,
  compression, ordering, isolation, format. Moving AGENTS.md content to the top
  of context reportedly cut style violations by 35–40%.
- **Spec-driven development** (constitution → spec → plan → tasks → implement →
  converge) is the dominant structure for agent work. A spec plus a verification
  gate beats one-shot prompting.
- **Reverse engineering** works best as a resumable pipeline: inventory → typed
  dependency map → bounded evidence packets → candidate rule extraction →
  source-anchor verification → reconciliation → versioned docs with confidence
  (the Reversa framework). Evidence links and review status are the difference
  between useful documentation and plausible fiction.
- **Memory loops** matter. Graphify records useful / dead-end / corrected signals
  and reflects them into a lessons document. Agents otherwise re-litigate the
  same decisions every session.
- **One graph tool per layer.** Code graph for symbols, flow graph for execution,
  document graph for prose. Do not hand an agent three overlapping tools and
  hope it picks well.

### 3.3 Implications for astack

1. Keep the agent-facing surface small; hide tool choice behind subcommands.
2. Make every command degrade gracefully when one index is missing.
3. Provide budgeted **context packs**, not raw dumps.
4. Treat documentation and decisions as first-class, versioned artifacts.
5. Verify before declaring done: cycles, affected tests, stale indexes.

---

## 4. Product definition

**Binary:** `astack` (package `astack`, MIT OR Apache-2.0).
**Tagline:** the agent stack helper.

Design principles:

- **One obvious command per intent.** `index`, `status`, `impact`, `ask`.
- **No shell interpolation.** Arguments are passed as arrays; no `sh -c`.
- **Dry-run everything.** `--dry-run` prints the exact argv.
- **Never rewrite the user's agent files** unless explicitly asked.
- **Degrade, do not fail.** Missing index or tool produces a hint and a specific
  exit code, not a stack trace.
- **Deterministic help.** `-h` is clap; `astack help` is the embedded manual.

### 4.1 Toolchain and project layout

The project follows the local `prj` / mise conventions used in `~/dotfiles`:
`mise.toml` pins the toolchain, exposes tasks, and `.env.example` documents
overrides. `prj` has no plain Rust binary stack (only `rust-ffi` and
`linux-driver-rust`), so the `rust-ffi` mise/task layout was adapted rather
than running `prj init`, which would scaffold the wrong crate type.

```
mise.toml        rust pin + build/test/lint/package tasks
.env.example     ASTACK_* overrides
.gitignore       target/ plus generated index directories
README.md        quick start
Cargo.toml
src/ tests/ docs/ scripts/
debian/          debhelper packaging (native 3.0)
```

Toolchain commands: `mise trust`, `mise install`, `mise run check`.
Packaging: `mise run package`, `mise run package-clean`.

---

## 5. CLI surface

### 5.1 v0.1 (Phase 1 — implemented)

| Command | Purpose | Underlying call |
|---|---|---|
| `astack status [--json]` | Tool + index health, versions, freshness, next step | `codegraph status --json`, `gitnexus status --json`, graph file |
| `astack index [--only code\|flows\|graph] [--force]` | Build or refresh all indexes | `codegraph init/index`, `gitnexus analyze`, `graphify update` |
| `astack sync` | Incremental refresh | `codegraph sync`, `gitnexus analyze`, `graphify update` |
| `astack explore <query>` | Symbols, source, call paths | `codegraph explore` |
| `astack flows <concept>` | Execution flows | `gitnexus query` |
| `astack impact <symbol>` | Blast radius across all indexes | `codegraph impact`, `gitnexus impact`, `graphify affected` |
| `astack changes [scope]` | Map diff hunks to symbols and flows | `gitnexus detect-changes` |
| `astack ask <question>` | Architecture question over code + docs | `graphify query` |
| `astack hubs [--top N]` | Most connected architectural nodes | `graphify god-nodes` |
| `astack help [topic]` | Long-form manual | embedded `docs/GUIDE.md` |
| `astack completions <shell>` | Shell completions | `clap_complete` |

Every passthrough command accepts `-- <args>` and forwards them verbatim.

### 5.2 Roadmap modules (prioritized)

| Priority | Command | Value |
|---|---|---|
| P1 | `context <task>` | Budgeted context pack (codegraph context → markdown) |
| P1 | `verify` | Cycles, affected tests, stale indexes; one pre-commit gate |
| P1 | `review` | Diff + blast radius + affected tests + risk summary |
| P1 | `handoff` | Regenerate AGENTS.md from repo facts and index state |
| P2 | `setup` / `init` | Wire MCP servers, .gitignore, git hooks, first index |
| P2 | `tests <files>` | `codegraph affected` → configured test command |
| P2 | `reverse` | Evidence-linked legacy documentation pipeline |
| P2 | `memory` | Graphify save-result / reflect + decision log |
| P3 | `wiki`, `trace`, `cypher`, `search`, `stats`, `bench`, `export`, `mcp`, `agents`, `guard`, `watch` | Convenience and passthrough layers |

---

## 6. Architecture

```
Cargo.toml
src/
  main.rs              dispatch, exit-code mapping
  cli.rs               clap derive types
  config.rs            .astack.toml discovery + env overrides
  exec.rs              Runner trait, CommandSpec, real/dry-run runners
  ui.rs                TTY-aware color and labels
  guide.rs             include_str!("../docs/GUIDE.md") + topic lookup
  tools/mod.rs         Tool enum, versions, install hints
  tools/codegraph.rs   command builders + status JSON parsing
  tools/gitnexus.rs    command builders + banner-tolerant JSON parsing
  tools/graphify.rs    command builders + graph file inspection
  commands/mod.rs      Context (root, config, runner, ui)
  commands/*.rs        one module per subcommand
docs/GUIDE.md          the astack help manual
tests/cli.rs           assert_cmd integration tests with fake tools
```

Key types:

- `CommandSpec { program, args, cwd }` — a command as data. Testable, printable.
- `Runner` — `which`, `run` (inherited stdio), `capture` (buffered). Real and
  dry-run implementations.
- `Tool` — enum with binary name, index path, install hint.
- `Context` — resolved project root, config, runner, UI, global flags.

Dependency choices: clap 4.6 (derive), anyhow + thiserror, serde/serde_json,
toml, which, anstyle, clap_complete. Dev: assert_cmd, predicates, tempfile.

---

## 7. Help system

- `astack -h` / `astack --help`: clap-generated, one line per command.
- `astack help`: prints the embedded manual with tutorials.
- `astack help <topic>`: prints one `## astack <topic>` section.
- `astack help --pager`: pipes through `$ASTACK_PAGER` / `$PAGER` / `less -R`
  when stdout is a TTY. Never pages in scripts or tests.

The manual is plain text so it renders identically everywhere and is trivial to
test.

---

## 8. Configuration

Optional `.astack.toml` (or `astack.toml`), discovered by walking up from the
working directory:

```toml
[tools]
codegraph = "codegraph"
gitnexus  = "gitnexus"
graphify  = "graphify"
```

Environment overrides: `ASTACK_CODEGRAPH_BIN`, `ASTACK_GITNEXUS_BIN`,
`ASTACK_GRAPHIFY_BIN`. `NO_COLOR` disables color.

---

## 9. Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Usage, configuration, or unexpected error |
| 2 | An external tool failed |
| 3 | Missing prerequisite (tool not installed, index not built) |

Passthrough commands propagate the underlying tool's exit code when it is
nonzero (for example Graphify's 3 = ambiguous name, 4 = no match).

---

## 10. Phases

### Phase 0 — Research and documents (done)

- Tool inventory, verified CLI behavior, research summary.
- This plan and `AGENTS.md`.

### Phase 1 — Rust MVP (done)

Deliverables:

- Cargo crate with the architecture above.
- `status`, `index` (all three, `--only`, `--force`), `sync`.
- Parity commands: `explore`, `flows`, `impact`, `changes`, `ask`, `hubs`.
- `help` manual and `completions`.
- Integration tests with fake tools; no real indexing in tests.
- `astack.sh` deleted after parity was verified.

Acceptance criteria:

1. `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` pass.
2. `astack index` on a fresh repo creates all three indexes.
3. `astack status` reports versions, counts, and staleness; `--json` is valid.
4. `astack impact` fans out and still answers when one index is missing.
5. `astack help` prints the manual; `-h` stays conventional.
6. Every command supports `--dry-run` and prints the exact argv.

### Phase 2 — Context and verification

`context`, `verify`, `review`, `handoff`, `tests`. Acceptance: an agent can go
from task to context pack to diff review using only astack.

### Phase 3 — Bootstrap and integration

`setup`, `init`, `mcp`, `agents`, git hooks, `.gitignore` management,
`astack watch`.

### Phase 4 — Reverse engineering and memory

`reverse` pipeline (inventory → flows → evidence → docs), `memory`, `wiki`,
`bench`, `export`.

### Phase 5 — Distribution (in progress)

Debian package via debhelper, manual page, and shell completions are done.
Still to do: release binaries, install script, docs site.

---

## 11. Testing strategy

- **Unit:** command builders (exact argv), config precedence, guide topic
  lookup, JSON parsers (including GitNexus' banner before JSON).
- **Integration:** `assert_cmd` against a temp project; fake `codegraph`,
  `gitnexus`, `graphify` scripts on `PATH` append argv to a log. Assert ordering,
  `--only` filtering, dry-run behavior, graceful failure, exit codes.
- **Smoke:** run against a real scratch repo (not CI) to confirm index creation
  and status parsing with the installed tool versions.

No network access in tests. No real index builds in CI.

---

## 12. Risks

| Risk | Mitigation |
|---|---|
| GitNexus is PolyForm Noncommercial | Document clearly; astack is a thin wrapper; users are responsible for their GitNexus license. |
| Index builds are slow and memory-hungry | Sequential by default; `--only`; clear progress and timings. |
| Tool CLIs change | Command builders isolated per tool; version reported by `status`; integration tests pin expected argv. |
| Staleness heuristic is approximate | Label it as a heuristic; combine with codegraph pending-change counts. |
| Graph JSON can be huge | Only parse counts under a size cap; otherwise report file size and mtime. |
| Agent files get rewritten | `--skip-agents-md --skip-skills` by default; opt in with `--with-agents-md`. |

---

## 13. Open questions

1. Should `astack index` default to full rebuild or incremental when an index
   exists? Current: `index` refreshes (codegraph `index`, gitnexus `analyze`),
   `sync` is the cheap path.
2. Should `impact` merge results into one ranked list instead of three sections?
   Sections are honest for v0.1; ranking needs confidence data.
3. Which license for astack? Proposed: MIT OR Apache-2.0.
4. Should `astack setup` install MCP servers globally or per project? Proposed:
   per project by default, `--global` opt-in.

---

## 14. Decision log

| Date | Decision | Rationale |
|---|---|---|
| 2026-12-16 | Binary name `astack` | Short, matches existing muscle memory. |
| 2026-12-16 | `index` is the umbrella build command | Familiar verb; `--only` selects a layer. |
| 2026-12-16 | Delete `astack.sh` after parity | One implementation, no drift. |
| 2026-12-16 | Plain-text embedded guide | Deterministic, testable, no renderer dependency. |
| 2026-12-16 | Sequential indexing | Avoid three heavy processes competing for RAM. |
| 2026-12-16 | mise toolchain (`rust = 1.100.1`) + prj-style tasks | Reproducible builds; `prj` has no plain Rust CLI stack, so the rust-ffi layout was adapted. |
| 2026-12-16 | Debian packaging via debhelper (native 3.0) | Matches the `prj --pkg deb` convention; no extra tooling beyond `dpkg-buildpackage`. |