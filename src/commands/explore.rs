use anyhow::Result;

use crate::cli::ExploreArgs;
use crate::commands::{Context, passthrough, tool_present};
use crate::tools::{Tool, codegraph};

pub fn run(ctx: &Context, args: &ExploreArgs) -> Result<u8> {
    let tool = Tool::Codegraph;
    if !tool_present(ctx, tool) {
        return Ok(3);
    }
    let mut spec = codegraph::explore(&ctx.program(tool), &ctx.root, &args.query, args.max_files);
    if !args.extra.is_empty() {
        spec = spec.args(args.extra.clone());
    }
    passthrough(ctx, spec)
}
