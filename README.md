# astack — agent stack helper

One command surface for the code knowledge graphs that AI coding agents use.
`astack` builds and queries three indexes so an agent spends fewer tokens
re-discovering structure:

- **CodeGraph** — symbols, call paths, impact, affected tests (`.codegraph/`).
- **GitNexus** — execution flows, blast radius, change detection (`.gitnexus/`).
- **Graphify** — code + docs architecture graph, visual map (`graphify-out/`).

## Quick start

```bash
mise trust
mise install
mise run build

astack index          # build all three indexes
astack status         # health, versions, freshness
astack explore auth   # symbols, source, call paths
astack impact login   # blast radius across all indexes
astack help           # long-form guide with workflows
```

## Commands

```
astack status [--json]
astack index [--only code|flows|graph] [--force]
astack sync
astack explore <query> [--max-files N]
astack flows <concept> [--limit N]
astack impact <symbol> [--depth N] [--direction upstream|downstream]
astack changes [unstaged|staged|all|compare] [--base-ref REF]
astack ask <question> [--budget N] [--depth N] [--save]
astack hubs [--top N]
astack help [topic] [--pager]
astack completions <bash|zsh|fish|powershell|elvish>
```

Global flags: `--dry-run`, `-v/--verbose`, `--no-color`, `--json`.

## Debian package

```bash
mise run package
sudo apt install ../astack_0.1.0_amd64.deb
```

The package installs `/usr/bin/astack`, the manual page, and bash/zsh/fish
completions. Remove build artifacts with `mise run package-clean`.

## Development

```bash
mise run check     # fmt --check + clippy -D warnings + test
mise run build
mise run install
```

The integration tests use fake `codegraph`, `gitnexus`, and `graphify`
executables on `PATH`; they never build a real index.

## Notes

- GitNexus is PolyForm Noncommercial 1.0.0. Commercial use needs a license from
  Akon Labs. `astack` is a thin wrapper and grants no GitNexus rights.
- Generated indexes stay out of git (see `.gitignore`).
- `astack index` passes `--skip-agents-md --skip-skills` to GitNexus by default.

See `PLAN.md` for the roadmap and `AGENTS.md` for the hand-off notes.