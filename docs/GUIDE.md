# astack — the agent stack helper

astack builds and queries the code knowledge graphs that AI coding agents use.
One small command surface, three indexes behind it:

  codegraph   symbols, call paths, impact, affected tests   .codegraph/
  gitnexus    execution flows, blast radius, change diffs   .gitnexus/
  graphify    code + docs architecture graph, visual map    graphify-out/

The point is cost. An agent that greps and reads its way through a large repo
burns tool calls and tokens re-discovering structure. astack front-loads that
work once, then answers in one call.

Run `astack help` for this guide, `astack help <command>` for one section, and
`astack --help` for the compact command list.

## Quick start

  # 1. Build every index (first run can take a while)
  astack index

  # 2. Check what is ready
  astack status

  # 3. Ask questions
  astack explore "where is auth handled"
  astack flows "checkout"
  astack impact validate_token
  astack ask "how does the payment retry path work"

  # 4. Refresh after a pull or a large edit
  astack sync

A fresh checkout only needs `astack index`. After that, `astack sync` is the
cheap path.

## astack status

Show tool versions, index presence, a freshness heuristic, and the next useful
command. Exits 3 when a tool is missing or an index has not been built.

  astack status
  astack status --json

The freshness check compares the index mtime with the last commit time. It is a
heuristic: a dirty working tree can be newer than the index without being
detected. CodeGraph's own pending-change count is included when available.

## astack index

Build or refresh the indexes. By default all three layers run sequentially,
because they are heavy and would compete for memory.

  astack index                    # all three
  astack index --only code        # CodeGraph only
  astack index --only flows,graph # GitNexus + Graphify
  astack index --force            # full rebuild, not a refresh

Options:

  --only code|flows|graph|all   pick layers (repeatable or comma-separated)
  -f, --force                   full rebuild
  --with-agents-md              let GitNexus update AGENTS.md and CLAUDE.md

By default GitNexus runs with `--skip-agents-md --skip-skills`, so it cannot
rewrite your agent instructions. Use `--with-agents-md` to opt in.

Exit codes: 0 all steps succeeded, 2 at least one tool failed, 3 a tool is
missing. A missing tool does not stop the remaining layers.

## astack sync

Refresh incrementally. CodeGraph runs `sync`, GitNexus re-analyzes without
`--force`, and Graphify re-extracts changed code. If a CodeGraph index does not
exist yet, sync creates it.

  astack sync

Use this after `git pull`, a branch switch, or a session of edits. Run it before
`astack changes` or `astack impact` if the index may be behind.

## astack explore

Ask CodeGraph for the symbols, source, and call paths around a query. This is
the default "where is this and who uses it" command.

  astack explore "rate limiter"
  astack explore "UserService" --max-files 6
  astack explore "config loader" -- --path ../other-repo

Options:

  --max-files N     cap the number of files whose source is included
  -- ARGS           forward extra arguments to codegraph

## astack flows

Ask GitNexus for execution flows related to a concept. Use it when the question
is about behavior ("what happens when an order is placed") rather than a symbol.

  astack flows "order placement"
  astack flows "login" --limit 10

Options:

  -l, --limit N     maximum number of processes to return
  -- ARGS           forward extra arguments to gitnexus

Requires a GitNexus index. Run `astack index --only flows` first.

## astack impact

Show the blast radius of a symbol across every index that is available. Each
layer answers a different question:

  codegraph   which symbols depend on this one
  gitnexus    which execution flows and processes are affected, with confidence
  graphify    which architecture nodes are reachable from this one

  astack impact validate_token
  astack impact validate_token --depth 4
  astack impact validate_token --direction downstream --include-tests

Options:

  --depth N                          relationship depth (default 3)
  --direction upstream|downstream    what depends on it / what it depends on
  --include-tests                    include test files in the GitNexus result

If one index is missing, the other layers still answer. Exit 3 means no index
exists; exit 2 means indexes exist but none could answer.

## astack changes

Map uncommitted changes to indexed symbols and affected execution flows.

  astack changes                  # unstaged changes
  astack changes staged
  astack changes all
  astack changes compare --base-ref main

Scopes: unstaged (default), staged, all, compare. Use `--branch NAME` to target
a per-branch index.

