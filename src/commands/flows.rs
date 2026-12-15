use anyhow::Result;

use crate::cli::FlowsArgs;
use crate::commands::{Context, passthrough, tool_present};
use crate::tools::{Tool, gitnexus};

pub fn run(ctx: &Context, args: &FlowsArgs) -> Result<u8> {
    let tool = Tool::Gitnexus;
    if !tool_present(ctx, tool) {
        return Ok(3);
    }
    if !ctx.root.join(".gitnexus").exists() {
        eprintln!(
            "{} no GitNexus index; run `astack index --only flows`",
            ctx.ui.warn("hint:")
        );
        return Ok(3);
    }
    let mut spec = gitnexus::query(&ctx.program(tool), &ctx.root, &args.concept, args.limit);
    if !args.extra.is_empty() {
        spec = spec.args(args.extra.clone());
    }
    passthrough(ctx, spec)
}
