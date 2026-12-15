use anyhow::Result;

use crate::cli::HubsArgs;
use crate::commands::{Context, passthrough, tool_present};
use crate::tools::{Tool, graphify};

pub fn run(ctx: &Context, args: &HubsArgs) -> Result<u8> {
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
    let spec = graphify::god_nodes(&ctx.program(tool), &graph, args.top, ctx.json);
    passthrough(ctx, spec)
}
