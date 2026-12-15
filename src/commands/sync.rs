use anyhow::Result;

use crate::commands::{Context, execute_step, tool_present};
use crate::tools::{Tool, codegraph, gitnexus, graphify};

pub fn run(ctx: &Context) -> Result<u8> {
    let mut failures = 0;
    if !run_code(ctx) {
        failures += 1;
    }
    if !run_flows(ctx) {
        failures += 1;
    }
    if !run_graph(ctx) {
        failures += 1;
    }

    println!();
    if failures == 0 {
        println!("{} all indexes refreshed", ctx.ui.ok("ok:"));
        Ok(0)
    } else {
        println!(
            "{} {failures} index step(s) failed",
            ctx.ui.error("failed:")
        );
        Ok(2)
    }
}

fn run_code(ctx: &Context) -> bool {
    let tool = Tool::Codegraph;
    if !tool_present(ctx, tool) {
        return false;
    }
    let program = ctx.program(tool);
    let exists = ctx.root.join(".codegraph").exists();
    let (label, spec) = if exists {
        ("codegraph sync", codegraph::sync(&program, &ctx.root))
    } else {
        ("codegraph init", codegraph::init(&program, &ctx.root))
    };
    execute_step(ctx, label, &spec)
}

fn run_flows(ctx: &Context) -> bool {
    let tool = Tool::Gitnexus;
    if !tool_present(ctx, tool) {
        return false;
    }
    let spec = gitnexus::analyze(&ctx.program(tool), &ctx.root, false, true, true);
    execute_step(ctx, "gitnexus analyze", &spec)
}

fn run_graph(ctx: &Context) -> bool {
    let tool = Tool::Graphify;
    if !tool_present(ctx, tool) {
        return false;
    }
    let spec = graphify::update(&ctx.program(tool), &ctx.root, false);
    execute_step(ctx, "graphify update", &spec)
}
