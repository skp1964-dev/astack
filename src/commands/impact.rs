use anyhow::Result;

use crate::cli::ImpactArgs;
use crate::commands::Context;
use crate::exec::CommandSpec;
use crate::tools::{Tool, codegraph, gitnexus, graphify};

pub fn run(ctx: &Context, args: &ImpactArgs) -> Result<u8> {
    let codegraph_index = ctx.root.join(".codegraph").exists();
    let gitnexus_index = ctx.root.join(".gitnexus").exists();
    let graph_file = ctx.root.join("graphify-out/graph.json");
    let graph_index = graph_file.exists();

    if !codegraph_index && !gitnexus_index && !graph_index {
        eprintln!(
            "{} no indexes found; run `astack index`",
            ctx.ui.warn("hint:")
        );
        return Ok(3);
    }

    let mut answered = 0;

    if codegraph_index {
        let spec = codegraph::impact(
            &ctx.program(Tool::Codegraph),
            &ctx.root,
            &args.symbol,
            args.depth,
        );
        if section(ctx, &format!("codegraph: {}", args.symbol), &spec) {
            answered += 1;
        }
    }

    if gitnexus_index {
        let spec = gitnexus::impact(
            &ctx.program(Tool::Gitnexus),
            &ctx.root,
            &args.symbol,
            args.direction.as_str(),
            args.depth,
            args.include_tests,
        );
        if section(ctx, &format!("gitnexus: {}", args.symbol), &spec) {
            answered += 1;
        }
    }

    if graph_index {
        let spec = graphify::affected(
            &ctx.program(Tool::Graphify),
            &graph_file,
            &args.symbol,
            args.depth,
        );
        if section(ctx, &format!("graphify: {}", args.symbol), &spec) {
            answered += 1;
        }
    }

    println!();
    if answered == 0 {
        eprintln!(
            "{} no index could answer; run `astack index`",
            ctx.ui.error("failed:")
        );
        Ok(2)
    } else {
        println!(
            "{} {answered} of 3 index layer(s) answered",
            ctx.ui.ok("ok:")
        );
        Ok(0)
    }
}

fn section(ctx: &Context, title: &str, spec: &CommandSpec) -> bool {
    println!();
    println!("{}", ctx.ui.heading(&format!("== {title} ==")));
    if ctx.runner.which(&spec.program).is_none() {
        println!("  {}", ctx.ui.warn("tool not installed"));
        return false;
    }
    match ctx.runner.capture(spec) {
        Ok(output) => {
            print!("{}", output.stdout);
            if !output.stdout.is_empty() && !output.stdout.ends_with('\n') {
                println!();
            }
            if !output.stderr.is_empty() {
                eprint!("{}", output.stderr);
            }
            output.success()
        }
        Err(err) => {
            eprintln!("  {err:#}");
            false
        }
    }
}
