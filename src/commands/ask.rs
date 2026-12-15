use anyhow::Result;

use crate::cli::AskArgs;
use crate::commands::{Context, passthrough, tool_present};
use crate::tools::{Tool, graphify};

pub fn run(ctx: &Context, args: &AskArgs) -> Result<u8> {
    let tool = Tool::Graphify;
    if !tool_present(ctx, tool) {
        return Ok(3);
    }
    let graph = ctx.root.join("graphify-out/graph.json");
    if !graph.exists() {
        eprintln!(
            "{} no Graphify graph; run `astack index --only graph`",
            ctx.ui.warn("hint:")
        );
        return Ok(3);
    }

    let question = args.question.join(" ");
    let program = ctx.program(tool);
    let spec = graphify::query(&program, &graph, &question, args.budget, args.depth);

    if !args.save {
        return passthrough(ctx, spec);
    }

    let output = ctx.runner.capture(&spec)?;
    print!("{}", output.stdout);
    if !output.stdout.is_empty() && !output.stdout.ends_with('\n') {
        println!();
    }
    if !output.stderr.is_empty() {
        eprint!("{}", output.stderr);
    }
    if !output.success() {
        return Ok(match output.code {
            Some(code) => code.clamp(1, 255) as u8,
            None => 2,
        });
    }

    let answer: String = output.stdout.chars().take(8000).collect();
    let save = graphify::save_result(&program, &question, &answer);
    let _ = ctx.runner.run(&save);
    Ok(0)
}
