use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(
    name = "astack",
    version,
    about = "Agent stack helper: build and query code knowledge graphs",
    long_about = "astack is a single entry point for the code knowledge graphs that AI coding agents use.\n\nRun `astack help` for the full guide with workflows and examples.",
    disable_help_subcommand = true,
    propagate_version = true,
    arg_required_else_help = true
)]
pub struct Cli {
    /// Print the commands that would run, without running them.
    #[arg(long, global = true)]
    pub dry_run: bool,

    /// Show each external command before it runs.
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Disable colored output.
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Emit JSON where the command supports it.
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: CliCommand,
}

#[derive(Subcommand, Debug)]
pub enum CliCommand {
    /// Show tool and index health.
    Status(StatusArgs),
    /// Build or refresh the code knowledge indexes.
    Index(IndexArgs),
    /// Refresh the indexes incrementally.
    Sync,
    /// Explore code with CodeGraph: symbols, source, call paths.
    Explore(ExploreArgs),
    /// Trace execution flows with GitNexus.
    Flows(FlowsArgs),
    /// Show the blast radius of a symbol across all indexes.
    Impact(ImpactArgs),
    /// Map uncommitted changes to symbols and execution flows.
    Changes(ChangesArgs),
    /// Ask the architecture graph a question.
    Ask(AskArgs),
    /// List the most connected architectural nodes.
    Hubs(HubsArgs),
    /// Print the long-form guide.
    Help(HelpArgs),
    /// Generate shell completions.
    Completions(CompletionsArgs),
}

#[derive(Args, Debug)]
pub struct StatusArgs {}

#[derive(Args, Debug)]
pub struct IndexArgs {
    /// Limit the build to one or more layers.
    #[arg(long, value_enum, value_delimiter = ',', value_name = "TARGET")]
    pub only: Vec<IndexTarget>,

    /// Force a full rebuild instead of an incremental refresh.
    #[arg(short, long)]
    pub force: bool,

    /// Let GitNexus update AGENTS.md and CLAUDE.md.
    #[arg(long)]
    pub with_agents_md: bool,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexTarget {
    /// CodeGraph symbol index.
    Code,
    /// GitNexus execution-flow index.
    Flows,
    /// Graphify architecture graph.
    Graph,
    /// All three layers.
    All,
}

#[derive(Args, Debug)]
pub struct ExploreArgs {
    /// Symbol, file, or question to explore.
    #[arg(required = true, num_args = 1.., value_name = "QUERY")]
    pub query: Vec<String>,

    /// Maximum number of files to include source from.
    #[arg(long, value_name = "N")]
    pub max_files: Option<usize>,

    /// Extra arguments forwarded to codegraph.
    #[arg(last = true, value_name = "ARG")]
    pub extra: Vec<String>,
}

#[derive(Args, Debug)]
pub struct FlowsArgs {
    /// Concept or execution flow to search for.
    #[arg(required = true, num_args = 1.., value_name = "CONCEPT")]
    pub concept: Vec<String>,

    /// Maximum number of processes to return.
    #[arg(short, long, value_name = "N")]
    pub limit: Option<usize>,

    /// Extra arguments forwarded to gitnexus.
    #[arg(last = true, value_name = "ARG")]
    pub extra: Vec<String>,
}

#[derive(Args, Debug)]
pub struct ImpactArgs {
    /// Symbol whose blast radius to inspect.
    pub symbol: String,

    /// Maximum relationship depth.
    #[arg(long, default_value_t = 3, value_name = "N")]
    pub depth: u8,

    /// Direction of the blast radius.
    #[arg(long, value_enum, default_value_t = Direction::Upstream)]
    pub direction: Direction,

    /// Include test files in the GitNexus result.
    #[arg(long)]
    pub include_tests: bool,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// What depends on this symbol.
    Upstream,
    /// What this symbol depends on.
    Downstream,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Upstream => "upstream",
            Self::Downstream => "downstream",
        }
    }
}

#[derive(Args, Debug)]
pub struct ChangesArgs {
    /// What to analyze.
    #[arg(default_value = "unstaged", value_parser = ["unstaged", "staged", "all", "compare"])]
    pub scope: String,

    /// Base branch or commit for the compare scope.
    #[arg(long, value_name = "REF")]
    pub base_ref: Option<String>,

    /// Scope to a specific branch index.
    #[arg(long, value_name = "NAME")]
    pub branch: Option<String>,
}

#[derive(Args, Debug)]
pub struct AskArgs {
    /// Question for the architecture graph.
    #[arg(required = true, num_args = 1.., value_name = "QUESTION")]
    pub question: Vec<String>,

    /// Token budget for the answer.
    #[arg(long, value_name = "N")]
    pub budget: Option<usize>,

    /// Traversal depth (1-6).
    #[arg(long, value_name = "N")]
    pub depth: Option<u8>,

    /// Save the answer to the graph memory feedback loop.
    #[arg(long)]
    pub save: bool,
}

#[derive(Args, Debug)]
pub struct HubsArgs {
    /// How many hubs to show.
    #[arg(long, default_value_t = 10, value_name = "N")]
    pub top: usize,
}

#[derive(Args, Debug)]
pub struct HelpArgs {
    /// Command to show help for.
    pub topic: Option<String>,

    /// Page the output when stdout is a terminal.
    #[arg(long)]
    pub pager: bool,
}

#[derive(Args, Debug)]
pub struct CompletionsArgs {
    /// Shell to generate completions for.
    #[arg(value_enum)]
    pub shell: ShellArg,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellArg {
    Bash,
    Zsh,
    Fish,
    Powershell,
    Elvish,
}
