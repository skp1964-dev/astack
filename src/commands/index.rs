use anyhow::Result;

use crate::cli::{IndexArgs, IndexTarget};
use crate::commands::{Context, execute_step, tool_present};
use crate::tools::{Tool, codegraph, gitnexus, graphify};

pub fn run(ctx: &Context, args: &IndexArgs) -> Result<u8> {
    let targets = selected(args);
    let mut failures = 0;

    for target in &targets {
        let ok = match *target {
            "code" => run_code(ctx),
            "flows" => run_flows(ctx, args.force, args.with_agents_md),
            "graph" => run_graph(ctx, args.force),
            _ => unreachable!("unknown index target"),
        };
        if !ok {
            failures += 1;
        }
    }

    println!();
    if failures == 0 {
        println!(
            "{} {} index step(s) completed",
            ctx.ui.ok("ok:"),
            targets.len()
        );
        Ok(0)
    } else {
        println!(
            "{} {} of {} index step(s) failed",
            ctx.ui.error("failed:"),
            failures,
            targets.len()
        );
        Ok(2)
    }
}

fn selected(args: &IndexArgs) -> Vec<&'static str> {
    if args.only.is_empty() {
        return vec!["code", "flows", "graph"];
    }
    let mut targets = Vec::new();
    for target in &args.only {
        let items: &[&str] = match target {
            IndexTarget::All => &["code", "flows", "graph"],
            IndexTarget::Code => &["code"],
            IndexTarget::Flows => &["flows"],
            IndexTarget::Graph => &["graph"],
        };
        for item in items {
            if !targets.contains(item) {
                targets.push(*item);
            }
        }
    }
    targets
}

fn run_code(ctx: &Context) -> bool {
    let tool = Tool::Codegraph;
    if !tool_present(ctx, tool) {
        return false;
    }
    let program = ctx.program(tool);
    let exists = ctx.root.join(".codegraph").exists();
    let (label, spec) = if exists {
        ("codegraph index", codegraph::index(&program, &ctx.root))
    } else {
        ("codegraph init", codegraph::init(&program, &ctx.root))
    };
    execute_step(ctx, label, &spec)
}

fn run_flows(ctx: &Context, force: bool, with_agents_md: bool) -> bool {
    let tool = Tool::Gitnexus;
    if !tool_present(ctx, tool) {
        return false;
    }
    let spec = gitnexus::analyze(&ctx.program(tool), &ctx.root, force, !with_agents_md, true);
    execute_step(ctx, "gitnexus analyze", &spec)
}

fn run_graph(ctx: &Context, force: bool) -> bool {
    let tool = Tool::Graphify;
    if !tool_present(ctx, tool) {
        return false;
    }
    let spec = graphify::update(&ctx.program(tool), &ctx.root, force);
    execute_step(ctx, "graphify update", &spec)
}
