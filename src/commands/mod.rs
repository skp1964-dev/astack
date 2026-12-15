use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::cli::Cli;
use crate::config::Config;
use crate::exec::{CommandSpec, DryRunRunner, RealRunner, Runner};
use crate::tools::Tool;
use crate::ui::Ui;

pub mod ask;
pub mod changes;
pub mod explore;
pub mod flows;
pub mod help;
pub mod hubs;
pub mod impact;
pub mod index;
pub mod status;
pub mod sync;

pub struct Context {
    pub root: PathBuf,
    pub config: Config,
    pub runner: Box<dyn Runner>,
    pub ui: Ui,
    pub json: bool,
}

impl Context {
    pub fn new(cli: &Cli) -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let root = project_root(&cwd);
        let config = Config::load(&root);
        let runner: Box<dyn Runner> = if cli.dry_run {
            Box::new(DryRunRunner)
        } else {
            Box::new(RealRunner {
                verbose: cli.verbose,
            })
        };
        Self {
            root,
            config,
            runner,
            ui: Ui::new(cli.no_color),
            json: cli.json,
        }
    }

    pub fn program(&self, tool: Tool) -> String {
        let env_key = match tool {
            Tool::Codegraph => "ASTACK_CODEGRAPH_BIN",
            Tool::Gitnexus => "ASTACK_GITNEXUS_BIN",
            Tool::Graphify => "ASTACK_GRAPHIFY_BIN",
        };
        if let Some(value) = std::env::var_os(env_key) {
            return value.to_string_lossy().into_owned();
        }
        self.config
            .tool_override(tool.binary())
            .map(str::to_string)
            .unwrap_or_else(|| tool.binary().to_string())
    }
}

pub fn tool_present(ctx: &Context, tool: Tool) -> bool {
    let program = ctx.program(tool);
    if ctx.runner.which(&program).is_some() {
        return true;
    }
    eprintln!(
        "{} {} is not installed — {}",
        ctx.ui.error("missing:"),
        tool.label(),
        tool.install_hint()
    );
    false
}

pub fn execute_step(ctx: &Context, label: &str, spec: &CommandSpec) -> bool {
    println!("{} {}", ctx.ui.heading("==>"), label);
    let started = Instant::now();
    match ctx.runner.run(spec) {
        Ok(output) if output.success() => {
            println!(
                "{} {} ({:.1}s)",
                ctx.ui.ok("ok"),
                label,
                started.elapsed().as_secs_f64()
            );
            true
        }
        Ok(output) => {
            if !output.stderr.is_empty() {
                eprint!("{}", output.stderr);
            }
            let code = output
                .code
                .map_or_else(|| "signal".to_string(), |code| code.to_string());
            println!("{} {} (exit {code})", ctx.ui.error("failed"), label);
            false
        }
        Err(err) => {
            eprintln!("{} {err:#}", ctx.ui.error("failed"));
            false
        }
    }
}

pub fn passthrough(ctx: &Context, spec: CommandSpec) -> anyhow::Result<u8> {
    let output = ctx.runner.run(&spec)?;
    Ok(match output.code {
        Some(0) => 0,
        Some(code) => code.clamp(1, 255) as u8,
        None => 2,
    })
}

fn project_root(cwd: &Path) -> PathBuf {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(cwd)
        .output();
    if let Ok(output) = output {
        if output.status.success() {
            let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !root.is_empty() {
                return PathBuf::from(root);
            }
        }
    }
    cwd.to_path_buf()
}
