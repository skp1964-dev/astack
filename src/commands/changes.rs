use anyhow::Result;

use crate::cli::ChangesArgs;
use crate::commands::{Context, passthrough, tool_present};
use crate::tools::{Tool, gitnexus};

pub fn run(ctx: &Context, args: &ChangesArgs) -> Result<u8> {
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
    let spec = gitnexus::detect_changes(
        &ctx.program(tool),
        &ctx.root,
        &args.scope,
        args.base_ref.as_deref(),
        args.branch.as_deref(),
    );
    passthrough(ctx, spec)
}