Requires a GitNexus index. This is the fastest way to answer "what did I just
touch, and what does it reach?"

## astack ask

Ask the Graphify architecture graph a question in natural language. Graphify
walks the graph breadth-first from the question's keywords, so this works best
for architecture and "how does X relate to Y" questions.

  astack ask "how does the retry policy reach the queue"
  astack ask "where are feature flags read" --budget 4000 --depth 3
  astack ask "what owns tenant isolation" --save

Options:

  --budget N     cap the answer at N tokens (default from .graphifyrc, else 2000)
  --depth N      traversal depth 1-6
  --save         also record the Q&A in graphify-out/memory for the feedback loop

Exit code 3 means the question is ambiguous (Graphify lists candidates), 4 means
no node matched. astack propagates those codes.

## astack hubs

List the most connected nodes in the architecture graph. These are the files,
modules, or concepts that everything depends on; changes there deserve extra
review.

  astack hubs
  astack hubs --top 25
  astack hubs --json

## astack help

Print this guide, or one section of it.

  astack help
  astack help index
  astack help impact
  astack help --pager

`astack -h` and `astack --help` stay compact and conventional. `astack help`
is the long-form manual. Paging only happens with `--pager` on a terminal.

## astack completions

Generate shell completions on stdout.

  astack completions bash  > ~/.local/share/bash-completion/completions/astack
  astack completions zsh   > ~/.zfunc/_astack
  astack completions fish  > ~/.config/fish/completions/astack.fish

## Workflows

### Understand an unfamiliar repository

  1. astack index
  2. astack status
  3. astack hubs                  # what is central
  4. astack flows "startup"       # how the program runs
  5. astack explore "<area>"      # symbols and call paths
  6. astack ask "how does X work" # architecture and docs

Stop when the answer is specific enough. Do not read the whole tree.

### Change code safely

  1. astack explore <symbol>      # find the implementation
  2. astack impact <symbol>       # who depends on it
  3. edit
  4. astack changes               # what the diff reaches
  5. astack impact <symbol>       # re-check after the edit
  6. run the tests named by the tool output

### Review a diff

  1. astack sync
  2. astack changes all
  3. astack impact <each changed symbol>
  4. astack hubs                  # flag changes to central nodes

### Reverse engineer a legacy system

Start broad, then narrow, and keep evidence:

  1. astack index
  2. astack hubs                  # structural centers
  3. astack flows "<business action>"
  4. astack explore "<domain term>"
  5. astack ask "where is <rule> enforced"
  6. write findings with file and symbol references, not prose alone

Treat every generated explanation as a hypothesis until a source location
confirms it. The graphs are good at pointing; they are not a substitute for
reading the cited code.

## Configuration

Optional `.astack.toml` or `astack.toml`, found by walking up from the working
directory:

  [tools]
  codegraph = "codegraph"
  gitnexus  = "gitnexus"
  graphify  = "graphify"

Environment overrides take precedence:

  ASTACK_CODEGRAPH_BIN
  ASTACK_GITNEXUS_BIN
  ASTACK_GRAPHIFY_BIN
  NO_COLOR

## Exit codes

  0   success
  1   usage, configuration, or unexpected error
  2   an external tool failed
  3   missing prerequisite: tool not installed, or index not built

Passthrough commands propagate a tool's own nonzero exit code.

## Troubleshooting

  "missing: GitNexus is not installed"
      npm i -g gitnexus, then astack status

  "no GitNexus index"
      astack index --only flows

  "no Graphify graph"
      astack index --only graph

  status says stale
      astack sync

  index step failed
      run the same command with -v to see the exact argv, then run the tool
      directly to read its full error

  help is hard to read in a narrow terminal
      astack help <topic> prints one section; --pager opens it in less

## Tool notes

  CodeGraph   MIT. One MCP tool by default. `codegraph install` wires agents.
  GitNexus    PolyForm Noncommercial 1.0.0. Commercial use needs a license from
              Akon Labs. astack is a thin wrapper and grants no GitNexus rights.
  Graphify    Apache-2.0. PyPI package is `graphifyy` (two y's). Handles code,
              docs, PDFs, images, and a memory feedback loop.

Generated indexes are local build artifacts. Keep .codegraph/, .gitnexus/, and
graphify-out/ out of version control.